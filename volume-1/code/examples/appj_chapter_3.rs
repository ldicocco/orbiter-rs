// harness: run
//! The numbers and the program for Volume 1, Appendix J, Chapter 3.
//!
//! Run with: `cargo run -p volume-1 --example appj_chapter_3`

use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;

use orbiter_core::bodies::find;
use orbiter_core::constants::DAY;
use orbiter_core::dates::Date;
use orbiter_core::time::SimClock;

/// Exercise 2: how fine a date is as an `f64`.
fn resolution() {
    println!("Exercise 2: the distance from one f64 to the next");
    for mjd in [32_768.0_f64, 51_544.5, 65_535.0, 65_536.0] {
        let step = (mjd.next_up() - mjd) * DAY;
        println!("  {}: {:.2} µs", Date::from_mjd(mjd), step * 1e6);
    }
    let since_1970 = Date::new(2026, 12, 28).mjd() - Date::new(1970, 1, 1).mjd();
    let seconds = since_1970 * DAY;
    let step = seconds.next_up() - seconds;
    println!("  the same day in seconds since 1970: {:.2} µs", step * 1e6);
}

/// Exercise 3: steps per revolution at every time warp.
fn steps_per_revolution() {
    let period = find("Earth").expect("a body").circular_period(400e3);
    println!("Exercise 3: steps per revolution at 400 km, at 60 frames per second");
    for power in 0..=5 {
        let warp = 10_f64.powi(power);
        println!("  warp {warp:>6}: {:>9.1}", period / (warp / 60.0));
    }
}

/// Exercise 4: the time that passes while the warp grows from 1 to 1000.
fn speeding_up() {
    let integral = 0.5 * (1000.0 - 1.0) / 10_f64.ln();
    println!("Exercise 4: seconds of simulation until the warp is 1000");
    println!("  the integral:     {integral:.1}");
    for rate in [60, 600, 6000] {
        let mut clock = SimClock::new(0.0);
        clock.set_warp(1000.0, 0.5);
        for _ in 0..rate * 3 / 2 {
            clock.begin_step(1.0 / f64::from(rate));
            clock.end_step();
        }
        println!("  {rate:>4} frames/s:    {:.1}", clock.now());
    }
}

// ANCHOR: parse
/// Why a text is not a date.
#[derive(Debug, PartialEq)]
enum DateError {
    /// Not six parts.
    Parts(usize),
    /// A part that is not a number.
    Number(ParseIntError),
    /// No such day or time.
    Range,
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parts(count) => write!(f, "expected 6 numbers, found {count}"),
            Self::Number(error) => write!(f, "{error}"),
            Self::Range => write!(f, "there is no such date"),
        }
    }
}

impl std::error::Error for DateError {}

impl From<ParseIntError> for DateError {
    fn from(error: ParseIntError) -> Self {
        Self::Number(error)
    }
}

/// `Date` belongs to another crate, and so does `FromStr`: a type of our own is needed.
struct Written(Date);

impl FromStr for Written {
    type Err = DateError;

    fn from_str(text: &str) -> Result<Self, DateError> {
        let parts = text
            .split(['-', ' ', ':'])
            .map(str::parse)
            .collect::<Result<Vec<i32>, _>>()?;
        let &[year, month, day, hour, minute, second] = parts.as_slice() else {
            return Err(DateError::Parts(parts.len()));
        };
        let date = Date::new(year, month, day).at(hour, minute, second);
        // A date that does not exist comes back from its MJD as another one.
        if (1..=12).contains(&month) && Date::from_mjd(date.mjd()) == date {
            Ok(Self(date))
        } else {
            Err(DateError::Range)
        }
    }
}
// ANCHOR_END: parse

/// Exercise 5: from a text to a date.
fn read_dates() {
    println!("Exercise 5:");
    for text in [
        "2026-12-28 18:00:00",
        "2027-02-29 12:00:00",
        "1582-10-10 00:00:00",
        "2016-12-31 23:59:60",
        "2026-12-28",
        "2026-Dec-28 18:00:00",
    ] {
        match text.parse() {
            Ok(Written(date)) => println!("  {text:<21} is {date}"),
            Err(error) => println!("  {text:<21} is not a date: {error}"),
        }
    }
}

fn main() {
    let parts: [fn(); 4] = [resolution, steps_per_revolution, speeding_up, read_dates];
    for (i, part) in parts.into_iter().enumerate() {
        if i > 0 {
            println!();
        }
        part();
    }
}
