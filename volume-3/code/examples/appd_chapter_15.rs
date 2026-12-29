// harness: run data timeout=60
//! Answers to the exercises of Volume 3, Chapter 15.

use std::f64::consts::{PI, TAU};

use orbiter_core::atmosphere::Atmosphere;
use orbiter_core::clouds::Clouds;
use orbiter_core::config::Config;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::files::Installation;
use orbiter_core::skylight::{Colors, Eclipse, Mixture, Sight, Sky, brightness};
use orbiter_core::sunlight::covered;
use orbiter_core::system::System;
use volume_3::flight::Failure;

/// The radius of the Sun's disk as seen from the Earth, in radians.
const SUN: f64 = 4.65e-3;

// ANCHOR: above
/// The light that is bent to a place in the shadow, if clouds stop every ray that comes
/// lower than this.
fn above(sky: &Sky, eclipse: Eclipse, clouds: f64) -> Colors {
    let Mixture { radius, top, .. } = sky.mixture;
    let Eclipse {
        distance,
        sun,
        apart,
    } = eclipse;
    let rings = (0..400).map(|step| {
        let lowest = top * (f64::from(step) / 400.0).powi(2);
        let next = top * (f64::from(step + 1) / 400.0).powi(2);
        let seen_at = (radius + lowest) / distance;
        let from = seen_at - sky.mixture.bending(lowest);
        let reach = (from * from + apart * apart - sun * sun)
            / (2.0 * from.abs() * apart).max(1e-12);
        let share = reach.clamp(-1.0, 1.0).acos() / PI;
        let part = (radius + lowest) / (radius + top);
        let grazing = Sight {
            altitude: top,
            up: -(1.0 - part * part).sqrt(),
        };
        let size = 2.0 * seen_at * ((next - lowest) / distance) / (sun * sun);
        sky.thinned(grazing) * share * size * f64::from(u8::from(lowest >= clouds))
    });
    rings.sum()
}
// ANCHOR_END: above

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let body = |name: &str| system.index(name).map(|index| &system.bodies[index]);
    let earth = body("Earth").ok_or("no Earth")?;
    let saturn = body("Saturn").ok_or("no Saturn")?;

    println!("1. in the middle of an eclipse");
    println!("   in front of the Sun    its size   light that is left");
    for (name, radius, distance, sun) in [
        ("the Moon, near", 1737.4, 356_500.0 - 6371.0, SUN),
        ("the Moon, far away", 1737.4, 406_700.0 - 6371.0, SUN),
        ("Phobos, from Mars", 11.1, 9376.0 - 3389.5, SUN / 1.524),
    ] {
        let moon = f64::asin(radius / distance);
        println!(
            "   {name:20} {:9.3} {:13.1} %",
            moon / sun,
            100.0 * (1.0 - covered(0.0, sun, moon)),
        );
    }

    println!("2. the shadow of a wing of 18 m");
    println!("   altitude    soft edge   black part");
    for altitude in [2.0, 20.0, 200.0, 1000.0, 2000.0] {
        let edge = 2.0 * SUN * altitude;
        println!(
            "   {altitude:6.0} m {edge:9.2} m {:10.1} m",
            f64::max(18.0 - edge, 0.0)
        );
    }

    println!("3. from the day into the night");
    println!("    altitude    the edge   the night   all around");
    let mass = GRAVITATIONAL_CONSTANT * earth.mass;
    for altitude in [200.0, 400.0, 20_200.0, 35_786.0, 378_000.0] {
        // ANCHOR: edge
        let from_center = earth.radius + altitude * 1000.0;
        let turn = (mass / from_center.powi(3)).sqrt();
        let edge = 2.0 * SUN / turn;
        let night = 2.0 * (earth.radius / from_center).asin() / turn;
        // ANCHOR_END: edge
        println!(
            "   {altitude:6.0} km {edge:8.1} s {:7.1} min {:8.1} h",
            night / 60.0,
            TAU / turn / 3600.0,
        );
    }

    println!("4. the wind of the clouds at the equator");
    for name in ["Earth", "Venus", "Triton"] {
        let file = orbiter.read(&format!("Config/{name}.cfg"))?;
        let radius = body(name).ok_or("no such body")?.radius;
        let clouds = Clouds::from_config(&Config::parse(&file.text), radius)?;
        let clouds = clouds.ok_or("no clouds")?;
        let period = clouds.period.ok_or("no period")?;
        println!(
            "   {name:6} once around in {:5.1} days, {:6.1} m/s",
            period / 86_400.0,
            TAU * (radius + clouds.altitude) / period,
        );
    }

    println!("5. how long a piece of Saturn's rings is in the dark, in minutes");
    println!("    radii   once around   Sun at 0°     15°   26.7°");
    for edge in [1.278, 1.6, 2.0, 2.2, 2.407_f64] {
        let mass = GRAVITATIONAL_CONSTANT * saturn.mass;
        let period = TAU * ((edge * saturn.radius).powi(3) / mass).sqrt() / 60.0;
        let dark = [0.0, 15.0, 26.7_f64].map(|height| {
            // ANCHOR: dark
            let cosine = (1.0 - edge.powi(-2)).sqrt() / height.to_radians().cos();
            let part = cosine.min(1.0).acos() / PI;
            // ANCHOR_END: dark
            part * period
        });
        let [spring, between, summer] = dark;
        println!(
            "   {edge:6.3} {:10.1} h {spring:11.0} {between:7.0} {summer:7.0}",
            period / 60.0
        );
    }

    println!("6. clouds at the edge of the Earth, and the light in the shadow");
    println!("   their top      in the middle       at 2300 km");
    let air = Atmosphere::by_name("EarthAtm2006").ok_or("no such model")?;
    let weight = mass / earth.radius.powi(2);
    let mixture = Mixture::of("Earth", &air, earth.radius, weight).ok_or("no air")?;
    let sky = Sky::new(mixture);
    let magnitudes = |apart: f64, clouds: f64| {
        let eclipse = Eclipse {
            distance: 384.4e6,
            sun: SUN,
            apart: (apart / 384.4e3).atan(),
        };
        -2.5 * brightness(above(&sky, eclipse, clouds)).log10()
    };
    for clouds in [0.0, 2.0, 3.0, 4.0, 6.0] {
        let [middle, beside] = [0.0, 2300.0].map(|apart| {
            let magnitudes = magnitudes(apart, clouds * 1000.0);
            if magnitudes.is_finite() {
                format!("{magnitudes:.1} magnitudes")
            } else {
                "nothing".to_owned()
            }
        });
        println!("   {clouds:6.0} km {middle:>18} {beside:>16}");
    }
    Ok(())
}
