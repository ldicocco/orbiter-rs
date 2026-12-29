// harness: run data
//! Chapter 12: a program that flies. It turns the plane of an orbit, climbs to another one,
//! and burns the same maneuver with a strong and with a weak engine.

use orbiter_core::autopilot::Direction;
use orbiter_core::files::Installation;
use orbiter_core::maneuvers::{Hohmann, sudden_turn};
use volume_2::flight::{Failure, Flight};
use volume_2::pilots::{self, next_node, plan};

const SCENARIO: &str = include_str!("../scenarios/to-the-station.scn");

/// Turns the plane of the orbit into that of the station, and prints how.
fn align(flight: &mut Flight) -> Option<()> {
    let before = plan(flight).tilt;
    let (side, burn) = next_node(flight)?;
    println!(
        "tilt {:.3}°, {side:?} node in {:.0} s, {:.1} m/s in {:.1} s",
        before.to_degrees(),
        burn.node.time,
        burn.cost,
        burn.length,
    );
    let [cost, time] = pilots::align(flight, (side, burn));
    let after = plan(flight).tilt.to_degrees();
    println!("burned {cost:.1} m/s in {time:.1} s, tilt {after:.3}°");
    let sudden = sudden_turn(burn.node.speed, before);
    println!("a sudden push would be {sudden:.1} m/s");
    Some(())
}

// ANCHOR: climb
/// Climbs to the altitude of the station with two burns.
fn climb(flight: &mut Flight) {
    const GOAL: f64 = 407e3;
    let radius = 6_371_010.0;
    let (state, mu) = flight.motion(flight.ship);
    let from = state.position.length();
    let planned = Hohmann::new(mu, from, radius + GOAL);
    let [first, second] = planned.burns;
    println!(
        "planned {first:.1} m/s, {second:.1} m/s, {:.0} s",
        planned.time
    );
    show(flight, "before");

    let high = |flight: &Flight| flight.orbit().apoapsis_distance().unwrap_or(0.0);
    let [first, _] = flight.burn(1.0, |flight| high(flight) >= radius + GOAL);
    show(flight, "first burn");
    let time = flight.orbit().time_to_apoapsis(0.0).unwrap_or(0.0);
    flight.wait(time - 1.0);
    let low = |flight: &Flight| flight.orbit().periapsis_distance();
    let [second, _] = flight.burn(1.0, |flight| low(flight) >= radius + GOAL - 1e3);
    show(flight, "second burn");
    println!("flown   {first:.1} m/s, {second:.1} m/s, {time:.0} s");
}
// ANCHOR_END: climb

fn show(flight: &Flight, name: &str) {
    let orbit = flight.orbit();
    let [low, high] = [Some(orbit.periapsis_distance()), orbit.apoapsis_distance()]
        .map(|distance| (distance.unwrap_or(f64::NAN) - 6_371_010.0) / 1e3);
    let speed = flight.motion(flight.ship).0.velocity.length();
    println!("{name:<12}{low:>7.1} km ×{high:>7.1} km {speed:>9.1} m/s");
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("Align");
    let mut flight = Flight::begin(&orbiter, SCENARIO)?;
    align(&mut flight).ok_or("a node")?;

    println!("\nClimb");
    flight.point(Direction::Prograde);
    flight.wait(60.0);
    climb(&mut flight);

    // ANCHOR: weak
    println!("\nWeak engines: up to 2000 km");
    println!("thrust      Δv     time   lost");
    let mut strong = 0.0;
    for thrust in [1.0, 0.1, 0.03, 0.01] {
        let mut flight = Flight::begin(&orbiter, SCENARIO)?;
        flight.point(Direction::Prograde);
        flight.wait(60.0);
        let [cost, time] = flight.burn(thrust, |flight| {
            flight.orbit().apoapsis_distance() >= Some(8_371_010.0)
        });
        if thrust == 1.0 {
            strong = cost;
        }
        let lost = cost - strong;
        println!(
            "{:>5.0}% {cost:>7.1} {time:>7.0}s {lost:>6.1}",
            thrust * 100.0
        );
    }
    // ANCHOR_END: weak
    Ok(())
}
