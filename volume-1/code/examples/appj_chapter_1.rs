// harness: run
//! The numbers in the answers to the exercises of Chapter 1.
//!
//! Run with: `cargo run -p volume-1 --example appj_chapter_1`

use std::ops::ControlFlow;

use orbiter_core::bodies::{Body, find};
use orbiter_core::glam::DVec2;

const ALTITUDE: f64 = 400e3;

/// Whether the new velocity or the old one moves the ball.
#[derive(Clone, Copy)]
enum Order {
    VelocityFirst,
    PositionFirst,
}

/// Flies for a number of revolutions and calls `visit` with the revolutions flown so far
/// and the altitude, after every step.
fn fly(
    earth: &Body,
    step: f64,
    order: Order,
    mut visit: impl FnMut(u32, f64) -> ControlFlow<()>,
) {
    let mut position = DVec2::new(0.0, earth.radius + ALTITUDE);
    let mut velocity = DVec2::new(earth.circular_speed(ALTITUDE), 0.0);
    let mut revolutions = 0;
    loop {
        let gravity = -earth.mu() * position / position.length().powi(3);
        let before = position;
        match order {
            Order::VelocityFirst => {
                velocity += gravity * step;
                position += velocity * step;
            }
            Order::PositionFirst => {
                position += velocity * step;
                velocity += gravity * step;
            }
        }
        if before.x < 0.0 && position.x >= 0.0 && position.y > 0.0 {
            revolutions += 1;
        }
        if visit(revolutions, position.length() - earth.radius).is_break() {
            return;
        }
    }
}

fn main() {
    let earth = find("Earth").expect("a body of the catalogue");

    println!("Exercise 2: altitudes during one revolution");
    for step in [10.0, 1.0, 0.1] {
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        fly(
            earth,
            step,
            Order::VelocityFirst,
            |revolutions, altitude| {
                low = low.min(altitude);
                high = high.max(altitude);
                if revolutions == 1 {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            },
        );
        println!(
            "  step {step:4} s: {:.3} to {:.3} km",
            low / 1e3,
            high / 1e3
        );
    }

    println!("Exercise 3: position first, step 1 s");
    for wanted in [1, 2, 10] {
        let mut high = f64::NEG_INFINITY;
        fly(earth, 1.0, Order::PositionFirst, |revolutions, altitude| {
            high = high.max(altitude);
            if revolutions == wanted {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        });
        println!(
            "  highest after {wanted:2} revolutions: {:.0} km",
            high / 1e3
        );
    }

    let moon = find("Moon").expect("a body of the catalogue");
    println!(
        "Exercise 1: {:.0} m/s, {:.1} min",
        moon.circular_speed(0.0),
        moon.circular_period(0.0) / 60.0
    );
}
