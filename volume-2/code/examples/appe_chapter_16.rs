// harness: run
//! Appendix E: the numbers in the answers to the exercises of Chapter 16.

use std::f64::consts::PI;

use orbiter_core::bodies::find;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::vessel::{Attachment, Design};

type Failure = Box<dyn std::error::Error>;

// ANCHOR: joints
/// The angles of an arm with two parts of this length, for a hand that shall be so far in
/// front of the shoulder and above it. `None` if the arm is too short.
fn joints(length: f64, [ahead, above]: [f64; 2]) -> Option<[f64; 2]> {
    let half = ahead.hypot(above) / (2.0 * length);
    (half <= 1.0).then(|| {
        let half = half.acos();
        [above.atan2(ahead) - half, 2.0 * half]
    })
}
// ANCHOR_END: joints

fn main() -> Result<(), Failure> {
    println!("Exercise 1");
    let earth = find("Earth").ok_or("a planet")?;
    let period = 2.0 * PI / earth.circular_speed(400e3) * (earth.radius + 400e3);
    let speed = f64::to_radians(2.0) * 4.0;
    println!("  {speed:.3} m/s, one revolution takes {period:.0} s");
    println!("  after that {:.0} m away", 3.0 * period * speed);

    println!("Exercise 2");
    let [ship, load] = [1250.0, 5000.0];
    let center = DVec3::new(0.0, 3.1, -0.8) * load / (ship + load);
    let torque = DVec3::new(0.0, 0.0, 30e3).cross(-center);
    println!("  common center {center:.2} m");
    println!("  torque {:.1} kN·m", torque / 1e3);

    println!("Exercise 3");
    for place in [[0.0, 6.0], [-2.7, 2.6], [0.5, 0.0], [5.0, 4.0]] {
        match joints(3.0, place) {
            Some(angles) => {
                let [shoulder, elbow] = angles.map(f64::to_degrees);
                println!("  {place:?}: {shoulder:.0}°, {elbow:.0}°");
            }
            None => println!("  {place:?}: too far"),
        }
    }

    println!("Exercise 4");
    let push = 0.1;
    for (name, own, other) in [("load", load, ship), ("ship", ship, load)] {
        println!("  the {name} gets {:.2} m/s", push * other / (own + other));
    }

    println!("Exercise 5");
    let own = Installation::new(env!("CARGO_MANIFEST_DIR"));
    let lorry = Design::read(&own, "Lorry")?;
    let back = lorry.attachments.first().ok_or("a place")?;
    let below = Attachment {
        place: DVec3::new(0.0, -2.9, -0.8),
        direction: DVec3::NEG_Y,
        ..back.clone()
    };
    // The first point of the capsule.
    let hook = Attachment {
        to_parent: true,
        place: DVec3::ZERO,
        direction: DVec3::NEG_Y,
        name: "XS".to_owned(),
        ..back.clone()
    };
    for (name, hold) in [("above", back), ("below", &below)] {
        let frame = hold.frame() * hold.grip(&hook, None);
        let up = (frame.rotation * DVec3::Y).round();
        println!("  {name}: at {:.1}, its top looks to {up}", frame.origin);
    }

    Ok(())
}
