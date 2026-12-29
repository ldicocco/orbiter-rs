// harness: run data
//! Appendix E: the numbers in the answers to the exercises of Chapter 3.

use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::ships::shuttle_pb;
use orbiter_core::vessel::{Design, Group};
use orbiter_sim::celestials::Mass;
use orbiter_sim::engines::Thrust;
use orbiter_sim::vessels::{Parts, Tank, equip};
use orbiter_sim::{Clock, SimStep, SimulationPlugin, advance};

type Failure = Box<dyn std::error::Error>;

// ANCHOR: push
/// Force, torque and flow of propellant when some engines run, in N, N·m and kg/s.
fn push(design: &Design, engines: &[usize]) -> (DVec3, DVec3, f64) {
    let engines = engines
        .iter()
        .map(|&number| design.thrusters[number].engine);
    let nothing = (DVec3::ZERO, DVec3::ZERO, 0.0);
    engines.fold(nothing, |(force, torque, flow), engine| {
        let push = engine.force(1.0, 0.0);
        let (more_torque, more_flow) = (engine.torque(push), engine.flow(1.0));
        (force + push, torque + more_torque, flow + more_flow)
    })
}
// ANCHOR_END: push

// ANCHOR: leak
/// A ship whose first tank leaks.
#[derive(Component)]
struct Leaking;

fn leak(
    clock: Res<Clock>,
    ships: Query<&Parts, With<Leaking>>,
    mut tanks: Query<&mut Tank>,
) {
    for parts in &ships {
        if let Some(tank) = parts.iter().find(|&part| tanks.contains(part))
            && let Ok(mut tank) = tanks.get_mut(tank)
        {
            tank.contents = (tank.contents - 0.001 * clock.step()).max(0.0);
        }
    }
}

fn leaking_module(app: &mut App) {
    app.add_systems(SimStep, leak.in_set(Thrust::Command));
}
// ANCHOR_END: leak

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("Exercise 1");
    let station = Design::read(&orbiter, "ISS")?;
    let real = station.body().inertia;
    let forgotten = Design {
        inertia: None,
        ..station
    };
    let guess = forgotten.body().inertia;
    println!("  {guess} instead of {real}: faster by {:.1}", real / guess);

    println!("Exercise 2");
    let ship = shuttle_pb();
    for (what, engines) in [
        ("1, 3, 6", &[0, 2, 5][..]),
        ("1, 6", &[0, 5]),
        ("3, 6", &[2, 5]),
    ] {
        let (force, torque, _) = push(&ship, engines);
        println!("  {what:<8}{force} N, {torque} N m");
    }

    println!("Exercise 3");
    let mut app = App::new();
    app.add_plugins((SimulationPlugin { start: MJD_J2000 }, leaking_module));
    let leaking = app.world_mut().spawn(Leaking).id();
    equip(app.world_mut(), leaking, &ship);
    for _ in 0..600 {
        advance(app.world_mut(), 0.1);
    }
    let mass = app.world().get::<Mass>(leaking).map_or(0.0, |mass| mass.0);
    println!("  after a minute {mass:.3} kg");

    println!("Exercise 4");
    let satellite = Design::read(&orbiter, "LDEF")?;
    let team = satellite
        .groups
        .iter()
        .find(|(group, _)| *group == Group::PitchUp)
        .map_or(&[][..], |(_, engines)| engines);
    let (_, torque, flow) = push(&satellite, team);
    let mass = satellite.empty_mass + satellite.tanks[0].capacity;
    let rate = torque.x / mass / satellite.body().inertia.x * 10.0;
    println!("  {} N m, {:.0} mg", torque.x, flow * 10.0 * 1e6);
    println!(
        "  {rate:.2} rad/s or {:.0} degrees per second",
        rate.to_degrees()
    );
    Ok(())
}
