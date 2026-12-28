// harness: run
//! Newton's cannon: a ball fired horizontally 400 km above the Earth, at several speeds.
//!
//! Run with: `cargo run -p volume-1 --example ch01_orbit`

use std::fmt;

use orbiter_core::bodies::{Body, find};
use orbiter_core::glam::DVec2;

const ALTITUDE: f64 = 400e3;
/// The length of a step, in seconds.
const STEP: f64 = 1.0;

// ANCHOR: outcome
/// How a flight ends.
enum Outcome {
    /// The ball reaches the ground, this far around the Earth.
    Impact { minutes: f64, kilometers: f64 },
    /// The ball comes back to where it started.
    Orbit { minutes: f64, highest: f64 },
    /// The ball is still on its way out after ten days.
    Away { kilometers: f64 },
}
// ANCHOR_END: outcome

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Impact {
                minutes,
                kilometers,
            } => {
                write!(
                    f,
                    "hits the ground after {minutes:.0} min and {kilometers:.0} km"
                )
            }
            Self::Orbit { minutes, highest } => {
                write!(
                    f,
                    "comes back after {minutes:.0} min, at most {highest:.0} km up"
                )
            }
            Self::Away { kilometers } => {
                write!(
                    f,
                    "never comes back ({kilometers:.0} km away after 10 days)"
                )
            }
        }
    }
}

// ANCHOR: fly
/// Follows a ball fired in the direction of x from a point on the y axis.
fn fly(earth: &Body, speed: f64) -> Outcome {
    let mut position = DVec2::new(0.0, earth.radius + ALTITUDE);
    let mut velocity = DVec2::new(speed, 0.0);
    let mut highest = position.length();

    for step in 1..=864_000 {
        let gravity = -earth.mu() * position / position.length().powi(3);
        velocity += gravity * STEP;
        let before = position;
        position += velocity * STEP;

        highest = highest.max(position.length());
        let minutes = f64::from(step) * STEP / 60.0;
        if position.length() < earth.radius {
            let angle = position
                .angle_to(DVec2::Y)
                .rem_euclid(std::f64::consts::TAU);
            let kilometers = angle * earth.radius / 1e3;
            return Outcome::Impact {
                minutes,
                kilometers,
            };
        }
        // From left to right through the y axis, above the Earth: once around.
        if before.x < 0.0 && position.x >= 0.0 && position.y > 0.0 {
            let highest = (highest - earth.radius) / 1e3;
            return Outcome::Orbit { minutes, highest };
        }
    }
    Outcome::Away {
        kilometers: position.length() / 1e3,
    }
}
// ANCHOR_END: fly

fn main() {
    let earth = find("Earth").expect("the Earth is in the catalogue");
    println!("Fired horizontally from {:.0} km:", ALTITUDE / 1e3);
    for speed in [2.0, 4.0, 6.0, 7.5, 7.67, 9.0, 10.5, 11.0] {
        println!("{speed:6.2} km/s: {}", fly(earth, speed * 1e3));
    }
    println!();
    println!(
        "Circular orbit: {:.0} m/s. Escape from there: {:.0} m/s.",
        earth.circular_speed(ALTITUDE),
        earth.circular_speed(ALTITUDE) * std::f64::consts::SQRT_2,
    );
}
