// harness: run tiles timeout=120
//! The flight of the User Manual, Chapter 21: a Delta-glider follows the checklist from
//! the runway in Florida to the orbit of the space station. The figures of the chapter
//! read the second table.

use bevy::prelude::Entity;
use orbiter_core::attitude::Leveled;
use orbiter_core::autopilot::Direction;
use orbiter_core::constants::DAY;
use orbiter_core::elements::Orbit;
use orbiter_core::files::Installation;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::vessel::{Device, Group};
use orbiter_sim::animations::Turn;
use volume_2::flight as pilot;
use volume_3::flight::{Failure, Flight};
use volume_3::steering::Wish;

/// 15:08 UT on the 15th of March 2001, when the pilot opens the throttle.
const START: f64 = 51983.0 + (15.0 + 8.0 / 60.0) / 24.0;

/// The heading of the climb, in degrees.
const COURSE: f64 = 140.0;

/// The distance from the center of the Earth at which the engines stop, in meters.
const TARGET: f64 = 6.731e6;

/// The mean radius of the Earth, in meters.
const RADIUS: f64 = 6.37101e6;

/// The Delta-glider without the fuel of its main engines: the hull and the tank of the
/// small thrusters, in kilograms.
const DRY: f64 = 11_600.0;

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let scenario = orbiter.read("Scenarios/Checklists/Mission 1 - DG to ISS.scn")?;
    let mut flight = Flight::begin(&orbiter, &scenario.text)?;
    let wait = (START - date(&flight)) * DAY;
    flight.wait(wait, wait / 600.0);

    println!(
        "a Delta-glider of {:.0} kg starts at 15:08 UT",
        flight.mass()
    );
    println!("   time  event            altitude   over the ground    nose   RInc");
    let mut log = Log::default();
    log.event(&flight, "full thrust");
    let run = run(&mut flight, &mut log);
    turn(&mut flight, &mut log);
    climb(&mut flight, &mut log);
    let off = flight.orbit();
    let growth = apoapsis_growth(&flight);
    circle(&mut flight, &mut log)?;

    let orbit = flight.orbit();
    let heights = |orbit: Orbit| {
        let highest = orbit.apoapsis_distance().unwrap_or(f64::NAN);
        [orbit.periapsis_distance(), highest].map(|radius| (radius - RADIUS) / 1e3)
    };
    let [[lowest, highest], [low, high]] = [heights(off), heights(orbit)];
    println!("runway: {run:.0} m");
    println!(
        "engines off: {lowest:.0} x {highest:.0} km, and {growth:.1} km more for every m/s"
    );
    println!(
        "at the end: {low:.0} x {high:.0} km, {:.1} min, {:.0} kg of fuel in the main tank",
        orbit.period().unwrap_or(f64::NAN) / 60.0,
        flight.mass() - DRY
    );
    println!("the station is {:.1}° ahead", ahead(&flight));
    println!("\nthe same flight, seen from the center of the Earth");
    println!(
        "    time   altitude      angle       ahead          up    nose       mass  event"
    );
    log.print();
    Ok(())
}

/// The run on the runway, with a pull at 150 m/s. Returns its length in meters.
fn run(flight: &mut Flight, log: &mut Log) -> f64 {
    let runway = flight.around().angles.heading;
    let start = flight.around().height();
    let level = |pitch: f64| {
        DQuat::from(Leveled {
            heading: runway,
            pitch: pitch.to_radians(),
            bank: 0.0,
        })
    };
    let mut way = 0.0;
    flight.throttle(Group::Main, 1.0);
    flight.fly_as(60.0, |flight| {
        log.note(flight);
        way += flight.around().speed() * 0.1;
        (flight.around().speed() < 150.0).then(|| level(0.0))
    });
    log.event(flight, "pull");
    flight.fly_as(60.0, |flight| {
        log.note(flight);
        way += flight.around().speed() * 0.1;
        (flight.around().height() < start + 1.0).then(|| level(10.0))
    });
    log.event(flight, "in the air");
    way
}

/// A right turn to the course of the climb, with 60 degrees of bank.
fn turn(flight: &mut Flight, log: &mut Log) {
    flight.operate(Device::Gear, Turn::Close);
    flight.fly(5.0, |flight| {
        log.note(flight);
        Some(climb_at(flight, 8.0, 0.0))
    });
    flight.fly(120.0, |flight| {
        log.note(flight);
        let heading = flight.around().angles.heading.to_degrees();
        let left = (COURSE - heading + 180.0).rem_euclid(360.0) - 180.0;
        (left.abs() > 10.0).then(|| climb_at(flight, 8.0, -60.0))
    });
}

