// harness: run data timeout=300 last-digits=10-48,55-75
//! Chapter 5: a Space Shuttle flies from its pad into a round orbit.

use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::files::Installation;
use orbiter_sim::composites::{company_of, lead_of};
use orbiter_sim::engines::parts_with;
use orbiter_sim::stack::Stage;
use orbiter_sim::vessels::Tank;
use volume_3::flight::Failure;
use volume_4::launch::{Launch, Moment};

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    // ANCHOR: launch
    // Fifty steps in a second.
    let mut launch = Launch::new(&orbiter, 0.02, |pilot| {
        pilot.altitude = 350e3;
        pilot.makes_round = true;
    })?;
    // ANCHOR_END: launch
    weigh(&launch);

    println!("\nthe ascent");
    println!(
        "  time  altitude    speed     mass  engines   felt  pitch   tilt      orbit"
    );
    // ANCHOR: log
    let mut news = Vec::new();
    let mut curve = Vec::new();
    let mut last: Option<Moment> = None;
    // One second, then 20, 40 and so on up to 500, and after that every five minutes.
    let climb = (1..=25).map(|number| 20.0 * f64::from(number));
    let coast = (1..).map(|number| 500.0 + 300.0 * f64::from(number));
    let mut times = [1.0].into_iter().chain(climb).chain(coast).peekable();
    for now in &mut launch {
        if let Some(last) = last.filter(|last| last.stage != now.stage) {
            news.push(last);
        }
        if times.next_if(|time| now.time >= *time).is_some() {
            print_row(&now);
        }
        // Every five seconds, for the figures.
        if now.stage < Stage::Orbit && now.time >= 5.0 * curve.len() as f64 {
            curve.push(now);
        }
        last = Some(now);
    }
    // ANCHOR_END: log
    if let Some(end) = last {
        print_row(&end);
    }

    println!("\nthe last moment of each stage");
    for moment in &news {
        println!(
            "  {:<14} {:>6.1} s {:>6.1} km {:>7.0} m/s {:>7.1} t",
            moment.stage.to_string(),
            moment.time,
            moment.altitude / 1e3,
            moment.speed,
            moment.mass / 1e3,
        );
    }

    let log = launch.shuttle().log;
    let since = |event: Option<f64>| Some(event? - log.liftoff?);
    let events = [
        ("the main engines stop", since(log.cutoff)),
        ("the small engines start", since(log.round[0])),
        ("the small engines stop", since(log.round[1])),
    ];
    for (event, time) in events {
        println!("  {event:<24} {:>7.1} s", time.unwrap_or(f64::NAN));
    }
    let inclination = launch.inclination().unwrap_or(f64::NAN);
    println!("  the angle between the orbit and the equator is {inclination:.2}°");
    weigh(&launch);

    println!("\nseconds, kilometers, and what the crew feels in g");
    for row in curve.chunks(5) {
        let words = row.iter().map(|now| {
            let felt = now.felt / STANDARD_GRAVITY;
            format!("{:3.0} {:5.1} {felt:.2}", now.time, now.altitude / 1e3)
        });
        println!("  {}", words.collect::<Vec<_>>().join("   "));
    }
    Ok(())
}

/// Everything that flies together, and what is in its tanks.
fn weigh(launch: &Launch) {
    let world = launch.flight.app.world();
    let cockpit = launch.flight.cockpit();
    println!("{:<14} {:>9} {:>11}", "", "empty", "propellant");
    let ships = company_of(world, lead_of(world, cockpit.ship));
    let mut sum = [0.0; 2];
    for ship in ships {
        let tanks = parts_with::<Tank>(world, ship).into_iter();
        let propellant: f64 = tanks
            .filter_map(|tank| Some(world.get::<Tank>(tank)?.contents))
            .sum();
        let empty = cockpit.mass(ship).unwrap_or_default() - propellant;
        sum = [sum[0] + empty, sum[1] + propellant];
        print_masses(cockpit.name(ship), [empty, propellant]);
    }
    print_masses("together", sum);
}

fn print_masses(name: &str, [empty, propellant]: [f64; 2]) {
    println!(
        "{name:<14} {:>7.1} t {:>9.1} t",
        empty / 1e3,
        propellant / 1e3
    );
}

fn print_row(moment: &Moment) {
    let [low, high] = moment.heights.map(|height| height / 1e3);
    // Only the main engines turn.
    let tilt = if moment.stage < Stage::Orbit && moment.level > 0.0 {
        format!("{:.1}°", moment.tilt)
    } else {
        String::new()
    };
    println!(
        "{:>5.0} s {:>6.1} km {:>5.0} m/s {:>6.0} t {:>6.0}% {:>5.2} g {:>5.1}° {tilt:>6} \
         {low:>6.0} ×{high:>4.0} km",
        moment.time,
        moment.altitude / 1e3,
        moment.speed,
        moment.mass / 1e3,
        100.0 * moment.level,
        moment.felt / STANDARD_GRAVITY,
        moment.pitch,
    );
}
