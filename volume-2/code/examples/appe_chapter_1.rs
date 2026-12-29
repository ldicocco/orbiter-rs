// harness: run last-digits=16,19-21
//! Appendix E: the answers to the exercises of Chapter 1.

use std::f64::consts::{FRAC_PI_2, TAU};

use orbiter_core::attitude::{Leveled, change};
use orbiter_core::frames::{attitude, turn};
use orbiter_core::glam::{DMat3, DQuat, DVec3};

/// The angle of a turn.
fn angle(turn: DQuat) -> f64 {
    2.0 * turn.xyz().length().atan2(turn.w.abs())
}

fn main() {
    println!("Exercise 1: level, to the east");
    // ANCHOR: east
    let east = DQuat::from(Leveled {
        heading: FRAC_PI_2,
        ..Leveled::default()
    });
    for (axis, name) in [(DVec3::X, "right"), (DVec3::Y, "up"), (DVec3::Z, "forward")] {
        // Adding zero turns -0 into 0.
        println!("  {name:<8} {}", (east * axis).round() + DVec3::ZERO);
    }
    // ANCHOR_END: east

    println!("\nExercise 2: left without yaw");
    // ANCHOR: left
    let bank = |angle: f64| turn(-DVec3::Z * angle);
    let left = bank(FRAC_PI_2) * turn(DVec3::X * FRAC_PI_2) * bank(-FRAC_PI_2);
    let wanted = turn(DVec3::Y * FRAC_PI_2);
    println!("  difference: {:.1}°", angle(left * wanted.inverse()));
    // ANCHOR_END: left

    println!("\nExercise 3: the missing part of a full turn, in degrees");
    println!("  steps   as in the original   repaired");
    // ANCHOR: repaired
    for steps in [10, 100, 1000] {
        let part = DVec3::X * TAU / f64::from(steps);
        let longer = part * (1.0 + part.length_squared() / 12.0);
        let missing = [part, longer].map(|part| {
            let end = (0..steps).fold(DQuat::IDENTITY, |now, _| {
                (now + change(now, part)).normalize()
            });
            angle(end).to_degrees()
        });
        println!("  {steps:5}   {:18.7}   {:.10}", missing[0], missing[1]);
    }
    // ANCHOR_END: repaired

    println!("\nExercise 4: from the station to the Shuttle");
    // ANCHOR: between
    let ship = |angles: [f64; 3]| attitude(DVec3::from(angles).map(f64::to_radians));
    let station = ship([110.0, -10.0, 80.0]);
    let shuttle = ship([-70.0, 10.0, 100.0]);
    let between = station.inverse() * shuttle;
    let axis = between.xyz().normalize();
    println!("  {:.1}° about {axis:.3}", angle(between).to_degrees());
    // ANCHOR_END: between

    println!("\nExercise 5: ten million steps");
    // ANCHOR: crooked
    let part = turn(DVec3::new(1.0, 2.0, 2.0) / 3.0 * (1.0f64 / 3.0).to_radians());
    let part_matrix = DMat3::from_quat(part);
    let mut matrix = DMat3::IDENTITY;
    let mut quaternion = DQuat::IDENTITY;
    for _ in 0..10_000_000 {
        matrix *= part_matrix;
        quaternion *= part;
    }
    let crooked = matrix.x_axis.angle_between(matrix.z_axis) - FRAC_PI_2;
    println!(
        "  right side and nose: {:.0e} radians from 90°",
        crooked.abs()
    );
    println!(
        "  the matrix makes a meter longer by {:.0e} m",
        (matrix.x_axis.length() - 1.0).abs()
    );
    println!(
        "  length of the quaternion: 1 and {:.0e}",
        (quaternion.length() - 1.0).abs()
    );
    // ANCHOR_END: crooked
}
