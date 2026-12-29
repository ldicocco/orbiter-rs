// harness: run data
//! Chapter 3: a satellite that is only a file, a ship as a tree of entities, what three
//! combinations of its thrusters do, and a module of our own.

use std::fmt::Write as _;

use bevy::ecs::system::SystemState;
use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::ships::shuttle_pb;
use orbiter_core::vessel::{Design, Group};
use orbiter_sim::celestials::Mass;
use orbiter_sim::engines::{Helm, Thrust};
use orbiter_sim::ships::Ship;
use orbiter_sim::vessels::{
    DockingPort, FedBy, Parts, Tank, Throttle, Thruster, ThrusterGroup, equip,
};
use orbiter_sim::{SimStep, SimulationPlugin, State, advance};

type Failure = Box<dyn std::error::Error>;

/// A direction along one of the axes of the ship, as a word.
fn word(direction: DVec3) -> &'static str {
    let words = [
        (DVec3::X, "right"),
        (-DVec3::X, "left"),
        (DVec3::Y, "up"),
        (-DVec3::Y, "down"),
        (DVec3::Z, "forward"),
        (-DVec3::Z, "back"),
    ];
    let found = words.iter().find(|(axis, _)| *axis == direction);
    found.map_or("elsewhere", |(_, word)| word)
}

// ANCHOR: tree
/// What a part has to say about itself.
fn describe(world: &World, part: Entity) -> String {
    let name = |entity| world.get::<Name>(entity).map_or("nobody", Name::as_str);
    let mut text = format!("  {:<18}", name(part));
    if let Some(tank) = world.get::<Tank>(part) {
        write!(text, "{} of {} kg", tank.contents, tank.capacity).ok();
    }
    if let Some(Thruster(engine)) = world.get(part) {
        let (thrust, [x, y, z]) = (engine.thrust, engine.place.to_array());
        write!(text, "{thrust:>5} N at {x:>2} {y:>4} {z:>5}").ok();
        write!(text, ", {:<7}", word(engine.direction)).ok();
    }
    if let Some(FedBy(tank)) = world.get(part) {
        write!(text, " from {}", name(*tank)).ok();
    }
    if let Some(ThrusterGroup { thrusters, .. }) = world.get(part) {
        let numbers = thrusters.iter().map(|&one| name(one));
        let numbers = numbers.map(|name| name.trim_start_matches("thruster "));
        let numbers: Vec<_> = numbers.collect();
        write!(text, "thrusters {}", numbers.join(", ")).ok();
    }
    if let Some(DockingPort(port)) = world.get(part) {
        write!(text, "at {}, looks {}", port.place, word(port.direction)).ok();
    }
    text
}
// ANCHOR_END: tree

// ANCHOR: sum
/// Force and torque of some of the thrusters of a design, in N and N·m.
fn push(design: &Design, numbers: &[usize]) -> (DVec3, DVec3) {
    let engines = numbers
        .iter()
        .map(|number| design.thrusters[number - 1].engine);
    engines.fold((DVec3::ZERO, DVec3::ZERO), |(force, torque), engine| {
        let push = engine.force(1.0, 0.0);
        (force + push, torque + engine.torque(push))
    })
}
// ANCHOR_END: sum

// ANCHOR: module
/// A ship with a thrifty engine: it stops when only half of the propellant is left.
#[derive(Component)]
struct Thrifty;

fn save_fuel(
    mut helm: Helm,
    ships: Query<(Entity, &Parts), With<Thrifty>>,
    tanks: Query<&Tank>,
) {
    for (ship, parts) in &ships {
        let mut tanks = parts.iter().filter_map(|part| tanks.get(part).ok());
        if tanks.any(|tank| tank.contents <= tank.capacity / 2.0) {
            helm.set(ship, Group::Main, 0.0);
        }
    }
}

/// The module of the thrifty ship.
fn thrifty_module(app: &mut App) {
    app.add_systems(SimStep, save_fuel.in_set(Thrust::Command));
}
// ANCHOR_END: module

// ANCHOR: report
/// A line of the log: the time, what is left in the tank, the mass, and the main engine.
fn report(world: &World, ship: Entity, minute: u32) -> String {
    let parts = || world.get::<Parts>(ship).into_iter().flat_map(Parts::iter);
    let tanks = parts().filter_map(|part| world.get::<Tank>(part));
    let left: f64 = tanks.map(|tank| tank.contents).sum();
    let throttles = parts().filter_map(|part| world.get::<Throttle>(part));
    let running = throttles.filter(|throttle| throttle.level > 0.0).count();
    let mass = world.get::<Mass>(ship).map_or(0.0, |mass| mass.0);
    format!("{minute:>2} min {left:>9.1} kg {mass:>9.1} kg {running:>8}")
}
// ANCHOR_END: report

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    // ANCHOR: file
    let satellite = Design::read(&orbiter, "LDEF")?;
    println!(
        "LDEF: {} kg, {} m, inertia {}, {} thrusters in {} groups",
        satellite.empty_mass,
        satellite.size,
        satellite.body().inertia,
        satellite.thrusters.len(),
        satellite.groups.len(),
    );
    // ANCHOR_END: file

    // ANCHOR: ship
    let design = shuttle_pb();
    let mut app = App::new();
    app.add_plugins((SimulationPlugin { start: MJD_J2000 }, thrifty_module));
    let world = app.world_mut();
    let ship = world
        .spawn((Name::new("PB-01"), Ship, State::default()))
        .id();
    equip(world, ship, &design);
    // ANCHOR_END: ship
    let world = app.world();
    println!(
        "\nPB-01, {} kg",
        world.get::<Mass>(ship).map_or(0.0, |mass| mass.0)
    );
    for part in world.get::<Parts>(ship).into_iter().flat_map(Parts::iter) {
        println!("{}", describe(world, part));
    }

    println!(
        "\n{:<24}{:>14}{:>18}",
        "thrusters", "force, N", "torque, N m"
    );
    for (what, numbers) in [
        ("1, 3, 6, 8: nose up", &[1, 3, 6, 8][..]),
        ("1, 3, 5, 7: up", &[1, 3, 5, 7]),
        ("1, 3, 6: one has failed", &[1, 3, 6]),
    ] {
        let (force, torque) = push(&design, numbers);
        let [force, torque] = [force, torque].map(|vector| vector.to_string());
        println!("{what:<24}{force:>14}{torque:>18}");
    }

    // ANCHOR: flight
    println!("\n  time  propellant         mass  engines");
    app.world_mut().entity_mut(ship).insert(Thrifty);
    let mut start = SystemState::<Helm>::new(app.world_mut());
    start.get_mut(app.world_mut())?.set(ship, Group::Main, 1.0);
    for minute in 1..=12 {
        for _ in 0..600 {
            advance(app.world_mut(), 0.1);
        }
        if minute % 2 == 0 {
            println!("{}", report(app.world(), ship, minute));
        }
    }
    // ANCHOR_END: flight
    Ok(())
}
