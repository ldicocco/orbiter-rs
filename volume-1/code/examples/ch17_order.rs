// harness: run data last-digits=12-17
//! Chapter 17: who moves first, and what a step may see.

use bevy::prelude::*;
use orbiter_core::almanac::Almanac;
use orbiter_core::bodies::find;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::dates::Date;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::integrators::Plan;
use orbiter_core::system::System;
use orbiter_sim::celestials::{Sky, spawn_system};
use orbiter_sim::ships::launch;
use orbiter_sim::{
    Clock, NextState, SimStep, SimulationPlugin, State, StepPhase, advance,
};

const FRAME: f64 = 1.0 / 60.0;
const SPEED: f64 = 7.67e3;

// ANCHOR: tether
/// A ship that hangs on a rubber band of 100 meters. Its other end is another ship.
#[derive(Component)]
struct Tethered {
    other: Entity,
    /// How far ahead the other ship seems to be, in meters.
    seen: f64,
}

/// The pull of the band, for a ship that sees the other end this far ahead.
fn pull(ahead: f64) -> f64 {
    let stretched = ahead.abs() - 100.0;
    0.01 * stretched * ahead.signum()
}
// ANCHOR_END: tether

// ANCHOR: wrong
/// Moves one ship after the other. Each one looks at where the other is *now*.
fn one_after_the_other(
    clock: Res<Clock>,
    order: Query<Entity, With<Tethered>>,
    mut ships: Query<(&mut Tethered, &mut State, &mut NextState)>,
) {
    for ship in &order {
        let Ok((tethered, ..)) = ships.get(ship) else {
            continue;
        };
        let Ok([mut own, other]) = ships.get_many_mut([ship, tethered.other]) else {
            continue;
        };
        own.0.seen = other.1.position.x - own.1.position.x;
        own.1.velocity.x += pull(own.0.seen) * clock.step();
        let way = own.1.velocity * clock.step();
        own.1.position += way;
        own.2.0 = *own.1;
    }
}
// ANCHOR_END: wrong

// ANCHOR: right
/// Moves all ships at once. Each one looks at where the other was at the beginning.
fn all_at_once(
    clock: Res<Clock>,
    states: Query<&State>,
    mut ships: Query<(&mut Tethered, &State, &mut NextState)>,
) {
    for (mut tethered, own, mut next) in &mut ships {
        let Ok(other) = states.get(tethered.other) else {
            continue;
        };
        tethered.seen = other.position.x - own.position.x;
        next.0.velocity.x = own.velocity.x + pull(tethered.seen) * clock.step();
        next.0.position = own.position + next.0.velocity * clock.step();
    }
}
// ANCHOR_END: right

/// Two ships fly for ten seconds, 100 meters apart. Prints what they saw.
fn formation<Marker>(
    title: &str,
    system: impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, Marker>,
) {
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 })
        .add_systems(SimStep, system.in_set(StepPhase::Vessels));
    let world = app.world_mut();
    let state = |x: f64| State {
        position: DVec3::X * x,
        velocity: DVec3::X * SPEED,
    };
    let [back, front] = [0.0, 100.0].map(|x| world.spawn(state(x)).id());
    for (ship, other) in [(back, front), (front, back)] {
        world.entity_mut(ship).insert(Tethered { other, seen: 0.0 });
    }
    println!("{title}");
    advance(world, FRAME);
    let seen = |world: &World, ship| world.get::<Tethered>(ship).map(|t| t.seen);
    if let (Some(a), Some(b)) = (seen(world, back), seen(world, front)) {
        println!("  the ship behind sees the other one {a:+.1} m ahead");
        println!("  the ship in front sees the other one {b:+.1} m ahead");
    }
    for _ in 1..600 {
        advance(world, FRAME);
    }
    let speed = |ship| world.get::<State>(ship).map_or(0.0, |s| s.velocity.x);
    let gain = (speed(back) + speed(front)) / 2.0 - SPEED;
    println!("  after 10 seconds both together are {gain:+.3} m/s faster");
}

fn main() -> Result {
    formation("One after the other", one_after_the_other);
    formation("All at once", all_at_once);

    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let earth = system.index("Earth").ok_or("no Earth")?;
    let mu = find("Earth").ok_or("not in the catalogue")?.mu();

    // ANCHOR: flight
    // One revolution at a warp of 100, on computers of different speed.
    let radius: f64 = 6.771e6;
    let start = StateVector {
        position: DVec3::X * radius,
        velocity: DVec3::new(0.0, 0.6, 0.8) * (mu / radius).sqrt(),
    };
    let fly = |frames: u32| -> Result<StateVector> {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin {
            start: Date::new(2026, 12, 29).mjd(),
        });
        let world = app.world_mut();
        spawn_system(world, &system, Almanac::read(&orbiter, &system)?);
        let earth = world.resource::<Sky>().entities()[earth];
        let ship = launch(world, "GL-01", earth, start).ok_or("no Earth")?;
        world.resource_mut::<Clock>().set_warp(100.0, 0.0);
        for _ in 0..frames * 56 {
            advance(world, 1.0 / f64::from(frames));
        }
        let state = |body| world.get::<State>(body).copied().unwrap_or_default();
        Ok(StateVector::from(state(ship)) - state(earth).into())
    };
    // ANCHOR_END: flight
    let usual = fly(60)?;
    println!("\nOne revolution at a warp of 100");
    println!("  the same flight twice: {}", fly(60)? == usual);
    for frames in [30, 50, 60, 75, 144, 240] {
        let step = 100.0 / f64::from(frames);
        let end = fly(frames)?;
        println!(
            "  {frames:>3} frames per second, steps of {step:.2} s, {:?}: {:>6.2} mm",
            Plan::choose(step, 0.0).method,
            (end.position - usual.position).length() * 1e3,
        );
    }
    Ok(())
}
