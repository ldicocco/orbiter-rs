// harness: run data timeout=300
//! Chapter 7: the same ships five hours later, in every way that somebody can choose.

use bevy::prelude::*;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::editing::{Axes, Conic, signed_degrees};
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::frames::Place;
use orbiter_core::gravity::StateVector;
use orbiter_core::settings::{Physics, Rules};
use orbiter_sim::celestials::{Mass, Orbits, Radius, Rotation};
use orbiter_sim::displays::Cockpit;
use orbiter_sim::editing::{Edit, create, edit};
use orbiter_sim::jump::{Moves, Way, jump};
use orbiter_sim::loading::Loaded;
use orbiter_sim::{Clock, SimulationPlugin, advance, session};

/// The mean radius of the Earth in meters, from its file.
const RADIUS: f64 = 6.371_01e6;
const FLIGHT: &str = "Scenarios/Delta-glider/Docked at ISS.scn";

/// The world with the station, a glider on its runway, and a ship on a path that leads
/// through the ground.
fn begin(orbiter: &Installation, file: &TextFile, physics: &Physics) -> Result<App> {
    let rules = Rules::default();
    let loaded = Loaded::with_rules(orbiter, file.clone(), &rules, physics)?;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 0.0 });
    session::begin(app.world_mut(), loaded, 0.0);

    let world = app.world_mut();
    let arrow = create(world, "Arrow", "ShuttlePB")?;
    let earth = named(world, "Earth")?;
    let (radius, mu) = size(world, earth)?;
    // Half an hour of flight, and at the moment it is at its highest point.
    let path = Conic {
        lowest: 0.5 * radius,
        eccentricity: 0.0,
        inclination: 0.5,
        node: 0.0,
        argument: 0.0,
        anomaly: std::f64::consts::PI,
    }
    .between(0.5 * radius, radius + 8e5);
    let &Rotation(spin) = world.get(earth).ok_or("no axis")?;
    let date = world.resource::<Clock>().date();
    let state = path.state(mu).ok_or("no path")?;
    let state = Axes::Equator.state(state, &spin, date);
    edit(world, arrow, Edit::Fly(earth, state))?;
    Ok(app)
}

fn named(world: &mut World, name: &str) -> Result<Entity> {
    let mut all = world.query::<(Entity, &Name)>();
    let found = all.iter(world).find(|(_, other)| other.as_str() == name);
    Ok(found.ok_or_else(|| format!("no {name}"))?.0)
}

/// The radius of a body and its gravitational parameter.
fn size(world: &World, body: Entity) -> Result<(f64, f64)> {
    let parts = world.entity(body).get_components::<(&Radius, &Mass)>();
    let (radius, mass) = parts?;
    Ok((radius.0, GRAVITATIONAL_CONSTANT * mass.0))
}

/// Where a ship is, seen from the stars and seen from the ground.
fn seen(world: &World, ship: Entity) -> Result<(StateVector, Place)> {
    let &Orbits(body) = world.get(ship).ok_or("no orbit")?;
    let motion = Cockpit { world, ship }.motion(ship, body);
    let state = motion.ok_or("no ship")?;
    let &Rotation(spin) = world.get(body).ok_or("no axis")?;
    let date = world.resource::<Clock>().date();
    let place = Place::from(Axes::Ground.view(state, &spin, date).position);
    Ok((state, place))
}

/// A number with a few digits behind the point, and without a sign if they are all zero.
fn rounded(number: f64, digits: i32) -> f64 {
    let factor = 10_f64.powi(digits);
    (number * factor).round() / factor + 0.0
}

fn station(app: &mut App) -> Result<StateVector> {
    let station = named(app.world_mut(), "ISS")?;
    Ok(seen(app.world(), station)?.0)
}

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let file = orbiter.read(FLIGHT)?;
    let ball = Physics::default();
    let real = Physics {
        uneven_gravity: true,
        ..Physics::default()
    };
    println!("Five hours later:");
    println!("               seen from       moved over the ground");
    println!("ship   way     the stars        east    north    altitude");
    for (name, ways) in [
        ("ISS", &[Way::Orbit, Way::Space, Way::Ground][..]),
        ("Arrow", &[Way::Orbit, Way::Space, Way::Ground]),
        ("GL-01", &[Way::Orbit]),
    ] {
        // ANCHOR: ways
        for &way in ways {
            let mut app = begin(&orbiter, &file, &ball)?;
            let world = app.world_mut();
            let ship = named(world, name)?;
            let (state, place) = seen(world, ship)?;
            let date = world.resource::<Clock>().date() + 5.0 / 24.0;
            let moves = Moves {
                orbiting: way,
                falling: way,
            };
            jump(world, date, moves);
            let (later, there) = seen(world, ship)?;
            // ANCHOR_END: ways
            let angle = state.position.angle_between(later.position).to_degrees();
            let east = signed_degrees(there.longitude - place.longitude);
            let north = (there.latitude - place.latitude).to_degrees();
            let [angle, east, north] = [angle, east, north].map(|it| rounded(it, 2));
            let height = rounded((there.radius - RADIUS) / 1e3, 1);
            let way = format!("{way:?}");
            println!(
                "{name:6} {way:7} {angle:7.2}° {east:+12.2}° {north:+7.2}° {height:11.1} km"
            );
        }
    }

    println!("\nThe Space Station after a flight, compared with a jump:");
    println!("the Earth pulls  hours  along the orbit    to the side       up");
    for (gravity, physics) in [("as a ball", ball), ("as it is", real)] {
        let mut flown = begin(&orbiter, &file, &physics)?;
        let mut hours = 0;
        for until in [1, 5, 24] {
            // ANCHOR: compare
            for _ in 0..(until - hours) * 360 {
                advance(flown.world_mut(), 10.0);
            }
            hours = until;
            let mut jumped = begin(&orbiter, &file, &physics)?;
            let date = flown.world().resource::<Clock>().date();
            jump(jumped.world_mut(), date, Moves::default());
            // ANCHOR_END: compare
            let [flight, simple] = [station(&mut flown)?, station(&mut jumped)?];
            // Along the orbit of the jump, across it, and up.
            let up = simple.position.normalize();
            let side = simple.angular_momentum().normalize();
            let along = up.cross(side);
            let radius = simple.position.length();
            let [forward, high] = [along, up].map(|axis| flight.position.dot(axis));
            let ahead = radius * forward.atan2(high);
            let beside = flight.position.dot(side);
            let above = flight.position.length() - radius;
            let [ahead, beside, above] =
                [ahead, beside, above].map(|way| rounded(way / 1e3, 1));
            println!(
                "{gravity:15} {until:6} {ahead:13.1} km {beside:11.1} km {above:5.1} km"
            );
        }
    }
    Ok(())
}