/// First up, then along the horizon.
fn climb(flight: &mut Flight, log: &mut Log) {
    log.event(flight, "nose to 70°");
    flight.fly_as(300.0, |flight| {
        log.note(flight);
        (flight.around().altitude < 30e3).then(|| nose(flight, COURSE, 70.0))
    });
    log.event(flight, "nose to 20°");
    let [mut course, mut step] = [COURSE, 2.0];
    let mut last = f64::INFINITY;
    let mut ticks = 0u32;
    flight.fly_as(1500.0, |flight| {
        log.note(flight);
        ticks += 1;
        if ticks.is_multiple_of(600) {
            log.event(flight, "");
        }
        // Every twenty seconds a look at the angle between the planes. If it grows, the
        // other side is better.
        if ticks.is_multiple_of(200) {
            let angle = between_planes(flight);
            if angle > last {
                step = -step;
                course += step;
            }
            last = angle;
        }
        if apoapsis(flight) > 6.6e6 {
            flight.throttle(Group::Main, 0.25);
        }
        // The vertical speed stays between 0 and 100 m/s.
        let rise = flight.around().velocity.y;
        let wanted = 60.0 - 0.6 * (rise - 60.0).clamp(-100.0, 200.0);
        let pitch = (20.0 + 0.1 * (wanted - rise)).clamp(0.0, 25.0);
        (apoapsis(flight) < TARGET).then(|| nose(flight, course, pitch))
    });
    flight.throttle(Group::Main, 0.0);
    log.event(flight, "engines off");
}

/// The way to the highest point, and the burn that makes a circle there.
fn circle(flight: &mut Flight, log: &mut Log) -> Result<(), Failure> {
    let ship = flight.ship;
    steer(flight, |flight| flight.point(Direction::Prograde));
    let left = |flight: &Flight| flight.orbit().time_to_apoapsis(0.0);
    while left(flight).ok_or("an ellipse")? > 63.0 {
        log.note(flight);
        flight.wait(60.0, 1.0);
    }
    let rest = left(flight).ok_or("an ellipse")? - 3.0;
    flight.wait(rest, rest / 60.0);
    log.event(flight, "second burn");
    let [mass, speed] = [flight.mass(), flight.velocity().length()];
    let seconds = steer(flight, |flight| {
        let [_, seconds] = flight.burn(1.0, |flight| {
            let (StateVector { position, velocity }, mu) = flight.motion(ship);
            velocity.length() > (mu / position.length()).sqrt()
        });
        seconds
    });
    log.event(flight, "in orbit");
    println!(
        "second burn: {:.0} m/s, {seconds:.1} s, {:.0} kg of fuel",
        flight.velocity().length() - speed,
        mass - flight.mass()
    );
    Ok(())
}

/// Lets the pilot of Volume 2 do something, who knows the autopilot.
fn steer<T>(flight: &mut Flight, order: impl FnOnce(&mut pilot::Flight) -> T) -> T {
    let ship = flight.ship;
    let mut other = pilot::Flight {
        app: std::mem::take(&mut flight.app),
        ship,
        station: ship,
    };
    let answer = order(&mut other);
    flight.app = other.app;
    answer
}

fn date(flight: &Flight) -> f64 {
    flight.cockpit().clock().date()
}

/// The largest distance from the center of the Earth, in meters. `ApR` on the screen.
fn apoapsis(flight: &Flight) -> f64 {
    flight.orbit().apoapsis_distance().unwrap_or(f64::INFINITY)
}

/// How much farther out the highest point is for every m/s more, in kilometers.
fn apoapsis_growth(flight: &Flight) -> f64 {
    let (motion, mu) = flight.motion();
    let faster = StateVector {
        velocity: motion.velocity + motion.velocity.normalize(),
        ..motion
    };
    let faster = Orbit::from_state(faster, mu);
    (faster.apoapsis_distance().unwrap_or(f64::NAN) - apoapsis(flight)) / 1e3
}

/// The space station.
fn station(flight: &Flight) -> Option<StateVector> {
    let cockpit = flight.cockpit();
    let is_station = |ship: &Entity| cockpit.name(*ship) == "ISS";
    let station = cockpit.ships().into_iter().find(is_station)?;
    cockpit.motion(station, cockpit.center(flight.ship)?)
}

