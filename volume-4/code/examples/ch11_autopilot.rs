// harness: run data timeout=120 last-digits=23-25
//! Chapter 11: a script that holds a height, and what happens if it looks too seldom.

use orbiter_core::files::Installation;
use orbiter_script::{Script, ScriptPlugin, scripts};
use orbiter_sim::advance;
use volume_3::flight::{Failure, Flight, Start};

// ANCHOR: pilot
/// Where the flights begin, in meters above the mean radius of the Moon.
const HEIGHT: f64 = 1000.0;

/// A Delta-glider that stands still above the Moon, and a script that flies it.
fn fly(orbiter: &Installation, line: &str) -> Result<Flight, Failure> {
    let start = Start {
        body: "Moon",
        place: [0.0, 0.0],
        altitude: HEIGHT,
        speed: 0.0,
        ..Start::default()
    };
    let mut flight = start.begin(orbiter)?;
    // The folder with the script is an add-on. It could be in the simulator as well.
    let add_on = concat!(env!("CARGO_MANIFEST_DIR"), "/add-on");
    let files = orbiter.clone().with_add_ons([add_on.into()]);
    flight.app.add_plugins(ScriptPlugin::reading(files));
    let world = flight.app.world_mut();
    let terminal = scripts::open(world, "terminal");
    let mut script = world.get_mut::<Script>(terminal).ok_or("a terminal")?;
    script.enter("dry = true run('hover')");
    script.enter(line);
    Ok(flight)
}

/// The height above the beginning.
fn height(flight: &Flight) -> f64 {
    flight.around().altitude - HEIGHT
}
// ANCHOR_END: pilot

/// Two ways to go up by 20 m.
fn compare(orbiter: &Installation) -> Result<(), Failure> {
    let mut flights = [
        fly(orbiter, "hover(1020, 0.25, 0)")?,
        fly(orbiter, "hover(1020, 0.25, 1)")?,
    ];
    println!("20 m up:  spring alone  with a damper");
    for time in (0..=60).step_by(5) {
        // Whole centimeters, and no zero with a minus.
        let rounded = |flight| (height(flight) * 100.0).round() / 100.0 + 0.0;
        let [spring, both] = flights.each_ref().map(rounded);
        println!("{time:>4} s {spring:>12.2} m {both:>12.2} m");
        for flight in &mut flights {
            flight.wait(5.0, 0.05);
        }
    }
    Ok(())
}

// ANCHOR: steps
/// How far the ship is from its goal at most during the third minute, if the script looks
/// once in every step.
fn wobble(orbiter: &Installation, step: f64) -> Result<f64, Failure> {
    let mut flight = fly(orbiter, "hover(1001, 0.25, 1)")?;
    flight.wait(120.0, step);
    let mut most = 0.0;
    let count = (60.0 / step).round() as usize;
    for _ in 0..count {
        advance(flight.app.world_mut(), step);
        most = f64::max(most, (height(&flight) - 1.0).abs());
    }
    Ok(most)
}
// ANCHOR_END: steps

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    compare(&orbiter)?;
    println!("\n1 m up, one look in every step:");
    for step in [0.02, 0.1, 0.5, 1.0, 1.5, 1.9, 2.1, 2.5, 3.0] {
        let wobble = wobble(&orbiter, step)?;
        println!("{step:>5} s: {wobble:>8.3} m from the goal");
    }
    Ok(())
}
