// harness: run
//! Chapter 5: where the center of mass of a Space Shuttle is, and in which direction its
//! engines have to push.

use orbiter_core::ascent;
use orbiter_core::gimbal::Gimbal;
use orbiter_core::glam::DVec3;
use orbiter_core::ships::atlantis::{booster, tank};
use volume_4::stack::{Push, Stack};

/// The pressure at the sea, in pascals.
const SEA: f64 = 101_325.0;

fn main() {
    let [full, solid] = [tank(), booster()].map(|part| part.tanks[0].capacity);
    // ANCHOR: moments
    let liftoff = (
        "at liftoff".to_owned(),
        Stack {
            tank: full,
            boosters: Some(solid),
        },
        Push {
            levels: [1.0, ascent::booster(0.001)],
            pressure: SEA,
        },
    );
    let later = [0.75, 0.5, 0.25, 0.1, 0.0].map(|part| {
        let stack = Stack {
            tank: part * full,
            boosters: None,
        };
        // Near the end, the engines run with less thrust.
        let push = Push {
            levels: [if part < 0.2 { 0.8 } else { 1.0 }, 0.0],
            pressure: 0.0,
        };
        (format!("tank {:.0}% full", 100.0 * part), stack, push)
    });
    // ANCHOR_END: moments
    println!(
        "                          center of mass   balance   without it, the nose"
    );
    println!(
        "                    mass  ahead    below        at   falls in 1 second by"
    );
    // ANCHOR: table
    for (name, stack, push) in [liftoff].into_iter().chain(later) {
        let whole = stack.whole();
        let angle = stack.balance(push);
        // If the engines pushed along the orbiter, this would be the angular acceleration.
        let torque = stack.torque(push, &Gimbal(DVec3::ZERO));
        let turn = torque / (whole.tensor.x_axis.x * whole.mass);
        // ANCHOR_END: table
        println!(
            "{name:<15} {:>6.0} t {:>5.1} m {:>6.1} m {:>8.1}° {:>12.0}°",
            whole.mass / 1e3,
            whole.center.z,
            -whole.center.y,
            -angle.to_degrees(),
            // The way of a constant acceleration in the first second.
            -(turn / 2.0).to_degrees(),
        );
    }
}
