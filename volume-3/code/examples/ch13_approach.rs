// harness: run tiles timeout=90
//! A glider comes home: from the end of its entry to a runway, without engines.

use orbiter_core::base::{Base, Object};
use orbiter_core::files::Installation;
use orbiter_core::radio::Channel;
use volume_3::approach::{Approach, Phase, STEEP};
use volume_3::flight::{Failure, Flight, Start};

fn main() -> Result<(), Failure> {
    let folder = std::env::args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);

    // ANCHOR: start
    // Where the entry of Chapter 6 ends, southwest of the runway.
    let start = Start {
        place: [-81.26, 27.94],
        altitude: 26e3,
        heading: 20.0,
        speed: 750.0,
        attack: 11.0,
        notes: "TRIM 1\nPRPLEVEL 0:0.1 1:1",
        ..Start::default()
    };
    let mut flight = start.begin(&orbiter)?;
    let runways = flight.stations(Channel::nearest(134.2));
    let mut approach = Approach::choose(&flight, &runways).ok_or("a runway")?;
    // ANCHOR_END: start
    println!(
        "a glider of {:.0} kg, to the runway with the course {:.0}°, with a curve to the {:?}",
        flight.mass(),
        approach.course.to_degrees(),
        approach.side
    );
    let papi = {
        let base = orbiter.read("Config/Earth/Base/Canaveral.cfg")?;
        let base = Base::read(&base.text)?;
        let lights = base.objects.into_iter().find_map(|object| match object {
            Object::RunwayLights(lights) => lights.papi,
            _ => None,
        });
        lights.ok_or("lamps for the glide slope")?
    };

    // ANCHOR: tell
    println!(
        "  time       ahead     aside    height     speed  brakes    side   slope  lamps"
    );
    let mut last = None;
    let mut ticks = 0u32;
    approach.land(&mut flight, |approach, flight| {
        let every = match approach.phase {
            Phase::Curve => 300,
            Phase::Glide => 200,
            Phase::Flare => 10,
            Phase::Roll => 100,
        };
        let is_new = last.replace(approach.phase) != Some(approach.phase);
        if is_new {
            println!("  {:?}", approach.phase);
        }
        if is_new || ticks.is_multiple_of(every) {
            let around = flight.around();
            let spot = approach.spot(flight);
            let fix = approach.fix(flight);
            let side = fix.deviation(approach.course).to_degrees();
            let slope = fix.slope(approach.course, around.height()).to_degrees();
            let to_lamps = spot.ahead - STEEP[0];
            let whites = papi.whites(around.height().atan2(to_lamps.abs()));
            let mut line = format!(
                "{:>4.0} s{:>9.2} km{:>8.0} m{:>8.0} m{:>6.0} m/s{:>6.0} %",
                f64::from(ticks) / 10.0,
                spot.ahead / 1e3,
                spot.aside,
                around.height(),
                around.speed(),
                100.0 * flight.air_brakes(),
            );
            if approach.phase != Phase::Curve && spot.ahead > 100.0 {
                line += &format!("{side:>+7.1}°{:>+7.1}°", slope - 4.0);
                if to_lamps > 0.0 {
                    let colors = ["R".repeat(4 - whites), "W".repeat(whites)].concat();
                    line += &format!("  {colors}");
                }
            }
            println!("{line}");
        }
        ticks += 1;
    });
    // ANCHOR_END: tell

    // ANCHOR: others
    println!("\nother ways home");
    println!(
        "  comes from          mass   course   curve     touches at   sinks   stands at"
    );
    for (place, heading) in [
        ([-81.6, 28.6], 90.0),
        ([-80.7, 29.4], 180.0),
        ([-79.8, 28.6], 270.0),
        ([-81.25, 29.2], 130.0),
    ] {
        for notes in ["TRIM 1\nPRPLEVEL 0:0.1 1:1", "TRIM 1"] {
            let flight = Start {
                place,
                heading,
                notes,
                ..start
            };
            tell(flight.begin(&orbiter)?, place)?;
        }
    }
    // ANCHOR_END: others
    Ok(())
}

/// Lands, and says in one line how it was.
fn tell(mut flight: Flight, place: [f64; 2]) -> Result<(), Failure> {
    let runways = flight.stations(Channel::nearest(134.2));
    let mut approach = Approach::choose(&flight, &runways).ok_or("a runway")?;
    let mass = flight.mass();
    let mut touch = None;
    let mut sink = 0.0;
    approach.land(&mut flight, |approach, flight| match approach.phase {
        Phase::Roll => {
            touch.get_or_insert_with(|| {
                (approach.spot(flight), flight.around().speed())
            });
        }
        _ => sink = -flight.around().velocity.y,
    });
    let (spot, speed) = touch.ok_or("the ground")?;
    let end = approach.spot(&flight);
    println!(
        "{:>6.2} {:>6.2}{mass:>9.0} kg{:>7.0}°   {:<5}{:>7.0} m, {speed:.0} m/s{sink:>5.1} m/s{:>7.0} m, {:.1} m aside",
        place[0],
        place[1],
        approach.course.to_degrees(),
        format!("{:?}", approach.side),
        -spot.ahead,
        -end.ahead,
        end.aside.abs(),
    );
    Ok(())
}
