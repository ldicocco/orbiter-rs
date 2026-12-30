// harness: run kernel
//! Chapter 12: how far the theories of Volume 1 are from the kernels, and how far the
//! kernels are from what JPL says today.

use std::path::Path;

use orbiter_core::almanac::Almanac;
use orbiter_core::dates::Date;
use orbiter_core::files::Installation;
use orbiter_core::gravity::StateVector;
use orbiter_core::system::System;
use orbiter_golden::horizons;

type Failure = Box<dyn std::error::Error>;

/// A system and where its bodies are.
struct Sky {
    system: System,
    almanac: Almanac,
}

impl Sky {
    fn read(orbiter: &Installation) -> Result<Self, Failure> {
        let system = System::read(orbiter, "Sol")?;
        let almanac = Almanac::read(orbiter, &system)?;
        Ok(Self { system, almanac })
    }

    /// The states of the bodies with these names relative to their parents.
    fn at(&self, date: f64, names: &[&str]) -> Vec<StateVector> {
        let states = self.almanac.states_at(date);
        let place = |name: &&str| {
            let body = self.system.index(name)?;
            let parent = self.system.bodies[body].parent;
            let parent = parent.map_or(StateVector::default(), |index| states[index]);
            Some(states[body] - parent)
        };
        names.iter().filter_map(place).collect()
    }
}

/// What Volume 1 has for a body.
fn theory(name: &str) -> &'static str {
    match name {
        "Sun" | "Mercury" | "Venus" | "Earth" | "Mars" | "Jupiter" | "Saturn"
        | "Uranus" | "Neptune" => "VSOP87",
        "Moon" => "ELP82",
        "Io" | "Europa" | "Ganymede" | "Callisto" => "E15",
        "Mimas" | "Enceladus" | "Tethys" | "Dione" | "Rhea" | "Titan" | "Iapetus" => {
            "TASS17"
        }
        _ => "ellipse",
    }
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    // ANCHOR: read
    let add_on = Path::new(&folder).join("Add-ons/SPICE");
    let orbiter = Installation::new(folder);
    let theories = Sky::read(&orbiter)?;
    let kernels = Sky::read(&orbiter.with_add_ons([add_on]))?;
    // ANCHOR_END: read
    let [begin, end] = kernels.almanac.reach().ok_or("no kernel")?;
    println!(
        "{} bodies in the kernel, from {} to {}\n",
        kernels.system.bodies.len(),
        Date::from_mjd(begin),
        Date::from_mjd(end),
    );

    // ANCHOR: compare
    let bodies = &theories.system.bodies;
    let names: Vec<_> = bodies.iter().map(|body| body.name.as_str()).collect();
    let mut worst = vec![0.0f64; names.len()];
    let mut seconds = vec![0.0f64; names.len()];
    let days = (end - begin) as usize;
    for day in (1..days).step_by(5) {
        let date = begin + day as f64;
        let [old, new] = [&theories, &kernels].map(|sky| sky.at(date, &names));
        for (index, (old, new)) in old.iter().zip(&new).enumerate() {
            let error = (old.position - new.position).length();
            worst[index] = worst[index].max(error);
            seconds[index] = seconds[index].max(error / new.velocity.length());
        }
    }
    // ANCHOR_END: compare
    println!("The theories of Volume 1, compared with the kernel:");
    println!("  body      theory       largest error   that is a delay of");
    for ((body, error), delay) in bodies.iter().zip(&worst).zip(&seconds) {
        println!(
            "  {:<10}{:<12}{:>11.0} km{delay:>17.0} s",
            body.name,
            theory(&body.name),
            error / 1e3,
        );
    }

    // ANCHOR: jpl
    println!(
        "\nThe kernel, compared with Horizons on 1 January 2000 and 28 December 2026:"
    );
    for name in [
        "Mercury", "Venus", "Earth", "Moon", "Io", "Titan", "Miranda", "Proteus",
    ] {
        let inside = horizons("centuries", name).into_iter();
        let inside = inside.filter(|(date, _)| (begin..end).contains(date));
        let errors = inside.map(|(date, truth)| {
            let states = kernels.at(date, &[name]);
            let error = states[0] - StateVector::from(truth);
            format!("{:>12.1} m", error.position.length())
        });
        println!("  {name:<10}{}", errors.collect::<String>());
    }
    // ANCHOR_END: jpl
    Ok(())
}
