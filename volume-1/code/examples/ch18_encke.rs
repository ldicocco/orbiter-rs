// harness: run data last-digits=5-9,13-17
//! Chapter 18: why the original's version of Encke's method was not stable.

use orbiter_core::almanac::Almanac;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::Date;
use orbiter_core::elements::Orbit;
use orbiter_core::files::Installation;
use orbiter_core::flight::{Attractor, Field, Flight};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::sources::Source;
use orbiter_core::system::System;

type Failure = Box<dyn std::error::Error>;

/// The table of `RigidBody::Encke`: Fehlberg's method of order 8 with 13 stages.
const NODES: [f64; 13] = [
    0.0,
    2.0 / 27.0,
    1.0 / 9.0,
    1.0 / 6.0,
    5.0 / 12.0,
    0.5,
    5.0 / 6.0,
    1.0 / 6.0,
    2.0 / 3.0,
    1.0 / 3.0,
    1.0,
    0.0,
    1.0,
];
#[rustfmt::skip]
const COUPLING: [&[f64]; 13] = [
    &[],
    &[2.0 / 27.0],
    &[1.0 / 36.0, 1.0 / 12.0],
    &[1.0 / 24.0, 0.0, 1.0 / 8.0],
    &[5.0 / 12.0, 0.0, -25.0 / 16.0, 25.0 / 16.0],
    &[0.05, 0.0, 0.0, 0.25, 0.2],
    &[-25.0 / 108.0, 0.0, 0.0, 125.0 / 108.0, -65.0 / 27.0, 125.0 / 54.0],
    &[31.0 / 300.0, 0.0, 0.0, 0.0, 61.0 / 225.0, -2.0 / 9.0, 13.0 / 900.0],
    &[2.0, 0.0, 0.0, -53.0 / 6.0, 704.0 / 45.0, -107.0 / 9.0, 67.0 / 90.0, 3.0],
    &[-91.0 / 108.0, 0.0, 0.0, 23.0 / 108.0, -976.0 / 135.0, 311.0 / 54.0, -19.0 / 60.0,
        17.0 / 6.0, -1.0 / 12.0],
    &[2383.0 / 4100.0, 0.0, 0.0, -341.0 / 164.0, 4496.0 / 1025.0, -301.0 / 82.0,
        2133.0 / 4100.0, 45.0 / 82.0, 45.0 / 164.0, 18.0 / 41.0],
    &[3.0 / 205.0, 0.0, 0.0, 0.0, 0.0, -6.0 / 41.0, -3.0 / 205.0, -3.0 / 41.0, 3.0 / 41.0,
        6.0 / 41.0, 0.0],
    &[-1777.0 / 4100.0, 0.0, 0.0, -341.0 / 164.0, 4496.0 / 1025.0, -289.0 / 82.0,
        2193.0 / 4100.0, 51.0 / 82.0, 33.0 / 164.0, 12.0 / 41.0, 0.0, 1.0],
];
const WEIGHTS: [f64; 13] = [
    0.0,
    0.0,
    0.0,
    0.0,
    0.0,
    34.0 / 105.0,
    9.0 / 35.0,
    9.0 / 35.0,
    9.0 / 280.0,
    9.0 / 280.0,
    0.0,
    41.0 / 840.0,
    41.0 / 840.0,
];

// ANCHOR: repairs
/// What has been repaired in the original's version.
#[derive(Clone, Copy, Debug, Default)]
struct Repairs {
    /// Of the others, only the tide counts, not the pull.
    tides: bool,
    /// The last number of every row is used, too.
    table: bool,
    /// The central body pulls differently beside the ellipse than on it.
    term: bool,
}
// ANCHOR_END: repairs

