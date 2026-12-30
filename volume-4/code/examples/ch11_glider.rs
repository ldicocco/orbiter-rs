// harness: run data timeout=120
//! Chapter 11: a script of the original flies our Delta-glider.

use orbiter_core::files::Installation;
use orbiter_script::{Script, ScriptPlugin};
use orbiter_sim::air_pilot::{AirPilot, Goal};
use volume_3::flight::{Failure, Flight, Start};

// ANCHOR: panel
/// What a pilot does on the panel: turns a number, and presses the button beside it.
fn hold(flight: &mut Flight, goal: Goal, value: f64) -> Result<(), Failure> {
    let mut ship = flight.app.world_mut().entity_mut(flight.ship);
    let mut pilot = ship.get_mut::<AirPilot>().ok_or("no autopilot")?;
    pilot.set(goal, value);
    if !pilot.is_on(goal) {
        pilot.switch(goal);
    }
    Ok(())
}
// ANCHOR_END: panel

/// Prints a line every 20 seconds.
fn watch(flight: &mut Flight, times: std::ops::Range<u32>) {
    for time in times.step_by(20) {
        let around = flight.around();
        println!(
            "{time:>4} s {:>7.0} m {:>7.1} m/s {:>7.1}° {:>7.1}°",
            around.altitude,
            around.stream.velocity.length(),
            around.angles.heading.to_degrees(),
            // There is no negative zero.
            (around.angles.bank.to_degrees() * 10.0).round() / 10.0 + 0.0,
        );
        flight.wait(20.0, 0.05);
    }
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let start = Start {
        body: "Earth",
        place: [-80.0, 28.0],
        altitude: 3000.0,
        speed: 200.0,
        ..Start::default()
    };
    let mut flight = start.begin(&orbiter)?;
    let scripts = ScriptPlugin::reading(orbiter);
    flight.app.add_plugins(scripts);

    println!("  time altitude     speed  heading     bank");
    hold(&mut flight, Goal::Altitude, 5000.0)?;
    hold(&mut flight, Goal::Speed, 250.0)?;
    watch(&mut flight, 0..200);
    hold(&mut flight, Goal::Heading, f64::to_radians(180.0))?;
    watch(&mut flight, 200..401);

    println!("\nwhat the panel has typed, and the answers:");
    let mut scripts = flight.app.world_mut().query::<&Script>();
    for script in scripts.iter(flight.app.world()) {
        for line in &script.lines {
            println!("{}", line.text);
        }
    }
    Ok(())
}
