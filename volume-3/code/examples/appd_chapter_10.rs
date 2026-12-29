// harness: run tiles
//! Appendix D: the numbers in the answers to the exercises of Chapter 10.

use std::env::args;

use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::files::Installation;
use orbiter_core::glam::DQuat;
use orbiter_core::ships::{delta_glider, shuttle_pb};
use volume_3::flight::{Failure, Start};
use volume_3::runway::Parked;

fn main() -> Result<(), Failure> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);
    let [glider, pb] = [delta_glider(false), shuttle_pb()];

    println!("Exercise 1");
    for (name, design, mass) in
        [("glider", &glider, 24_500.0), ("ShuttlePB", &pb, 1250.0)]
    {
        for (place, gravity) in [
            ("Moon", 1.62),
            ("Earth", STANDARD_GRAVITY),
            ("Jupiter", 24.8),
        ] {
            let [nose, left, _] =
                (design.gear.compression(mass * gravity) * 100.0).to_array();
            println!("  {name} on {place}: nose {nose:.1} cm, main {left:.1} cm");
        }
    }

    println!("Exercise 2");
    // The nose wheel is 10 meters ahead, the main wheels are one meter behind.
    let main = |friction: f64| 10.0 / (11.0 + friction * 2.5);
    for friction in [3.0, 0.8] {
        let pull = friction * main(friction) * STANDARD_GRAVITY;
        println!(
            "  μ = {friction}: main wheels {:.2} of the weight, {pull:.1} m/s², {:.0} m",
            main(friction),
            100.0f64.powi(2) / (2.0 * pull)
        );
    }

    println!("Exercise 3");
    for (name, friction) in [
        ("glider with brakes", 3.0),
        ("glider without brakes", 0.19),
        ("ShuttlePB", 1.0),
    ] {
        let steepest: f64 = friction * f64::sqrt(0.1 * 0.03);
        println!("  {name}: {:.1}°", steepest.atan().to_degrees());
    }

    println!("Exercise 4");
    let [height, half]: [f64; 2] = [2.47, 3.5];
    let rise = height.hypot(half) - height;
    println!(
        "  the center has to rise by {rise:.2} m, which takes {:.1} m/s",
        (2.0 * STANDARD_GRAVITY * rise).sqrt()
    );
    // ANCHOR: slide
    for speed in [5.0, 10.0, 15.0, 20.0, 30.0, 40.0, 50.0] {
        let mut flight = Start {
            place: Parked::default().place,
            altitude: 4.0 + 2.47,
            speed,
            notes: "GEAR 1 0",
            ..Start::default()
        }
        .begin(&orbiter)?;
        flight.turn(|attitude| {
            attitude.0.attitude *= DQuat::from_rotation_y(90f64.to_radians());
        });
        let mut most = 0.0_f64;
        for _ in 0..1000 {
            flight.wait(0.01, 0.01);
            most = most.max(flight.around().angles.bank.abs());
        }
        let bank = flight.around().angles.bank.abs();
        println!(
            "  {speed:4.1} m/s sideways: leans over by {:.1}°, and lies at {:.1}°",
            most.to_degrees(),
            bank.to_degrees()
        );
    }
    // ANCHOR_END: slide

    println!("Exercise 5");
    let slope = 16.3f64.to_radians();
    let pull = 1.62 * slope.sin();
    let grip = 3.0 * 1.62 * slope.cos();
    println!(
        "  the law of the chapter: {:.2} m",
        slide(pull, |speed, _| {
            -grip * speed.signum() * (0.1 * speed.abs()).min(1.0).sqrt()
        })
    );
    println!("  with a memory: {:.4} m", slide(pull, remember(grip)));
    println!(
        "  with a memory and μ = 0.2: {:.0} m",
        slide(pull, remember(grip / 15.0))
    );
    Ok(())
}

// ANCHOR: memory
/// A foot that knows where it stands. It pulls back to this place, in m/s², but not
/// harder than its grip. If it would have to, the place slides along.
fn remember(grip: f64) -> impl FnMut(f64, f64) -> f64 {
    const SPRING: f64 = 100.0;
    const DAMPER: f64 = 20.0;
    let mut place = 0.0;
    move |speed, way| {
        let wanted = -SPRING * (way - place) - DAMPER * speed;
        let friction = wanted.clamp(-grip, grip);
        if friction != wanted {
            place = way + (friction + DAMPER * speed) / SPRING;
        }
        friction
    }
}

/// The way of a block down a slope in two minutes, in meters.
fn slide(pull: f64, mut friction: impl FnMut(f64, f64) -> f64) -> f64 {
    const STEP: f64 = 0.001;
    let steps = 0..120_000;
    let [_, way] = steps.fold([0.0, 0.0], |[speed, way], _| {
        let speed = speed + (pull + friction(speed, way)) * STEP;
        [speed, way + speed * STEP]
    });
    way
}
// ANCHOR_END: memory
