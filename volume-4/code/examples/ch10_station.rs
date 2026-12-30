// harness: run data
//! Chapter 10: a station that is nothing but a file. It turns, and somebody in it lets a
//! ball fall.

use std::error::Error;
use std::f64::consts::TAU;

use orbiter_core::config::Config;
use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::scenario::Notes;
use orbiter_sim::trial::Trial;
use orbiter_sim::turning::Attitude;
use orbiter_sim::vessels::Hull;

// ANCHOR: fall
/// A ball that somebody lets go in a wheel, at a height above the rim.
struct Fall {
    /// How long it flies, in seconds.
    time: f64,
    /// How far beside the place below the hand it lands, in meters along the rim.
    aside: f64,
}

impl Fall {
    fn new(radius: f64, rate: f64, height: f64) -> Self {
        // Nothing pulls the ball. It goes straight on, as fast as the hand has moved.
        let start = radius - height;
        let way = (radius.powi(2) - start.powi(2)).sqrt();
        let time = way / (rate * start);
        // The angle to the place where it lands, and that by which the floor has turned.
        let ball = (start / radius).acos();
        let floor = rate * time;
        Self {
            time,
            aside: radius * (floor - ball),
        }
    }
}
// ANCHOR_END: fall

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    // What the file says about itself.
    let orbiter = Installation::new(&folder);
    let file = orbiter.read("Config/Vessels/Wheel.cfg")?;
    let config = Config::parse(&file.text);
    let promised = config.number("ZrotFreq")?.ok_or("a frequency")? * TAU;

    // ANCHOR: station
    // The station as the scenarios have it.
    let mut notes = Notes::default();
    notes.set("VROT", "0 0 10");
    let mut trial = Trial::new(|_| (), &folder, "Wheel", notes)?;
    let radius = trial.part::<Hull>().size;
    let rate = trial.part::<Attitude>().0.spin.z.abs();
    // ANCHOR_END: station
    println!("a wheel with a radius of {radius} m");
    for (name, rate) in [("the file", promised), ("a scenario", rate)] {
        println!(
            "{name:>10}: once in {:4.1} s, {:.2} g at the rim",
            TAU / rate,
            rate.powi(2) * radius / STANDARD_GRAVITY
        );
    }

    println!("\nheight    time   aside");
    for height in [1.5, 10.0, 100.0] {
        let Fall { time, aside } = Fall::new(radius, rate, height);
        println!("{height:4} m {time:5.2} s {aside:5.1} m");
    }

    // ANCHOR: crew
    // The longest of these falls again, in the simulation. The ball flies straight on, and
    // the attitude of the station says where the crew sees it. The axes are left-handed, so
    // that a point of a turning body moves with r × w, and not with w × r.
    let hand = DVec3::new(0.0, -150.0, 0.0);
    let throw = hand.cross(trial.part::<Attitude>().0.spin);
    let fall = Fall::new(radius, rate, 100.0);
    println!("\ntime      x       y   from the center");
    for tenth in 0..=10 {
        let time = fall.time * f64::from(tenth) / 10.0;
        let ball = hand + throw * time;
        let seen = trial.part::<Attitude>().0.attitude.inverse() * ball;
        let distance = seen.length();
        println!("{time:4.1} {:7.1} {:7.1} {distance:7.1}", seen.x, seen.y);
        trial.fly(10, fall.time / 100.0);
    }
    // ANCHOR_END: crew
    Ok(())
}
