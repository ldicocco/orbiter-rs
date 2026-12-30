// harness: run data timeout=120
//! Chapter 1: a Delta-glider with ramjets climbs along the corridor in the sky, and one
//! climbs on rockets alone.

use orbiter_core::files::Installation;
use orbiter_core::vessel::Group;
use volume_3::climb::Climb;
use volume_3::flight::{Failure, Flight, Start};
use volume_4::corridor::{Corridor, Leg, ramjets, tanks};

/// Behind the end of the runway of the Kennedy Space Center.
const TAKE_OFF: Start = Start {
    date: 51_544.8,
    class: "DG-S",
    body: "Earth",
    place: [-80.7, 28.6],
    altitude: 100.0,
    heading: 90.0,
    speed: 150.0,
    climb: 5.0,
    attack: 6.0,
    notes: "",
};

/// To an orbit 200 kilometers high.
const CLIMB: Climb = Climb {
    altitude: 200e3,
    inclination: 28.6,
    steepest: 40.0,
};

/// What is left in the tanks for the main engines and for the ramjets, in kilograms.
fn left(flight: &Flight) -> [f64; 2] {
    let contents = tanks(flight);
    [contents[1], contents[0]]
}

fn row(time: f64, leg: &str, flight: &Flight) {
    let around = flight.around();
    let [main, breathing] = left(flight);
    let rockets = flight.thrust(around.pressure()).length();
    let pressure = around.stream.dynamic_pressure() / 1e3;
    // Far up there is no sound, and so nothing to compare the speed with.
    let mach = if around.altitude < 90e3 {
        format!("{:.2}", around.stream.mach)
    } else {
        String::new()
    };
    println!(
        "{time:>5.0} s{:>7.1} km{mach:>6}{pressure:>7.1} kPa{:>6.0} kN{:>5.0} kN\
         {main:>8.0} kg{breathing:>7.0} kg   {leg}",
        around.altitude / 1e3,
        rockets / 1e3,
        ramjets(flight) / 1e3,
    );
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    println!("a DG-S climbs along the corridor");
    println!("   time  altitude  Mach    ½ϱv²    rockets ramjets       fuel for them");
    let corridor = Corridor {
        pressures: [13e3, 70e3],
        ignition: 2.0,
        handover: 3.5,
        end: 7.0,
        attack: 3.0,
    };
    let mut flight = TAKE_OFF.begin(&orbiter)?;
    let mut ticks = 0;
    let mut last = Leg::Rockets;
    corridor.fly(&mut flight, |leg, flight| {
        if ticks % 200 == 1 || leg != last {
            row(f64::from(ticks) / 10.0, leg.name(), flight);
        }
        last = leg;
        ticks += 1;
    });
    let begin = f64::from(ticks) / 10.0;
    CLIMB.fly(&mut flight, |time, flight| {
        if time % 60.0 < 0.05 {
            row(begin + time, "rockets", flight);
        }
    });
    let orbit = flight.orbit();
    let radius = 6371.01e3;
    println!(
        "in orbit: {:.0} x {:.0} km",
        (orbit.periapsis_distance() - radius) / 1e3,
        (orbit.apoapsis_distance().ok_or("an ellipse")? - radius) / 1e3
    );
    if let Some(path) = std::env::args().nth(2) {
        std::fs::write(path, on_the_way(&orbiter, &corridor)?)?;
    }

    println!("\nthree ways to the same orbit");
    println!("                              main    ramjets     both    empty mass");
    let bill = |name: &str, start: [f64; 2], end: [f64; 2], empty: f64| {
        let [main, breathing] = [0, 1].map(|tank| start[tank] - end[tank]);
        println!(
            "  {name:<24}{main:>6.0} kg{breathing:>8.0} kg{:>6.0} kg{empty:>11.0} kg",
            main + breathing
        );
    };
    let full = [10_400.0, 2_500.0];
    bill("DG-S, with its ramjets", full, left(&flight), 13e3);
    let mut flight = TAKE_OFF.begin(&orbiter)?;
    CLIMB.fly(&mut flight, |_, _| ());
    bill("DG-S, on rockets alone", full, left(&flight), 13e3);
    let mut start = TAKE_OFF;
    start.class = "DeltaGlider";
    let mut flight = start.begin(&orbiter)?;
    CLIMB.fly(&mut flight, |_, _| ());
    bill(
        "Delta-glider",
        [12_900.0, 0.0],
        [tanks(&flight)[0], 0.0],
        11e3,
    );
    Ok(())
}

/// A DG-S on its ramjets, as a scenario for the simulator.
fn on_the_way(orbiter: &Installation, corridor: &Corridor) -> Result<String, Failure> {
    let mut flight = TAKE_OFF.begin(orbiter)?;
    let corridor = Corridor {
        end: 5.0,
        ..*corridor
    };
    corridor.fly(&mut flight, |_, _| ());
    flight.throttle(Group::Ramjet, 1.0);
    flight.save()
}
