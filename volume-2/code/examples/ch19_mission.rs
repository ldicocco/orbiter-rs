// harness: run data
//! Chapter 19: from a low orbit to a port of the Space Station, without a window. The
//! program flies three times: after the plan, after a mistake, and around an Earth with
//! a bulge.

use std::sync::Arc;

use orbiter_core::files::Installation;
use orbiter_core::harmonics::Harmonics;
use orbiter_sim::ships::Uneven;
use volume_2::flight::Failure;
use volume_2::mission::Mission;

/// Flies the mission, and prints its log.
fn report(title: &str, mut mission: Mission) -> Result<(), Failure> {
    let result = mission.fly();
    println!("{title}");
    println!(" time  event           forward       up     tilt      m/s   spent");
    for event in &mission.log {
        println!("{event}");
    }
    println!();
    result
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    // ANCHOR: flights
    report("The plan", Mission::begin(&orbiter)?)?;

    let mut mission = Mission::begin(&orbiter)?;
    mission.mistake = 20e3;
    report("The first burn aims 20 km too high", mission)?;

    let mut mission = Mission::begin(&orbiter)?;
    let earth = mission.flight.body("Earth").ok_or("the Earth")?;
    let mu = mission.flight.cockpit().mu(earth).ok_or("a mass")?;
    let bulge = Harmonics::zonal(6.378e6, mu, &[1.0826e-3]);
    let world = mission.flight.app.world_mut();
    world.entity_mut(earth).insert(Uneven(Arc::new(bulge)));
    report("The Earth has a bulge", mission)
    // ANCHOR_END: flights
}