/// The angle between the orbit and that of the station, in degrees.
fn between_planes(flight: &Flight) -> f64 {
    station(flight).map_or(f64::NAN, |station| {
        let (ship, _) = flight.motion();
        let [ship, station] = [ship, station].map(normal);
        ship.angle_between(station).to_degrees()
    })
}

/// How far the station is ahead on its orbit, in degrees.
fn ahead(flight: &Flight) -> f64 {
    station(flight).map_or(f64::NAN, |station| {
        let (ship, _) = flight.motion();
        angle(normal(station), ship.position, station.position).to_degrees()
    })
}

/// The axis around which something flies. Our frames are left-handed.
fn normal(motion: StateVector) -> DVec3 {
    motion.position.cross(motion.velocity).normalize()
}

/// The angle from one direction to another around an axis.
fn angle(axis: DVec3, from: DVec3, to: DVec3) -> f64 {
    from.cross(to).dot(axis).atan2(from.dot(to))
}

/// Holds the angle of the path with the elevator, at a bank. All angles in degrees.
fn climb_at(flight: &Flight, climb: f64, bank: f64) -> Wish {
    let around = flight.around();
    let now = (around.velocity.y / around.speed()).asin().to_degrees();
    let load = 1.0 / bank.to_radians().cos();
    Wish {
        attack: (4.0 * load + climb - now).clamp(0.0, 14.0),
        bank,
    }
}

/// Raises or lowers the nose with three degrees per second to an angle above the horizon,
/// on a course. In thick air the angle of attack stays small.
fn nose(flight: &Flight, course: f64, pitch: f64) -> DQuat {
    let around = flight.around();
    let now = around.angles.pitch.to_degrees();
    let mut pitch = now + (pitch - now).clamp(-3.0, 3.0);
    if around.stream.dynamic_pressure() > 1e3 {
        let path = (around.velocity.y / around.speed()).asin().to_degrees();
        pitch = pitch.clamp(path - 3.0, path + 14.0);
    }
    DQuat::from(Leveled {
        heading: course.to_radians(),
        pitch: pitch.to_radians(),
        bank: 0.0,
    })
}

/// A moment of the flight.
#[derive(Clone, Copy, Debug)]
struct Moment {
    /// What the pilot does now.
    event: &'static str,
    /// In seconds.
    time: f64,
    motion: StateVector,
    /// The nose above the horizon, in degrees.
    pitch: f64,
    mass: f64,
}

/// The flight as somebody writes it down who sits in the center of the Earth.
#[derive(Debug, Default)]
struct Log(Vec<Moment>);

impl Log {
    /// Keeps a moment every five seconds, and later every ten.
    fn note(&mut self, flight: &Flight) {
        let time = (date(flight) - START) * DAY;
        let pause = if time < 240.0 { 4.95 } else { 9.95 };
        if self.0.last().is_none_or(|last| time - last.time > pause) {
            self.keep(flight, "");
        }
    }

    fn keep(&mut self, flight: &Flight, event: &'static str) {
        self.0.push(Moment {
            event,
            time: (date(flight) - START) * DAY,
            motion: flight.motion().0,
            pitch: flight.around().angles.pitch.to_degrees(),
            mass: flight.mass(),
        });
    }

    /// Keeps a moment, and prints it as the pilot sees it.
    fn event(&mut self, flight: &Flight, event: &'static str) {
        if !event.is_empty() {
            self.keep(flight, event);
        }
        let around = flight.around();
        let seconds = ((date(flight) - START) * DAY).round();
        println!(
            "{:>4.0}:{:02.0}  {event:<14}{:>8.1} km{:>13.0} m/s{:>7.0}°{:>6.2}°",
            (seconds / 60.0).floor(),
            seconds % 60.0,
            around.altitude / 1e3,
            around.speed(),
            around.angles.pitch.to_degrees(),
            between_planes(flight),
        );
    }

    /// All moments, in the plane of the last one.
    fn print(&self) {
        let [Some(first), Some(last)] = [self.0.first(), self.0.last()] else {
            return;
        };
        let axis = normal(last.motion);
        for moment in &self.0 {
            let StateVector { position, velocity } = moment.motion;
            let up = position.normalize();
            println!(
                "{:>6.1} s{:>8.2} km{:>10.4}°{:>8.1} m/s{:>8.1} m/s{:>7.1}°{:>8.0} kg  {}",
                moment.time,
                (position.length() - RADIUS) / 1e3,
                angle(axis, first.motion.position, position)
                    .to_degrees()
                    .max(0.0),
                velocity.dot(axis.cross(up)),
                velocity.dot(up),
                moment.pitch,
                moment.mass,
                moment.event
            );
        }
    }
}
