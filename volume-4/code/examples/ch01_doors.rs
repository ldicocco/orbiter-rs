// harness: run
//! Chapter 1: the devices of a Delta-glider, a walk in space, and a hatch that somebody
//! opens at the wrong moment.

use bevy::prelude::*;
use orbiter_core::ships::delta_glider;
use orbiter_core::vessel::Device;
use orbiter_sim::animations::{AnimationStates, Switches, Turn, operate};
use orbiter_sim::cabin::LifeSupport;
use orbiter_sim::vessels::equip;
use orbiter_sim::{SimulationPlugin, advance};

/// The valves of the cabin, by their places in the design.
const LOCK_TO_SPACE: usize = 3;
const BOTTLES_TO_LOCK: usize = 4;

/// A ship somewhere in empty space.
struct Space {
    app: App,
    ship: Entity,
    time: f64,
}

impl Space {
    fn new() -> Self {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 60_000.0 });
        let ship = app.world_mut().spawn_empty().id();
        equip(app.world_mut(), ship, &delta_glider(true));
        Self {
            app,
            ship,
            time: 0.0,
        }
    }

    fn turn(&mut self, device: Device, turn: Turn) {
        operate(self.app.world_mut(), self.ship, device, turn);
    }

    fn valve(&mut self, valve: usize, is_open: bool) {
        let life = self.app.world_mut().get_mut::<LifeSupport>(self.ship);
        life.expect("a cabin").cabin.valves[valve] = is_open;
    }

    fn wait(&mut self, seconds: f64) {
        for _ in 0..(10.0 * seconds).round() as u32 {
            advance(self.app.world_mut(), 0.1);
        }
        self.time += seconds;
    }

    /// The pressures in the cabin and in the lock, in kPa.
    fn pressures(&self) -> [f64; 2] {
        let life = self.app.world().get::<LifeSupport>(self.ship);
        let pressures = &life.expect("a cabin").cabin.pressures;
        [0, 1].map(|room| pressures[room] / 1e3)
    }

    fn state(&self, device: Device) -> f64 {
        let world = self.app.world();
        let states = world.get::<AnimationStates>(self.ship);
        let switches = world.get::<Switches>(self.ship);
        let state = states.zip(switches);
        let state = state.and_then(|(states, switches)| switches.state(device, states));
        state.unwrap_or(0.0)
    }

    fn row(&self, what: &str) {
        let [cabin, lock] = self.pressures();
        println!(
            "  {:>5.1} s{cabin:>8.2} kPa{lock:>8.2} kPa{:>7.2}{:>7.2}   {what}",
            self.time,
            self.state(Device::InnerLock),
            self.state(Device::OuterLock)
        );
    }
}

fn main() {
    println!("what a pilot of the DG-S can open");
    println!("                    seconds   rests at        needs");
    for switch in &delta_glider(true).switches {
        let rests: Vec<_> = switch.rests.iter().map(f64::to_string).collect();
        let needs = switch.needs.iter().map(|need| need.device().to_string());
        let needs: Vec<_> = needs.collect();
        println!(
            "  {:<16}{:>9.1}   {:<13} {}",
            switch.device,
            1.0 / switch.speed,
            rests.join(", "),
            needs.join(", ")
        );
    }

    println!("\na walk in space");
    println!("     time       cabin        lock  inner  outer");
    let mut ship = Space::new();
    ship.row("somebody sits in the lock, in a suit");
    ship.turn(Device::NoseCone, Turn::Open);
    ship.valve(LOCK_TO_SPACE, true);
    for _ in 0..3 {
        ship.wait(20.0);
        ship.row("the valve to space is open");
    }
    ship.wait(40.0);
    ship.row("... almost nothing is left");
    ship.turn(Device::OuterLock, Turn::Open);
    ship.wait(10.0);
    ship.row("the outer door is open");
    ship.wait(600.0);
    ship.turn(Device::OuterLock, Turn::Close);
    ship.valve(LOCK_TO_SPACE, false);
    ship.wait(10.0);
    ship.row("back, and the outer door is closed");
    ship.valve(BOTTLES_TO_LOCK, true);
    for _ in 0..3 {
        ship.wait(10.0);
        ship.row("fresh air from the bottles");
    }
    ship.turn(Device::InnerLock, Turn::Open);
    ship.wait(10.0);
    ship.row("home");

    println!("\nthe hatch, at the wrong moment");
    println!("     time       cabin        lock  inner  outer");
    let mut ship = Space::new();
    ship.turn(Device::Hatch, Turn::Open);
    for _ in 0..8 {
        ship.row("");
        ship.wait(0.2);
    }
}
