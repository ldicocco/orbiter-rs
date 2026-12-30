// harness: run data timeout=300
//! Answers to the exercises of Volume 4, Chapter 7.

use std::f64::consts::TAU;
use std::str::FromStr;

use bevy::prelude::*;
use orbiter_core::dates::{Date, tt_to_utc};
use orbiter_core::editing::Conic;
use orbiter_core::files::Installation;
use orbiter_core::gravity::StateVector;
use orbiter_core::settings::{Physics, Rules};
use orbiter_sim::celestials::Orbits;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::editing::{Edit, Obstacle, edit};
use orbiter_sim::engines::parts_with;
use orbiter_sim::ground::Landed;
use orbiter_sim::jump::{Moves, jump};
use orbiter_sim::loading::Loaded;
use orbiter_sim::turning::Attitude;
use orbiter_sim::vessels::Tank;
use orbiter_sim::{Clock, SimulationPlugin, session};

/// How long the Earth needs for a turn, in seconds, from its file.
const SIDEREAL_DAY: f64 = 86_164.101_32;

// ANCHOR: next_pass
/// The angle between two ships, seen from the center of the body around which the first
/// one flies.
fn angle(world: &World, ship: Entity, other: Entity) -> Option<f64> {
    let cockpit = Cockpit { world, ship };
    let center = cockpit.center(ship)?;
    let [one, other] = [ship, other].map(|ship| cockpit.motion(ship, center));
    Some(one?.position.angle_between(other?.position))
}

/// When a ship is over somebody on the ground for the next time, and how large the angle
/// between them is at this moment. Afterward the world is as it was.
fn next_pass(
    world: &mut World,
    ship: Entity,
    ground: Entity,
    limit: f64,
) -> Option<(f64, f64)> {
    const MINUTE: f64 = 1.0 / 1440.0;
    let start = world.resource::<Clock>().date();
    let mut best: Option<(f64, f64)> = None;
    for minute in 1..=3 * 1440 {
        let date = start + f64::from(minute) * MINUTE;
        jump(world, date, Moves::default());
        let now = angle(world, ship, ground)?;
        match best {
            // It comes nearer, or is still too far away.
            _ if now > limit && best.is_none() => {}
            Some((_, nearest)) if now > nearest => break,
            _ => best = Some((date, now)),
        }
    }
    jump(world, start, Moves::default());
    best
}
// ANCHOR_END: next_pass

// ANCHOR: undo
/// Changes a ship, and says with which changes everything becomes as it was.
fn change(world: &mut World, ship: Entity, new: Edit) -> Result<Vec<Edit>, Obstacle> {
    let cockpit = Cockpit { world, ship };
    let stands = world.get::<Landed>(ship).is_some();
    let turning = world.get::<Attitude>(ship).map(|turning| turning.0);
    let before = match new {
        Edit::Fly(..) if !stands => {
            let center = cockpit.center(ship);
            let motion =
                center.and_then(|body| Some((body, cockpit.motion(ship, body)?)));
            let motion = motion.map(|(body, state)| Edit::Fly(body, state));
            motion.into_iter().collect()
        }
        Edit::Turn(_) => {
            let old = turning.map(|turning| Edit::Turn(turning.attitude));
            old.into_iter().collect()
        }
        Edit::Spin(_) => {
            let old = turning.map(|turning| Edit::Spin(turning.spin));
            old.into_iter().collect()
        }
        Edit::Fill(..) => {
            let tanks = parts_with::<Tank>(world, ship).into_iter().enumerate();
            let levels = tanks.filter_map(|(number, tank)| {
                let tank = world.get::<Tank>(tank)?;
                Some(Edit::Fill(Some(number), tank.contents / tank.capacity))
            });
            levels.collect()
        }
        // How the ship stood on the ground, and who was at its port: one would have to
        // remember more than an `Edit` can say.
        Edit::Fly(..) | Edit::Stand(..) | Edit::Dock(..) | Edit::Undock(_) => {
            Vec::new()
        }
    };
    edit(world, ship, new)?;
    Ok(before)
}
// ANCHOR_END: undo

// ANCHOR: console
/// What somebody can type.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Typed {
    Warp(f64),
    Later(f64),
    Date(Date),
    Pause,
}

/// What is wrong with a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NotACommand;

impl FromStr for Typed {
    type Err = NotACommand;

