// harness: run
//! Appendix E: answers to the exercises of Chapter 13.

use std::f64::consts::TAU;

use orbiter_core::bodies::find;
use orbiter_core::glam::DVec3;
use orbiter_core::rendezvous::{Phasing, Relative};

/// Where the station flies, in meters.
const ALTITUDE: f64 = 407e3;

// ANCHOR: nearest
/// How near a ship comes to the station in the next revolution, in steps of a second.
fn nearest(ship: Relative, rate: f64) -> f64 {
    let seconds = (TAU / rate) as u32;
    (0..seconds)
        .map(|second| ship.after(rate, f64::from(second)).position.length())
        .fold(f64::INFINITY, f64::min)
}
// ANCHOR_END: nearest

fn main() {
    let earth = find("Earth").expect("a body");
    let radius = earth.radius + ALTITUDE;
    let speed = earth.circular_speed(ALTITUDE);
    let rate = speed / radius;
    let period = TAU / rate;

    println!("Exercise 1");
    for (lead, revolutions) in [(40_f64, 5), (-320.0, 5), (-320.0, 15), (-20.0, 1)] {
        let lead = lead.to_radians();
        let plan = Phasing::new(earth.mu(), radius, lead, revolutions);
        println!(
            "{:>5.0}°, {revolutions:>2} times around: {:>6.1} m/s, {:>5.0} km, {:>4.1} h",
            lead.to_degrees(),
            plan.burn,
            (plan.opposite - earth.radius) / 1e3,
            plan.time / 3600.0
        );
    }

    println!("\nExercise 2");
    let gain = 3.0 * std::f64::consts::PI * 100.0;
    let angle = (gain * 1e3 / radius).to_degrees();
    println!("{gain:.0} km, {angle:.1} degrees");

    println!("\nExercise 3");
    let start = Relative {
        position: DVec3::ZERO,
        velocity: DVec3::X,
    };
    let farthest = 0.75_f64.acos() / rate;
    let DVec3 { x, y, .. } = start.after(rate, farthest).position;
    println!("{farthest:.0} s, {x:.0} m forward, {y:.0} m up");

    println!("\nExercise 4");
    // ANCHOR: safe
    let start = Relative {
        position: DVec3::new(-500.0, 0.0, 0.0),
        velocity: DVec3::ZERO,
    };
    let goal = DVec3::new(-100.0, 0.0, 0.0);
    for (name, time) in [("toward the Earth", period / 2.0), ("backward", period)] {
        // After exactly one revolution the equations have no answer for a push upward.
        let velocity = start.velocity_to(goal, rate, 0.9999 * time);
        let ship = Relative { velocity, ..start };
        let there = ship.after(rate, time);
        println!(
            "{name:<17} {:.2} m/s, then as near as {:.0} m",
            velocity.length(),
            nearest(there, rate)
        );
        let after = there.after(rate, period).position;
        println!("  a revolution later {:.0} m forward", after.x);
    }
    // ANCHOR_END: safe

    println!("\nExercise 5");
    for degrees in [0.1_f64, 1.0] {
        let tilt = degrees.to_radians();
        println!(
            "{degrees:.1}°: {:.0} km, {:.0} m/s",
            radius * tilt / 1e3,
            speed * tilt
        );
    }
}
