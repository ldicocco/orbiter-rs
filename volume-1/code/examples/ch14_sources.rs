// harness: run data
//! Who pulls at a ship, how much of it matters, and what happens if somebody is forgotten.
//!
//! Run with: `cargo run -p volume-1 --example ch14_sources`

use orbiter_core::almanac::Almanac;
use orbiter_core::bodies::find;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::Date;
use orbiter_core::ephemeris::between;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::integrators::{Method, falling};
use orbiter_core::sources::{Source, acceleration, dominant};
use orbiter_core::system::System;

type Failure = Box<dyn std::error::Error>;

/// The bodies of the solar system and where they are.
struct Sky {
    system: System,
    almanac: Almanac,
}

impl Sky {
    fn index(&self, name: &str) -> usize {
        self.system.index(name).expect("a body of the system")
    }

    // ANCHOR: seen_from
    /// All bodies at a date, as seen from one of them.
    fn seen_from(&self, center: usize, date: f64) -> Vec<Source> {
        let states = self.almanac.states_at(date);
        self.system
            .bodies
            .iter()
            .zip(&states)
            .map(|(body, state)| Source {
                position: state.position - states[center].position,
                mu: GRAVITATIONAL_CONSTANT * body.mass,
            })
            .collect()
    }
    // ANCHOR_END: seen_from
}

fn who_matters(sky: &Sky, date: f64) {
    let earth = sky.index("Earth");
    let bodies = &sky.system.bodies;
    let sources = sky.seen_from(earth, date);
    let [moon, mars] = ["Moon", "Mars"].map(|name| sources[sky.index(name)].position);
    let places = [
        ("400 km above the Earth", DVec3::X * 6.771e6),
        ("in the geostationary orbit", DVec3::X * 4.2164e7),
        ("halfway to the Moon", moon / 2.0),
        ("100 km above the Moon", moon + DVec3::X * 1.8374e6),
        ("halfway to Mars", mars / 2.0),
    ];
    for (name, place) in places {
        // ANCHOR: matters
        let (center, share) = dominant(place, &sources).expect("the Sun, at least");
        let others = sky.seen_from(center, date);
        let place = place - sources[center].position;
        let strongest = others[center].pull(place).length();
        let mut tides: Vec<_> = others
            .iter()
            .zip(bodies)
            .enumerate()
            .filter(|(index, _)| *index != center)
            .map(|(_, (other, body))| {
                (other.tide(place).length() / strongest, &body.name)
            })
            .collect();
        tides.sort_by(|(a, _), (b, _)| b.total_cmp(a));
        // ANCHOR_END: matters
        println!("{name}: {}, {:.4} of all pulls", bodies[center].name, share);
        let line: Vec<_> = tides[..5]
            .iter()
            .map(|(tide, name)| format!("{name} {tide:.0e}"))
            .collect();
        println!("  tides: {}", line.join(", "));
    }
}

/// Where the strongest body changes on the straight way from the Earth to the Moon.
fn on_the_way(sky: &Sky, date: f64) {
    let sources = sky.seen_from(sky.index("Earth"), date);
    let moon = sources[sky.index("Moon")].position;
    let at = |step: u32| moon * (f64::from(step) / 10_000.0);
    let strongest = |step| dominant(at(step), &sources).map_or(0, |(index, _)| index);
    println!(
        "The way to the Moon, today {:.0} km long",
        moon.length() / 1e3
    );
    for step in 200..9950 {
        let [before, after] = [step, step + 1].map(strongest);
        if before != after {
            println!(
                "  from {} to {}: {:.0} thousand km from the Earth, {:.0} from the Moon",
                sky.system.bodies[before].name,
                sky.system.bodies[after].name,
                at(step).length() / 1e6,
                at(step).distance(moon) / 1e6,
            );
        }
    }
}

