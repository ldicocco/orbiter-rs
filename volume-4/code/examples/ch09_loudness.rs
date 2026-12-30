// harness: run data timeout=300
//! Chapter 9: a Space Shuttle leaves its pad, and somebody listens from five kilometers
//! away.

use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::sound::{Fading, Puff, Sound, Trail, carried, decibels};
use orbiter_sim::air::Envelope;
use orbiter_sim::noises::{NoisePlugin, Noises};
use volume_3::flight::Failure;
use volume_4::launch::Launch;

fn main() -> Result<(), Failure> {
    /// The distance up to which engines are as loud as they can be, in meters.
    const FULL: f64 = 125.0;
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    const STEP: f64 = 0.02;
    // ANCHOR: ear
    let mut launch = Launch::new(&orbiter, STEP, |_| {})?;
    launch.flight.app.add_plugins(NoisePlugin);
    let pad = launch.flight.around().place;
    // To the north, along the ground.
    let latitude = pad.latitude + 5000.0 / pad.radius;
    let ear = DVec3::from(Place { latitude, ..pad });
    let mut trail = Trail::default();
    // ANCHOR_END: ear

    println!("            the shuttle now             what one hears of it");
    println!("  time  altitude  distance  Mach    from   pitch   nature  original");
    let mut before = DVec3::from(pad);
    let mut rows = (0..).map(|number| 10.0 * f64::from(number)).peekable();
    let mut first = None;
    while let Some(moment) = launch.next() {
        // ANCHOR: send
        let around = launch.flight.around();
        let position = DVec3::from(around.place);
        let velocity = (position - std::mem::replace(&mut before, position)) / STEP;
        let cockpit = launch.flight.cockpit();
        let earth = cockpit.center(cockpit.ship).ok_or("a planet")?;
        let Envelope(atmosphere) = cockpit.world.get(earth).ok_or("some air")?;
        let noises = cockpit.world.get::<Noises>(cockpit.ship);
        let mut engines = noises.into_iter().flat_map(|noises| &noises.lasting);
        let engines = engines.find(|(sound, _)| *sound == Sound::MainEngines);
        let volume = engines.map_or(0.0, |(_, volume)| *volume);
        if let Some(air) = around.air {
            trail.send(Puff {
                time: moment.time,
                position,
                velocity,
                speed: atmosphere.speed_of_sound(&air),
                content: volume * carried(air.pressure),
            });
        }
        // ANCHOR_END: send
        // ANCHOR: hear
        let heard = trail.hear(moment.time, ear, DVec3::ZERO);
        let heard = heard.filter(|heard| heard.puff.content > 0.0);
        if heard.is_some() {
            first.get_or_insert(moment.time);
        }
        if rows.next_if(|time| moment.time >= *time).is_none() {
            continue;
        }
        let words = heard.map_or("silence".to_owned(), |heard| {
            let loudness = [Fading::Nature, Fading::Square].map(|fading| {
                let volume = heard.puff.content * fading.at(heard.distance, FULL);
                if volume > 0.0 {
                    format!("{:5.1} dB", decibels(volume))
                } else {
                    "silence".to_owned()
                }
            });
            let [nature, original] = loudness;
            let Puff { time, .. } = heard.puff;
            format!(
                "{time:5.1} s   {:.2} {nature:>8} {original:>8}",
                heard.pitch
            )
        });
        // ANCHOR_END: hear
        println!(
            "{:4.0} s {:6.1} km {:6.1} km  {:4.2}  {words}",
            moment.time,
            around.altitude / 1e3,
            position.distance(ear) / 1e3,
            around.stream.mach,
        );
        // The last column ends long before the one of nature.
        if moment.time > 60.0 && words.contains("silence  silence") {
            break;
        }
    }
    let first = first.ok_or("a sound")?;
    println!("the first sound arrives after {first:.1} s");
    Ok(())
}
