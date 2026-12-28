// harness: run
//! Appendix J: answers to the exercises of Chapter 14.

use orbiter_core::bodies::find;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::glam::DVec3;
use orbiter_core::integrators::{Method, falling};
use orbiter_core::lagrange::{on_the_line, points};
use orbiter_core::sources::{Source, acceleration};

fn main() {
    let mu = |name: &str| find(name).expect("in the catalogue").mu();

    println!("Exercise 1: how much room a satellite has");
    // ANCHOR: room
    let phobos = GRAVITATIONAL_CONSTANT * 1.066e16;
    let moon = find("Moon").expect("in the catalogue");
    for (name, center, small, distance, radius) in [
        ("Phobos", mu("Mars"), phobos, 9376.0, 11.1),
        ("Moon", mu("Earth"), moon.mu(), 384_400.0, 1738.0),
    ] {
        let [l1, l2, _] = on_the_line(small / (center + small));
        println!(
            "  {name}: L1 {:.1} km and L2 {:.1} km from the center, radius {radius} km",
            (1.0 - l1) * distance,
            (l2 - 1.0) * distance
        );
    }
    // ANCHOR_END: room

    println!("\nExercise 2: the tide of the Sun, by a subtraction");
    // ANCHOR: digits
    let sun = Source {
        position: DVec3::new(1.2e11, 3.0e10, -9.0e10),
        mu: mu("Sun"),
    };
    for (what, distance) in [
        ("1 m", 1.0),
        ("1 km", 1e3),
        ("7000 km", 7e6),
        ("the Moon", 3.844e8),
    ] {
        let ship = DVec3::new(0.6, 0.0, 0.8) * distance;
        let tide = sun.tide(ship);
        let subtracted = sun.pull(ship) - sun.pull(DVec3::ZERO);
        let error = subtracted.distance(tide) / tide.length();
        println!("  {what:<9}10 to the power {:.0}", error.log10());
    }
    // ANCHOR_END: digits

    println!("\nExercise 4: the Earth in front of the Sun, seen from L2");
    // ANCHOR: shadow
    let [earth, sun] = ["Earth", "Sun"].map(|name| find(name).expect("a body"));
    let year = 1.495_978_707e11;
    let both = earth.mu() + moon.mu();
    let [_, l2, _] = on_the_line(both / (both + sun.mu()));
    let size = |radius: f64, distance: f64| (2.0 * radius / distance).to_degrees();
    let of_earth = size(earth.radius, (l2 - 1.0) * year);
    let of_sun = size(sun.radius, l2 * year);
    println!("  Earth {of_earth:.3}°, Sun {of_sun:.3}°");
    println!("  covered: {:.0} %", (of_earth / of_sun).powi(2) * 100.0);
    // ANCHOR_END: shadow

    println!("\nExercise 5: L4 for heavier and heavier moons");
    // ANCHOR: heavy
    for share in [0.012, 0.030, 0.038, 0.039, 0.042, 0.050] {
        // Both masses together are 1, and so is the distance. A revolution takes 2π.
        let circle = Elements {
            semi_major_axis: 1.0,
            ..Elements::default()
        };
        let orbit = Orbit::new(circle, 1.0);
        let period = orbit.period().expect("a circle");
        let step = period / 200.0;
        let [.., mut ship, _] = points(orbit.state_at(0.0), share);
        ship.position.x += 1e-6;
        let mut widest: f64 = 0.0;
        for number in 0..100 * 200 {
            let time = f64::from(number) * step;
            let rate = falling(|part, position| {
                let small = Source {
                    position: orbit.state_at(time + part).position,
                    mu: share,
                };
                acceleration(position, 1.0 - share, [small])
            });
            ship = Method::Rk8.step(ship, step, rate);
            let [.., place, _] = points(orbit.state_at(time + step), share);
            widest = widest.max(ship.position.distance(place.position));
        }
        match widest {
            ..0.5 => println!("  share {share:.3}: up to {widest:.0e}"),
            _ => println!("  share {share:.3}: gone"),
        }
    }
    // ANCHOR_END: heavy
}
