// harness: run data
//! Chapter 13: a train of ships around the Earth, longer and longer. The times go to the
//! error output, because they are different on every computer.

use std::fmt::Write;
use std::time::Instant;

use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::files::Installation;
use orbiter_core::gravity::StateVector;
use orbiter_sim::advance;
use volume_3::flight::{Failure, Flight};

// ANCHOR: train
/// A scenario with this many gliders on a circle, one every hundred meters.
fn train(count: u32) -> Result<String, Failure> {
    const RADIUS: f64 = 6.771e6;
    const DISTANCE: f64 = 100.0;
    const EARTH: f64 = 5.973_698_9e24;
    let speed = (GRAVITATIONAL_CONSTANT * EARTH / RADIUS).sqrt();
    let mut text =
        "BEGIN_ENVIRONMENT\nSystem Sol\nDate MJD 61403.0\nEND_ENVIRONMENT\n".to_owned();
    text += "BEGIN_FOCUS\nShip GL-0\nEND_FOCUS\nBEGIN_SHIPS\n";
    for number in 0..count {
        let (sin, cos) = (f64::from(number) * DISTANCE / RADIUS).sin_cos();
        let [x, z] = [RADIUS * cos, RADIUS * sin];
        let [vx, vz] = [-speed * sin, speed * cos];
        writeln!(text, "GL-{number}:DeltaGlider\n  STATUS Orbiting Earth")?;
        writeln!(text, "  RPOS {x} 0 {z}\n  RVEL {vx} 0 {vz}\nEND")?;
    }
    Ok(text + "END_SHIPS\n")
}
// ANCHOR_END: train

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let mut alone: Option<StateVector> = None;
    for count in [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000] {
        const STEPS: u32 = 60;
        let mut flight = Flight::begin(&orbiter, &train(count)?)?;
        advance(flight.app.world_mut(), 1.0 / 60.0);
        let began = Instant::now();
        for _ in 0..STEPS {
            advance(flight.app.world_mut(), 1.0 / 60.0);
        }
        let each = began.elapsed().as_secs_f64() * 1e6 / f64::from(STEPS);
        let (state, _) = flight.motion();
        let alone = *alone.get_or_insert(state);
        let same = if state == alone {
            "the same"
        } else {
            "another"
        };
        println!("{count:4} ships: the first one is at {same} place as alone");
        eprintln!("{count:4} ships {each:9.1} us");
    }
    Ok(())
}
