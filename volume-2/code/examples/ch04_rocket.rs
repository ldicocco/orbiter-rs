// harness: run data
//! Chapter 4: a sledge with stones, a ShuttlePB that burns its whole tank in steps of
//! different lengths, what the ships of the original can do, and engines in air.

use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::engine::{Engine, burn_time, gain, propellant};
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::gravity::StateVector;
use orbiter_core::ships::{delta_glider, shuttle_pb};
use orbiter_core::vessel::{Design, Group};
use orbiter_sim::collisions::Collisions;
use orbiter_sim::loading::Loaded;
use orbiter_sim::{SimulationPlugin, State, advance};

type Failure = Box<dyn std::error::Error>;

// ANCHOR: sledge
/// The speed of a sledge, in units of the throwing speed, when `part` of its mass has been
/// thrown away in equal pieces.
fn sledge(part: f64, pieces: u32) -> f64 {
    let piece = part / f64::from(pieces);
    let mut mass = 1.0;
    let mut speed = 0.0;
    for _ in 0..pieces {
        // Sledge and stone fly apart with speed 1, and the momentum of both stays the same.
        speed += piece / mass;
        mass -= piece;
    }
    speed
}
// ANCHOR_END: sledge

// ANCHOR: flight
/// Far away from all planets, with the main engine at full thrust.
const FLIGHT: &str = "\
BEGIN_SHIPS
PB-01:ShuttlePB
  STATUS Orbiting Sun
  RPOS 0 6e12 0
  RVEL 0 0 0
  THLEVEL 14:1
END
Stone:Module2
  STATUS Orbiting Sun
  RPOS 0 6e12 0
  RVEL 0 0 0
END
END_SHIPS";

/// How much faster than a stone the ShuttlePB is when its tank is empty, in m/s.
fn fly(orbiter: &Installation, step: f64) -> Result<f64, Failure> {
    let file = TextFile {
        path: "flight".into(),
        text: FLIGHT.to_owned(),
    };
    let mut app = App::new();
    // Both begin at the same place, and must not feel each other.
    app.add_plugins(SimulationPlugin { start: MJD_J2000 })
        .insert_resource(Collisions::none());
    Loaded::from_file(orbiter, file)?.spawn(app.world_mut(), MJD_J2000);
    // The tank lasts for 1250 seconds.
    for _ in 0..(1300.0 / step) as u32 {
        advance(app.world_mut(), step);
    }
    let mut ships = app
        .world_mut()
        .query_filtered::<&State, With<orbiter_sim::ships::Ship>>();
    let states = ships
        .iter(app.world())
        .map(|&state| StateVector::from(state));
    let [ship, stone] = states.collect::<Vec<_>>()[..] else {
        return Err("two ships were expected".into());
    };
    Ok((ship - stone).velocity.length())
}
// ANCHOR_END: flight

// ANCHOR: original
/// The same in the way of the original: every step takes the mass at its beginning, and the
/// last one has the whole thrust.
fn as_the_original(ship: &Design, engine: &Engine, step: f64) -> f64 {
    let mut tank = ship.tanks[0].capacity;
    let mut speed = 0.0;
    while tank > 0.0 {
        speed += engine.thrust / (ship.empty_mass + tank) * step;
        tank -= engine.flow(1.0) * step;
    }
    speed
}
// ANCHOR_END: original

/// The engines of a group as if they were one.
fn together(design: &Design, group: Group) -> Engine {
    let engines = design.groups.iter().find(|(other, _)| *other == group);
    let numbers = engines.map_or(&[][..], |(_, numbers)| numbers);
    let engine = design.thrusters[numbers[0]].engine;
    let thrust = numbers
        .iter()
        .map(|&number| design.thrusters[number].engine.thrust);
    Engine {
        thrust: thrust.sum(),
        ..engine
    }
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("a sledge that throws away 60 % of its mass");
    for pieces in [1, 3, 10, 100, 1000] {
        println!("  {pieces:>4} pieces  {:.4}", sledge(0.6, pieces));
    }
    println!("  a rocket     {:.4}", gain(1.0, 1.0, 0.4));

    let pb = shuttle_pb();
    let main = together(&pb, Group::Main);
    let exact = gain(main.exhaust_speed, 1250.0, 500.0);
    println!("\nShuttlePB, a full tank: {exact:.2} m/s");
    println!("  step, s     ours   original");
    for step in [0.1, 1.0, 16.0, 100.0] {
        let errors = [fly(&orbiter, step)?, as_the_original(&pb, &main, step)];
        // Adding zero turns -0 into 0.
        let [ours, original] =
            errors.map(|speed| ((speed - exact) * 1e3).round() / 1e3 + 0.0);
        println!("  {step:>7}{ours:>9.3}{original:>+11.3}");
    }

    let glider = delta_glider(false);
    let full = glider.empty_mass + glider.tanks[0].capacity + glider.tanks[1].capacity;
    let engine = together(&glider, Group::Main);
    println!(
        "\nship                       start   end    ratio  exhaust    gain   time"
    );
    let used = full - glider.tanks[0].capacity;
    for (name, engine, before, after) in [
        ("ShuttlePB", main, 1250.0, 500.0),
        ("Delta-glider", engine, full, used),
        (
            "with a Shuttle's engines",
            Engine {
                exhaust_speed: 4442.0,
                ..engine
            },
            full,
            used,
        ),
    ] {
        let gained = gain(engine.exhaust_speed, before, after);
        let time = burn_time(engine.thrust, engine.exhaust_speed, before, gained);
        println!(
            "{name:<25}{before:>7}{after:>7}{:>8.2}{:>9}{gained:>8.0}{time:>7.0}",
            before / after,
            engine.exhaust_speed,
        );
    }

    println!("\nDelta-glider, 90 m/s more");
    let needed = propellant(engine.exhaust_speed, full, 90.0);
    let time = burn_time(engine.thrust, engine.exhaust_speed, full, 90.0);
    let simple = full * 90.0 / engine.thrust;
    println!("  {needed:.1} kg in {time:.3} s, with the simple formula {simple:.3} s");

    println!("\nthe main engines of the Delta-glider in air");
    for (place, pressure) in [("space", 0.0), ("Mars", 610.0), ("Earth", 101.4e3)] {
        let thrust = engine.force(1.0, pressure).length() / 1e3;
        let flow = engine.flow(1.0);
        println!("  {place:<6}{thrust:>7.1} kN with {flow} kg/s");
    }
    Ok(())
}
