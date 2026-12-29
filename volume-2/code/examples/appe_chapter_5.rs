// harness: run
//! Appendix E: the numbers in the answers to the exercises of Chapter 5.

use orbiter_core::glam::DVec3;
use orbiter_core::ships::shuttle_pb;
use orbiter_core::vessel::Group;
use orbiter_sim::pilot::{Control, Pilot};

// ANCHOR: stick
/// What a stick says: nothing near the middle, and a full 1 at its end.
fn cured(value: f64) -> f64 {
    const DEAD: f64 = 0.15;
    let size = (value.abs() - DEAD).max(0.0) / (1.0 - DEAD);
    size.copysign(value)
}

/// Pulls and pushes of a stick, as wishes to a pilot. Both numbers are from -1 to 1.
fn steer(pilot: &mut Pilot, right: f64, back: f64) {
    for (value, minus, plus) in [
        (cured(right), Group::YawLeft, Group::YawRight),
        (cured(back), Group::PitchDown, Group::PitchUp),
    ] {
        let group = if value < 0.0 { minus } else { plus };
        pilot.hold(Control::Fire(group), value.abs());
    }
}
// ANCHOR_END: stick

fn main() {
    let ship = shuttle_pb();
    let members = |group| {
        let found = ship.groups.iter().find(|(other, _)| *other == group);
        found.map_or(&[][..], |(_, members)| members)
    };

    println!("Exercise 1");
    let inertia = 1250.0 * ship.body().inertia.x;
    let rate = f64::to_degrees(2400.0 / inertia * 0.1);
    println!("  {rate:.2} degrees per second, {:.1} s", 90.0 / rate - 0.1);

    println!("Exercise 2");
    // ANCHOR: both
    let mut levels = vec![0.0_f64; ship.thrusters.len()];
    for group in [Group::PitchUp, Group::BankLeft] {
        for &member in members(group) {
            levels[member] += 1.0;
        }
    }
    let mut torque = DVec3::ZERO;
    for (number, (level, thruster)) in (1..).zip(levels.iter().zip(&ship.thrusters)) {
        if *level > 0.0 {
            let force = thruster.engine.force(level.min(1.0), 0.0);
            torque += thruster.engine.torque(force);
            print!("  {number}: {level}");
        }
    }
    println!("\n  {torque} N m");
    // ANCHOR_END: both

    println!("Exercise 4");
    println!("  {:.2} in one frame", 0.2 * 100.0 / 60.0);

    println!("Exercise 5");
    for value in [0.1, 0.2, -0.5, 1.0] {
        println!("  {value:>4} -> {:.2}", cured(value));
    }
    let mut pilot = Pilot::default();
    steer(&mut pilot, 0.05, -0.5);
}
