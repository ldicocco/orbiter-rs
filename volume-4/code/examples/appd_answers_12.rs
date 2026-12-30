// harness: run last-digits=32-33
//! Appendix D: the numbers of the answers to Chapter 12, as far as the small kernel has
//! them.

use std::f64::consts::PI;
use std::fs::File;
use std::io::BufReader;

use orbiter_core::chebyshev::{fit, sum};
use orbiter_core::constants::DAY;
use orbiter_core::glam::DVec3;
use orbiter_core::spk::{Segment, Spk};

type Failure = Box<dyn std::error::Error>;

/// The coefficients of the whole pieces of a path, in meters: x, y and z in one vector.
fn pieces(kernel: &Spk, path: &Segment) -> Vec<Vec<DVec3>> {
    let half = path.length / 2.0;
    let middles = (0..path.count).map(|number| {
        let number = 2.0 * number as f64 + 1.0;
        path.begin + number * half
    });
    let is_whole =
        |middle: &f64| path.covers(middle - half) && path.covers(middle + half);
    let coefficients = |middle: f64| {
        let axis = |axis: usize| {
            fit(path.terms(), |x| {
                let state = kernel.state_at(path.body, middle + half * x);
                state.map_or(f64::NAN, |(_, state)| state.position[axis] * 1e3)
            })
        };
        let [x, y, z] = [axis(0), axis(1), axis(2)];
        let xyz = x.into_iter().zip(y).zip(z);
        xyz.map(|((x, y), z)| DVec3::new(x, y, z)).collect()
    };
    middles.filter(is_whole).map(coefficients).collect()
}

fn main() -> Result<(), Failure> {
    let file = File::open(orbiter_golden::file("winter.bsp"))?;
    let kernel = Spk::new(BufReader::new(file))?;

    println!("1. 3 + 2 T1 + T2 at 0.5: {}", sum(&[3.0, 2.0, 1.0], 0.5)[0]);

    // ANCHOR: titan
    println!("\n2. The first term that is missing for Titan:");
    let [radius, period] = [1.2219e9, 15.95];
    for days in [3.0, 6.0, 7.0, 7.5, 8.0, 9.0] {
        let angle = PI * days / period;
        // From degree 1 to degree 13, one factor after the other.
        let term =
            (1..=13).fold(2.0 * radius, |term, n| term * (angle / 2.0) / f64::from(n));
        println!("  pieces of {days} days: {term:>10.7} m");
    }
    // ANCHOR_END: titan

    // ANCHOR: shorter
    println!("\n3. Coefficients in winter.bsp:\n  body  now   for one meter");
    let mut words = [0; 2];
    for path in kernel.segments() {
        let pieces = pieces(&kernel, path);
        // So many are necessary that the others together stay below a meter.
        let enough = |piece: &Vec<DVec3>| {
            let mut left_out = 0.0;
            let last = piece.iter().rposition(|coefficient| {
                left_out += coefficient.length();
                left_out > 1.0
            });
            last.map_or(0, |last| last + 1)
        };
        let enough = pieces.iter().map(enough).max().unwrap_or(path.terms());
        println!("  {:>4}{:>5}{enough:>10}", path.body, path.terms());
        for (words, terms) in words.iter_mut().zip([path.terms(), enough]) {
            *words += path.count * (2 + 3 * terms);
        }
    }
    let [before, after] = words.map(|words| words * 8);
    println!("  {before} bytes before, {after} after");
    // ANCHOR_END: shorter

    // ANCHOR: weigh
    println!("\n4. The Earth is heavier than the Moon by a factor of");
    let start = kernel.segments()[0].span[0];
    let ratios = (0..=62).filter_map(|day| {
        let seconds = start + f64::from(day) * DAY;
        let (_, moon) = kernel.state_at(301, seconds)?;
        let (_, earth) = kernel.state_at(399, seconds)?;
        Some(moon.position.length() / earth.position.length())
    });
    let ratios: Vec<_> = ratios.collect();
    let smallest = ratios.iter().copied().fold(f64::INFINITY, f64::min);
    let largest = ratios.iter().copied().fold(0.0, f64::max);
    println!("  {smallest:.10} at least and\n  {largest:.10} at most");
    println!(
        "  {:.4} in the original's files",
        5.97369890113e24 / 7.347671770631794e22
    );
    // ANCHOR_END: weigh

    println!("\n6. In 1.7 milliseconds the Earth comes");
    let (_, earth) = kernel.state_at(3, start).ok_or("no Earth")?;
    println!("  {:.0} meters far", earth.velocity.length() * 1.7);
    Ok(())
}
