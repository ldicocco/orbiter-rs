// harness: run data timeout=300 last-digits=2-3,27-28
//! Answers to the exercises of Volume 4, Chapter 5.

use orbiter_core::ascent::{booster, inclination};
use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::ships::atlantis::{self, MOTOR};
use orbiter_sim::stack::Stage;
use volume_3::flight::Failure;
use volume_4::arm::{hand, search};
use volume_4::launch::{Launch, Moment};

/// The thrust of the three main engines in a vacuum, in newtons, and what they burn in a
/// second, in kilograms.
const MAIN: [f64; 2] = [3.0 * 2_170_732.15, 1466.0];

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let short = climb(&orbiter, 0.05)?;
    let long = climb(&orbiter, 0.1)?;

    println!("1. where the acceleration goes");
    let felt: f64 = short.moments.iter().map(|now| now.felt * 0.05).sum();
    let [before, after] = short.speeds;
    println!("   the crew feels {felt:.0} m/s in all");
    println!("   the speed grows from {before:.0} to {after:.0} m/s");
    println!("   lost: {:.0} m/s", felt - (after - before));

    println!("\n2. to the space station");
    let [latitude, wanted] = [28.6, 51.6_f64].map(f64::to_radians);
    let speeds = [7697.0, 408.0];
    // The inclination grows from east to north.
    let mut range = [0.0, 90.0_f64].map(f64::to_radians);
    for _ in 0..50 {
        let middle = (range[0] + range[1]) / 2.0;
        let is_too_steep = inclination(latitude, middle, speeds) > wanted;
        range[usize::from(!is_too_steep)] = middle;
    }
    let simple = (wanted.cos() / latitude.cos()).asin();
    println!(
        "   azimuth {:.1}°, and {:.1}° on a planet that does not turn",
        range[0].to_degrees(),
        simple.to_degrees()
    );
    let missed = inclination(latitude, simple, speeds);
    println!(
        "   with this one, the orbit has {:.1}°",
        missed.to_degrees()
    );

    println!("\n3. when the boosters become a burden");
    burden();

    println!("\n4. without the limit");
    let mass = |time| {
        let mut moments = short.moments.iter();
        moments
            .find(|now| now.time >= time)
            .map_or(0.0, |now| now.mass)
    };
    let end = short.moments.iter().rev().find(|now| now.level > 0.0);
    let end = end.ok_or("a flight")?;
    println!(
        "   at the end, {:.0} t and {:.1} g",
        end.mass / 1e3,
        MAIN[0] / end.mass / STANDARD_GRAVITY
    );
    let time = (mass(440.0) - end.mass) / MAIN[1];
    println!(
        "   from 440 s on, the engines run {time:.0} s and not {:.0} s",
        end.time - 440.0
    );

    println!("\n5. how much the direction of the hand counts");
    println!("   per radian   away    aside");
    let handle = DVec3::new(0.0, 0.9, 0.1);
    for per_radian in [0.0, 0.5, 1.0, 2.0, 4.0, 8.0] {
        let hand = hand(&search(handle, per_radian).joints);
        println!(
            "   {per_radian:>6.1} m {:>6.0} mm {:>6.1}°",
            1000.0 * hand.place.distance(handle),
            hand.direction.angle_between(DVec3::NEG_Y).to_degrees()
        );
    }

    println!("\n6. longer steps");
    for (step, climb) in [(0.1, long), (0.05, short)] {
        let Some(end) = climb.moments.last() else {
            continue;
        };
        let [low, high] = end.heights.map(|height| height / 1e3);
        println!(
            "   {step:.2} s: {low:.0} × {high:.0} km, from {:.1} km with {:.0} m/s",
            end.altitude / 1e3,
            climb.speeds[1]
        );
    }
    Ok(())
}

/// A flight until the tank leaves.
struct Climb {
    moments: Vec<Moment>,
    /// The speed on the pad and at the end, as seen from a center that does not turn.
    speeds: [f64; 2],
}

fn climb(orbiter: &Installation, step: f64) -> Result<Climb, Failure> {
    let mut launch = Launch::new(orbiter, step, |_| ())?;
    let speed = |launch: &Launch| launch.flight.motion().0.velocity.length();
    let before = speed(&launch);
    let moments = launch.by_ref();
    let moments = moments.take_while(|now| now.stage < Stage::Orbit);
    let moments = moments.filter(|now| now.time > 0.0).collect();
    Ok(Climb {
        moments,
        speeds: [before, speed(&launch)],
    })
}

// ANCHOR: burden
/// Compares what a booster could do alone with what the others can do without it.
fn burden() {
    const STEP: f64 = 0.1;
    let [orbiter, tank, solid] =
        [atlantis::orbiter(), atlantis::tank(), atlantis::booster()];
    let full = |ship: &orbiter_core::vessel::Design| {
        let fuel: f64 = ship.tanks.iter().map(|tank| tank.capacity).sum();
        ship.empty_mass + fuel
    };
    let engine = solid.thrusters[MOTOR].engine;
    let mut own = full(&solid);
    let others = full(&orbiter) + full(&tank);
    let times = (0..1260).map(|number| STEP * (f64::from(number) + 0.5));
    let mut pulls = times.map(|time| {
        let thrust = engine.thrust * booster(time);
        own -= thrust / engine.exhaust_speed * STEP;
        [time, thrust / own, MAIN[0] / (others - MAIN[1] * time)]
    });
    if let Some([time, alone, rest]) = pulls.find(|[_, alone, rest]| alone < rest) {
        println!(
            "   after {time:.0} s: {alone:.1} m/s² alone, {rest:.1} m/s² without it"
        );
    }
}
// ANCHOR_END: burden
