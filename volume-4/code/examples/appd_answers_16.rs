// harness: run data timeout=200
//! Appendix D: answers to the exercises of Chapter 16.

use bevy::prelude::*;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::Date;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::harmonics::Harmonics;
use orbiter_core::integrators::{Method, falling};
use orbiter_core::recording::Recording;
use orbiter_core::system::{CelestialBody, System};
use orbiter_sim::celestials::Rotation;
use orbiter_sim::{Clock, State, advance};
use volume_3::flight::{Failure, Flight};
use volume_4::coast::{BULGE, TO_THE_MOON, Trial};

/// Your town: its longitude and latitude in degrees. This one is Greenwich.
const TOWN: [f64; 2] = [0.0, 51.478];

// ANCHOR: seen
/// What somebody sees who stands on a planet.
struct Seen {
    /// The height of the station over the horizon, in degrees.
    station: f64,
    /// That of the Sun.
    sun: f64,
    /// Whether the Sun shines on the station.
    is_lit: bool,
}

/// The height over the horizon in degrees, for somebody at `eye`, as seen from the center.
fn height(eye: DVec3, target: DVec3) -> f64 {
    let up = eye.normalize();
    (target - eye).normalize().dot(up).asin().to_degrees()
}

fn look(world: &World, bodies: [Entity; 3], town: Place) -> Option<Seen> {
    let [station, earth, sun] =
        bodies.map(|body| world.get::<State>(body).map(|state| state.position));
    let (station, sun) = (station? - earth?, sun? - earth?);
    let date = world.resource::<Clock>().0.date();
    let planet = world.get::<Rotation>(bodies[1])?.0.attitude_at(date);
    let eye = planet * DVec3::from(town);
    let toward_sun = sun.normalize();
    // Behind the Earth, a body in the shadow is nearer to the axis than one radius.
    let is_behind = station.dot(toward_sun) < 0.0;
    let from_axis = station.reject_from(toward_sun).length();
    Some(Seen {
        station: height(eye, station),
        sun: height(eye, sun),
        is_lit: !is_behind || from_axis > town.radius,
    })
}
// ANCHOR_END: seen

// ANCHOR: bulge
/// Where a station is after some time around an Earth without a Moon, which pulls with
/// these numbers of its bulge.
fn after(
    seconds: f64,
    start: StateVector,
    earth: &CelestialBody,
    numbers: &[f64],
) -> StateVector {
    let mu = GRAVITATIONAL_CONSTANT * earth.mass;
    let field = Harmonics::zonal(earth.radius, mu, numbers);
    // The bulge is the same all around, so the axes need not turn with the Earth.
    let pull = falling(|_, position: DVec3| {
        field.sum(position).1 - mu / position.length().powi(3) * position
    });
    let count = (seconds / 5.0).ceil();
    (0..count as u32).fold(start, |state, _| {
        Method::Rk4.step(state, seconds / count, &pull)
    })
}

/// The same station with the bulge and without it.
fn bulge(orbiter: &Installation) -> Result<(), Failure> {
    let film = Recording::read(orbiter, "Space Shuttle to ISS").ok_or("a recording")?;
    let system = System::read(orbiter, "Sol")?;
    let mut bodies = system.bodies.iter();
    let earth = bodies
        .find(|body| body.name == "Earth")
        .ok_or("the Earth")?;
    let leg = film.tracks["ISS"].path.first().ok_or("a path")?;
    let (time, _) = *leg.samples.first().ok_or("a sample")?;
    let date = film.start.ok_or("a date")?;
    let start = leg.state_at(time, date, &earth.spin).ok_or("a state")?;
    // From the axes of the stars to those of the Earth, with the north up.
    let start = earth.spin.attitude_at(date).inverse() * start;

    let seconds = 7.96 * 3600.0;
    let [ball, real] =
        [&[][..], &BULGE[..1]].map(|numbers| after(seconds, start, earth, numbers));
    let plane = |state: StateVector| state.position.cross(state.velocity).normalize();
    let [flat, turned] = [plane(ball), plane(real)].map(|normal| normal.with_y(0.0));
    let node = flat.angle_between(turned);
    let difference = (real.position - ball.position) / 1e3;
    let across = difference.dot(plane(ball));
    let along = difference.dot(ball.velocity.normalize());
    println!("the node turns by {:.2} degrees", node.to_degrees());
    println!("the station is {:.0} km away", difference.length());
    println!("  {:.0} km to the side", across.abs());
    println!("  {:.0} km along its way", along.abs());
    Ok(())
}
// ANCHOR_END: bulge

fn named(world: &World, name: &str) -> Option<Entity> {
    let mut names = world.try_query_filtered::<(Entity, &Name), With<State>>()?;
    let mut names = names.iter(world);
    names.find_map(|(entity, own)| (own.as_str() == name).then_some(entity))
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("2. the way to the Moon with other steps");
    for step in [1.0, 10.0, 100.0] {
        let trial = Trial {
            step,
            ..Trial::default()
        };
        let (_, meters) = TO_THE_MOON.end(&orbiter, trial)?;
        println!("{step:6} s {meters:10.1} m");
    }

    println!("\n3. a little faster at the start");
    for push in [-0.001, -0.0005, 0.0, 0.0005, 0.0007, 0.001] {
        let trial = Trial {
            push,
            ..Trial::default()
        };
        let (_, meters) = TO_THE_MOON.end(&orbiter, trial)?;
        println!("{:6.1} mm/s {meters:7.0} m", push * 1e3);
    }

    println!("\n4. a station that does not know the bulge");
    bulge(&orbiter)?;

    println!("\n5. the station over the town");
    println!("rises                 minutes  highest    the Sun");
    let file = orbiter.read("Scenarios/Delta-glider/Docked at ISS.scn")?;
    let mut flight = Flight::begin(&orbiter, &file.text)?;
    let world = flight.app.world_mut();
    let find = |name| named(world, name).ok_or("a body");
    let bodies = [find("ISS")?, find("Earth")?, find("Sun")?];
    let [longitude, latitude] = TOWN.map(f64::to_radians);
    let town = Place {
        longitude,
        latitude,
        radius: 6.371_01e6,
    };
    // ANCHOR: passes
    let mut pass: Option<(f64, Seen)> = None;
    for _ in 0..(DAY / 10.0) as u32 {
        advance(world, 10.0);
        let date = world.resource::<Clock>().0.date();
        let seen = look(world, bodies, town).ok_or("a view")?;
        pass = match pass {
            None if seen.station > 0.0 => Some((date, seen)),
            Some((rise, best)) if seen.station > 0.0 => {
                let is_higher = seen.station > best.station;
                Some((rise, if is_higher { seen } else { best }))
            }
            Some((rise, best)) => {
                let is_bright = best.is_lit && best.sun < -6.0;
                println!(
                    "{} {:6.1} {:7.0}° {:9.0}°{}",
                    Date::from_mjd(rise),
                    (date - rise) * 1440.0,
                    best.station,
                    best.sun,
                    if is_bright { "   look up!" } else { "" },
                );
                None
            }
            None => None,
        };
    }
    // ANCHOR_END: passes
    Ok(())
}
