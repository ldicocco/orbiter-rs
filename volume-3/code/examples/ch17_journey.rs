// harness: run tiles timeout=120
//! Chapter 17: from the runway in Florida to a landing pad at Brighton Beach on the Moon,
//! planned backward and flown without a cut, and what happens if the world is a little
//! different.

use std::env::args;
use std::path::Path;
use std::{fs, thread};

use orbiter_core::constants::DAY;
use orbiter_core::dates::Date;
use orbiter_core::files::Installation;
use volume_3::flight::{Failure, Flight};
use volume_3::goal::Goal;
use volume_3::journey::{Journey, Log, Nature, Orders};
use volume_3::landing::{Gate, Model};
use volume_3::runway::Parked;

/// The mass of the Delta-glider without fuel, in kilograms.
const EMPTY: f64 = 11_000.0;

fn main() -> Result<(), Failure> {
    let folder = args().nth(1).ok_or("a folder with an installation")?;
    let orbiter = Installation::new(folder);

    // ANCHOR: plan
    // A rehearsal shows in which plane the climb ends.
    let rehearsal = Journey {
        orbiter: &orbiter,
        start: Date::new(2027, 1, 1).mjd(),
        pad: ("Brighton Beach", 5),
        nature: Nature::default(),
        lowest: 15e3,
        share: 0.38,
    };
    let flight = rehearsal.launch(&mut Log::default())?;
    let (base, number) = rehearsal.pad;
    let goal = Goal::find(flight.cockpit(), base, number)?;
    let plane = goal.plane(&flight, rehearsal.start);
    let world = flight.app.world();

    let morning = goal
        .morning(world, rehearsal.start, 10.0)
        .ok_or("a morning")?;
    // Three days for the way, and some turns around the Moon.
    let mut windows = goal.windows(world, plane, morning - 3.1);
    let start = windows.next().ok_or("a window")?;
    let journey = Journey { start, ..rehearsal };
    // ANCHOR_END: plan
    println!("the plan, backward");
    println!("  the Sun is 10° high    {}", Date::from_mjd(morning));
    for start in goal.windows(world, plane, morning - 4.1) {
        let sun = goal.sun(world, start + 3.03);
        println!(
            "  a way to the Moon      {}   the Sun {sun:.0}° high",
            Date::from_mjd(start)
        );
    }

    // ANCHOR: flight
    let mut log = Log::default();
    let (mut flight, orders) = journey.fly(&mut log)?;
    // ANCHOR_END: flight
    println!("\nthe log book");
    for entry in &log.0 {
        println!(
            "  {} {:<20}{:<6}{:>9.1} km{:>7.0} m/s{:>7.0} kg",
            elapsed(entry.date - start),
            entry.what,
            entry.body,
            entry.altitude / 1e3,
            entry.speed,
            entry.mass
        );
    }
    println!(
        "  {:.0} cm from the middle of the pad",
        100.0 * beside(&flight, &goal)
    );

    bill(&log);
    apollo(&log);
    shares(&journey)?;
    budget(&journey, orders, &goal)?;
    if let Some(folder) = args().nth(2) {
        let folder = Path::new(&folder);
        fs::write(folder.join("pad.scn"), flight.save()?)?;
        let (mut flight, _) = journey.fly_to_the_gate(&mut Log::default())?;
        fs::write(folder.join("gate.scn"), flight.save()?)?;
        let parked = Parked {
            date: start,
            ..Parked::default()
        };
        let mut flight = parked.begin(&orbiter)?;
        flight.take_off(150.0, 10.0);
        fs::write(folder.join("take-off.scn"), flight.save()?)?;
    }
    Ok(())
}

/// Days, hours, minutes and seconds.
fn elapsed(days: f64) -> String {
    let seconds = (days * DAY).round() as u32;
    let [minutes, hours] = [seconds / 60, seconds / 3600];
    format!(
        "{} {:02}:{:02}:{:02}",
        hours / 24,
        hours % 24,
        minutes % 60,
        seconds % 60
    )
}

/// How far a ship is from the middle of its pad, in meters.
fn beside(flight: &Flight, goal: &Goal) -> f64 {
    flight.around().place.course_to(goal.pad).angle * goal.pad.radius
}