/// Where an orbit around the Moon and one around the Earth are disturbed equally.
fn influence() -> Result<(), Failure> {
    println!("Radius of the sphere of influence");
    for (name, center) in [("Moon", "Earth"), ("Earth", "Sun")] {
        let [body, center] = [name, center].map(find);
        let (body, center) = body.zip(center).ok_or("not in the catalogue")?;
        let radius = body.sphere_of_influence(center).ok_or("another center")?;
        println!("  {name:<6}{:.0} thousand km", radius / 1e6);
    }
    // ANCHOR: tie
    let [earth, moon] = ["Earth", "Moon"].map(find);
    let (earth, moon) = earth.zip(moon).ok_or("not in the catalogue")?;
    let way = DVec3::X * 3.844e8;
    // The tide of `other` in parts of the pull of the body in the origin.
    let disturbance = |place: DVec3, mu: f64, other: Source| {
        other.tide(place).length() / pull(place, mu).length()
    };
    for (side, direction) in [
        ("toward the Earth", -DVec3::X),
        ("to the side", DVec3::Z),
        ("away from it", DVec3::X),
    ] {
        let tie = (1..200).map(|step| f64::from(step) * 1e6).find(|&away| {
            let place = direction * away;
            let of_earth = Source {
                position: -way,
                mu: earth.mu(),
            };
            let of_moon = Source {
                position: way,
                mu: moon.mu(),
            };
            disturbance(place, moon.mu(), of_earth)
                > disturbance(way + place, earth.mu(), of_moon)
        });
        let tie = tie.ok_or("no tie")?;
        println!("  equally good {side}: {:.0}", tie / 1e6);
    }
    // ANCHOR_END: tie
    Ok(())
}

/// How many kilometers two ways to count change a year in the geostationary orbit.
fn forgotten(sky: &Sky, date: f64) {
    const STEPS_A_DAY: u32 = 24;
    const STEP: f64 = DAY / STEPS_A_DAY as f64;
    let earth = sky.index("Earth");
    let mu = GRAVITATIONAL_CONSTANT * sky.system.bodies[earth].mass;
    let radius: f64 = 4.2164e7;
    let start = StateVector {
        position: DVec3::X * radius,
        velocity: DVec3::Z * (mu / radius).sqrt(),
    };
    let mut ships = [start; 2];
    let at = |step: u32| sky.almanac.states_at(date + f64::from(step) * STEP / DAY);
    let mut ends = [at(0), at(1)];
    println!("A year in the geostationary orbit: apart by");
    for step in 0..365 * STEPS_A_DAY {
        // Every body on its way from one end of the step to the other.
        let source = |index: usize, u: f64| {
            let [body, earth] = [index, earth]
                .map(|index| between([ends[0][index], ends[1][index]], STEP, u));
            Source {
                position: body.position - earth.position,
                mu: GRAVITATIONAL_CONSTANT * sky.system.bodies[index].mass,
            }
        };
        let others: Vec<_> =
            (0..ends[0].len()).filter(|&index| index != earth).collect();
        // ANCHOR: list
        // The original's list: more than a millionth of the sum of all pulls.
        let pulled = |index: usize| source(index, 0.0).pull(ships[1].position).length();
        let sum: f64 = (0..ends[0].len()).map(pulled).sum();
        let list: Vec<_> = others
            .iter()
            .copied()
            .filter(|&index| pulled(index) > 1e-6 * sum)
            .collect();
        // ANCHOR_END: list
        // ANCHOR: both
        let complete = falling(|time, position| {
            let others = others.iter().map(|&index| source(index, time / STEP));
            acceleration(position, mu, others)
        });
        let original = falling(|time, position| {
            let pulls = |bodies: &[usize], position| -> DVec3 {
                bodies
                    .iter()
                    .map(|&index| source(index, time / STEP).pull(position))
                    .sum()
            };
            // The ship asks its list, but the Earth goes where it goes.
            let ship = pull(-position, mu) + pulls(&list, position);
            ship - pulls(&others, DVec3::ZERO)
        });
        ships = [
            Method::Rk8.step(ships[0], STEP, complete),
            Method::Rk8.step(ships[1], STEP, original),
        ];
        // ANCHOR_END: both
        let day = (step + 1) / STEPS_A_DAY;
        if (step + 1) % STEPS_A_DAY == 0 && [30, 91, 182, 365].contains(&day) {
            let names: Vec<_> = list
                .iter()
                .map(|&index| sky.system.bodies[index].name.as_str())
                .collect();
            let apart = ships[0].position.distance(ships[1].position) / 1e3;
            println!(
                "  {day:>3} days {apart:>4.0} km; list: {}",
                names.join(", ")
            );
        }
        let [_, end] = ends;
        ends = [end, at(step + 2)];
    }
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let sky = Sky { system, almanac };
    let date = Date::new(2026, 12, 28).mjd();

    who_matters(&sky, date);
    println!();
    on_the_way(&sky, date);
    println!();
    influence()?;
    println!();
    forgotten(&sky, date);
    Ok(())
}
