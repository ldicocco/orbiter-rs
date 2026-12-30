// harness: run data timeout=120
//! Chapter 16: the same coast in both programs. The original has recorded it, and we start
//! where its recording starts.

use orbiter_core::files::Installation;
use volume_3::flight::Failure;
use volume_4::coast::{Coast, Gravity, TO_THE_MOON, Trial};

const COASTS: [Coast; 7] = [
    TO_THE_MOON,
    Coast::new("DG to the moon", "GL-01", 283_604.0, 304_440.0),
    Coast::new("DG to the moon", "ISS", 0.0, f64::INFINITY),
    Coast::new("DG-ISS Sync Dock", "ISS", 0.0, f64::INFINITY),
    Coast::new("DG-ISS Sync Dock", "Mir", 0.0, f64::INFINITY),
    // Then the shuttle arrives, and gives the station a push.
    Coast::new("Space Shuttle to ISS", "ISS", 0.0, 28_650.0),
    Coast::new("Welcome", "Hubble", 0.0, f64::INFINITY),
];

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    println!("                               difference at the end in m");
    println!(
        "flight               ship     hours        ball         J2   J2 to J4   \
         J2 to J5      model"
    );
    for coast in &COASTS {
        let mut hours = 0.0;
        let mut row = String::new();
        for gravity in [
            Gravity::Ball,
            Gravity::Bulge(1),
            Gravity::Bulge(3),
            Gravity::Bulge(4),
            Gravity::Model,
        ] {
            let trial = Trial {
                gravity,
                ..Trial::default()
            };
            let (time, meters) = coast.end(&orbiter, trial)?;
            hours = time / 3600.0;
            row += &format!(" {meters:>10.1}");
        }
        println!("{:<20} {:<6} {hours:7.2} {row}", coast.flight, coast.ship);
    }

    let whole = TO_THE_MOON.fly(&orbiter, Trial::default())?;
    println!("\non the way to the Moon, after");
    for hours in [0.1, 1.0, 3.0, 8.0, 24.0, 48.0, 72.0] {
        let number = whole.partition_point(|(time, _)| *time < hours * 3600.0);
        if let Some((time, meters)) = whole.get(number) {
            println!("{:8.2} hours {meters:8.1} m", time / 3600.0);
        }
    }

    println!("\nand at the Moon, if we join the flight later, by");
    let [begin, end] = TO_THE_MOON.during;
    for hours in [0.0, 1.0, 2.0, 6.0, 24.0] {
        let coast = Coast {
            during: [begin + hours * 3600.0, end],
            ..TO_THE_MOON
        };
        let (_, meters) = coast.end(&orbiter, Trial::default())?;
        println!("{hours:8.2} hours {meters:8.1} m");
    }
    Ok(())
}
