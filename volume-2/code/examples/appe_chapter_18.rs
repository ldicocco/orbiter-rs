// harness: run data timeout=600
//! The numbers for the answers to the exercises of Chapter 18.

use std::f64::consts::PI;

use orbiter_core::autopilot::Direction;
use orbiter_core::bodies::{Body, find};
use orbiter_core::constants::DAY;
use orbiter_core::dates::Date;
use orbiter_core::files::Installation;
use orbiter_core::maneuvers::{Escape, Hohmann};
use volume_2::crossing::{Route, steer};
use volume_2::flight::Failure;
use volume_2::voyage::{TO_MARS, Voyage};

fn body(name: &str) -> &'static Body {
    find(name).expect("a body of the catalogue")
}

/// The mean distance of a planet from the Sun, in meters, and its year in days.
fn year(planet: &Body) -> [f64; 2] {
    let radius = planet.orbit.expect("an orbit").semi_major_axis;
    let year = 2.0 * PI * (radius.powi(3) / body("Sun").mu()).sqrt();
    [radius, year / DAY]
}

// ANCHOR: visits
/// Exercise 1: how long a visit takes if both flights are the cheapest ones.
fn visits() {
    let [home, home_year] = year(body("Earth"));
    println!("         every, days   flight   stay   away in all");
    for name in ["Venus", "Mars", "Jupiter"] {
        let [there, there_year] = year(body(name));
        let every = 1.0 / (1.0 / home_year - 1.0 / there_year).abs();
        let flight = Hohmann::new(body("Sun").mu(), home, there).time / DAY;
        // How far the planet is ahead of the Earth when the ship arrives, in
        // revolutions. When the way back begins, the Earth has to be ahead of the
        // planet by the same angle. Both are negative if the Earth is the faster one.
        let ahead = 0.5 - flight / home_year;
        let stay =
            (2.0 * ahead * every * (there_year - home_year).signum()).rem_euclid(every);
        println!(
            "{name:<8} {every:>11.0} {flight:>8.0} {stay:>6.0} {:>13.0}",
            2.0 * flight + stay
        );
    }
}
// ANCHOR_END: visits

/// Exercise 2: the same way out from circles of different sizes.
fn circles() {
    let earth = body("Earth");
    let low = earth.radius + 400e3;
    println!("altitude, km   to get there   burn    sum, m/s");
    for altitude in [400e3, 2_000e3, 35_793e3, 378_000e3] {
        let radius = earth.radius + altitude;
        let climb: f64 = Hohmann::new(earth.mu(), low, radius).burns.iter().sum();
        let burn = Escape::new(earth.mu(), radius, 2_945.0).burn;
        println!(
            "{:>12.0} {climb:>14.0} {burn:>6.0} {:>11.0}",
            altitude / 1e3,
            climb + burn
        );
    }
}

// ANCHOR: swing
/// Exercise 5: a ship comes to Jupiter on half an ellipse and passes it.
fn swing() {
    let [sun, jupiter] = ["Sun", "Jupiter"].map(body);
    let ([home, _], [there, _]) = (year(body("Earth")), year(jupiter));
    let planet = (sun.mu() / there).sqrt();
    // The ship is slower than Jupiter, so seen from there it comes from the front.
    let excess = Hohmann::new(sun.mu(), home, there).burns[1];
    println!(
        "\nbefore: {:.2} km/s around the Sun",
        (planet - excess) / 1e3
    );
    println!("escape: {:.2} km/s", planet * f64::sqrt(2.0) / 1e3);
    println!("radii   turn, °   after, km/s   gets as far as, au");
    for radii in [1.1, 2.0, 5.0, 10.0, 30.0] {
        let lowest = radii * jupiter.radius;
        // The way in is the mirror image of the way out.
        let turn = 2.0 * Escape::new(jupiter.mu(), lowest, excess).angle - PI;
        let [along, aside] = [planet - excess * turn.cos(), excess * turn.sin()];
        let speed = along.hypot(aside);
        let axis = 1.0 / (2.0 / there - speed.powi(2) / sun.mu());
        let momentum = there * along;
        let shape = (1.0 - momentum.powi(2) / (sun.mu() * axis)).sqrt();
        println!(
            "{radii:>5.1} {:>9.1} {:>13.2} {:>20.1}",
            turn.to_degrees(),
            speed / 1e3,
            axis * (1.0 + shape) / home,
        );
    }
}
// ANCHOR_END: swing

