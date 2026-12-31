// harness: run data
//! Five ships in the five points of Lagrange, for a year.
//!
//! Run with: `cargo run -p volume-1 --example ch14_lagrange`

use orbiter_core::almanac::Almanac;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::Date;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::ephemeris::between;
use orbiter_core::files::Installation;
use orbiter_core::integrators::{Method, falling};
use orbiter_core::lagrange::{on_the_line, points};
use orbiter_core::sources::{Source, acceleration};
use orbiter_core::system::System;

type Failure = Box<dyn std::error::Error>;

const STEP: f64 = 3600.0;
const STEPS_A_DAY: u32 = 24;

/// The five points of a pair of bodies, in thousands of kilometers.
fn places(names: [&str; 2], mu: [f64; 2], distance: f64) {
    let share = mu[1] / (mu[0] + mu[1]);
    println!(
        "{} and {}, {:.0} thousand km apart",
        names[0],
        names[1],
        distance / 1e6
    );
    for (x, name) in on_the_line(share).into_iter().zip(["L1", "L2", "L3"]) {
        println!(
            "  {name}: {:>7.0} from the {}, {:>7.0} from the {}",
            x.abs() * distance / 1e6,
            names[0],
            (x - 1.0).abs() * distance / 1e6,
            names[1],
        );
    }
}

/// The Moon on a circle, nobody else, and every ship one meter from its place.
fn alone(mu: [f64; 2]) {
    // ANCHOR: alone
    let share = mu[1] / (mu[0] + mu[1]);
    let circle = Elements {
        semi_major_axis: 3.844e8,
        ..Elements::default()
    };
    let moon = Orbit::new(circle, mu[0] + mu[1]);
    let start = moon.state_at(0.0);
    let mut ships = points(start, share);
    for ship in &mut ships {
        ship.position += start.position.normalize();
    }
    // The first day on which a ship is so far from its place.
    const LIMITS: [f64; 4] = [1e1, 1e3, 1e6, 1e7];
    let mut days = [[None; LIMITS.len()]; 5];
    for step in 0..365 * STEPS_A_DAY {
        let time = f64::from(step) * STEP;
        let rate = falling(|part, position| {
            let position_of_moon = moon.state_at(time + part).position;
            let moon = Source {
                position: position_of_moon,
                mu: mu[1],
            };
            acceleration(position, mu[0], [moon])
        });
        ships = ships.map(|ship| Method::Rk8.step(ship, STEP, &rate));
        let places = points(moon.state_at(time + STEP), share);
        for ((ship, place), days) in ships.iter().zip(places).zip(&mut days) {
            let away = ship.position.distance(place.position);
            for (day, _) in days
                .iter_mut()
                .zip(LIMITS)
                .filter(|(day, limit)| day.is_none() && away > *limit)
            {
                *day = Some((step + 1).div_ceil(STEPS_A_DAY));
            }
        }
    }
    // ANCHOR_END: alone
    println!("The Moon on a circle, nobody else, one meter from the place");
    println!("  day on which it is   10 m    1 km  1000 km  10,000 km  away");
    for (days, number) in days.iter().zip(1..) {
        let cells = days.map(|day| day.map_or("-".to_owned(), |day| day.to_string()));
        let [a, b, c, d] = cells;
        println!("  L{number}{a:>23}{b:>8}{c:>9}{d:>11}");
    }
}

/// The real Moon, the Sun and all the others, and every ship exactly in its place.
fn everybody(system: &System, almanac: &Almanac, date: f64) -> Result<(), Failure> {
    let index = |name: &str| system.index(name).ok_or("no such body");
    let [earth, moon] = [index("Earth")?, index("Moon")?];
    let mu = |index: usize| GRAVITATIONAL_CONSTANT * system.bodies[index].mass;
    let share = mu(moon) / (mu(earth) + mu(moon));
    let others: Vec<_> = (0..system.bodies.len())
        .filter(|&index| index != earth)
        .collect();
    let at = |step: u32| almanac.states_at(date + f64::from(step) * STEP / DAY);
    let mut ends = [at(0), at(1)];

    println!("The real Moon and everybody else: thousand km from the place");
    println!("  day     L1     L2     L3     L4     L5");
    let mut ships = points(ends[0][moon] - ends[0][earth], share);
    let mut gone = [false; 5];
    for step in 0..365 * STEPS_A_DAY {
        // ANCHOR: everybody
        let seen = |index: usize, u: f64| {
            let [body, earth] = [index, earth]
                .map(|index| between([ends[0][index], ends[1][index]], STEP, u));
            body - earth
        };
        ships = ships.map(|ship| {
            let rate = falling(|time, position| {
                let sources = others.iter().map(|&index| Source {
                    position: seen(index, time / STEP).position,
                    mu: mu(index),
                });
                acceleration(position, mu(earth), sources)
            });
            Method::Rk8.step(ship, STEP, rate)
        });
        let places = points(seen(moon, 1.0), share);
        // ANCHOR_END: everybody
        let mut away = [0.0; 5];
        for (index, (ship, place)) in ships.iter().zip(places).enumerate() {
            away[index] = ship.position.distance(place.position) / 1e6;
            gone[index] |= away[index] > 300.0;
        }
        let day = (step + 1) / STEPS_A_DAY;
        let show = [1, 3, 10, 20, 30, 60, 90, 180, 270, 365].contains(&day);
        if show && (step + 1) % STEPS_A_DAY == 0 {
            let cells: String = away
                .iter()
                .zip(gone)
                .map(|(away, gone)| {
                    if gone {
                        format!("{:>7}", "gone")
                    } else {
                        format!("{away:>7.1}")
                    }
                })
                .collect();
            println!("  {day:>3}{cells}");
        }
        let [_, end] = ends;
        ends = [end, at(step + 2)];
    }
    Ok(())
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let mu = |name: &str| -> Result<f64, Failure> {
        let index = system.index(name).ok_or("no such body")?;
        Ok(GRAVITATIONAL_CONSTANT * system.bodies[index].mass)
    };
    let [sun, earth, moon] = [mu("Sun")?, mu("Earth")?, mu("Moon")?];

    places(["Earth", "Moon"], [earth, moon], 3.844e8);
    places(["Sun", "Earth"], [sun, earth + moon], 1.495_978_707e11);
    println!();
    alone([earth, moon]);
    println!();
    everybody(&system, &almanac, Date::new(2026, 12, 28).mjd())
}
