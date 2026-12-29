// harness: run
//! Chapter 5: what the groups of the ShuttlePB do, and a short flight that somebody else
//! flies: levers, keys, and the two modes of the small thrusters.

use bevy::ecs::system::SystemState;
use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::glam::DVec3;
use orbiter_core::ships::shuttle_pb;
use orbiter_core::vessel::{Design, Group};
use orbiter_sim::engines::Helm;
use orbiter_sim::pilot::{Control, Lever, Pilot, SmallThrusters};
use orbiter_sim::turning::{Attitude, Push};
use orbiter_sim::vessels::equip;
use orbiter_sim::{Clock, SimStep, SimulationPlugin, StepPhase, advance};

type Failure = Box<dyn std::error::Error>;

/// Force and torque of a group with full thrust, in N and N·m.
fn push(design: &Design, members: &[usize]) -> (DVec3, DVec3) {
    let engines = members
        .iter()
        .map(|&member| design.thrusters[member].engine);
    engines.fold((DVec3::ZERO, DVec3::ZERO), |(force, torque), engine| {
        let push = engine.force(1.0, 0.0);
        (force + push, torque + engine.torque(push))
    })
}

// ANCHOR: program
/// What the hands do, and for how many seconds.
const FLIGHT: [(&str, Option<Control>, u32); 8] = [
    ("main lever up", Some(Control::Raise(Lever::Main)), 3),
    ("nothing", None, 1),
    ("main key", Some(Control::Fire(Group::Main)), 1),
    ("nothing", None, 1),
    ("nose up", Some(Control::Fire(Group::PitchUp)), 2),
    ("nothing", None, 1),
    ("nose down", Some(Control::Fire(Group::PitchDown)), 2),
    ("engines off", Some(Control::Cut), 1),
];
// ANCHOR_END: program

/// The push during the last step, which the step itself forgets at its end.
#[derive(Resource, Default)]
struct LastPush(Push);

fn note(pushes: Query<&Push>, mut last: ResMut<LastPush>) {
    last.0 = pushes.iter().copied().next().unwrap_or_default();
}

fn main() -> Result<(), Failure> {
    let design = shuttle_pb();
    println!(
        "{:<12}{:>9}{:>17}{:>20}",
        "group", "thrusters", "force, N", "torque, N m"
    );
    for (group, members) in &design.groups {
        let (force, torque) = push(&design, members);
        let [force, torque] = [force, torque].map(|vector| (vector + 0.0).to_string());
        println!("{group:<12}{:>9}{force:>17}{torque:>20}", members.len());
    }

    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 })
        .init_resource::<LastPush>()
        .add_systems(SimStep, note.in_set(StepPhase::Composites));
    let world = app.world_mut();
    let ship = world.spawn_empty().id();
    equip(world, ship, &design);

    println!("\nhands            time  lever  force, N  torque, N m");
    let mut time = 0;
    // ANCHOR: flight
    for (what, control, seconds) in FLIGHT {
        for _ in 0..seconds * 50 {
            if let Some(control) = control {
                world
                    .get_mut::<Pilot>(ship)
                    .ok_or("a pilot")?
                    .hold(control, 1.0);
            }
            advance(world, 0.02);
        }
        time += seconds;
        // ANCHOR_END: flight
        let mut state = SystemState::<Helm>::new(world);
        let lever = state.get_mut(world)?.lever(ship, Group::Main);
        let LastPush(push) = world.resource::<LastPush>();
        let [force, torque] = [push.force.z, push.torque.x].map(f64::round);
        println!("{what:<15}{time:>4} s{lever:>7.2}{force:>10}{torque:>13}");
    }

    println!("\nthe key for nose up, held for a second in each mode");
    // ANCHOR: modes
    for mode in [
        SmallThrusters::Turn,
        SmallThrusters::Move,
        SmallThrusters::Off,
    ] {
        world.entity_mut(ship).insert((mode, Attitude::default()));
        for _ in 0..50 {
            let mut pilot = world.get_mut::<Pilot>(ship).ok_or("a pilot")?;
            // On the keyboard, one key asks for both.
            pilot.hold(Control::Fire(Group::PitchUp), 1.0);
            pilot.hold(Control::Fire(Group::Up), 1.0);
            advance(world, 0.02);
        }
        let LastPush(push) = world.resource::<LastPush>();
        let mode = format!("{mode:?}");
        println!(
            "  {mode:<6}{:>5} N up{:>6} N m",
            push.force.y, push.torque.x
        );
    }
    // ANCHOR_END: modes

    println!("\na lever at a time warp of 10");
    world.resource_mut::<Clock>().speed_up();
    for frame in 1..=3 {
        let mut pilot = world.get_mut::<Pilot>(ship).ok_or("a pilot")?;
        pilot.hold(Control::Raise(Lever::Hover), 1.0);
        advance(world, 0.1);
        let mut state = SystemState::<Helm>::new(world);
        let lever = state.get_mut(world)?.lever(ship, Group::Hover);
        println!("  frame {frame} of 0.1 s: {lever:.1}");
    }
    Ok(())
}
