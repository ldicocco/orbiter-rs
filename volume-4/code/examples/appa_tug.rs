// harness: run
//! Appendix A: a ship of the C++ interface with a member, some callbacks and a line in the
//! scenario, and what it looks like here.

use std::error::Error;

use bevy::prelude::*;
use orbiter_core::scenario::Notes;
use orbiter_sim::engines::put_lever;
use orbiter_sim::loading::save;
use orbiter_sim::modules::{AddShips, Module, Moment};
use orbiter_sim::pilot::Lever;
use orbiter_sim::trial::Trial;
use orbiter_sim::vessels::{Parts, Throttle};
use orbiter_sim::{Clock, SimStep};

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tug");

// ANCHOR: tug
/// For how many seconds the engine has worked.
#[derive(Component)]
struct Meter(f64);

fn tug(app: &mut App) {
    app.add_ship(Module {
        // Instead of clbkLoadStateEx.
        rig: |ship, notes| {
            let seconds = notes.read("METER", |line| line.number())?;
            ship.insert(Meter(seconds.unwrap_or(0.0)));
            Ok(())
        },
        // Instead of clbkSaveState.
        write: |world, ship, notes| {
            if let Some(Meter(seconds)) = world.get(ship) {
                notes.set("METER", seconds);
            }
        },
        ..Module::new("Tug")
    })
    .add_systems(SimStep, count.in_set(Moment::Watch));
}

/// Instead of clbkPostStep, and for all ships of this class at once.
fn count(
    clock: Res<Clock>,
    mut tugs: Query<(&mut Meter, &Parts)>,
    engines: Query<&Throttle>,
) {
    for (mut meter, parts) in &mut tugs {
        let mut engines = parts.iter().filter_map(|part| engines.get(part).ok());
        if engines.any(|engine| engine.level > 0.0) {
            meter.0 += clock.step();
        }
    }
}
// ANCHOR_END: tug

fn main() -> Result<(), Box<dyn Error>> {
    let mut notes = Notes::default();
    notes.set("METER", 100);
    let mut trial = Trial::new(tug, FOLDER, "Tug", notes)?;
    for lever in [1.0, 0.0] {
        let world = trial.app.world_mut();
        put_lever(world, trial.ship, Lever::Main, None, lever);
        trial.fly(60, 1.0);
        println!(
            "after a minute with the lever at {lever}: {} s",
            trial.part::<Meter>().0
        );
    }
    let text = save(trial.app.world_mut())?;
    let lines = text.lines().map(str::trim);
    println!("\nin the scenario:");
    for line in lines.filter(|line| line.starts_with("METER")) {
        println!("  {line}");
    }
    Ok(())
}
