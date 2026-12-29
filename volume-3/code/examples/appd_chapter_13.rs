// harness: run tiles timeout=90
//! Appendix D: the numbers in the answers to the exercises of Chapter 13.

use std::env::args;
use std::f64::consts::{PI, TAU};

use orbiter_core::base::bases;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DMat2, DVec2};
use orbiter_core::radio::Channel;
use orbiter_core::stations::{Fix, Kind};
use orbiter_core::system::System;
use volume_3::approach::{Approach, Phase, STEEP, Spot};
use volume_3::flight::{Failure, Start};
use volume_3::path::RADIUS;

// ANCHOR: name
/// The number of a runway: its course in tens of degrees, from 01 to 36.
fn number(course: f64) -> u32 {
    // North is 36 and not 0.
    match (course.to_degrees() / 10.0).round() as u32 % 36 {
        0 => 36,
        number => number,
    }
}
// ANCHOR_END: name

// ANCHOR: beam
/// How much higher than the steep path a ship is, in degrees, seen from the place to
/// which this path leads.
fn above_the_beam(spot: Spot, height: f64) -> f64 {
    let [end, slope] = STEEP;
    height.atan2(spot.ahead - end).to_degrees() - slope
}
// ANCHOR_END: beam

// ANCHOR: guess
/// The place from which two stations are seen in these directions.
fn locate(stations: [Place; 2], bearings: [f64; 2]) -> Place {
    let place = |guess: DVec2| Place {
        longitude: guess.x,
        latitude: guess.y,
        radius: RADIUS,
    };
    // How wrong the bearings are, if we are there.
    let error = |guess: DVec2| {
        let [one, two] =
            stations.map(|station| Fix::new(place(guess), station).bearing);
        let away = |angle: f64| (angle + PI).rem_euclid(TAU) - PI;
        DVec2::new(away(one - bearings[0]), away(two - bearings[1]))
    };
    // Between the stations, a little to the west.
    let middle = |of: fn(Place) -> f64| stations.map(of).iter().sum::<f64>() / 2.0;
    let mut guess = DVec2::new(middle(|at| at.longitude), middle(|at| at.latitude));
    guess.x -= 0.02;
    for _ in 0..10 {
        // A small step to the east and one to the north say how the errors change.
        const STEP: f64 = 1e-6;
        let now = error(guess);
        let change =
            [DVec2::X, DVec2::Y].map(|axis| (error(guess + axis * STEP) - now) / STEP);
        guess -= DMat2::from_cols(change[0], change[1]).inverse() * now;
    }
    place(guess)
}
// ANCHOR_END: guess