    fn from_str(line: &str) -> Result<Self, NotACommand> {
        fn read<T: FromStr>(text: &str) -> Result<T, NotACommand> {
            text.parse().map_err(|_| NotACommand)
        }
        let (word, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
        match (word, rest.trim()) {
            ("pause", "") => Ok(Self::Pause),
            ("warp", warp) => read(warp).map(Self::Warp),
            ("date", date) => read(date).map(Self::Date),
            // Hours are more useful than days, and `+` is a sign that numbers can have.
            ("later", hours) => read(hours).map(Self::Later),
            _ => Err(NotACommand),
        }
    }
}
// ANCHOR_END: console

fn named(world: &mut World, name: &str) -> Result<Entity> {
    let mut all = world.query::<(Entity, &Name)>();
    let found = all.iter(world).find(|(_, other)| other.as_str() == name);
    Ok(found.ok_or_else(|| format!("no {name}"))?.0)
}

/// The place of a ship as seen from its planet.
fn place(world: &World, ship: Entity) -> Option<StateVector> {
    let &Orbits(body) = world.get(ship)?;
    Cockpit { world, ship }.motion(ship, body)
}

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("1. Seen from the stars, five hours later:");
    let turn = TAU * 5.0 * 3600.0 / SIDEREAL_DAY;
    for latitude in [0.0_f64, 23.0, 51.6, 90.0] {
        let angle = 2.0 * ((0.5 * turn).sin() * latitude.to_radians().cos()).asin();
        println!("   latitude {latitude:4.1}°: {:5.2}°", angle.to_degrees());
    }

    println!("2. Escape from a circle at 400 km:");
    let (radius, mu) = (6.371e6, 3.986e14);
    let orbit = |eccentricity| Conic {
        lowest: radius + 4e5,
        eccentricity,
        inclination: 0.0,
        node: 0.0,
        argument: 0.0,
        anomaly: 0.0,
    };
    let speed = |e| orbit(e).state(mu).map(|state| state.velocity.length());
    if let (Some(circle), Some(parabola)) = (speed(0.0), speed(1.0)) {
        println!(
            "   {circle:.0} m/s, {parabola:.0} m/s: {:.0} more",
            parabola - circle
        );
        println!("   factor {:.6}", parabola / circle);
    }

    let file = orbiter.read("Scenarios/Delta-glider/Docked at ISS.scn")?;
    let (rules, physics) = (Rules::default(), Physics::default());
    let loaded = Loaded::with_rules(&orbiter, file, &rules, &physics)?;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 0.0 });
    session::begin(app.world_mut(), loaded, 0.0);
    let world = app.world_mut();
    let [station, parked] = [named(world, "ISS")?, named(world, "GL-01")?];

    println!("3. The station over Habana:");
    let start = world.resource::<Clock>().date();
    let before = place(world, station).ok_or("no station")?;
    println!("   now        {}", Date::from_mjd(tt_to_utc(start)));
    let pass = next_pass(world, station, parked, 5_f64.to_radians());
    if let Some((date, angle)) = pass {
        let moment = Date::from_mjd(tt_to_utc(date));
        println!("   next pass  {moment}, {:.1}° away", angle.to_degrees());
    }
    let after = place(world, station).ok_or("no station")?;
    let moved = before.position.distance(after.position);
    println!(
        "   the search has moved the station by less than a meter: {}",
        moved < 1.0
    );

    println!("4. There and back:");
    let earth = named(world, "Earth")?;
    let glider = named(world, "SH-01")?;
    let old = place(world, station).ok_or("no station")?;
    let higher = StateVector {
        velocity: old.velocity * 1.1,
        ..old
    };
    let back = change(world, station, Edit::Fly(earth, higher))?;
    println!("   one change to go back: {}", back.len() == 1);
    for edit in back {
        change(world, station, edit)?;
    }
    let now = place(world, station).ok_or("no station")?;
    let moved = old.position.distance(now.position);
    println!("   moved by less than a millimeter: {}", moved < 1e-3);
    let back = change(world, glider, Edit::Fill(None, 0.25))?;
    for edit in &back {
        println!("   {edit:?}");
    }

    println!("5. Typed:");
    for line in [
        "warp 100",
        "later -2.5",
        "date 2026-12-31 18:00",
        "pause",
        "warp x",
    ] {
        println!("   {line:22} {:?}", line.parse::<Typed>());
    }
    Ok(())
}
