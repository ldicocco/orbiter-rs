// harness: run data timeout=300 last-digits=7,11
//! Chapter 6: a flight that is saved in the middle, and what the second half says about it.

use bevy::prelude::*;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::gravity::StateVector;
use orbiter_core::settings::{Physics, Rules};
use orbiter_sim::ascent::{AscentPilot, engage};
use orbiter_sim::loading::{Loaded, save};
use orbiter_sim::pilot::Focus;
use orbiter_sim::ships::Ship;
use orbiter_sim::vessels::Tank;
use orbiter_sim::{Clock, SimulationPlugin, State, advance, session};

const STEP: f64 = 0.05;

// ANCHOR: begin
/// A world with one flight.
fn begin(orbiter: &Installation, file: TextFile) -> Result<App> {
    let (rules, physics) = (Rules::default(), Physics::default());
    let loaded = Loaded::with_rules(orbiter, file, &rules, &physics)?;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 0.0 });
    session::begin(app.world_mut(), loaded, 0.0);
    Ok(app)
}

fn fly(app: &mut App, seconds: f64) {
    let steps = (seconds / STEP).round() as usize;
    for _ in 0..steps {
        advance(app.world_mut(), STEP);
    }
}
// ANCHOR_END: begin

/// If this is a shuttle on its pad, its autopilot takes it into its orbit.
fn launch(app: &mut App) {
    let world = app.world_mut();
    let ship = world.resource::<Focus>().0;
    if let Some(ship) = ship.filter(|ship| world.get::<AscentPilot>(*ship).is_some()) {
        engage(world, ship);
    }
}

/// Where the ship of the pilot is, seen from the Earth, how many ships there are, and
/// how much is in all tanks.
fn seen(app: &mut App) -> Option<(StateVector, usize, f64)> {
    let world = app.world_mut();
    let ships = world.query::<&Ship>().iter(world).count();
    let mut tanks = world.query::<&Tank>();
    let fuel = tanks.iter(world).map(|tank| tank.contents).sum();
    let ship = world.resource::<Focus>().0?;
    let earth = world.get::<orbiter_sim::celestials::Orbits>(ship)?.0;
    let state = |body| world.get::<State>(body).copied().map(StateVector::from);
    Some((state(ship)? - state(earth)?, ships, fuel))
}

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    for (path, first, second) in [
        ("Delta-glider/Docked at ISS", 600.0, 600.0),
        ("Demo/Atlantis Ascent AP", 60.0, 60.0),
        ("Demo/Atlantis Ascent AP", 200.0, 100.0),
    ] {
        let file = orbiter.read(&format!("Scenarios/{path}.scn"))?;
        // ANCHOR: twice
        let mut straight = begin(&orbiter, file)?;
        launch(&mut straight);
        fly(&mut straight, first);
        let text = save(straight.world_mut())?;
        let time = straight.world().resource::<Clock>().now();
        fly(&mut straight, second);

        let file = TextFile {
            path: "saved.scn".into(),
            text,
        };
        let mut saved = begin(&orbiter, file)?;
        fly(&mut saved, second);
        // ANCHOR_END: twice
        let (Some(one), Some(other)) = (seen(&mut straight), seen(&mut saved)) else {
            continue;
        };
        println!("{path}, saved after {time:.0} s, seen {second:.0} s later:");
        let [way, speed] = [
            one.0.position - other.0.position,
            one.0.velocity - other.0.velocity,
        ]
        .map(|difference| difference.length());
        println!("  ships: {} and {}", one.1, other.1);
        println!("  difference: {way:.2e} m, {speed:.2e} m/s");
        println!("  propellant: {:.1} and {:.1} kg", one.2, other.2);
    }
    Ok(())
}
