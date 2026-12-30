// harness: run kernel
//! Appendix D: Uranus at the seams of its path, for the answers to Chapter 12.

use std::path::Path;
use std::sync::Arc;

use orbiter_core::chebyshev::fit;
use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::dates::Date;
use orbiter_core::ephemeris::between;
use orbiter_core::files::Installation;
use orbiter_core::spice::{self, Kernels};
use orbiter_core::system::System;

type Failure = Box<dyn std::error::Error>;

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let add_on = Path::new(&folder).join("Add-ons/SPICE");
    let orbiter = Installation::new(folder).with_add_ons([add_on]);
    let system = System::read(&orbiter, "Sol")?;
    let kernels = Kernels::read(&orbiter, &system)?.ok_or("no kernel")?;
    let kernels = Arc::new(kernels);
    let start = Date::new(2026, 12, 29).mjd();
    println!("5.         interval     error   smaller by   nearest seam");
    // ANCHOR: halves
    for (name, body, origin, days, interval) in [
        ("Uranus", 799, 10, 400.0 * 15000.0 / DAY, 15000.0),
        ("Titan", 606, 699, 400.0 * 4100.0 / DAY, 4100.0),
    ] {
        let path = spice::Path::new(&kernels, body, origin).ok_or("no path")?;
        let mut pieces = kernels.segments();
        let piece = pieces.find(|path| path.body == body).ok_or("no path")?;
        let at = |seconds: f64| path.state_at(start + seconds / DAY).ok_or("outside");
        let mut last = None;
        for halves in 0..4 {
            let interval = interval / f64::exp2(f64::from(halves));
            let mut worst = (0.0, 0.0);
            for number in 0..(days * DAY / interval) as u32 {
                let begin = interval * f64::from(number);
                let ends = [at(begin)?, at(begin + interval)?];
                let middle = begin + interval / 2.0;
                let error =
                    between(ends, interval, 0.5).position - at(middle)?.position;
                if error.length() > worst.0 {
                    worst = (error.length(), middle);
                }
            }
            let (error, seconds) = worst;
            let factor = last.replace(error).map(|last: f64| last / error);
            let factor = factor.map_or(String::new(), |factor| format!("{factor:.1}"));
            // How far the worst moment is from the end of a piece, as a part of the piece.
            let since = (start - MJD_J2000) * DAY + seconds;
            let part = ((since - piece.begin) / piece.length).fract();
            let seam = part.min(1.0 - part);
            println!("{name:<10}{interval:>9}{error:>10.4}{factor:>13}{seam:>15.3}");
        }
    }
    // ANCHOR_END: halves

    // ANCHOR: last
    println!("\nThe last three coefficients in a piece, in meters:");
    for (name, body) in [("Uranus", 799), ("Titan", 606)] {
        let mut pieces = kernels.segments();
        let path = pieces.find(|path| path.body == body).ok_or("no path")?;
        let half = path.length / 2.0;
        let sizes = [0, 1, 2].map(|axis| {
            fit(path.terms(), |x| {
                let seconds = path.begin + half * (3.0 + x);
                let state = kernels.state_at(body, path.center, seconds);
                state.map_or(f64::NAN, |state| state.position[axis] * 1e3)
            })
        });
        print!("{name:<10}");
        for n in path.terms() - 3..path.terms() {
            let size = sizes.iter().map(|axis| axis[n].powi(2)).sum::<f64>().sqrt();
            print!("{size:>12.6}");
        }
        println!();
    }
    // ANCHOR_END: last
    Ok(())
}
