// harness: run data timeout=60
//! Appendix D: the numbers in the answers to the exercises of Chapter 6.

use orbiter_core::files::Installation;
use volume_3::entry::{hardest, heat};
use volume_3::flight::{Failure, Start};
use volume_3::homecoming::Homecoming;
use volume_3::path::{RADIUS, gravity};

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("Exercise 1");
    let height = 200e3;
    let motion = 7784f64.powi(2) / 2.0;
    let place = gravity(0.0) * RADIUS * height / (RADIUS + height);
    // To warm water by 80 degrees, and to turn it into steam.
    let steam = 80.0 * 4.19e3 + 2.26e6;
    println!(
        "  {:.1} + {:.1} = {:.1} MJ, {:.1} kg of water",
        motion / 1e6,
        place / 1e6,
        (motion + place) / 1e6,
        (motion + place) / steam
    );

    println!("Exercise 3");
    const LAYER: f64 = 11e3;
    let sine = 12f64.to_radians().sin();
    println!("  {:.1} g", hardest(5.6e3, 12.0, LAYER));
    for load in [100.0, 350.0, 1500.0] {
        println!(
            "  {load:>4} kg/m²: hardest at {:.4} kg/m³",
            load * sine / LAYER
        );
    }

    println!("Exercise 4");
    let capsule = heat(1e-4, 7e3, 3.0);
    for (name, density, speed, nose) in [
        ("a nose of 3 m", 1e-4, 7e3, 3.0),
        ("a nose of 0.3 m", 1e-4, 7e3, 0.3),
        ("twice the density", 2e-4, 7e3, 3.0),
        ("half the speed", 1e-4, 3.5e3, 3.0),
    ] {
        let heat = heat(density, speed, nose);
        println!(
            "  {name:<18}{:>5.0} kW/m², {:.2} times",
            heat / 1e3,
            heat / capsule
        );
    }

    println!("Exercise 5");
    // ANCHOR: far
    for longitude in [-60.0, -30.0, 0.0] {
        let mut flight = Start {
            place: [longitude, 0.0],
            heading: 35.6,
            altitude: 370e3,
            speed: 7390.0,
            notes: "TRIM 1",
            ..Start::default()
        }
        .begin(&orbiter)?;
        let mut home = Homecoming::new([-80.7, 28.6], 90e3);
        home.leave_orbit(&mut flight, 100.0);
        let around = flight.around();
        let [distance, direction] = home.bearing(around.place);
        let course = around.velocity.x.atan2(around.velocity.z);
        let aside = (distance / RADIUS).sin() * (direction - course).sin();
        flight.fly(6000.0, |flight| home.wish(flight));
        // ANCHOR_END: far
        println!(
            "  {longitude:>4}°: {:>5.0} km beside the path, ends {:.0} km before the runway",
            RADIUS * aside.asin().abs() / 1e3,
            home.bearing(flight.around().place)[0] / 1e3
        );
    }
    Ok(())
}
