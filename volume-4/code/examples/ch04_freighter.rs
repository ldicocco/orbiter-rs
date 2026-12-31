// harness: run data timeout=60
//! Chapter 4: where a freighter can lift its cargo, how fast the cargo lets it become, what
//! happens if the containers count where they hang, and how one of them comes down.

use std::f64::consts::PI;

use orbiter_core::atmosphere::Air;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::engine::{Engine, gain};
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::parachute::{Stage, sinking_speed};
use orbiter_core::ships::shuttle_a::{container, shuttle_a};
use orbiter_core::system::System;
use orbiter_core::vessel::{Design, Group};
use orbiter_sim::advance;
use orbiter_sim::air::Nearby;
use orbiter_sim::cargo::{put_in_place, switch_clamp};
use orbiter_sim::engines::put_lever;
use orbiter_sim::panels::Reading;
use orbiter_sim::parachutes::Canopies;
use orbiter_sim::pilot::Lever;
use volume_3::flight::{Failure, Flight};

/// The scenario with six containers above the sea.
const DROP: &str = "Scenarios/Shuttle-A/Shuttle-A Drop.scn";

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let ship = shuttle_a();
    let load = container().empty_mass;

    println!(
        "the ship has {:.1} t, and with full tanks",
        ship.empty_mass / 1e3
    );
    let full: f64 = ship.tanks.iter().map(|tank| tank.capacity).sum();
    let full = ship.empty_mass + full;
    println!(
        "{:.1} t. A container has {:.0} t.\n",
        full / 1e3,
        load / 1e3
    );
    lift(&orbiter, &ship, full, load)?;
    speed(&ship, full, load);
    turn(&ship);
    balance(&orbiter)?;
    fall(&orbiter)
}

/// The engines of a group.
fn engines(ship: &Design, group: Group) -> impl Iterator<Item = &Engine> {
    let members = ship.groups.iter().filter(move |(kind, _)| *kind == group);
    let members = members.flat_map(|(_, thrusters)| thrusters);
    members.map(|&thruster| &ship.thrusters[thruster].engine)
}

fn lift(
    orbiter: &Installation,
    ship: &Design,
    full: f64,
    load: f64,
) -> Result<(), Failure> {
    println!("how many containers it lifts from the ground, with full tanks");
    println!("             gravity    pressure   hover engines   and pods   with six");
    // ANCHOR: lift
    let force = |groups: &[Group], pressure| -> f64 {
        let engines = groups.iter().flat_map(|&group| engines(ship, group));
        engines
            .map(|engine| engine.force(1.0, pressure).length())
            .sum()
    };
    let system = System::read(orbiter, "Sol")?;
    for name in [
        "Earth", "Moon", "Mars", "Mercury", "Venus", "Ganymede", "Titan",
    ] {
        let body = &system.bodies[system.index(name).ok_or("a planet")?];
        let gravity = GRAVITATIONAL_CONSTANT * body.mass / body.radius.powi(2);
        let air = body.atmosphere().map(|air| air.on_the_ground());
        let pressure = air.map_or(0.0, |Air { pressure, .. }| pressure);
        let [alone, all] = [&[Group::Hover][..], &[Group::Hover, Group::Pods]]
            .map(|groups| force(groups, pressure));
        let count = |force: f64| ((force / gravity - full) / load).floor().min(6.0);
        // ANCHOR_END: lift
        let words = |force: f64| match count(force) {
            count if count < 0.0 => "it stays".to_owned(),
            count => format!("{count:.0}"),
        };
        println!(
            "  {name:<9}{gravity:>6.2} m/s²{:>8.1} kPa{:>13}{:>13}{:>8.2} g",
            pressure / 1e3,
            words(alone),
            words(all),
            all / (full + 6.0 * load) / gravity,
        );
    }
    Ok(())
}

fn speed(ship: &Design, full: f64, load: f64) {
    println!("\nwhat the same fuel is worth, in km/s");
    // ANCHOR: speed
    let engine = &ship.thrusters[0].engine;
    let fuel = ship.tanks[0].capacity;
    let gains = (0..=6).map(|count| {
        let mass = full + load * f64::from(count);
        gain(engine.exhaust_speed, mass, mass - fuel)
    });
    // ANCHOR_END: speed
    for (count, gain) in gains.enumerate() {
        print!("  {count}: {:.1}", gain / 1e3);
    }
    println!();
}

fn turn(ship: &Design) {
    println!("\nthe pods turn from \"hover\" to \"ahead\"");
    let pod = ship.pods[0];
    let force: f64 = engines(ship, Group::Pods).map(|engine| engine.thrust).sum();
    for part in 0..=3 {
        let angle = PI / 2.0 + PI / 6.0 * f64::from(part);
        let seconds = (angle - PI / 2.0) / pod.speed;
        println!(
            "  after {seconds:>3.1} s: {:>4.0}°, {:>3.0} kN up and {:>3.0} kN ahead",
            angle.to_degrees(),
            force * angle.sin() / 1e3,
            force * angle.cos().abs() / 1e3,
        );
    }
}

