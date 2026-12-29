// harness: run data
//! Chapter 14: a program that docks a Delta-glider to the station, and what a port catches.

use orbiter_core::docking::{Approach, Capture};
use orbiter_core::files::Installation;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_sim::composites::lead_of;
use orbiter_sim::docking::{DockingRules, undock_first};
use volume_2::flight::{Failure, Flight};
use volume_2::pilots::dock;

const SCENARIO: &str = include_str!("../scenarios/near-the-station.scn");
// ANCHOR: radios
/// Prints what the receivers of the ship hear.
fn listen(flight: &Flight) {
    let cockpit = flight.cockpit();
    for (number, &channel) in (1..).zip(cockpit.receivers()) {
        let heard = cockpit.signal(channel);
        let name = heard.map_or("-".to_owned(), |signal| signal.sender.name(cockpit));
        println!("NAV{number}  {channel} MHz  {name}");
    }
}
// ANCHOR_END: radios

/// The six errors, and how fast the ship moves.
fn report(time: f64, approach: &Approach) {
    let Approach {
        offset,
        velocity,
        aim,
        roll,
        ..
    } = *approach;
    println!(
        "{time:>5.0} {:>8.2} {:>7.2} {:>7.2} {:>7.1} {:>7.1} {:>7.1} {:>7.3} {:>7.3}",
        approach.distance(),
        offset.x,
        offset.y,
        aim.x.to_degrees(),
        aim.y.to_degrees(),
        roll.to_degrees(),
        velocity.z,
        velocity.truncate().length(),
    );
}

// ANCHOR: rules
/// How many of a thousand ships that fly straight through a port are caught, by the rule of
/// the original and by those of the port. They all have the same speed, and somebody looks
/// after every step.
fn count_caught(speed: f64, step: f64) -> [u32; 3] {
    let far = 2.0 * speed * step + 1.0;
    let mut caught = [0; 3];
    for ship in 0..1000 {
        // They begin at different places, and so the steps end at different places.
        let mut way = far + speed * step * f64::from(ship) / 1000.0;
        // The original must see a ship in reach twice: while it comes, and when it leaves.
        let mut was_seen = false;
        let mut holds = [false; 3];
        while way > -far {
            let approach = Approach {
                way: DVec3::Z * way,
                offset: DVec2::ZERO,
                velocity: DVec3::Z * speed,
                aim: DVec2::ZERO,
                roll: 0.0,
                spin: DVec3::ZERO,
            };
            let is_near = approach.distance() < Capture::REACH;
            holds[0] |= is_near && was_seen && way < 0.0;
            holds[1] |= Capture::Forgiving.holds(&approach, step);
            holds[2] |= Capture::Strict.holds(&approach, step);
            was_seen |= is_near;
            way -= speed * step;
        }
        for (count, holds) in caught.iter_mut().zip(holds) {
            *count += u32::from(holds);
        }
    }
    caught
}
// ANCHOR_END: rules

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let mut flight = Flight::begin(&Installation::new(folder), SCENARIO)?;
    listen(&flight);

    println!(
        "\n    s        m   right      up   right      up    roll   ahead sideways"
    );
    // Only a good pilot can dock.
    let world = flight.app.world_mut();
    world.insert_resource(DockingRules(Capture::Strict));
    let fuel = flight.mass();
    // One line each minute, and one at the end.
    let (mut next, mut last) = (0.0, None);
    dock(&mut flight, |time, approach| {
        if time > next - 0.01 {
            report(time, approach);
            next += 60.0;
        }
        last = Some((time, *approach));
    })?;
    if let Some((time, approach)) = last {
        report(time, &approach);
    }
    println!("docked, with {:.1} kg of fuel", fuel - flight.mass());

    // ANCHOR: undock
    let world = flight.app.world_mut();
    let station = flight.station;
    println!(
        "the station leads: {}",
        lead_of(world, flight.ship) == station
    );
    undock_first(world, flight.ship);
    let cockpit = flight.cockpit();
    let apart = cockpit.motion(flight.ship, station).ok_or("two ships")?;
    println!("undocked: {:.2} m/s apart", apart.velocity.length());
    // ANCHOR_END: undock

    println!("\n  m/s  step, s  original  forgiving  strict");
    for (speed, step) in [
        (0.05, 0.02),
        (0.05, 2.0),
        (0.05, 200.0),
        (5.0, 0.02),
        (5.0, 0.15),
        (5.0, 2.0),
    ] {
        let [original, forgiving, strict] = count_caught(speed, step);
        println!("{speed:>5} {step:>8} {original:>9} {forgiving:>10} {strict:>7}");
    }
    Ok(())
}
