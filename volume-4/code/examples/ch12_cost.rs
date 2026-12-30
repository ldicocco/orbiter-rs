// harness: run kernel
//! Chapter 12: how much work it is to ask for all bodies. The times go to the error output,
//! because they are different on every computer.

use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

use orbiter_core::almanac::Almanac;
use orbiter_core::constants::DAY;
use orbiter_core::dates::Date;
use orbiter_core::files::Installation;
use orbiter_core::spice::Kernels;
use orbiter_core::system::System;

type Failure = Box<dyn std::error::Error>;

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let add_on = Path::new(&folder).join("Add-ons/SPICE");
    let classic = Installation::new(folder);
    let modern = classic.clone().with_add_ons([add_on]);

    let system = System::read(&modern, "Sol")?;
    let kernels = Kernels::read(&modern, &system)?.ok_or("no kernel")?;
    let paths = kernels.segments().map(|path| (path.body, path.terms()));
    let mut paths: Vec<_> = paths.collect();
    paths.sort_unstable();
    paths.dedup_by_key(|(body, _)| *body);
    let terms: usize = paths.iter().map(|(_, terms)| 3 * terms).sum();
    println!(
        "{} paths with {terms} coefficients at every moment",
        paths.len()
    );

    // ANCHOR: measure
    const TIMES: u32 = 2000;
    let start = Date::new(2026, 12, 29).mjd();
    for (name, orbiter) in [("theories", &classic), ("kernels", &modern)] {
        let system = System::read(orbiter, "Sol")?;
        let almanac = Almanac::read(orbiter, &system)?;
        for (what, step) in [("frame by frame", 1.0 / 60.0 / DAY), ("day by day", 3.7)]
        {
            let begin = Instant::now();
            for number in 0..TIMES {
                black_box(almanac.states_at(start + f64::from(number) * step));
            }
            let each = begin.elapsed() / TIMES;
            eprintln!("{name}, {} bodies, {what}: {each:?}", system.bodies.len());
        }
    }
    // ANCHOR_END: measure
    Ok(())
}
