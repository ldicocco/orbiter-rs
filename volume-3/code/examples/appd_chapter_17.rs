// harness: run tiles timeout=90
//! The answers to the exercises of Chapter 17.

use orbiter_core::dates::Date;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_sim::air::Terrain;
use volume_3::flight::Failure;
use volume_3::goal::Goal;
use volume_3::journey::{Journey, Log, Nature};

/// How the small thrusters push the glider down above the Moon, in m/s².
const DOWN: f64 = 5e3 / 17_189.0;

fn main() -> Result<(), Failure> {
    let folder = std::env::args()
        .nth(1)
        .ok_or("a folder with an installation")?;
    let orbiter = Installation::new(folder);

    println!("Exercise 1: with real engines");
    // ANCHOR: ratio
    for exhaust in [40.0_f64, 4.4, 3.0] {
        let ratio = (16.321 / exhaust).exp();
        println!(
            "  {exhaust:>4.1} km/s: {ratio:>6.1} times, {:>6.0} t",
            11.0 * ratio
        );
    }
    // ANCHOR_END: ratio

    println!("\nExercise 2: falling while braking");
    // ANCHOR: fall
    let gravity = 1.62;
    for time in [98.0_f64, 127.0] {
        let fall = gravity * time.powi(2) / 4.0;
        let sink = 2.0 / 3.0 * gravity * time;
        let [push, faster] = [DOWN * time.powi(2) / 2.0, DOWN * time];
        println!(
            "  {time:.0} s: {fall:.0} m and {push:.0} m, {sink:.0} m/s and {faster:.0} m/s"
        );
    }
    // ANCHOR_END: fall

    let journey = Journey {
        orbiter: &orbiter,
        start: Date::new(2027, 1, 16).at(0, 19, 14).mjd(),
        pad: ("Brighton Beach", 5),
        nature: Nature::default(),
        lowest: 15e3,
        share: 0.38,
    };
    let flight = journey.launch(&mut Log::default())?;
    let goal = Goal::find(flight.cockpit(), journey.pad.0, journey.pad.1)?;
    let world = flight.app.world();

    println!("\nExercise 3: lower and later");
    let relief = world.get::<Terrain>(goal.moon).ok_or("mountains")?;
    // The ship comes from the northeast. The way back from the pad is a great circle.
    let horizon = goal.pad.horizon();
    let from = (212.0_f64 - 180.0).to_radians();
    let back = DVec3::new(from.sin(), 0.0, from.cos());
    let highest = (0..500).map(|kilometer| {
        let angle = f64::from(kilometer) * 1e3 / goal.pad.radius;
        let up = DVec3::Y * angle.cos() + back * angle.sin();
        let place = Place::from(horizon.direction_to_parent(up) * goal.pad.radius);
        relief.0.height(place)
    });
    println!(
        "  the highest ground on the last 500 km: {:.0} m, the pad: {:.0} m",
        highest.fold(f64::NEG_INFINITY, f64::max),
        relief.0.height(goal.pad)
    );
    // ANCHOR: lower
    for (lowest, share) in [
        (15e3, 0.38),
        (10e3, 0.45),
        (5e3, 0.55),
        (3e3, 0.65),
        (0.0, 0.9),
    ] {
        let mut log = Log::default();
        let other = Journey {
            lowest,
            share,
            ..journey
        };
        let (flight, _) = other.fly_to_the_gate(&mut log)?;
        let last = log.0.len() - 1;
        println!(
            "  {:>2.0} km, {:.0} %: {:>4.0} m/s, at the gate {:.0} m high",
            lowest / 1e3,
            100.0 * share,
            log.change(last - 2, last),
            flight.around().place.radius - goal.pad.radius
        );
    }
    // ANCHOR_END: lower

    println!("\nExercise 4: mornings");
    // ANCHOR: mornings
    let plane = goal.plane(&flight, journey.start);
    let mut date = Date::new(2027, 1, 1).mjd();
    for _ in 0..6 {
        let morning = goal.morning(world, date, 10.0).ok_or("a morning")?;
        print!("  {}", Date::from_mjd(morning));
        for start in goal.windows(world, plane, morning - 3.6) {
            print!("   {}", Date::from_mjd(start));
        }
        println!();
        date = morning + 20.0;
    }
    // ANCHOR_END: mornings

    println!("\nExercise 5: a second");
    let arrival = journey.start + 2.9;
    let moon = goal.moon_at(world, arrival);
    let step = 7784.0 / 6574.5e3;
    let distance = moon.position.length();
    println!(
        "  {:.4}° on the orbit, {:.0} km at the Moon, which is {:.0} km away",
        f64::to_degrees(step),
        step * distance / 1e3,
        distance / 1e3
    );
    // The orbit after the burn: its energy and its area in every second.
    // ANCHOR: slant
    let mu = 3.986e14_f64;
    let (radius, speed) = (6371.0e3 + 250.7e3, 10_892.0_f64);
    let energy = speed.powi(2) / 2.0 - mu / radius;
    let forward = radius * speed / distance;
    let outward = (2.0 * (energy + mu / distance) - forward.powi(2)).sqrt();
    let across = outward.atan2(moon.velocity.length() - forward);
    // ANCHOR_END: slant
    println!(
        "  the ship: {outward:.0} m/s outward, {forward:.0} m/s forward, the Moon: {:.0} m/s",
        moon.velocity.length(),
    );
    let turn = 360.0 / 86_164.1;
    let shift = (step - f64::to_radians(turn)) * distance / 1e3;
    println!(
        "  the Earth turns by {turn:.4}°, so {shift:.0} km, seen at {:.0}°: {:.0} km",
        across.to_degrees(),
        shift * across.sin()
    );

    println!("\nExercise 6: the way back");
    // ANCHOR: back
    let mut mass = 16_291.0_f64;
    for (name, change) in [
        ("up to the orbit", 1880.0),
        ("away from the Moon", 914.0),
        ("corrections", 40.0),
        ("into an orbit of the Earth", 3151.0),
        ("out of it again", 100.0),
    ] {
        let after = mass * f64::exp(-change / 40e3);
        println!("  {name:<28}{change:>6.0} m/s{:>6.0} kg", mass - after);
        mass = after;
    }
    // ANCHOR_END: back
    println!("  {:.0} kg of fuel left", mass - 11_000.0);
    Ok(())
}