fn main() -> Result<(), Failure> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);

    println!("so high does a ship have to be to see a beacon");
    for distance in [30e3, 130e3, 270e3, 500e3] {
        let height = RADIUS / f64::cos(distance / RADIUS) - RADIUS;
        println!("{:>6.0} km{height:>9.0} m", distance / 1e3);
    }
    let far = RADIUS * (RADIUS / (RADIUS + 10e3)).acos();
    println!("from 10 km one sees it at {:.0} km", far / 1e3);

    println!("\nrunways with another name");
    let system = System::read(&orbiter, "Sol")?;
    let mut count = 0;
    for body in &system.bodies {
        for base in bases(&orbiter, &body.name, MJD_J2000)? {
            for station in base?.stations(body.radius) {
                let Kind::Runway { course, base } = &station.kind else {
                    continue;
                };
                count += 1;
                let (name, number) = (station.kind.to_string(), number(*course));
                if !name.starts_with(&format!("ILS Rwy {number:02}")) {
                    let course = course.to_degrees();
                    println!("  {name}, {course:.1}°: {number:02} at {base}");
                }
            }
        }
    }
    println!("  of {count} runways");
    for course in [2.0, 94.9, 355.0, 359.9_f64] {
        print!("  {course}°: {:02}", number(course.to_radians()));
    }
    println!();

    let start = Start {
        place: [-81.26, 27.94],
        altitude: 26e3,
        heading: 20.0,
        speed: 750.0,
        attack: 11.0,
        notes: "TRIM 1\nPRPLEVEL 0:0.1 1:1",
        ..Start::default()
    };
    println!("\nabove the 4° of the HSI, and above the beam to the lamps");
    let mut flight = start.begin(&orbiter)?;
    let runways = flight.stations(Channel::nearest(134.2));
    let mut approach = Approach::choose(&flight, &runways).ok_or("a runway")?;
    let mut ticks = 0u32;
    approach.land(&mut flight, |approach, flight| {
        let spot = approach.spot(flight);
        if approach.phase == Phase::Glide
            && spot.ahead > STEEP[0]
            && ticks.is_multiple_of(200)
        {
            let height = flight.around().height();
            let slope = approach.fix(flight).slope(approach.course, height);
            println!(
                "{:>5.0} s{:>7.2} km{:>+7.1}°{:>+7.2}°",
                f64::from(ticks) / 10.0,
                spot.ahead / 1e3,
                slope.to_degrees() - 4.0,
                above_the_beam(spot, height)
            );
        }
        ticks += 1;
    });

    println!("\nwhere two bearings meet");
    let place = |longitude: f64, latitude: f64| Place {
        longitude: longitude.to_radians(),
        latitude: latitude.to_radians(),
        radius: RADIUS,
    };
    let beacons = [place(-80.538_35, 28.433_52), place(-82.5, 23.0)];
    for (longitude, latitude) in [(-79.5, 25.5), (-83.0, 26.0), (-81.6, 25.6)] {
        let ship = place(longitude, latitude);
        let bearings = beacons.map(|beacon| Fix::new(ship, beacon).bearing);
        let rounded = bearings.map(|angle| angle.to_degrees().round().to_radians());
        let errors = [bearings, rounded]
            .map(|bearings| Fix::new(ship, locate(beacons, bearings)).distance);
        println!(
            "{longitude:>7}° {latitude}°: KSCX {:>3.0}°, UHA {:>3.0}°, wrong by {:.0} m, rounded {:.1} km",
            bearings[0].to_degrees(),
            bearings[1].to_degrees(),
            errors[0],
            errors[1] / 1e3
        );
    }

    println!("\nif one starts too late into a plane of 51.6°");
    for minutes in [1.0, 5.0, 10.0, 60.0] {
        // ANCHOR: late
        let turn = minutes * 60.0 / 86_164.1 * TAU;
        let (sine, cosine) = 51.6_f64.to_radians().sin_cos();
        let between = (cosine * cosine + sine * sine * f64::cos(turn)).acos();
        let cost = 2.0 * 7.7e3 * (between / 2.0).sin();
        // ANCHOR_END: late
        println!(
            "{minutes:>4} min: the Earth turns {:>5.2}°, the planes differ by {:>5.2}°, {cost:>5.0} m/s",
            turn.to_degrees(),
            between.to_degrees()
        );
    }

    println!("\nfrom other distances");
    println!("  before the base   surplus   touches the ground");
    for distance in [10.0, 30.0, 60.0, 90.0, 130.0, 170.0, 180.0, 190.0] {
        let far = distance / 90.0;
        let mut flight = Start {
            place: [-80.65 - 0.61 * far, 28.58 - 0.64 * far],
            ..start
        }
        .begin(&orbiter)?;
        let runways = flight.stations(Channel::nearest(134.2));
        let mut approach = Approach::choose(&flight, &runways).ok_or("a runway")?;
        let surplus = approach.surplus(&flight) / 1e3;
        let mut touch = None;
        approach.land(&mut flight, |approach, flight| {
            if approach.phase == Phase::Roll {
                touch.get_or_insert_with(|| approach.spot(flight));
            }
        });
        let touch = touch.ok_or("the ground")?;
        println!(
            "{distance:>14.0} km{surplus:>7.1} km{:>11.0} m {}",
            touch.ahead.abs(),
            if touch.ahead < 0.0 {
                "behind the beginning of the runway"
            } else {
                "before it"
            }
        );
    }
    Ok(())
}
