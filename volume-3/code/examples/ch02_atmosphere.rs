// harness: run data timeout=120
//! Chapter 2: five models for one sky, the mistakes of one of them, and how long a
//! station stays up.

use std::f64::consts::TAU;
use std::iter;

use orbiter_core::atmosphere::{Atmosphere, Daylight, US_STANDARD_1976};
use orbiter_core::bodies::{Body, find};
use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::files::Installation;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::jacchia::JacchiaGill;
use orbiter_core::system::System;
use volume_3::flight::{Failure, Flight};
use volume_3::simple::SimpleAir;

// ANCHOR: station
/// A station: its drag area over its mass, in m²/kg.
#[derive(Clone, Copy)]
struct Station {
    drag_area_per_mass: f64,
}

impl Station {
    /// Like the International Space Station: 1000 m² with a drag coefficient of 2.2, and
    /// 420 tonnes.
    const ISS: Self = Self {
        drag_area_per_mass: 2.2 * 1000.0 / 420e3,
    };

    /// How fast a circular orbit sinks, in meters per second.
    fn sinks(self, earth: &Body, radius: f64, density: f64) -> f64 {
        density * self.drag_area_per_mass * (earth.mu() * radius).sqrt()
    }

    /// The days until the station is only 120 kilometers high.
    fn days_left(self, altitude: f64, density: impl Fn(f64) -> f64) -> f64 {
        /// The station sinks by so much in one step, in meters.
        const LAYER: f64 = 100.0;
        let earth = find("Earth").expect("a body of the catalogue");
        let layers = ((altitude - 120e3) / LAYER) as u32;
        let middles = (0..layers).map(|layer| 120e3 + (f64::from(layer) + 0.5) * LAYER);
        let times = middles.map(|middle| {
            LAYER / self.sinks(earth, earth.radius + middle, density(middle))
        });
        times.sum::<f64>() / DAY
    }
}
// ANCHOR_END: station

/// The mean density of the first of January at an altitude, over the equator.
fn mean_of_a_day(model: JacchiaGill, altitude: f64) -> f64 {
    let hours = (0..24u32).map(|hour| Daylight {
        date: MJD_J2000,
        // The Sun stands 23 degrees south of the equator.
        sun: [f64::from(hour) / 24.0 * TAU, -23f64.to_radians()],
    });
    hours
        .map(|daylight| model.at(altitude, [0.0; 2], &daylight).density)
        .sum::<f64>()
        / 24.0
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("the Earth in five models, at noon on the equator: K and kg/m³");
    println!(
        "     km   exponential   standard 1976            2006            J71G        repaired"
    );
    let simple = SimpleAir::of("Earth").ok_or("the Earth has air")?;
    let noon = Daylight {
        date: MJD_J2000,
        sun: [0.0; 2],
    };
    let models = ["EarthAtm2006", "EarthAtmJ71G", "EarthAtmJ71G-repaired"]
        .map(|name| Atmosphere::by_name(name).expect("a known model"));
    for km in [
        0.0, 5.0, 11.5, 20.0, 50.0, 80.0, 100.0, 200.0, 400.0, 1000.0,
    ] {
        let altitude = km * 1e3;
        let standard = (km <= 86.0).then(|| US_STANDARD_1976.at(altitude));
        print!("{km:>7} {:>14.2e}", simple.at(altitude).density);
        let others = models.map(|model| model.at(altitude, [0.0; 2], &noon));
        for air in iter::once(standard).chain(others) {
            match air {
                Some(air) => print!("{:>7.1}{:>9.2e}", air.temperature, air.density),
                None => print!("{:>16}", "–"),
            }
        }
        println!();
    }

    println!("\nthe Earth of the original near 12 km");
    let repaired = JacchiaGill {
        repaired: true,
        ..JacchiaGill::ORIGINAL
    };
    for km in [11.0, 11.99, 12.0, 13.0] {
        let [ours, theirs] = [repaired, JacchiaGill::ORIGINAL]
            .map(|model| model.at(km * 1e3, [0.0; 2], &noon).temperature);
        println!("  {km:>5} km  {theirs:>6.2} K instead of {ours:>6.2} K");
    }

    println!("\ndensity at 400 km over the equator, in 10⁻¹² kg/m³");
    println!("  hour        0     4     8    12    16    20");
    for (name, model, place) in [
        ("original", JacchiaGill::ORIGINAL, 0.0),
        ("repaired", repaired, 0.0),
        ("at 90° east", repaired, 0.25 * TAU),
    ] {
        print!("  {name:<11}");
        for hour in [0, 4, 8, 12, 16, 20].map(f64::from) {
            // At noon, the Sun stands over the longitude zero.
            let sun = [(12.0 - hour) / 24.0 * TAU, 0.0];
            let daylight = Daylight { sun, ..noon };
            let air = model.at(400e3, [place, 0.0], &daylight);
            print!("{:>6.2}", air.density * 1e12);
        }
        println!();
    }
    println!("  month     Jan   Apr   Jul   Oct");
    for (name, model) in [("original", JacchiaGill::ORIGINAL), ("repaired", repaired)] {
        print!("  {name:<8}");
        for month in [0.0, 3.0, 6.0, 9.0] {
            let date = MJD_J2000 + month / 12.0 * 365.25;
            let daylight = Daylight { date, ..noon };
            let air = model.at(400e3, [0.0; 2], &daylight);
            print!("{:>6.2}", air.density * 1e12);
        }
        println!();
    }

    println!("\ndays until a station like the ISS falls");
    println!("  solar flux   from 420 km   400 km   350 km   300 km   250 km   200 km");
    for solar_flux in [70.0, 140.0, 250.0] {
        let model = JacchiaGill {
            solar_flux,
            ..JacchiaGill::ORIGINAL
        };
        print!("  {solar_flux:>10}");
        for (km, width) in [420.0, 400.0, 350.0, 300.0, 250.0, 200.0]
            .into_iter()
            .zip([14, 9, 9, 9, 9, 9])
        {
            let days = Station::ISS
                .days_left(km * 1e3, |altitude| mean_of_a_day(model, altitude));
            print!("{days:>width$.1}");
        }
        println!();
    }

    println!("\nCarina at 250 km over the equator, in the simulator");
    let satellite = Satellite::new(&orbiter)?;
    for (name, has_air) in [("without air", false), ("with air", true)] {
        let change = satellite.fly_for_a_day(&orbiter, has_air)?;
        // Adding zero turns -0 into 0.
        println!(
            "  {name:<13}{:>8.1} m",
            (change * 10.0).round() / 10.0 + 0.0
        );
    }
    println!("  the formula  {:>8.1} m", satellite.expected());
    Ok(())
}

