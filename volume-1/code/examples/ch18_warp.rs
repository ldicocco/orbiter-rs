// harness: run data last-digits=3-6,10-13
//! Chapter 18: ten days in the orbit of the ISS, with steps of different length.

use std::sync::Arc;

use orbiter_core::almanac::Almanac;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::Date;
use orbiter_core::encke::LongSteps;
use orbiter_core::files::Installation;
use orbiter_core::flight::{Attractor, Field, Flight, Lumps};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::harmonics::Harmonics;
use orbiter_core::integrators::{Method, falling};
use orbiter_core::system::System;

type Failure = Box<dyn std::error::Error>;

/// The date at the beginning.
const START: Date = Date::new(2026, 12, 29);
/// The shortest step: one frame at a warp of 1000. All others are multiples of it.
const SHORTEST: f64 = 1e3 / 60.0;
/// How many of them make ten days, so that the longest steps fit, too.
const COUNT: u32 = 87 * 600;

/// The fields of all steps of the flight. `states` has the bodies after every shortest
/// step.
fn fields(system: &System, states: &[Vec<StateVector>], stride: usize) -> Vec<Field> {
    let chosen: Vec<_> = states.iter().step_by(stride).collect();
    let step = stride as f64 * SHORTEST;
    let field = |(number, ends): (usize, &[&Vec<StateVector>])| {
        let bodies = system.bodies.iter().enumerate();
        let bodies = bodies.map(|(index, body)| Attractor {
            mu: GRAVITATIONAL_CONSTANT * body.mass,
            ends: [ends[0][index], ends[1][index]],
            lumps: None,
        });
        Field {
            date: START.mjd() + number as f64 * step / DAY,
            step,
            bodies: bodies.collect(),
        }
    };
    chosen.windows(2).enumerate().map(field).collect()
}

/// The truth: RK8 in parts of 17 seconds.
fn carefully(flight: Flight, field: &Field) -> Flight {
    let parts = (field.step / SHORTEST).round() as u32;
    let state = (0..parts).fold(flight.state, |state, number| {
        let begin = f64::from(number) * SHORTEST;
        let rate = falling(|time, position| {
            field.acceleration(flight.center, begin + time, position)
        });
        Method::Rk8.step(state, SHORTEST, rate)
    });
    Flight { state, ..flight }
}

/// Warp factors, and frames per second.
const WARPS: [(f64, f64); 4] = [(1e3, 60.0), (1e4, 60.0), (1e5, 60.0), (1e5, 10.0)];

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let earth = system.index("Earth").ok_or("no Earth")?;
    let mu = GRAVITATIONAL_CONSTANT * system.bodies[earth].mass;
    let lumps = Harmonics::read(&orbiter, &system.bodies[earth])?.map(|field| Lumps {
        field: Arc::new(field),
        spin: system.bodies[earth].spin,
    });

    // Nearly a circle, 400 kilometers high, with the tilt of the ISS.
    let radius: f64 = 6.771e6;
    let (north, along) = 51.64_f64.to_radians().sin_cos();
    let start = Flight {
        center: earth,
        state: StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::new(0.0, north, along) * (1.001 * mu / radius).sqrt(),
        },
    };
    let revolution = std::f64::consts::TAU * (radius.powi(3) / mu).sqrt();

    let states: Vec<_> = (0..=COUNT)
        .map(|number| START.mjd() + f64::from(number) * SHORTEST / DAY)
        .map(|date| almanac.states_at(date))
        .collect();
    // Steps for the truth, and for three warps at 60 frames per second and one at 10.
    let mut flights =
        [3, 1, 10, 100, 600].map(|stride| fields(&system, &states, stride));
    for (title, lumps) in [("A round Earth", None), ("The real Earth", lumps)] {
        for field in flights.iter_mut().flatten() {
            field.bodies[earth].lumps.clone_from(&lumps);
        }
        let [fine, warped @ ..] = &flights;
        // ANCHOR: compare
        let fly = |fields: &[Field], method: &dyn Fn(Flight, &Field) -> Flight| {
            let end = fields.iter().fold(start, method);
            end.state.position
        };
        let truth = fly(fine, &carefully);
        println!("{title}: kilometers from the truth after ten days");
        println!(
            "   warp  frames/s  revolutions/step   integrated    ellipse       Encke"
        );
        for ((warp, frames), fields) in WARPS.into_iter().zip(warped) {
            let errors = [LongSteps::Integrate, LongSteps::Ellipse, LongSteps::Encke]
                .map(|mode| {
                    let end =
                        fly(fields, &|flight, field| flight.after_any(field, mode));
                    (end - truth).length() / 1e3
                });
            let [integrated, ellipse, encke] = errors;
            let part = warp / frames / revolution;
            println!(
                "{warp:>7}{frames:>10}{part:>18.3}{integrated:>13.6}{ellipse:>11.3}{encke:>12.6}"
            );
        }
        // ANCHOR_END: compare
        println!();
    }
    Ok(())
}
