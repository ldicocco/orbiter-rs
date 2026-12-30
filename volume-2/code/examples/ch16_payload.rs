// harness: run data
//! Chapter 16: a load on the back of a ship, one that is let go, and one on a robot arm.

use std::f64::consts::PI;

use bevy::prelude::*;
use orbiter_core::animation::{Animation, Motion, MovingPart};
use orbiter_core::files::Installation;
use orbiter_core::glam::{DMat3, DQuat, DVec3};
use orbiter_core::rendezvous::{Relative, orbit_axes};
use orbiter_core::rigid::Turning;
use orbiter_core::ships::shuttle_pb;
use orbiter_core::vessel::{Attachment, Design, Group};
use orbiter_sim::advance;
use orbiter_sim::animations::AnimationStates;
use orbiter_sim::attachments::{attach, release};
use orbiter_sim::pilot::{Control, Pilot};
use orbiter_sim::turning::Attitude;
use orbiter_sim::vessels::{Hull, equip};
use volume_2::flight::{Failure, Flight};

const SCENARIO: &str = include_str!("../scenarios/payload.scn");

// ANCHOR: arm
/// The shoulder of the arm, on the nose of the ship.
const SHOULDER: DVec3 = DVec3::new(0.0, 1.4, 2.0);
/// The lengths of its upper part and of its lower part, in meters.
const LENGTH: f64 = 3.0;

/// A ShuttlePB with a place for a load on its back, and with a robot arm. When it is at
/// rest, the arm looks forward. Both joints turn up and back, by half a circle.
fn lorry() -> Design {
    let mut design = shuttle_pb();
    let mut parent = None;
    for hinge in [SHOULDER, SHOULDER + LENGTH * DVec3::Z] {
        design.animations.parts.push(MovingPart {
            animation: design.animations.list.len(),
            during: [0.0, 1.0],
            mesh: 0,
            groups: Vec::new(),
            motion: Motion::Turn {
                hinge,
                axis: DVec3::NEG_X,
                angle: PI,
            },
            parent,
        });
        design.animations.list.push(Animation {
            drawn: 0.0,
            start: 0.0,
            word: None,
        });
        parent = Some(design.animations.parts.len() - 1);
    }
    let back = Attachment {
        to_parent: false,
        place: DVec3::new(0.0, 3.1, -0.8),
        direction: DVec3::Y,
        up: DVec3::Z,
        name: "X".to_owned(),
        is_loose: false,
        part: None,
    };
    let hand = Attachment {
        place: SHOULDER + 2.0 * LENGTH * DVec3::Z,
        direction: DVec3::Z,
        up: DVec3::Y,
        name: "G".to_owned(),
        is_loose: true,
        part: parent,
        ..back.clone()
    };
    design.attachments = vec![back, hand];
    design
}
// ANCHOR_END: arm

// ANCHOR: weight
/// Burns the main engines for a second, and returns the change of the velocity without what
/// gravity does.
fn pull(flight: &mut Flight) -> f64 {
    let (before, mu) = flight.motion(flight.ship);
    let gravity = -before.position * mu / before.position.length().powi(3);
    for _ in 0..100 {
        let pilot = flight.app.world_mut().get_mut::<Pilot>(flight.ship);
        pilot
            .expect("a pilot")
            .hold(Control::Fire(Group::Main), 1.0);
        advance(flight.app.world_mut(), 0.01);
    }
    let (after, _) = flight.motion(flight.ship);
    (after.velocity - before.velocity - gravity).length()
}

/// Makes a ship heavier or lighter, as the program of Atlantis does it with its loads.
fn add_weight(flight: &mut Flight, mass: f64) {
    if let Some(mut hull) = flight.app.world_mut().get_mut::<Hull>(flight.ship) {
        hull.empty_mass += mass;
    }
    flight.wait(0.01);
}
// ANCHOR_END: weight

// ANCHOR: let_go
/// Turns the ship so that its back and its nose look to these directions in the axes of
/// the orbit, lets the load go with 0.1 m/s while the nose rises with `pitch` radians
/// per second, and returns how far away the load is at most, and where it is after one
/// revolution.
fn let_go(flight: &mut Flight, [back, nose]: [DVec3; 2], pitch: f64) -> (f64, DVec3) {
    let [ship, load] = [flight.ship, flight.station];
    let axes = DMat3::from_cols(back.cross(nose), back, nose);
    let (state, _) = flight.motion(ship);
    let turning = Turning {
        attitude: DQuat::from_mat3(&(orbit_axes(state) * axes)),
        spin: DVec3::X * pitch,
    };
    flight
        .app
        .world_mut()
        .entity_mut(ship)
        .insert(Attitude(turning));
    // The load follows in the next step.
    flight.wait(0.01);
    release(flight.app.world_mut(), load, 0.1);

    let count = 500;
    let step = flight.orbit().period().expect("a closed orbit") / f64::from(count);
    let mut farthest: f64 = 0.0;
    let mut place = DVec3::ZERO;
    for _ in 0..count {
        flight.wait(step);
        let [(ship, _), (load, _)] = [ship, load].map(|ship| flight.motion(ship));
        place = Relative::new(ship, load).position;
        farthest = farthest.max(place.length());
    }
    (farthest, place)
}
// ANCHOR_END: let_go