/// A small satellite in a circular orbit over the equator, 250 kilometers high.
struct Satellite {
    earth: &'static Body,
    /// The axes of the Earth at the start. Its x and z lie in the equator.
    axes: DQuat,
    scenario: String,
}

impl Satellite {
    const ALTITUDE: f64 = 250e3;

    fn new(orbiter: &Installation) -> Result<Self, Failure> {
        let earth = find("Earth").ok_or("the Earth")?;
        let system = System::read(orbiter, "Sol")?;
        let home = system.bodies.iter().find(|body| body.name == "Earth");
        let axes = home.ok_or("the Earth")?.spin.attitude_at(MJD_J2000);
        let radius = earth.radius + Self::ALTITUDE;
        let position = axes * DVec3::X * radius;
        // The ground there moves to z.
        let velocity = axes * DVec3::Z * (earth.mu() / radius).sqrt();
        let [position, velocity] =
            [position, velocity].map(|v| format!("{} {} {}", v.x, v.y, v.z));
        let scenario = format!(
            "BEGIN_ENVIRONMENT\nSystem Sol\nDate MJD {MJD_J2000}\nEND_ENVIRONMENT\n\
             BEGIN_FOCUS\nShip Sat\nEND_FOCUS\n\
             BEGIN_SHIPS\nSat:Carina\nSTATUS Orbiting Earth\n\
             RPOS {position}\nRVEL {velocity}\nEND\nEND_SHIPS\n"
        );
        Ok(Self {
            earth,
            axes,
            scenario,
        })
    }

    // ANCHOR: day
    /// How much higher it is after a day in the simulator, in meters.
    fn fly_for_a_day(
        &self,
        orbiter: &Installation,
        has_air: bool,
    ) -> Result<f64, Failure> {
        let mut flight = Flight::begin_in(orbiter, &self.scenario, |system| {
            if has_air {
                system
            } else {
                system.without_air()
            }
        })?;
        // The bulge of the Earth and the Moon disturb the orbit in every turn, so we take
        // the mean altitude of a turn.
        let mean = |flight: &mut Flight| {
            let altitudes = (0..90).map(|_| {
                flight.wait(60.0, 10.0);
                flight.around().altitude
            });
            altitudes.sum::<f64>() / 90.0
        };
        let before = mean(&mut flight);
        flight.wait(DAY - 5400.0, 10.0);
        Ok(mean(&mut flight) - before)
    }
    // ANCHOR_END: day

    // ANCHOR: expected
    /// The same with the formula of this chapter.
    fn expected(&self) -> f64 {
        // Areas and coefficients from the file of the ship, for the flow along each axis.
        // The original takes half of them, and the dynamic pressure has another half.
        let areas = DVec3::new(5.0 * 2.45, 0.3 * 6.25, 10.0 * 2.45) / 2.0;
        // Its attitude stays, and so the flow comes from all sides during a turn.
        let sides = (0..360).map(|degrees| {
            let (sine, cosine) = f64::from(degrees).to_radians().sin_cos();
            (self.axes * DVec3::new(sine, 0.0, cosine)).abs().dot(areas)
        });
        let satellite = Station {
            drag_area_per_mass: sides.sum::<f64>() / 360.0 / 5000.0,
        };
        let radius = self.earth.radius + Self::ALTITUDE;
        // The air turns with the Earth, and so it meets the satellite more slowly.
        let speed = (self.earth.mu() / radius).sqrt();
        let wind = TAU / self.earth.rotation * radius;
        let density = mean_of_a_day(JacchiaGill::ORIGINAL, Self::ALTITUDE)
            * (1.0 - wind / speed).powi(2);
        -satellite.sinks(self.earth, radius, density) * DAY
    }
    // ANCHOR_END: expected
}
