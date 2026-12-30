// harness: run data
//! Appendix D: the numbers of the answers to Chapter 13. The times go to the error output,
//! because they are different on every computer.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::hint::black_box;
use std::thread;

use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::curves::Curve;
use orbiter_core::dice::Dice;
use orbiter_core::ephemeris::Ephemeris;
use orbiter_core::files::Installation;
use orbiter_core::flight::Field;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::neighbors::Span;
use volume_3::flight::Failure;
use volume_4::pulls::field;
use volume_4::stopwatch::fastest;

// ANCHOR: strong
/// The bodies with more than a millionth of all pulls at a place, and always the center.
fn strong(field: &Field, center: usize, place: DVec3) -> (Field, usize) {
    let here = field.bodies[center].ends[0].position + place;
    let pull = |index: usize| {
        let body = &field.bodies[index];
        body.mu / body.ends[0].position.distance_squared(here)
    };
    let all: f64 = (0..field.bodies.len()).map(pull).sum();
    let chosen: Vec<_> = (0..field.bodies.len())
        .filter(|&index| index == center || pull(index) > 1e-6 * all)
        .collect();
    let new_center = chosen.iter().position(|&index| index == center);
    let bodies = chosen.iter().map(|&index| field.bodies[index].clone());
    let few = Field {
        bodies: bodies.collect(),
        ..*field
    };
    (few, new_center.unwrap_or(0))
}
// ANCHOR_END: strong

// ANCHOR: looks
/// How many pairs `neighbors` looks at if it sorts by this axis.
fn looks(spans: &[Span], axis: usize) -> usize {
    let mut sorted: Vec<_> = spans.to_vec();
    sorted.sort_by(|a, b| a.low[axis].total_cmp(&b.low[axis]));
    let looks = sorted.iter().enumerate().map(|(place, one)| {
        let after = sorted[place + 1..].iter();
        after
            .take_while(|other| other.low[axis] <= one.high[axis])
            .count()
    });
    looks.sum()
}

/// The axis along which the boxes are spread most.
fn longest(spans: &[Span]) -> usize {
    let low = spans
        .iter()
        .fold(DVec3::INFINITY, |all, it| all.min(it.low));
    let high = spans
        .iter()
        .fold(DVec3::NEG_INFINITY, |all, it| all.max(it.low));
    (high - low).max_position()
}
// ANCHOR_END: looks

/// A moon on a circle, which counts how often somebody asks.
#[derive(Default)]
struct Moon(Cell<u32>);

impl Ephemeris for Moon {
    fn state_at(&self, date: f64) -> StateVector {
        self.0.set(self.0.get() + 1);
        let (sin, cos) = ((date - MJD_J2000) / 2.54).sin_cos();
        StateVector {
            position: DVec3::new(cos, 0.0, sin) * 1.2219e9,
            velocity: DVec3::ZERO,
        }
    }
}

// ANCHOR: sum
/// A sum in pieces of 64 numbers, however many threads there are.
fn sum(numbers: &[f64], threads: usize) -> f64 {
    const PIECE: usize = 64;
    let count = numbers.len().div_ceil(PIECE).div_ceil(threads);
    let add = |part: &[f64]| -> Vec<f64> {
        part.chunks(PIECE).map(|piece| piece.iter().sum()).collect()
    };
    thread::scope(|scope| {
        let workers: Vec<_> = numbers
            .chunks(count * PIECE)
            .map(|part| scope.spawn(move || add(part)))
            .collect();
        // The sums of the pieces are added in order, by one thread.
        let sums = workers.into_iter().map(|worker| worker.join());
        sums.flat_map(|sums| sums.expect("no panic")).sum()
    })
}
// ANCHOR_END: sum

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    let [before, after] = [50.0, 60.0].map(|rate| 1000.0 / rate);
    let part = 2.0 * (before - after);
    println!("1. The part took {part:.2} ms.");
    let limit = 1000.0 / (before - part);
    println!("   Without it there would be {limit:.0} frames per second.");

    let (field, earth) = field(&orbiter, 61_404.0, 0.1, None)?;
    let place = DVec3::new(0.6, 0.48, 0.64) * 6.771e6;
    let (few, center) = strong(&field, earth, place);
    let all = field.acceleration(earth, 0.0, place);
    let error = few.acceleration(center, 0.0, place) - all;
    println!(
        "\n3. {} of {} bodies are left.",
        few.bodies.len(),
        field.bodies.len()
    );
    println!("   The error is {:.0e} m/s².", error.length());
    let time = fastest(1000, || field.acceleration(earth, 0.0, black_box(place)));
    eprintln!("all bodies  {time:6.0} ns");
    let time = fastest(1000, || few.acceleration(center, 0.0, black_box(place)));
    eprintln!("a few       {time:6.0} ns");
    let time = fastest(1000, || strong(&field, earth, black_box(place)));
    eprintln!("their list  {time:6.0} ns");

    let mut dice = Dice(4);
    let tower: Vec<_> = (0..1000)
        .map(|floor| {
            let aside = dice.vector();
            let place = DVec3::new(aside.x, 10.0 * f64::from(floor), aside.z);
            Span::new(place, DVec3::ZERO, 2.0)
        })
        .collect();
    println!("\n4. A tower of 1000 ships:");
    println!("   sorted by x: {} looks", looks(&tower, 0));
    let axis = longest(&tower);
    println!(
        "   sorted by {}: {} looks",
        ["x", "y", "z"][axis],
        looks(&tower, axis)
    );

    println!("\n5. Ten days with Titan:");
    for (name, step) in [("in real time", 1.0 / 60.0), ("100,000 times", 1e5 / 60.0)] {
        let steps = (10.0 * DAY / step) as u32;
        let moon = Moon::default();
        let mut curve = Curve::with_pieces(DAY);
        for number in 1..=steps {
            curve.state_at(&moon, 61_404.0 + f64::from(number) * step / DAY);
        }
        println!("   {name:13} {steps:9} steps, {:4} calls", moon.0.get());
    }

    let numbers: Vec<_> = (0..10_000).map(|_| dice.roll() - 0.5).collect();
    let sums = [1, 2, 4, 8].map(|threads| sum(&numbers, threads).to_bits());
    let count = BTreeSet::from(sums).len();
    println!("\n6. {count} result from 4 numbers of threads");
    Ok(())
}