/// Prints what each part of the way costs.
fn bill(log: &Log) {
    let find = |what: &str| log.0.iter().position(|entry| entry.what == what);
    println!("\nwhat it costs");
    let parts = [
        ("to the parking orbit", "brakes off", "parking orbit"),
        ("away from the Earth", "leaving the Earth", "engine off"),
        ("two corrections", "engine off", "corrected again"),
        (
            "into the lunar orbit",
            "braking at the Moon",
            "orbit of the Moon",
        ),
        ("down to 15 km", "orbit of the Moon", "on the way down"),
        ("braking", "braking", "at the gate"),
        ("to the pad", "at the gate", "on the pad"),
        ("all", "brakes off", "on the pad"),
    ];
    for (name, from, to) in parts {
        let Some((from, to)) = find(from).zip(find(to)) else {
            continue;
        };
        let change = log.change(from, to);
        let fuel = log.0[from].mass - log.0[to].mass;
        println!("  {name:<22}{change:>6.0} m/s{fuel:>6.0} kg");
    }
    if let [first, .., last] = &log.0[..] {
        let ratio = first.mass / last.mass;
        println!(
            "  {ratio:.3} times lighter, {:.0} kg of fuel left",
            last.mass - EMPTY
        );
    }
}

/// Compares the way with that of Apollo 11. Its numbers are those of NASA SP-4029, in feet
/// and nautical miles.
fn apollo(log: &Log) {
    const FOOT: f64 = 0.3048;
    const MILE: f64 = 1852.0;
    let line = |what: &str| log.0.iter().find(|entry| entry.what == what);
    let time = |from: &str, to: &str| {
        let ends = line(from).zip(line(to));
        ends.map_or(f64::NAN, |(from, to)| (to.date - from.date) * DAY)
    };
    let change = |from: &str, to: &str| {
        let find = |what: &str| log.0.iter().position(|entry| entry.what == what);
        find(from)
            .zip(find(to))
            .map_or(f64::NAN, |(from, to)| log.change(from, to))
    };
    let (Some(away), Some(low)) = (line("engine off"), line("braking")) else {
        return;
    };
    // Our speed at the height at which the engine of Apollo 11 was switched off.
    let [earth, height] = [6371.01e3, 180.581 * MILE];
    let mu = 3.986_004e14;
    let climb = 2.0 * mu * (1.0 / (earth + away.altitude) - 1.0 / (earth + height));
    let ours = (away.speed.powi(2) - climb).sqrt();
    println!("\ncompared with Apollo 11");
    for (name, apollo, ours, unit) in [
        ("leaves the Earth with", 35_545.6 * FOOT, ours, "m/s"),
        (
            "first correction",
            20.9 * FOOT,
            change("engine off", "corrected"),
            "m/s",
        ),
        (
            "into the lunar orbit",
            (2917.5 + 158.8) * FOOT,
            change("braking at the Moon", "orbit of the Moon"),
            "m/s",
        ),
        (
            "down to the lowest point",
            76.4 * FOOT,
            change("orbit of the Moon", "on the way down"),
            "m/s",
        ),
        ("before the braking", 5564.9 * FOOT, low.speed, "m/s"),
        (
            "at an altitude of",
            6.4 * MILE / 1e3,
            low.altitude / 1e3,
            "km",
        ),
        (
            "time until the landing",
            756.39,
            time("braking", "on the pad"),
            "s",
        ),
    ] {
        println!("  {name:<26}{apollo:>7.0}{ours:>8.0} {unit}");
    }
}