/// One step after `RigidBody::Encke`, with disturbances.
fn step(flight: Flight, field: &Field, repairs: Repairs) -> Flight {
    let mu = field.bodies[flight.center].mu;
    let ellipse = Orbit::from_state(flight.state, mu);
    // ANCHOR: rate
    let acceleration = |time: f64, deviation: DVec3| {
        let expected = ellipse.state_at(time).position;
        let place = expected + deviation;
        let mut sum = DVec3::ZERO;
        for (index, body) in field.bodies.iter().enumerate() {
            if index != flight.center {
                let position = field.seen(flight.center, index, time).position;
                let source = Source {
                    position,
                    mu: body.mu,
                };
                sum += if repairs.tides {
                    source.tide(place)
                } else {
                    source.pull(place)
                };
            }
        }
        if repairs.term {
            let planet = Source {
                position: -expected,
                mu,
            };
            sum += planet.tide(deviation);
        }
        sum
    };
    // ANCHOR_END: rate
    // ANCHOR: stages
    // For each stage: how fast the deviation grows, and how much faster.
    let mut stages: Vec<[DVec3; 2]> = Vec::with_capacity(13);
    let sum = |weights: &[f64], stages: &[[DVec3; 2]]| {
        let zero = [DVec3::ZERO; 2];
        weights
            .iter()
            .zip(stages)
            .fold(zero, |sum, (weight, rate)| {
                [0, 1].map(|part| sum[part] + rate[part] * (weight * field.step))
            })
    };
    for (node, row) in NODES.iter().zip(COUPLING) {
        let used = if repairs.table {
            row.len()
        } else {
            row.len().saturating_sub(1)
        };
        let [away, faster] = sum(&row[..used], &stages);
        stages.push([faster, acceleration(node * field.step, away)]);
    }
    let [position, velocity] = sum(&WEIGHTS, &stages);
    // ANCHOR_END: stages
    let state = ellipse.state_at(field.step) + StateVector { position, velocity };
    Flight { state, ..flight }
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let earth = system.index("Earth").ok_or("no Earth")?;
    let mu = GRAVITATIONAL_CONSTANT * system.bodies[earth].mass;
    let begin = Date::new(2026, 12, 29).mjd();

    let fields = |step: f64, count: u32| -> Vec<Field> {
        let date = |number: u32| begin + f64::from(number) * step / DAY;
        let field = |number: u32| {
            let ends =
                [number, number + 1].map(|number| almanac.states_at(date(number)));
            let bodies = system.bodies.iter().enumerate();
            let bodies = bodies.map(|(index, body)| Attractor {
                mu: GRAVITATIONAL_CONSTANT * body.mass,
                ends: [ends[0][index], ends[1][index]],
                lumps: None,
            });
            Field {
                date: date(number),
                step,
                bodies: bodies.collect(),
            }
        };
        (0..count).map(field).collect()
    };

    let radius: f64 = 6.771e6;
    let (north, along) = 51.64_f64.to_radians().sin_cos();
    let start = Flight {
        center: earth,
        state: StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::new(0.0, north, along) * (1.001 * mu / radius).sqrt(),
        },
    };

    println!("The orbit of the ISS around a round Earth: how wrong is it, in meters?");
    for (warp, count) in [(1e4, 518), (1e5, 52)] {
        let step = warp / 60.0;
        let fields = fields(step, count);
        // After one step, and after a day.
        let errors = |method: &dyn Fn(Flight, &Field) -> Flight| {
            let mut flights = [start; 2];
            let mut errors = [0.0; 2];
            for (number, field) in fields.iter().enumerate() {
                flights = [method(flights[0], field), flights[1].around_ellipse(field)];
                let [ours, truth] = flights.map(|flight| flight.state.position);
                if number == 0 {
                    errors[0] = (ours - truth).length();
                }
                errors[1] = (ours - truth).length();
            }
            errors
        };
        println!("\nAt a warp of {warp}");
        println!("{:<28}{:>14}{:>16}", "", "after a step", "after a day");
        let nothing = Repairs::default();
        let tides = Repairs {
            tides: true,
            ..nothing
        };
        let table = Repairs {
            table: true,
            ..tides
        };
        let term = Repairs {
            term: true,
            ..table
        };
        for (name, repairs) in [
            ("as it is", nothing),
            ("+ tides instead of pulls", tides),
            ("+ the complete table", table),
            ("+ the forgotten term", term),
        ] {
            let [step, day] =
                errors(&|flight, field| self::step(flight, field, repairs));
            println!("{name:<28}{step:>14.4}{day:>16.4}");
        }
        let [step, day] = errors(&|flight, field| {
            flight.along_ellipse(field.bodies[flight.center].mu, field.step)
        });
        println!("{:<28}{step:>14.4}{day:>16.4}", "only the ellipse");
    }
    Ok(())
}