// ANCHOR: ridge
/// Exercise 6: a goal one degree above the plane of the Earth's orbit.
fn ridge() {
    let [home, _] = year(body("Earth"));
    let earth = (body("Sun").mu() / home).sqrt() / 1e3;
    println!("\nturn, °   tilt, °   sideways, km/s");
    let above = 1_f64.to_radians();
    for turn in [90_f64, 150.0, 170.0, 175.0, 178.0] {
        let tilt = (above.sin() / turn.to_radians().sin()).asin();
        let sideways = 2.0 * earth * (tilt / 2.0).sin();
        println!("{turn:>7} {:>9.1} {sideways:>16.1}", tilt.to_degrees());
    }
}
// ANCHOR_END: ridge

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let mut voyage = Voyage::begin(&orbiter, TO_MARS, ["Earth", "Mars"])?;

    visits();
    println!();
    circles();

    let route = Route::new(&voyage, [400e3, 300e3]).ok_or("two planets")?;
    let window = Date::new(2028, 5, 1).mjd()..Date::new(2029, 7, 1).mjd();
    println!("\nat most, days   start       burns, m/s     sum");
    for limit in [300.0, 200.0, 150.0, 120.0, 100.0] {
        // ANCHOR: limit
        let offer = route.cheapest(window.clone(), |offer| {
            let [start, arrival] = offer.dates;
            if arrival - start <= limit {
                offer.burns.iter().sum()
            } else {
                f64::INFINITY
            }
        });
        // ANCHOR_END: limit
        let offer = offer.ok_or("no flight")?;
        let Date {
            year, month, day, ..
        } = Date::from_mjd(offer.dates[0]);
        let [leave, brake] = offer.burns;
        println!(
            "{limit:>13} {year:>7}-{month:02}-{day:02} {leave:>6.0} {brake:>6.0} {:>7.0}",
            leave + brake
        );
    }

    // The flight of the chapter, with a correction on some day.
    let offer = route.cheapest(window, |offer| offer.burns.iter().sum());
    let offer = offer.ok_or("no flight")?;
    let (place, sun) = (route.beside(&offer), route.sun);
    let start = voyage.date();
    let (_, orbit) = voyage.around(voyage.home);
    let [excess, _] = offer.excess;
    let radius = orbit.elements.semi_major_axis;
    let Escape { burn, angle } = Escape::new(orbit.mu, radius, excess.length());
    let wait = orbit.time_to(orbit.anomaly_toward(excess) - angle, 0.0);
    let time = voyage.duration(burn);
    voyage.flight.point(Direction::Prograde);
    voyage.coast(start + (wait.ok_or("a circle")? - time / 2.0) / DAY);
    voyage.burn_to(voyage.home, -orbit.mu / excess.length_squared());
    println!("\nday   angle to the goal, °   push, m/s");
    voyage.coast(start + 1.0);
    for days in [1.0, 3.0, 10.0, 20.0, 25.0, 30.0, 35.0, 50.0, 100.0, 200.0] {
        voyage.cruise(start + days, 600.0);
        let here = voyage.around(sun).0.position;
        let push = steer(&voyage, sun, offer.dates[1], place);
        let push =
            push.map_or("none".to_owned(), |push| format!("{:.1}", push.length()));
        println!(
            "{days:>3} {:>22.1} {push:>11}",
            here.angle_between(place).to_degrees()
        );
    }
    swing();
    ridge();
    Ok(())
}