// ANCHOR: joints
/// How far shoulder and elbow have to turn so that the hand comes to a place above the
/// ship, as parts of half a circle.
fn joints(place: DVec3) -> [f64; 2] {
    let way = place - SHOULDER;
    // Two equal sides and the way between their ends: the law of cosines.
    let half = (way.length() / (2.0 * LENGTH)).acos();
    [way.y.atan2(way.z) - half, 2.0 * half].map(|angle| angle / PI)
}

/// Moves both joints in ten seconds.
fn move_arm(flight: &mut Flight, goal: [f64; 2]) {
    let ship = flight.ship;
    let arm = |flight: &mut Flight, change: &dyn Fn(usize, &mut f64)| {
        let states = flight.app.world_mut().get_mut::<AnimationStates>(ship);
        let mut states = states.expect("an arm");
        let first = states.0.len() - 2;
        for (joint, progress) in states.0[first..].iter_mut().enumerate() {
            change(joint, &mut progress.state);
        }
    };
    for rest in (0..100).rev() {
        arm(flight, &|joint, state| {
            *state += (goal[joint] - *state) / f64::from(rest + 1);
        });
        flight.wait(0.1);
    }
}
// ANCHOR_END: joints

/// The place of the load in the axes of the ship.
fn place(flight: &Flight) -> DVec3 {
    let [(ship, _), (load, _)] =
        [flight.ship, flight.station].map(|ship| flight.motion(ship));
    let Attitude(turning) = flight.app.world().get(flight.ship).expect("a ship");
    turning.attitude.inverse() * (load - ship).position
}

fn main() -> Result<(), Failure> {
    let data = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(data);
    let begin = || -> Result<_, Failure> {
        let mut flight = Flight::begin(&orbiter, SCENARIO)?;
        let ship = flight.ship;
        equip(flight.app.world_mut(), ship, &lorry());
        let cockpit = flight.cockpit();
        let holds: Vec<_> = cockpit.holds(ship).collect();
        let hooks: Vec<_> = cockpit.hooks(flight.station).collect();
        let ([back, hand], [below, above]) = (&holds[..], &hooks[..]) else {
            return Err("two points on each ship".into());
        };
        let points = [*back, *hand, *below, *above];
        Ok((flight, points))
    };

    // ANCHOR: load
    let (mut flight, [back, _, below, _]) = begin()?;
    println!("before      {:>5.1}", place(&flight));
    let near = !flight.cockpit().hooks_near(back, 0.5).is_empty();
    println!("in reach    {near:>5}");
    println!(
        "attached    {:>5}",
        attach(flight.app.world_mut(), back, below)
    );
    println!("after       {:>5.1}", place(&flight));
    // ANCHOR_END: load

    let load = flight.cockpit().mass(flight.station).ok_or("a mass")?;
    println!("\nOne second with all main engines");
    println!("the load has {load:.0} kg");
    println!("without its mass  {:>5.2} m/s", pull(&mut flight));
    add_weight(&mut flight, load);
    println!("with its mass     {:>5.2} m/s", pull(&mut flight));

    println!("\nLet go with 0.1 m/s, and then one revolution");
    println!("              stopped                  pitch 1°/s");
    println!("direction     farthest  forward   up    farthest  forward   up");
    for (name, directions) in [
        ("forward", [DVec3::X, DVec3::NEG_Y]),
        ("back", [DVec3::NEG_X, DVec3::Y]),
        ("up", [DVec3::Y, DVec3::X]),
        ("down", [DVec3::NEG_Y, DVec3::X]),
        ("aside", [DVec3::Z, DVec3::X]),
    ] {
        print!("{name:<12}");
        for pitch in [0.0, f64::to_radians(1.0)] {
            let (mut flight, [back, _, below, _]) = begin()?;
            attach(flight.app.world_mut(), back, below);
            let (farthest, place) = let_go(&mut flight, directions, pitch);
            print!("  {farthest:>8.0} {:>8.0} {:>4.0}", place.x, place.y);
        }
        println!();
    }

    println!("\nThe arm");
    // ANCHOR: grab
    let (mut flight, [back, hand, below, above]) = begin()?;
    attach(flight.app.world_mut(), back, below);
    // The upper hook of the capsule, in the axes of the ship.
    let goal = place(&flight) + DVec3::new(0.0, 0.9, 0.1);
    move_arm(&mut flight, joints(goal));
    let found = flight.cockpit().hooks_near(hand, 0.5).first() == Some(&above);
    println!("found the upper hook: {found}");
    attach(flight.app.world_mut(), hand, above);
    for degrees in [[60.0, 120.0], [60.0, 60.0], [60.0, 0.0], [20.0, 0.0]] {
        move_arm(&mut flight, degrees.map(|angle| angle / 180.0));
        let [shoulder, elbow] = degrees;
        println!("{shoulder:>4.0}° {elbow:>4.0}°  {:>5.2}", place(&flight));
    }
    release(flight.app.world_mut(), flight.station, 0.0);
    flight.wait(60.0);
    println!("a minute later {:>5.2}", place(&flight));
    // ANCHOR_END: grab
    Ok(())
}
