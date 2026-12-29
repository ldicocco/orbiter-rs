// harness: run data last-digits=3-7
//! Chapter 17: where is a moon in the middle of a step?

use orbiter_core::almanac::Almanac;
use orbiter_core::constants::DAY;
use orbiter_core::dates::Date;
use orbiter_core::ephemeris::between;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::system::System;

type Failure = Box<dyn std::error::Error>;

// ANCHOR: halves
/// The original's way, for a body relative to its parent: halve the step until less than
/// a hundredth is left, and then go straight on. Distances and directions are averaged on
/// their own. C++: `CelestialBody::InterpolatePosition`.
fn halves([start, end]: [DVec3; 2], n: f64) -> DVec3 {
    let middle = |[a, b]: [DVec3; 2], [ra, rb]: [f64; 2]| {
        let radius = (ra + rb) / 2.0;
        ((a + b).normalize() * radius, radius)
    };
    let mut ends = [start, end];
    let mut radii = ends.map(DVec3::length);
    let mut times = [0.0, 1.0];
    let (mut now, mut width) = (0.5, 0.5);
    let mut place = middle(ends, radii);
    while f64::abs(now - n) > 1e-2 && width > 1e-2 {
        width *= 0.5;
        let side = usize::from(now >= n);
        (ends[side], radii[side]) = place;
        times[side] = now;
        now += if side == 0 { width } else { -width };
        place = middle(ends, radii);
    }
    if f64::abs(now - n) <= 1e-10 {
        return place.0;
    }
    let part = (n - times[0]) / (times[1] - times[0]);
    let radius = radii[0] + (radii[1] - radii[0]) * part;
    (ends[0] + (ends[1] - ends[0]) * part).normalize() * radius
}
// ANCHOR_END: halves

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let date = Date::new(2026, 12, 29).mjd();
    // One frame at the highest warp.
    let step = 100_000.0 / 60.0;

    println!("The largest error inside a step of {step:.0} s, in meters");
    println!(
        "{:<10}{:>14}{:>14}{:>14}",
        "", "straight line", "halves", "cubic curve"
    );
    for name in ["Earth", "Moon", "Phobos", "Io", "Titan"] {
        let index = system.index(name).ok_or("no such body")?;
        let parent = system.bodies[index].parent.ok_or("no parent")?;
        // ANCHOR: compare
        let seen = |n: f64| -> StateVector {
            let states = almanac.states_at(date + n * step / DAY);
            states[index] - states[parent]
        };
        let ends = [seen(0.0), seen(1.0)];
        let places = ends.map(|state| state.position);
        let mut worst = [0.0_f64; 3];
        for n in (1..64).map(|n| f64::from(n) / 64.0) {
            let truth = seen(n).position;
            let guesses = [
                places[0].lerp(places[1], n),
                halves(places, n),
                between(ends, step, n).position,
            ];
            for (worst, guess) in worst.iter_mut().zip(guesses) {
                *worst = worst.max((guess - truth).length());
            }
        }
        // ANCHOR_END: compare
        let [line, halves, cubic] = worst;
        println!("{name:<10}{line:>14.0}{halves:>14.2}{cubic:>14.4}");
    }
    Ok(())
}
