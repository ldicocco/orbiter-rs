//! The Cricket: a small ship of our own, and a template for yours.
//!
//! What it is made of is in its ship file, `add-on/Config/Vessels/Cricket.toml`. This
//! program adds what no file can say: behind the hatch is air, and if somebody opens
//! the hatch in space, the air pushes the ship away.
//!
//! New: the original has no such ship.

use bevy::prelude::*;
use orbiter_app::{AddWindow, Simulator, egui};
use orbiter_core::config::Mistake;
use orbiter_core::glam::DVec3;
use orbiter_core::scenario::Notes;
use orbiter_core::vessel::Device;
use orbiter_sim::animations::{AnimationStates, Switches};
use orbiter_sim::modules::{AddShips, Module, Moment};
use orbiter_sim::pilot::Focus;
use orbiter_sim::turning::Push;
use orbiter_sim::{Clock, SimStep};

// ANCHOR: main
fn main() -> AppExit {
    Simulator::default()
        .with(cricket)
        .with_add_on(concat!(env!("CARGO_MANIFEST_DIR"), "/add-on"))
        .run()
}

/// Everything that belongs to the ship.
fn cricket(app: &mut App) {
    app.add_ship(Module {
        rig,
        write,
        ..Module::new("Cricket")
    })
    .add_systems(SimStep, leak.in_set(Moment::Push))
    .add_window("Air lock", "How much air is behind the hatch", lock_window);
}
// ANCHOR_END: main

// ANCHOR: lock
/// The air lock behind the hatch.
#[derive(Component, Clone, Copy, Debug)]
struct Lock {
    /// The air in it, in kilograms.
    air: f64,
}

impl Lock {
    /// How much room there is, in m³.
    const VOLUME: f64 = 2.0;
    /// The square of the speed that belongs to air at 20 °C, in (m/s)²: the gas constant of
    /// air times the temperature.
    const WARMTH: f64 = 287.05 * 293.15;
    /// The air at the pressure of the ground, in kilograms.
    const FULL: f64 = 101_325.0 * Self::VOLUME / Self::WARMTH;

    /// The pressure, in pascals.
    fn pressure(self) -> f64 {
        self.air * Self::WARMTH / Self::VOLUME
    }
}

/// A new ship gets its lock. The scenario can say `AIR 1.5`.
fn rig(ship: &mut EntityWorldMut, notes: &Notes) -> Result<(), Mistake> {
    let air = notes.read("AIR", |line| line.number())?;
    ship.insert(Lock {
        air: air.unwrap_or(Lock::FULL),
    });
    Ok(())
}

/// The same line for a saved flight.
fn write(world: &World, ship: Entity, notes: &mut Notes) {
    if let Some(lock) = world.get::<Lock>(ship) {
        notes.set("AIR", lock.air);
    }
}
// ANCHOR_END: lock

// ANCHOR: leak
/// Lets the air out through the open part of the hatch, as fast as sound.
fn leak(
    clock: Res<Clock>,
    mut ships: Query<(&mut Lock, &Switches, &AnimationStates, &mut Push)>,
) {
    /// The number of the hatch in the ship file.
    const HATCH: Device = Device::Own(1);
    /// The hole when the hatch is open, in m², and where it is.
    const HOLE: f64 = 0.5;
    const PLACE: DVec3 = DVec3::new(1.0, 0.0, 0.2);
    /// How much of the pressure times the hole is flow, and how much is push, for a gas
    /// like air that streams into nothing.
    const FLOW: f64 = 0.6847;
    const PUSH: f64 = 1.2679;
    let speed = Lock::WARMTH.sqrt();
    let step = clock.step();
    for (mut lock, switches, states, mut push) in &mut ships {
        let is_open = switches.state(HATCH, states).unwrap_or(0.0);
        if is_open == 0.0 || lock.air == 0.0 || step == 0.0 {
            continue;
        }
        // The part of the air that leaves in a second. The rest leaves ever more slowly.
        let rate = FLOW * is_open * HOLE * speed / Lock::VOLUME;
        let lost = lock.air * -(-rate * step).exp_m1();
        lock.air -= lost;
        let force = DVec3::NEG_X * (lost / step * speed * PUSH / FLOW);
        push.force += force;
        push.torque += force.cross(PLACE);
    }
}
// ANCHOR_END: leak

// ANCHOR: window
/// The window of the air lock: a bar for the pressure, and a button that fills it again.
fn lock_window(ui: &mut egui::Ui, world: &mut World) {
    let ship = world.resource::<Focus>().0;
    let parts = ship.and_then(|ship| {
        let ship = world.get_entity_mut(ship).ok()?;
        ship.into_mut::<Lock>()
    });
    let Some(mut lock) = parts else {
        ui.label("This ship has no air lock.");
        return;
    };
    let part = (lock.air / Lock::FULL) as f32;
    let words = format!("{:.1} kPa", lock.pressure() / 1e3);
    ui.add(egui::ProgressBar::new(part).text(words));
    if ui.button("Fill").clicked() {
        lock.air = Lock::FULL;
    }
}
// ANCHOR_END: window

#[cfg(test)]
mod tests {
    use orbiter_sim::State;
    use orbiter_sim::animations::{Turn, operate};
    use orbiter_sim::trial::Trial;
    use orbiter_sim::turning::Attitude;

    use super::*;

    const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/add-on");

    // ANCHOR: test_leak
    #[test]
    fn the_air_pushes_the_ship_when_the_hatch_opens() {
        // One flight with a full lock, and one with an empty lock.
        let [full, empty] = [Lock::FULL, 0.0].map(|air| {
            let mut notes = Notes::default();
            notes.set("AIR", air);
            let trial = Trial::new(cricket, FOLDER, "Cricket", notes);
            let mut trial = trial.expect("a ship file without mistakes");
            operate(
                trial.app.world_mut(),
                trial.ship,
                Device::Own(1),
                Turn::Open,
            );
            trial.fly(300, 1.0 / 60.0);
            trial
        });
        assert!(full.part::<Lock>().air < 1e-3 * Lock::FULL);
        let velocities = [&full, &empty].map(|ship| ship.part::<State>().velocity);
        // 2.4 kg of air at 537 m/s, against a ship of 1050 kg. While the air streams out,
        // the ship begins to turn, and so the last of it pushes in another direction.
        let gain = velocities[0].distance(velocities[1]);
        let most = 2.408 * 537.1 / 1050.0;
        assert!((0.98..1.0).contains(&(gain / most)), "{gain} {most}");
        // The nose turns to the left, by 16 degrees in a second.
        let spin = full.part::<Attitude>().0.spin.y.to_degrees();
        assert!((spin - 15.7).abs() < 0.1, "{spin}");
    }
    // ANCHOR_END: test_leak
}
