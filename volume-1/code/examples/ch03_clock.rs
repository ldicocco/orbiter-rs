// harness: run
//! Dates, the two times of a simulator, and a clock that runs a thousand times too fast.
//!
//! Run with: `cargo run -p volume-1 --example ch03_clock`

use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::dates::{Date, tt_minus_utc, utc_to_tt};
use orbiter_core::time::SimClock;

/// A frame of the picture, in seconds of real time.
const FRAME: f64 = 1.0 / 60.0;

fn dates() {
    // ANCHOR: dates
    let events = [
        ("day 0", Date::new(1858, 11, 17)),
        ("Sputnik", Date::new(1957, 10, 4).at(19, 28, 34)),
        ("Moon landing", Date::new(1969, 7, 20).at(20, 17, 40)),
        ("J2000", Date::new(2000, 1, 1).at(12, 0, 0)),
        ("this chapter", Date::new(2026, 12, 28).at(18, 0, 0)),
    ];
    for (name, date) in events {
        println!("{name:<13} {date}  MJD {:>12.5}", date.mjd());
    }
    // ANCHOR_END: dates
}

fn seconds_ahead() {
    println!("The planets' clock is ahead of the one on the wall by");
    for year in [1972, 1980, 1990, 2000, 2010, 2017, 2026] {
        let utc = Date::new(year, 7, 1).mjd();
        println!("  {:.3} s in July {year}", tt_minus_utc(utc));
    }
}

fn speeding_up() {
    // ANCHOR: warp
    let mut clock =
        SimClock::new(utc_to_tt(Date::new(2026, 12, 28).at(18, 0, 0).mjd()));
    clock.set_warp(1000.0, 0.5);
    println!("frame      warp    step (s)    time (s)");
    for frame in 1..=105 {
        clock.begin_step(FRAME);
        // Here the world moves from clock.now() to clock.next().
        clock.end_step();
        if frame % 15 == 0 {
            let (warp, step, now) = (clock.warp(), clock.step(), clock.now());
            println!("{frame:>5} {warp:>9.2} {step:>11.4} {now:>11.3}");
        }
    }
    // ANCHOR_END: warp
}

fn small_steps() {
    // ANCHOR: small
    // A day of frames at normal speed, after a year of simulation.
    let start = 365.0 * DAY;
    let frames = 24 * 60 * 60 * 60;

    let mut clock = SimClock::new(MJD_J2000);
    clock.jump_to(MJD_J2000 + 365.0);
    let mut date = clock.date();
    let mut seconds = start;
    let mut seconds_f32 = start as f32;
    for _ in 0..frames {
        clock.begin_step(FRAME);
        clock.end_step();
        date += FRAME / DAY;
        seconds += FRAME;
        seconds_f32 += FRAME as f32;
    }
    // ANCHOR_END: small
    let days = date - MJD_J2000 - 365.0;
    println!("A day in steps of 1/60 s, after a year. Lost or gained:");
    for (kind, passed) in [
        ("seconds in an f32", f64::from(seconds_f32) - start),
        ("days in an f64", days * DAY),
        ("seconds in an f64", seconds - start),
        ("the clock, in two parts", clock.now() - start),
    ] {
        println!("  {kind:<24} {:>+16.6} s", passed - DAY);
    }
}

fn main() {
    let parts: [fn(); 4] = [dates, seconds_ahead, speeding_up, small_steps];
    for (i, part) in parts.into_iter().enumerate() {
        if i > 0 {
            println!();
        }
        part();
    }
}