/// The scenario, for containers that count where they hang or do not.
fn balance(orbiter: &Installation) -> Result<(), Failure> {
    let begin = |has_air: bool| {
        let scenario = orbiter.read(DROP)?.text;
        Flight::begin_in(orbiter, &scenario, |system| {
            if has_air {
                system
            } else {
                system.without_air()
            }
        })
    };
    let mass = begin(true)?.mass();
    // ANCHOR: center
    // Where the center of the ship and its cargo is, and how the hover engines balance it.
    let ship = shuttle_a();
    let load = container().empty_mass;
    let hook = container().attachments[0].place;
    // A container hangs behind the hold, by the way from its hook to its middle.
    let places = ship.attachments.iter().map(|hold| hold.place.z - hook.z);
    let center = places.map(|place| place * load).sum::<f64>() / mass;
    let [front, back] = [2, 3].map(|engine| {
        let engine = &ship.thrusters[engine].engine;
        (engine.place.z - center).abs()
    });
    let level = back / front;
    // ANCHOR_END: center
    println!(
        "\nthe scenario \"Shuttle-A Drop\": {:.1} t, six containers",
        mass / 1e3
    );
    println!("their center is {:.2} m behind that of the ship", -center);
    println!("the nose, with the cargo in the center of the ship or in its place,");
    println!(
        "and without air for a front engine at 100 % and at {:.1} %",
        100.0 * level
    );
    println!(
        "  seconds   in the center   in its place      100 %     {:.1} %",
        100.0 * level
    );
    let mut flights = Vec::new();
    for (has_air, is_in_place, front) in [
        (true, false, 1.0),
        (true, true, 1.0),
        (false, true, 1.0),
        (false, true, level),
    ] {
        let mut flight = begin(has_air)?;
        let ship = flight.ship;
        // ANCHOR: honest
        let world = flight.app.world_mut();
        put_in_place(world, is_in_place);
        put_lever(world, ship, Lever::Hover, Some(0), front);
        // ANCHOR_END: honest
        if !has_air {
            put_lever(world, ship, Lever::Pods, None, 0.0);
        }
        flight.turn(|attitude| attitude.0.spin = DVec3::ZERO);
        flights.push(flight);
    }
    for second in 0..=4 {
        print!("  {second:>7}");
        for (flight, width) in flights.iter_mut().zip([15, 14, 10, 10]) {
            let pitch = flight.around().angles.pitch.to_degrees();
            print!("{pitch:>width$.1}°");
            flight.wait(1.0, 0.02);
        }
        println!();
    }
    Ok(())
}

/// Lets the first container go, and follows it.
fn fall(orbiter: &Installation) -> Result<(), Failure> {
    println!("\nthe container on the right side in front falls");
    println!("  seconds   altitude   sinks with   ½ϱv²        parachute");
    let mut flight = Flight::begin(orbiter, &orbiter.read(DROP)?.text)?;
    flight.wait(0.1, 0.02);
    // ANCHOR: drop
    let ship = flight.ship;
    let hold = flight.cockpit().holds(ship).next().ok_or("a hold")?;
    let load = flight.cockpit().load_at(hold).ok_or("a container")?;
    let before = flight.mass();
    if !switch_clamp(flight.app.world_mut(), ship, 0) {
        return Err("the clamps are locked".into());
    }
    let after = flight.mass();
    // ANCHOR_END: drop
    let open = flight.cockpit().read(Reading::Hold(0), 0);
    flight.ship = load;
    let stage = |flight: &Flight| {
        let canopies = flight.app.world().get::<Canopies>(load);
        canopies.map(|canopies| canopies.descent.stage)
    };
    let mut last = None;
    let mut ground = None;
    for step in 0..60_000 {
        let now = stage(&flight);
        let around = flight.around();
        if now != last || step % 3000 == 0 {
            let name = match now {
                Some(Stage::Folded) => "in the bag",
                Some(Stage::Small) => "the small one",
                Some(Stage::Large) => "the large one",
                _ => "gone",
            };
            println!(
                "  {:>7.1}{:>8.2} km{:>9.1} m/s{:>7.1} kPa   {name}",
                f64::from(step) * 0.02,
                around.altitude / 1e3,
                -around.velocity.y,
                around.stream.dynamic_pressure() / 1e3,
            );
            last = now;
        }
        if now == Some(Stage::Down) {
            break;
        }
        ground = Some((-around.velocity.y, around.stream.density));
        advance(flight.app.world_mut(), 0.02);
    }
    let (speed, density) = ground.ok_or("a fall")?;
    let balance = sinking_speed(20e3, 9.81, density, 0.025 * 2500.0);
    println!(
        "it arrives with {speed:.1} m/s, and weight and drag are equal at {balance:.1}"
    );
    println!(
        "the ship lost {:.0} t, and the button for this hold shows {open:.0}",
        (before - after) / 1e3
    );
    assert!(flight.app.world().get::<Nearby>(load).is_some());
    Ok(())
}
