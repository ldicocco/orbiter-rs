// harness: run last-digits=22-28
//! Appendix J: answers to the exercises of Chapter 18.

use std::f64::consts::TAU;
use std::sync::Arc;

use orbiter_core::bodies::find;
use orbiter_core::constants::{ASTRONOMICAL_UNIT, DAY};
use orbiter_core::elements::Orbit;
use orbiter_core::flight::{Attractor, Field, Flight, Lumps};
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::harmonics::Harmonics;
use orbiter_core::integrators::{Method, falling};
use orbiter_core::sources::Source;
use orbiter_core::system::Spin;

type Failure = Box<dyn std::error::Error>;

const J2: f64 = 1.082_63e-3;

fn main() -> Result<(), Failure> {
    let [sun, earth, moon] = ["Sun", "Earth", "Moon"].map(find);
    let (Some(sun), Some(earth), Some(moon)) = (sun, earth, moon) else {
        return Err("not in the catalogue".into());
    };

    println!("1. The warp that makes a step longer than 1 percent of a revolution");
    // ANCHOR: warps
    for (name, mu, radius) in [
        ("400 km above the Earth", earth.mu(), earth.radius + 400e3),
        ("geostationary", earth.mu(), 42_164e3),
        ("100 km above the Moon", moon.mu(), moon.radius + 100e3),
        (
            "around the Sun, like Mars",
            sun.mu(),
            1.524 * ASTRONOMICAL_UNIT,
        ),
    ] {
        let revolution = TAU * (radius.powi(3) / mu).sqrt();
        println!("{name:<28}{:>14.0}", 0.01 * revolution * 60.0);
    }
    // ANCHOR_END: warps

    println!("\n2. A constant push of 1 m/s² for a second");
    // ANCHOR: push
    /// The weights of the stages, with their times and the numbers that are left out.
    const STAGES: [(f64, f64, f64); 7] = [
        (34.0 / 105.0, 0.5, 0.2),
        (9.0 / 35.0, 5.0 / 6.0, 125.0 / 54.0),
        (9.0 / 35.0, 1.0 / 6.0, 13.0 / 900.0),
        (9.0 / 280.0, 2.0 / 3.0, 3.0),
        (9.0 / 280.0, 1.0 / 3.0, -1.0 / 12.0),
        (41.0 / 840.0, 0.0, 0.0),
        (41.0 / 840.0, 1.0, 1.0),
    ];
    let right: f64 = STAGES.iter().map(|(weight, time, _)| weight * time).sum();
    let lost: f64 = STAGES.iter().map(|(weight, _, last)| weight * last).sum();
    println!(
        "it should move by {right:.6} m, and moves by {:.6} m",
        right - lost
    );
    // ANCHOR_END: push

    println!("\n3. Where the Earth has 95 percent of all pulls");
    // ANCHOR: share
    let (sun_away, moon_away) = (ASTRONOMICAL_UNIT, 3.844e8);
    let bodies = [
        (earth.mu(), DVec3::ZERO),
        (sun.mu(), DVec3::X * sun_away),
        (moon.mu(), DVec3::Z * moon_away),
    ];
    let field = Field {
        date: 0.0,
        step: 60.0,
        bodies: bodies
            .map(|(mu, position)| Attractor {
                mu,
                ends: [StateVector {
                    position,
                    velocity: DVec3::ZERO,
                }; 2],
                lumps: None,
            })
            .into(),
    };
    for (name, direction) in [
        ("toward the Sun", DVec3::X),
        ("away from the Sun", DVec3::NEG_X),
        ("toward the Moon", DVec3::Z),
    ] {
        let kilometers = (1..400)
            .map(|thousand| f64::from(thousand) * 1e6)
            .take_while(|radius| field.share(0, direction * *radius) > 0.95)
            .last()
            .unwrap_or(0.0)
            / 1e3;
        println!("{name:<20}{kilometers:>8.0} km");
    }
    // ANCHOR_END: share

    // The Earth with its bulge, and a Moon that stands still.
    let lumps = Lumps {
        field: Arc::new(Harmonics::zonal(earth.radius, earth.mu(), &[J2])),
        spin: Spin::default(),
    };
    let field = |step: f64, lumps: Option<Lumps>| Field {
        step,
        date: 0.0,
        bodies: vec![
            Attractor {
                mu: earth.mu(),
                ends: [StateVector::default(); 2],
                lumps,
            },
            Attractor {
                mu: moon.mu(),
                ends: [StateVector {
                    position: DVec3::Z * moon_away,
                    velocity: DVec3::ZERO,
                }; 2],
                lumps: None,
            },
        ],
    };
    let radius: f64 = 6.771e6;
    let tilt = 51.64_f64.to_radians();
    let start = Flight {
        center: 0,
        state: StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::new(0.0, tilt.sin(), tilt.cos())
                * (earth.mu() / radius).sqrt(),
        },
    };

    println!("\n4. Ten days, by flying and by jumping");
    let lumpy = field(60.0, Some(lumps));
    // How long it takes from one pass to the north to the next, on average.
    let mut passes = Vec::new();
    let mut flight = start;
    for minute in 0..14_400 {
        let before = flight.state.position.y;
        flight = flight.after(&lumpy);
        let after = flight.state.position.y;
        if before < 0.0 && after >= 0.0 {
            passes.push(60.0 * (f64::from(minute) - before / (after - before)));
        }
    }
    let flown = flight.state;
    // ANCHOR: jump
    let time = 10.0 * DAY;
    let jumped = start.along_ellipse(earth.mu(), time).state;
    let mean = (earth.mu() / radius.powi(3)).sqrt();
    let drift = -1.5 * mean * J2 * (earth.radius / radius).powi(2) * tilt.cos();
    // Seen from the north, the node moves clockwise, and our frame is left-handed.
    let turned = DQuat::from_rotation_y(-drift * time) * jumped;
    // ANCHOR_END: jump
    for (name, state) in [("jump", jumped), ("jump, and turn", turned)] {
        let plane = |state: StateVector| state.angular_momentum();
        let angle = plane(state).angle_between(plane(flown)).to_degrees();
        let away = (state.position - flown.position).length() / 1e3;
        println!("{name:<16}{angle:>8.2}° between the planes{away:>9.0} km apart");
    }
    let first = Orbit::from_state(start.state, earth.mu()).period();
    println!(
        "a revolution of the first ellipse:{:>9.1} s",
        first.unwrap_or(f64::INFINITY)
    );
    if let [first, .., last] = passes[..] {
        let count = passes.len() - 1;
        let mean = (last - first) / count as f64;
        println!("{count} real revolutions, on average:{mean:>9.1} s");
    }

    println!("\n5. Encke's method with more and fewer parts: error after a day");
    // ANCHOR: parts
    let encke = |state: StateVector, part: f64| {
        let ellipse = Orbit::from_state(state, earth.mu());
        let rate = falling(|time, deviation: DVec3| {
            let expected = ellipse.state_at(time).position;
            let planet = Source {
                position: -expected,
                mu: earth.mu(),
            };
            planet.tide(deviation) + lumpy.disturbance(0, time, expected + deviation)
        });
        let deviation = Method::Rk8.step(StateVector::default(), part, rate);
        ellipse.state_at(part) + deviation
    };
    let revolution = TAU / mean;
    let day = |parts: u32| {
        let part = revolution / f64::from(parts);
        (0..16 * parts)
            .fold(start.state, |state, _| encke(state, part))
            .position
    };
    let truth = day(200);
    for parts in [8, 10, 15, 20, 30, 40, 60] {
        println!("{parts:>4}{:>16.6} m", (day(parts) - truth).length());
    }
    // ANCHOR_END: parts
    Ok(())
}
