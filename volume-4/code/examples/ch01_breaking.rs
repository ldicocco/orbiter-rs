// harness: run data
//! Chapter 1: how likely it is that a wing breaks, why the frame rate must not matter,
//! and a dive that goes on for too long.

use std::f64::consts::PI;

use orbiter_core::attitude::Leveled;
use orbiter_core::damage::{Damage, chance};
use orbiter_core::dice::Dice;
use orbiter_core::files::Installation;
use orbiter_core::glam::DQuat;
use orbiter_core::ships::delta_glider;
use orbiter_core::surroundings::Surroundings;
use orbiter_core::vessel::Group;
use orbiter_sim::damage::{Failures, Fragile};
use volume_3::flight::{Failure, Start};

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let strength = delta_glider(true).strength.ok_or("wings that can break")?;
    println!("too much pressure");
    println!(
        "    ½ϱv²      per second   whole after 1 s    10 s     60 s   half after"
    );
    for pressure in [300.0, 305.0, 310.0, 330.0, 360.0, 400.0] {
        let rate = strength.danger(0.0, pressure * 1e3);
        let whole = |seconds| 100.0 * (1.0 - chance(rate, seconds));
        let half = if rate > 0.0 {
            format!("{:.1} s", 2f64.ln() / rate)
        } else {
            "never".into()
        };
        println!(
            "  {pressure:>4.0} kPa{rate:>12.2}{:>17.0} %{:>6.0} %{:>7.0} %{half:>13}",
            whole(1.0),
            whole(10.0),
            whole(60.0)
        );
    }

    println!("\n10,000 gliders for two seconds at 350 kPa: how many are broken");
    println!("  frames per second   1 − e^(−αΔt)   1 % in every frame");
    let rate = strength.danger(0.0, 350e3);
    // ANCHOR: frames
    for frames in [1, 10, 60, 144] {
        let broken = |risk: f64| {
            let mut dice = Dice(1);
            let breaks = |_: &u32| (0..2 * frames).any(|_| dice.hits(risk));
            (0..10_000).filter(breaks).count()
        };
        let [right, wrong] = [chance(rate, 1.0 / f64::from(frames)), 0.01].map(broken);
        println!("  {frames:>17}{right:>15}{wrong:>21}");
    }
    // ANCHOR_END: frames

    println!("\na pilot who stays at 10 km with all engines");
    println!(
        "    time   altitude   Mach      ½ϱv²   left wing   right   ailerons    bank"
    );
    let orbiter = Installation::new(folder);
    // ANCHOR: stay
    let mut flight = Start {
        class: "DG-S",
        altitude: LEVEL,
        speed: 900.0,
        ..Start::default()
    }
    .begin(&orbiter)?;
    flight.app.world_mut().resource_mut::<Failures>().is_on = true;
    flight.throttle(Group::Main, 1.0);
    flight.throttle(Group::Ramjet, 1.0);
    // ANCHOR_END: stay
    let mut last = Damage::default();
    let mut ticks = 0;
    flight.fly_as(44.0, |flight| {
        let around = flight.around();
        let damage = flight.app.world().get::<Fragile>(flight.ship)?.damage;
        if ticks % 50 == 0 || last != damage {
            row(f64::from(ticks) / 10.0, &around, damage);
        }
        last = damage;
        ticks += 1;
        // Up if it is too low, and down if it climbs.
        let wanted = (LEVEL - around.altitude) / 1e3 - 0.1 * around.velocity.y;
        (around.altitude > 1.5e3).then(|| {
            DQuat::from(Leveled {
                heading: PI / 2.0,
                pitch: wanted.clamp(-5.0, 5.0).to_radians(),
                bank: 0.0,
            })
        })
    });
    Ok(())
}

/// Where the ship shall stay, in meters.
const LEVEL: f64 = 10e3;

fn row(time: f64, around: &Surroundings, damage: Damage) {
    let [left, right] = damage.wings.map(|wing| 100.0 * wing);
    let there = damage
        .ailerons
        .map(|there| if there { "yes" } else { "no" });
    println!(
        "  {time:>4.1} s{:>8.1} km{:>7.2}{:>7.0} kPa{left:>10.0} %{right:>6.0} %\
         {:>7} {:<4}{:>6.0}°",
        around.altitude / 1e3,
        around.stream.mach,
        around.stream.dynamic_pressure() / 1e3,
        there[0],
        there[1],
        around.angles.bank.to_degrees().round() + 0.0
    );
}
