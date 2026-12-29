// harness: run data timeout=180
//! Appendix E: answers to the exercises of Chapter 19.

use std::f64::consts::{PI, TAU};

use orbiter_core::files::Installation;
use orbiter_core::maneuvers::{Hohmann, sudden_turn};
use volume_2::flight::Failure;
use volume_2::mission::Mission;

/// The gravitational parameter of the Earth, in m³/s².
const MU: f64 = 3.986_004e14;
/// Its radius, in meters.
const RADIUS: f64 = 6.371e6;
/// The circle of the ship, and that of the station.
const CIRCLES: [f64; 2] = [RADIUS + 200e3, RADIUS + 404e3];

/// How fast something goes around on an orbit with this semi-major axis, in radians per
/// second.
fn rate(axis: f64) -> f64 {
    (MU / axis.powi(3)).sqrt()
}

// ANCHOR: waiting
/// How long the ship waits in the low orbit, or in the ellipse between both orbits.
fn waiting() {
    let [low, high] = CIRCLES;
    let climb = Hohmann::new(MU, low, high);
    // While the ship climbs, the station goes on.
    let lead = PI - rate(high) * climb.time;
    println!("leaves {:.1}° behind", lead.to_degrees());
    let ellipse = f64::midpoint(low, high);
    // After a whole revolution of the ship, the station is not where it was.
    let gain = TAU - rate(high) * TAU / rate(ellipse);
    println!("degrees  circle, h  revolutions of the ellipse");
    for behind in [10.0, 60.0, 180.0, 350.0] {
        let rest = f64::to_radians(behind) - lead;
        let hours = rest / (rate(low) - rate(high)) / 3600.0;
        println!("{behind:>7} {hours:>10.1} {:>10.1}", rest / gain);
    }
}
// ANCHOR_END: waiting

// ANCHOR: combined
/// The plane and the height, one after the other and with one burn.
fn combined() {
    let [low, high] = CIRCLES;
    let climb = Hohmann::new(MU, low, high);
    let circle = (MU / high).sqrt();
    let before = circle - climb.burns[1];
    let tilt = f64::to_radians(0.7);
    let early = sudden_turn((MU / low).sqrt(), tilt);
    // The third side of a triangle with these two speeds.
    let both =
        (before - circle).hypot(2.0 * (before * circle).sqrt() * (tilt / 2.0).sin());
    println!(
        "plane {early:.1} m/s, second burn {:.1} m/s",
        climb.burns[1]
    );
    println!("both at once {both:.1} m/s");
}
// ANCHOR_END: combined

// ANCHOR: mistakes
/// The same mission, after first burns that aim too low or too high.
fn mistakes(orbiter: &Installation) -> Result<(), Failure> {
    println!("aims, km  burns   time, h    m/s");
    for mistake in [-40, -20, -10, 0, 10, 20, 40, 100] {
        let mut mission = Mission::begin(orbiter)?;
        mission.mistake = 1e3 * f64::from(mistake);
        mission.fly()?;
        let burns = mission
            .log
            .iter()
            .filter(|event| event.what.ends_with("burn"));
        let end = mission.log.last().ok_or("an end")?;
        println!(
            "{mistake:>8} {:>6} {:>9.1} {:>6.0}",
            burns.count(),
            end.time / 3600.0,
            end.spent,
        );
    }
    Ok(())
}
// ANCHOR_END: mistakes

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    waiting();
    println!();
    combined();
    println!();
    mistakes(&Installation::new(folder))
}
