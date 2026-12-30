// harness: run data timeout=300
//! Answers to the exercises of Volume 4, Chapter 1.

use std::f64::consts::FRAC_PI_4;

use orbiter_core::aerodynamics::{AirControls, Posture, Stream};
use orbiter_core::atmosphere::US_STANDARD_1976;
use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::damage::chance;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::ramjet::{Cycle, Inflow, Ramjet};
use orbiter_core::ships::{delta_glider, glider};
use orbiter_core::vessel::FlightModel;
use volume_3::climb::Climb;
use volume_3::flight::{Failure, Start};
use volume_4::corridor::{Corridor, tanks};

const HIGH: f64 = 20e3;

fn main() -> Result<(), Failure> {
    println!("1. where the air alone is too hot");
    for hottest in [3200.0, 3500.0_f64] {
        // ANCHOR: hot
        let mach = ((hottest / 217.0 - 1.0) / 0.2).sqrt();
        // ANCHOR_END: hot
        println!("   {hottest} K at Mach {mach:.2}");
    }

    println!("\n3. from 100 kPa to one");
    for flow in [0.2, 1000.0] {
        // ANCHOR: empty
        let seconds = 4.0 / flow * f64::ln(100.0);
        // ANCHOR_END: empty
        println!("   {flow:>6} m³/s: {seconds:.3} s");
    }

    println!("\n4. as long as nine of ten ships are whole");
    let glider = delta_glider(true);
    let strength = glider.strength.as_ref().ok_or("wings that can break")?;
    // ANCHOR: whole
    let rate = strength.danger(0.0, 330e3);
    let seconds = -f64::ln(0.9) / rate;
    // ANCHOR_END: whole
    println!(
        "   {seconds:.2} s, and the check: {:.0} % are broken",
        100.0 * chance(rate, seconds)
    );

    println!("\n5. an intake that takes only what it meets, 20 km high");
    println!(
        "   Mach    swallowed     thrust of both        with the honest one     drag"
    );
    for mach in [3.0, 4.0, 5.0, 6.0, 7.0] {
        let [now, honest] = [glider::ramjet(FlightModel::Complex), honest(mach)]
            .map(|engine| engine.run(&inflow(mach), 1.0));
        let kilonewtons = |cycle: Cycle| 2.0 * cycle.thrust / 1e3;
        println!(
            "   {mach:>4}{:>8.0} kg/s{:>16.0} kN{:>8.0} kg/s{:>8.0} kN{:>8.0} kN",
            now.air,
            kilonewtons(now),
            honest.air,
            kilonewtons(honest),
            level_drag(mach) / 1e3
        );
    }

    println!("\n6. other corridors");
    println!("   pressure   handover       main    ramjets     both");
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    for (pressure, handover) in [
        (40e3, 3.5),
        (70e3, 3.5),
        (100e3, 3.5),
        (70e3, 3.0),
        (100e3, 3.0),
    ] {
        let [main, breathing] = bill(&orbiter, pressure, handover)?;
        println!(
            "   {:>4.0} kPa   Mach {handover:.1}{main:>8.0} kg{breathing:>8.0} kg{:>6.0} kg",
            pressure / 1e3,
            main + breathing
        );
    }
    Ok(())
}

/// The air 20 kilometers high.
fn inflow(mach: f64) -> Inflow {
    Inflow {
        air: US_STANDARD_1976.at(HIGH),
        mach,
        gamma: 1.4,
        gas_constant: 286.91,
    }
}

// ANCHOR: honest
/// The ramjet of the DG-S with an intake that is as small as it has to be.
fn honest(mach: f64) -> Ramjet {
    let engine = glider::ramjet(FlightModel::Complex);
    let speed = mach * US_STANDARD_1976.speed_of_sound(HIGH);
    let in_front = US_STANDARD_1976.at(HIGH).density * speed * engine.intake;
    let swallowed = engine.run(&inflow(mach), 0.0).air;
    Ramjet {
        intake: engine.intake * (in_front / swallowed).min(1.0),
        ..engine
    }
}
// ANCHOR_END: honest

// ANCHOR: drag
/// The drag of a ship of 25 tonnes that flies level, in newtons.
fn level_drag(mach: f64) -> f64 {
    let frame = delta_glider(true).airframe;
    let speed = mach * US_STANDARD_1976.speed_of_sound(HIGH);
    let load = |attack: f64| {
        let velocity = DVec3::new(0.0, -attack.sin(), attack.cos()) * speed;
        frame.load(&Posture {
            stream: Stream {
                velocity,
                density: US_STANDARD_1976.at(HIGH).density,
                mach,
            },
            spin: DVec3::ZERO,
            controls: AirControls::default(),
            states: &[],
            stopping: DVec3::INFINITY,
            bulk: 0.0,
        })
    };
    // The smallest angle that carries it.
    let weight = 25e3 * STANDARD_GRAVITY;
    let (mut low, mut high) = (0.0, FRAC_PI_4 / 3.0);
    for _ in 0..50 {
        let middle = 0.5 * (low + high);
        if load(middle).lift < weight {
            low = middle;
        } else {
            high = middle;
        }
    }
    load(high).drag
}
// ANCHOR_END: drag

/// The fuel for the main engines and for the ramjets to an orbit 200 kilometers high.
fn bill(
    orbiter: &Installation,
    pressure: f64,
    handover: f64,
) -> Result<[f64; 2], Failure> {
    let start = Start {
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
    let mut flight = start.begin(orbiter)?;
    let corridor = Corridor {
        pressures: [13e3, pressure],
        ignition: 2.0,
        handover,
        end: 7.0,
        attack: 3.0,
    };
    corridor.fly(&mut flight, |_, _| ());
    let climb = Climb {
        altitude: 200e3,
        inclination: 28.6,
        steepest: 40.0,
    };
    climb.fly(&mut flight, |_, _| ());
    let contents = tanks(&flight);
    Ok([10_400.0 - contents[1], 2_500.0 - contents[0]])
}