// ANCHOR: shares
/// Brakes above the Moon with several parts of the thrust.
fn shares(journey: &Journey) -> Result<(), Failure> {
    println!("\nbraking from 15 km with a part of the thrust, to a point 500 m high");
    let shares = [0.9, 0.7, 0.5, 0.4, 0.38, 0.3, 0.2];
    let flights = at_once(shares.map(|share| {
        move || {
            let mut log = Log::default();
            let other = Journey { share, ..*journey };
            let (flight, _) = other.fly_to_the_gate(&mut log)?;
            let goal = Goal::find(flight.cockpit(), other.pad.0, other.pad.1)?;
            let around = flight.around();
            Ok([
                (log.0[log.0.len() - 1].date - log.0[log.0.len() - 2].date) * DAY,
                around.place.radius - goal.pad.radius,
                -around.velocity.y,
                log.change(log.0.len() - 2, log.0.len() - 1),
            ])
        }
    }));
    // ANCHOR_END: shares
    // The same as a point with the engines of the glider.
    let point = Model {
        gravity: 1.62,
        radius: 1735.6e3,
        engines: [3.2e5, 1.825e5, 5e3].map(|thrust| thrust / 17_189.0),
    };
    println!("  share     time     height   sinks with     fuel for   as a point");
    for (share, flight) in shares.into_iter().zip(flights) {
        let [time, height, sink, change] = flight?;
        let path = point.brake(Gate::default(), 17.5e3, share);
        let (way, velocity) = path.last().ok_or("a path")?;
        println!(
            "  {:>4.0} %{time:>7.0} s{height:>9.0} m{sink:>9.0} m/s{change:>9.0} m/s\
             {:>8.0} m{:>5.0} m/s",
            100.0 * share,
            way.height,
            -velocity.y
        );
    }
    Ok(())
}

// ANCHOR: budget
/// Flies the same way in worlds that are a little different: once with the orders of the
/// first flight, and once with open eyes.
fn budget(journey: &Journey, orders: Orders, goal: &Goal) -> Result<(), Failure> {
    let same = Nature::default();
    let trials = [
        ("the same again", same, 0.0),
        ("steps of 10 s", Nature { step: 10.0, ..same }, 0.0),
        (
            "steps of 120 s",
            Nature {
                step: 120.0,
                ..same
            },
            0.0,
        ),
        ("no calm before a burn", Nature { calm: 0.0, ..same }, 0.0),
        (
            "another model of the air",
            Nature {
                air: "EarthAtm2006",
                ..same
            },
            0.0,
        ),
        (
            "lumps in Earth and Moon",
            Nature {
                has_lumps: true,
                ..same
            },
            0.0,
        ),
        ("a second late", same, 1.0),
        ("a minute late", same, 60.0),
    ];
    let flights = at_once(trials.map(|(_, nature, late)| {
        move || {
            let start = journey.start + late / DAY;
            let other = Journey {
                nature,
                start,
                ..*journey
            };
            let blind = other.blind(orders)?;
            let mut log = Log::default();
            let (flight, _) = other.fly(&mut log)?;
            Ok((blind, log, beside(&flight, goal)))
        }
    }));
    // ANCHOR_END: budget
    println!("\nthe same flight in other worlds");
    println!("                            by the clock        with open eyes");
    println!(
        "                            nose    misses      first       fuel   from the"
    );
    println!(
        "                            behind  its goal    correction  left   middle"
    );
    for ((name, ..), flight) in trials.into_iter().zip(flights) {
        let (blind, log, beside) = flight?;
        let find = |what: &str| log.0.iter().position(|entry| entry.what == what);
        let push = find("engine off").zip(find("corrected"));
        let push = push.map_or(f64::NAN, |(from, to)| log.change(from, to));
        let fuel = log.0.last().map_or(f64::NAN, |last| last.mass - EMPTY);
        println!(
            "  {name:<25}{:>6.1}°{:>8.0} km{push:>9.1} m/s{fuel:>7.0} kg{:>6.0} cm",
            blind.lag.to_degrees(),
            blind.miss / 1e3,
            100.0 * beside
        );
    }
    Ok(())
}

// ANCHOR: at_once
/// Lets every flight have a thread of its own. A failure becomes a text, because the errors
/// of other libraries may not leave their thread.
fn at_once<T: Send, const N: usize>(
    flights: [impl FnOnce() -> Result<T, Failure> + Send; N],
) -> [Result<T, String>; N] {
    thread::scope(|scope| {
        let flights = flights.map(|flight| {
            scope.spawn(move || flight().map_err(|failure| failure.to_string()))
        });
        flights.map(|flight| flight.join().expect("no flight panics"))
    })
}
// ANCHOR_END: at_once
