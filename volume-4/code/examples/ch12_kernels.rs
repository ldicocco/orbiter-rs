// harness: run last-digits=21-36,39-45
//! Chapter 12: what is in a kernel, and how the numbers in it get smaller.

use std::fs::File;
use std::io::BufReader;

use orbiter_core::chebyshev::fit;
use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::spk::Spk;

type Failure = Box<dyn std::error::Error>;

fn main() -> Result<(), Failure> {
    // ANCHOR: contents
    let file = File::open(orbiter_golden::file("winter.bsp"))?;
    let kernel = Spk::new(BufReader::new(file))?;
    println!("body  from   pieces   days each   terms   MJD");
    for path in kernel.segments() {
        let [begin, end] = path.span.map(|seconds| MJD_J2000 + seconds / DAY);
        println!(
            "{:>4}{:>6}{:>9}{:>12}{:>8}   {begin} to {end}",
            path.body,
            path.center,
            path.count,
            path.length / DAY,
            path.terms(),
        );
    }
    // ANCHOR_END: contents

    // ANCHOR: coefficients
    let find = |body| {
        let mut paths = kernel.segments().iter();
        paths.find(|path| path.body == body).ok_or("no such body")
    };
    // Through as many points as a polynomial has coefficients, there is no other one of
    // this degree. So this finds the numbers in the file again, for the second piece.
    let series = |body| {
        let path = find(body)?;
        let half = path.length / 2.0;
        let middle = path.begin + 3.0 * half;
        let x = |x: f64| {
            let state = kernel.state_at(body, middle + half * x);
            state.map_or(f64::NAN, |(_, state)| state.position.x * 1e3)
        };
        Ok::<_, Failure>(fit(path.terms(), x))
    };
    let [moon, io] = [series(301)?, series(501)?];
    // ANCHOR_END: coefficients
    println!("\nThe coefficients of x, in meters:");
    println!("  n              Moon                Io");
    for (n, io) in io.iter().enumerate() {
        let moon = moon
            .get(n)
            .map_or(String::new(), |moon| format!("{moon:.6}"));
        println!("{n:>3}{moon:>18}{io:>18.6}");
    }

    // ANCHOR: seams
    println!("\nWhere two pieces of the Moon's path meet, in millimeters:");
    let path = find(301)?;
    for number in 1..8 {
        let seam = path.begin + path.length * f64::from(number);
        let at = |seconds| kernel.state_at(301, seconds).ok_or("outside");
        // A power of two, so that no digit of the time gets lost.
        let instant = f64::exp2(-10.0);
        let [(_, before), (_, after)] = [at(seam - instant)?, at(seam)?];
        let gap = after.position - before.position - before.velocity * instant;
        println!("{number:>3}{:>12.6}", gap.length() * 1e6);
    }
    // ANCHOR_END: seams
    Ok(())
}
