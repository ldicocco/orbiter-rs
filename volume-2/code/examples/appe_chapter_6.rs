// harness: run
//! Appendix E: the answers to the exercises of Chapter 6.

use std::f64::consts::TAU;

use bevy::prelude::*;
use orbiter_core::animation::{Animation, Animations, Motion, MovingPart};
use orbiter_core::constants::MJD_J2000;
use orbiter_core::glam::DVec3;
use orbiter_core::mesh::Model;
use orbiter_core::ships::delta_glider;
use orbiter_core::sunlight::SUNLIGHT;
use orbiter_sim::animations::AnimationStates;
use orbiter_sim::vessels::equip;
use orbiter_sim::{SimulationPlugin, advance};

type Failure = Box<dyn std::error::Error>;

// ANCHOR: pyramid
/// A corner at the origin, and one on each axis. Seen from outside, every triangle is
/// clockwise.
const PYRAMID: &str = "\
MSHX1
GROUPS 1
NONORMAL
GEOM 4 4
0 0 0
1 0 0
0 1 0
0 0 1
0 2 1
0 1 3
0 3 2
1 2 3
";
// ANCHOR_END: pyramid

// ANCHOR: arm
/// Three joints, each at the end of the part before it: 4 meters, 3 meters and 1 meter.
fn arm() -> Animations {
    let lengths = [4.0, 3.0, 1.0];
    let joint = |index: usize| MovingPart {
        animation: index,
        during: [0.0, 1.0],
        mesh: 0,
        groups: vec![index],
        motion: Motion::Turn {
            hinge: DVec3::X * lengths[..index].iter().sum::<f64>(),
            axis: DVec3::Z,
            angle: TAU,
        },
        parent: index.checked_sub(1),
    };
    // In the middle, so that every joint can turn both ways.
    let straight = Animation {
        drawn: 0.5,
        start: 0.5,
        word: None,
    };
    Animations {
        list: vec![straight; 3],
        parts: (0..3).map(joint).collect(),
    }
}
// ANCHOR_END: arm

// ANCHOR: switch
/// Starts the landing gear of a ship toward its other end, wherever it is.
/// C++: `GearControl::ToggleGear`.
fn switch_gear(mut states: Mut<AnimationStates>) {
    /// The part of the way in a second. C++: `GEAR_OPERATING_SPEED`.
    const SPEED: f64 = 0.15;
    if let Some(gear) = states.0.first_mut() {
        let comes_out = gear.speed > 0.0 || (gear.speed == 0.0 && gear.state == 1.0);
        gear.speed = if comes_out { -SPEED } else { SPEED };
    }
}
// ANCHOR_END: switch

fn main() -> Result<(), Failure> {
    // 2. The normals of a pyramid.
    let pyramid = Model::read(PYRAMID)?;
    for corner in &pyramid.groups[0].corners {
        let [place, normal] = [corner.place, corner.normal].map(|vector| {
            let [x, y, z] = (vector + 0.0).to_array();
            format!("{x:>6.2}{y:>6.2}{z:>6.2}")
        });
        println!("corner{place}   normal{normal}");
    }

    // 3. Where the end of the arm is.
    let arm = arm();
    for degrees in [
        [0.0, 0.0, 0.0],
        [90.0, 0.0, 0.0],
        [90.0, -90.0, 0.0],
        [90.0, -90.0, -90.0],
    ] {
        let changes = arm.changes(&degrees.map(|angle| 0.5 + angle / 360.0));
        let end = changes[2].transform_point3(DVec3::X * 8.0);
        // Without the last digits, and without a zero that is negative.
        let end = (end * 1e6).round() / 1e6 + 0.0;
        println!("joints {degrees:?}: end at {:.2} {:.2}", end.x, end.y);
    }

    // 4. The light from the ground below.
    let ground = 0.3 * SUNLIGHT;
    let light = ground * (6371.0_f64 / (6371.0 + 400.0)).powi(2);
    println!(
        "light from below: {light:.0} lux, {:.0} % of the Sun's",
        100.0 * light / SUNLIGHT
    );

    // 5. The gear comes out, and somebody changes their mind.
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    let world = app.world_mut();
    let ship = world.spawn_empty().id();
    equip(world, ship, &delta_glider(false));
    print!("gear:");
    for second in 0..=12 {
        if [0, 5].contains(&second)
            && let Some(states) = world.get_mut::<AnimationStates>(ship)
        {
            switch_gear(states);
        }
        let state = world.get::<AnimationStates>(ship).ok_or("a ship")?.0[0].state;
        print!(" {state:.2}");
        advance(world, 1.0);
    }
    println!();
    Ok(())
}
