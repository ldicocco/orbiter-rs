// harness: run data
//! Chapter 15: an error of the original that was repaired in June 2026, with numbers.

use orbiter_core::almanac::Almanac;
use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::ephemeris::between;
use orbiter_core::files::Installation;
use orbiter_core::gravity::StateVector;
use orbiter_core::system::System;
use volume_3::flight::Failure;

// ANCHOR: old
/// What the original did for twenty years: a straight line for the position and one for the
/// velocity. Then the position is moved to the distance that it should have.
fn straight([start, end]: [StateVector; 2], u: f64) -> StateVector {
    let position = start.position.lerp(end.position, u);
    let [near, far] = [start, end].map(|state| state.position.length());
    let distance = near + u * (far - near);
    StateVector {
        position: position * (distance / position.length()),
        // Warning: velocities are not corrected here!
        velocity: start.velocity.lerp(end.velocity, u),
    }
}
// ANCHOR_END: old

/// The moons with this curve, and the seconds between two samples.
const BODIES: [(&str, f64); 5] = [
    ("Moon", 71.0),
    ("Io", 100.0),
    ("Europa", 100.0),
    ("Ganymede", 400.0),
    ("Callisto", 300.0),
];

// ANCHOR: slide
/// How far the velocity that a curve claims is from the one with which it really moves.
fn slide(curve: impl Fn(f64) -> StateVector, seconds: f64) -> f64 {
    const PART: f64 = 1e-3;
    let slides = (1..1000).map(|number| {
        let u = f64::from(number) * 1e-3;
        let way = curve(u + PART / 2.0).position - curve(u - PART / 2.0).position;
        (way / (PART * seconds) - curve(u).velocity).length()
    });
    slides.fold(0.0, f64::max)
}
// ANCHOR_END: slide

/// How far two curves are apart, at most.
fn apart(curves: [&dyn Fn(f64) -> StateVector; 2]) -> f64 {
    let places = (0..=1000).map(|number| {
        let [old, new] = curves.map(|curve| curve(f64::from(number) * 1e-3).position);
        old.distance(new)
    });
    places.fold(0.0, f64::max)
}

// ANCHOR: estimate
/// What the two mistakes of the old curve should be: half of what the speed away from the
/// planet changes between two samples, and what is missing on an arc.
fn estimate([start, end]: [StateVector; 2]) -> [f64; 2] {
    let away = |state: StateVector| state.position.normalize().dot(state.velocity);
    let arc = start.position.angle_between(end.position);
    [
        (away(end) - away(start)).abs() / 2.0,
        5.0 / 24.0 * arc.powi(2) * start.velocity.length(),
    ]
}
// ANCHOR_END: estimate

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    println!("            samples    wrong speed, m/s     estimated, m/s     apart");
    println!("                         old        new    distance     arc");
    for (name, interval) in BODIES {
        let number = |name| system.bodies.iter().position(|body| body.name == name);
        let index = number(name).ok_or("no such body")?;
        let parent = system.bodies[index].parent.ok_or("no parent")?;
        // As seen from the planet.
        let ends = [0.0, interval].map(|seconds| {
            let states = almanac.states_at(MJD_J2000 + 9500.0 + seconds / DAY);
            states[index] - states[parent]
        });
        let old = |u| straight(ends, u);
        let new = |u| between(ends, interval, u);
        let [distance, arc] = estimate(ends);
        println!(
            "{name:10} {interval:6} s {:10.3} {:10.3} {distance:10.3} {arc:8.3} {:7.2} m",
            slide(old, interval),
            slide(new, interval),
            apart([&old, &new]),
        );
    }
    Ok(())
}
