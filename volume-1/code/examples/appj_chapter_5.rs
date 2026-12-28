// harness: run
//! The numbers for Volume 1, Appendix J, Chapter 5.
//!
//! Run with: `cargo run -p volume-1 --example appj_chapter_5`

use orbiter_core::bodies::{Body, find};

/// Exercise 1: the largest moon that can be left by a jump.
fn jump(earth: &Body) {
    let speed = (2.0 * earth.surface_gravity() * 0.5).sqrt();
    println!("Exercise 1: a jump of half a meter begins with {speed:.2} m/s");
    let moon = find("Moon").expect("in the catalogue");
    println!("  escape from the Moon: {:.0} m/s", moon.escape_speed());
    println!(
        "  a moon of the same density for {speed:.2} m/s: radius {:.0} m",
        moon.radius * speed / moon.escape_speed()
    );
}

/// Exercise 2: the speed that is left far away.
fn far_away(earth: &Body) {
    println!("Exercise 2: from 400 km to infinity");
    let escape = earth.escape_speed() * (earth.radius / (earth.radius + 400e3)).sqrt();
    for percent in [1.0, 2.0, 10.0] {
        let speed = escape * (1.0 + percent / 100.0);
        let left = (speed * speed - escape * escape).sqrt();
        println!("  {percent:>2} % more than {escape:.0} m/s: {left:.0} m/s are left");
    }
}

/// Exercise 3: how high a ball flies.
fn upward(earth: &Body) {
    println!("Exercise 3: straight up from the ground");
    let (mu, radius) = (earth.mu(), earth.radius);
    for speed in [1.0, 5.0, 10.0] {
        let energy = (speed * 1e3_f64).powi(2) / 2.0 - mu / radius;
        let height = -mu / energy - radius;
        let constant = (speed * 1e3).powi(2) / (2.0 * earth.surface_gravity());
        println!(
            "  {speed:>2} km/s: {:>6.0} km, and with constant gravity {:>5.0} km",
            height / 1e3,
            constant / 1e3
        );
    }
}

/// Exercise 4: the center of mass of the Sun and Jupiter.
fn sun_and_jupiter() {
    let [sun, jupiter] = ["Sun", "Jupiter"].map(|name| find(name).expect("in it"));
    let distance = jupiter.orbit.expect("it has one").semi_major_axis;
    let center = distance * jupiter.mass / (sun.mass + jupiter.mass);
    println!("Exercise 4: the center of mass of the Sun and Jupiter");
    println!(
        "  {:.0} km from the Sun's center; its radius is {:.0} km",
        center / 1e3,
        sun.radius / 1e3
    );
}

fn main() {
    let earth = find("Earth").expect("in the catalogue");
    jump(earth);
    println!();
    far_away(earth);
    println!();
    upward(earth);
    println!();
    sun_and_jupiter();
}
