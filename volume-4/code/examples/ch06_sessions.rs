// harness: run data timeout=300
//! Chapter 6: one flight after another, and what is left behind.

use bevy::prelude::*;
use orbiter_core::files::Installation;
use orbiter_core::settings::{Physics, Rules};
use orbiter_sim::loading::Loaded;
use orbiter_sim::session::{self, BeginFlight, OfFlight};
use orbiter_sim::{SimulationPlugin, advance};

const FLIGHT: &str = "Scenarios/Delta-glider/Docked at ISS.scn";

// ANCHOR: flights
/// Flies the same flight several times. The answer is how many entities there are
/// during each flight and after it.
fn fly(orbiter: &Installation, app: &mut App, times: usize) -> Result<Vec<[u32; 2]>> {
    let world = app.world_mut();
    let mut counts = Vec::new();
    for _ in 0..times {
        let (rules, physics) = (Rules::default(), Physics::default());
        let loaded =
            Loaded::with_rules(orbiter, orbiter.read(FLIGHT)?, &rules, &physics)?;
        session::begin(world, loaded, 0.0);
        for _ in 0..10 {
            advance(world, 0.1);
        }
        let during = world.entities().count_spawned();
        session::end(world);
        counts.push([during, world.entities().count_spawned()]);
    }
    Ok(counts)
}
// ANCHOR_END: flights

fn world() -> App {
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 0.0 });
    app
}

fn print(counts: &[[u32; 2]]) {
    for (number, [during, after]) in counts.iter().enumerate() {
        println!(
            "  flight {}: {during:>4} entities, then {after}",
            number + 1
        );
    }
}

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("a new world has {} entities", {
        let app = world();
        app.world().entities().count_spawned()
    });
    print(&fly(&orbiter, &mut world(), 4)?);

    // ANCHOR: forget
    // Two plugins put something into every flight. One of them forgets to say so.
    let mut careful = world();
    careful.add_systems(BeginFlight, |mut commands: Commands| {
        commands.spawn((Name::new("a lamp"), OfFlight));
    });
    println!("with a lamp that belongs to the flight");
    print(&fly(&orbiter, &mut careful, 4)?);
    let mut careless = world();
    careless.add_systems(BeginFlight, |mut commands: Commands| {
        commands.spawn(Name::new("a lamp"));
    });
    println!("with a lamp that belongs to nobody");
    print(&fly(&orbiter, &mut careless, 4)?);
    // ANCHOR_END: forget
    Ok(())
}
