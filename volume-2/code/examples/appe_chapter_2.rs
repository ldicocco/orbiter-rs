// harness: run
//! Answers to the exercises of Chapter 2.

use std::f64::consts::{FRAC_PI_2, TAU};

use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::integrators::Plan;
use orbiter_core::rigid::{RigidBody, Turning};

const DEGREE: f64 = TAU / 360.0;

const GLIDER: RigidBody = RigidBody {
    inertia: DVec3::new(15.5, 22.1, 7.7),
    damping: 0.0,
};

// ANCHOR: over
/// When a pitching glider turns over, if this is its disturbance.
fn turns_over(disturbance: f64) -> Option<f64> {
    const STEP: f64 = 0.1;
    let start = Turning {
        attitude: DQuat::IDENTITY,
        spin: DVec3::new(10.0, disturbance, disturbance) * DEGREE,
    };
    std::iter::successors(Some(start), |now| Some(GLIDER.spun(*now, STEP)))
        .take(6000)
        .position(|turning| turning.spin.x < 0.0)
        .map(|steps| steps as f64 * STEP)
}
// ANCHOR_END: over

fn main() {
    println!("1. One engine");
    // ANCHOR: engine
    let push = DVec3::Z * 160e3 / 15e3;
    let engine = DVec3::X;
    let turn = GLIDER.angular_acceleration(push.cross(engine), DVec3::ZERO);
    let time = (2.0 * FRAC_PI_2 / turn.y).sqrt();
    // ANCHOR_END: engine
    println!("   {:.3} rad/s², so 90 degrees take {time:.1} s", turn.y);

    println!("2. A smaller disturbance");
    let DVec3 { x, y, z } = GLIDER.inertia;
    let growth = 10.0 * DEGREE * ((y - x) * (x - z) / (y * z)).sqrt();
    println!("   expected: {:.1} s later", 100f64.ln() / growth);
    if let (Some(large), Some(small)) = (turns_over(0.1), turns_over(0.001)) {
        println!("   measured: {small:.1} s instead of {large:.1} s");
    }

    println!("3. The end of a glider that bends");
    // ANCHOR: flat
    let spin = DVec3::new(-125.73, -37.25, 48.07) * DEGREE;
    let momentum = GLIDER.angular_momentum(spin).length();
    let last = DVec3::Y * momentum / GLIDER.inertia.y;
    let lost = 1.0 - GLIDER.energy(last) / GLIDER.energy(spin);
    // ANCHOR_END: flat
    println!(
        "   {:.1} degrees per second about y, and {:.0} % of the energy are lost",
        last.y / DEGREE,
        lost * 100.0,
    );

    println!("4. A fast world");
    // ANCHOR: parts
    let step = 10_000.0 / 60.0;
    let turned = 10.0 * step;
    let original = Plan::choose(step, turned * DEGREE).substeps;
    // ANCHOR_END: parts
    println!(
        "   {turned:.0}° in a frame: {original} parts of {:.0}° in the original, \
         {:.0} parts of 20° here",
        turned / f64::from(original),
        (turned / 20.0).ceil(),
    );

    println!("5. The angle of LDEF");
    // ANCHOR: lag
    let rate = (3.986e14 / 6.847e6f64.powi(3)).sqrt();
    let angle = 10.0 * rate * 11.7 / (11.7 - 2.85);
    // ANCHOR_END: lag
    println!("   {:.2} degrees", angle / DEGREE);
}
