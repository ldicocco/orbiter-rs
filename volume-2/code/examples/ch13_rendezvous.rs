// harness: run data
//! Chapter 13: from 40 degrees behind the station to 100 meters, and an attempt that fails.

use std::f64::consts::PI;

use orbiter_core::autopilot::Direction;
use orbiter_core::engine::gain;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::mfd::sync::{Axis, Race, Settings};
use orbiter_core::rendezvous::{Phasing, Relative};
use orbiter_core::units::Distance;
use volume_2::flight::{EXHAUST, Failure, Flight};
use volume_2::pilots::{approach, push, rate, relative};

const SCENARIO: &str = include_str!("../scenarios/behind-the-station.scn");
/// The radius of the Earth, in meters.
const RADIUS: f64 = 6_371_010.0;
/// The mass of the ship with a full tank, in kilograms.
const FULL: f64 = 1250.0;

// ANCHOR: plan
/// Chooses how many revolutions the ship takes to catch up, and prints the possible ones.
fn revolutions(flight: &Flight) -> Option<u32> {
    /// Below this altitude the air brakes the ship too much.
    const LOWEST: f64 = 200e3;
    let (station, mu) = flight.motion(flight.station);
    let radius = station.position.length();
    let lead = -relative(flight).position.x / radius;
    println!("the station is {:.1}° ahead", lead.to_degrees());
    println!("revolutions  burn, m/s  lowest, km  hours");
    let plans = (1..=6).map(|k| (k, Phasing::new(mu, radius, lead, k)));
    let altitude = |plan: &Phasing| plan.opposite - RADIUS;
    for (k, plan) in plans.clone() {
        println!(
            "{k:>11} {:>10.1} {:>11.0} {:>6.1}",
            plan.burn,
            altitude(&plan) / 1e3,
            plan.time / 3600.0
        );
    }
    let mut high = plans.filter(|(_, plan)| altitude(plan) > LOWEST);
    high.next().map(|(k, _)| k)
}
// ANCHOR_END: plan

/// Prints where the ship is and what it has spent since it had its first mass.
fn report(flight: &Flight, what: &str) {
    let Relative { position, velocity } = relative(flight);
    let DVec3 { x, y, .. } = position;
    let spent = gain(EXHAUST, FULL, flight.mass());
    println!(
        "{what:<20} {:>8} {:>8} {:>8.2} {spent:>8.1}",
        Distance(x).to_string(),
        Distance(y).to_string(),
        velocity.length(),
    );
}

// ANCHOR: race
/// What the Sync Orbit MFD shows for the highest point of the own orbit.
fn race(flight: &Flight) -> Race {
    let (ship, mu) = flight.motion(flight.ship);
    let (station, _) = flight.motion(flight.station);
    let settings = Settings {
        axis: Axis::OwnApoapsis,
        ..Settings::default()
    };
    Race::new(&settings, mu, [ship, station]).expect("two closed orbits")
}

/// Brakes until both will be at the same place after so many revolutions, and flies there.
fn catch_up(flight: &mut Flight, revolutions: u32) {
    let meeting = [revolutions - 1; 2];
    // The ship shall come a little later than the station.
    let gap = |flight: &Flight| race(flight).gap(meeting) - 0.5;
    flight.point(Direction::Retrograde);
    flight.wait(60.0);
    flight.burn(1.0, |flight| gap(flight) < 10.0);
    // The last meter per second with the small thrusters.
    while gap(flight) > 0.0 {
        let back = -flight.motion(flight.ship).0.velocity.normalize();
        flight.push(0.01 * back);
    }
    report(flight, "braked");
    flight.point(Direction::Prograde);
    for passage in 1..=revolutions {
        flight.wait(1000.0);
        let orbit = flight.orbit();
        flight.wait(orbit.time_to_apoapsis(0.0).unwrap_or(0.0));
        report(flight, &format!("revolution {passage}"));
    }
}
// ANCHOR_END: race

// ANCHOR: aim
/// A pilot who points the nose at the station every five minutes, and pushes.
fn aim(rate: f64) {
    const PUSH: f64 = 0.25;
    let start = Relative {
        position: DVec3::new(-500.0, 0.0, 0.0),
        velocity: DVec3::ZERO,
    };
    let mut ship = start;
    for minutes in (0..=40).step_by(5) {
        let away = ship.position.length();
        let DVec3 { x, y, .. } = ship.position;
        println!("{minutes:>7} {x:>8.0} {y:>8.0} {away:>8.0}");
        ship.velocity -= PUSH * ship.position / away;
        ship = ship.after(rate, 300.0);
    }
    let half = PI / rate;
    let DVec3 { x, y, .. } = start.velocity_to(DVec3::ZERO, rate, half);
    let minutes = half / 60.0;
    println!("one push: {x:.2} m/s forward, {y:.2} m/s up, {minutes:.0} min");
}
// ANCHOR_END: aim

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let mut flight = Flight::begin(&Installation::new(folder), SCENARIO)?;

    println!("The race");
    let revolutions = revolutions(&flight).ok_or("a way that is high enough")?;
    println!("\nwhat              forward, m    up, m      m/s    spent");
    report(&flight, "start");
    catch_up(&mut flight, revolutions);
    // Now as fast as the station.
    flight.burn(0.5, |flight| relative(flight).velocity.x > -0.1);
    report(&flight, "burned");

    // ANCHOR: last
    for (goal, minutes) in [(-500.0, 40.0), (-100.0, 10.0)] {
        approach(&mut flight, DVec3::X * goal, 60.0 * minutes);
        report(&flight, &format!("{minutes} minutes later"));
    }
    let velocity = relative(&flight).velocity;
    push(&mut flight, -velocity);
    report(&flight, "stopped");
    // ANCHOR_END: last

    println!("\nAlways toward the station");
    println!("minutes  forward       up     away");
    aim(rate(&flight));
    Ok(())
}
