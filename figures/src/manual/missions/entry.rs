//! The way home of Chapter 25: out of orbit, through the air, down to the runway. The
//! simulator has flown it (the example `manual_ch25`), and here its log is read.

use std::f64::consts::{PI, TAU};

use super::flight::{Shape, earth, wind};

const LOG: &str = include_str!("../../../../volume-3/code/output/manual_ch25.txt");

/// Where the air begins to matter, by convention.
pub const INTERFACE: f64 = 120e3;

/// The speed change that lowers the periapsis of a circular orbit, both as altitudes.
#[cfg(test)]
pub fn deorbit(orbit: f64, periapsis: f64) -> f64 {
    let (mu, r) = (earth().mu(), earth().radius + orbit);
    let ellipse = Shape::between(earth().radius + periapsis, r);
    (mu / r).sqrt() - ellipse.speed(mu, r)
}

/// How a ship falls from the burn to the beginning of the air.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    /// The angle flown around the Earth, in radians.
    pub angle: f64,
    /// In seconds.
    pub time: f64,
    /// Over the ground, in meters.
    pub distance: f64,
}

/// The way down from a circular orbit after a burn that lowers its other side. The
/// orbit has an inclination, in radians.
pub fn fall(orbit: f64, periapsis: f64, inclination: f64) -> Fall {
    let mu = earth().mu();
    let shape = Shape::between(earth().radius + periapsis, earth().radius + orbit);
    let p = shape.a * (1.0 - shape.e * shape.e);
    // The true anomaly, on the way down.
    let left = ((p / (earth().radius + INTERFACE) - 1.0) / shape.e).clamp(-1.0, 1.0);
    let anomaly = TAU - left.acos();
    let half = ((1.0 - shape.e) / (1.0 + shape.e)).sqrt() * (anomaly / 2.0).tan();
    let eccentric = (2.0 * half.atan()).rem_euclid(TAU);
    let mean = eccentric - shape.e * eccentric.sin();
    let time = (mean - PI) / TAU * shape.period(mu);
    let angle = anomaly - PI;
    let turned = wind(inclination).abs() * time;
    Fall {
        angle,
        time,
        distance: (angle - turned) * earth().radius,
    }
}

/// A line of the log, with angles in degrees and distances in kilometers.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// Seconds after the burn.
    pub time: f64,
    pub altitude: f64,
    pub longitude: f64,
    pub latitude: f64,
    /// Over the ground, in m/s.
    pub speed: f64,
    /// The distance to the Cape.
    pub left: f64,
}

/// The numbers of a line. Their units are stuck to them or stand behind them.
fn numbers(line: &str) -> impl Iterator<Item = f64> {
    line.split_whitespace()
        .filter_map(|word| word.trim_end_matches('°').parse().ok())
}

/// The lines of the table under a heading, without the names of its columns.
fn table(heading: &str) -> impl Iterator<Item = &'static str> {
    LOG.lines()
        .skip_while(move |line| !line.starts_with(heading))
        .skip(2)
        .take_while(|line| !line.is_empty())
}

/// The whole flight.
pub fn descent() -> Vec<Moment> {
    table("the whole flight")
        .map(|line| {
            let mut numbers = numbers(line);
            let mut next = || numbers.next().expect("a column of the log");
            Moment {
                time: next(),
                altitude: next(),
                longitude: next(),
                latitude: next(),
                speed: next(),
                left: {
                    next();
                    next()
                },
            }
        })
        .collect()
}

/// The lowest point after a burn, the burn in m/s, and how far the ship comes until it
/// is slower than 750 m/s. All distances in kilometers.
pub fn choices() -> Vec<[f64; 3]> {
    table("other burns")
        .map(|line| {
            let mut numbers = numbers(line);
            [(); 3].map(|()| numbers.next().expect("a column of the log"))
        })
        .collect()
}

/// What the pilot sees at an event of the first table: the time in seconds, the altitude
/// in kilometers, the speed in m/s, the vertical speed, and the kilometers to go.
#[cfg(test)]
pub fn event(name: &str) -> [f64; 5] {
    let line = LOG.lines().find(|line| line.ends_with(name));
    let line = line.expect("an event of the log").trim_start();
    let (time, rest) = line.split_once(' ').expect("a time");
    let (minutes, seconds) = time.split_once(':').expect("minutes and seconds");
    let [minutes, seconds] =
        [minutes, seconds].map(|part| part.parse::<f64>().expect("a number"));
    let mut numbers = numbers(rest);
    let mut next = || numbers.next().expect("a column of the log");
    [minutes * 60.0 + seconds, next(), next(), next(), next()]
}
