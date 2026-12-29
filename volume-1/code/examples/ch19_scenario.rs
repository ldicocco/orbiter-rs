// harness: run data last-digits=18-24,31-32
//! Chapter 19: a flight of the original, loaded, flown for an hour and saved.

use bevy::prelude::*;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::elements::Orbit;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_sim::celestials::{Mass, Orbits, Radius, Rotation};
use orbiter_sim::ground::Landed;
use orbiter_sim::loading::{Loaded, VesselClass, save};
use orbiter_sim::ships::{Ship, launch};
use orbiter_sim::{Clock, SimulationPlugin, State, advance};

const PATH: &str = "Scenarios/Delta-glider/Brighton Beach.scn";

/// Prints where all ships are.
fn print_ships(app: &mut App) {
    let world = app.world_mut();
    let mut ships = world.query_filtered::<
        (&Name, &VesselClass, &State, &Orbits, Has<Landed>),
        With<Ship>,
    >();
    let mut ships: Vec<_> = ships.iter(world).collect();
    ships.sort_by_key(|(name, ..)| name.as_str());
    let date = world.resource::<Clock>().date();
    for (name, class, state, orbits, is_landed) in ships {
        let body = world.entity(orbits.0);
        let parts = body.get_components::<(&Name, &State, &Mass, &Radius, &Rotation)>();
        let Ok((planet, center, mass, radius, Rotation(spin))) = parts else {
            continue;
        };
        let seen = StateVector::from(*state) - StateVector::from(*center);
        let place = Place::from(spin.attitude_at(date).inverse() * seen.position);
        print!("{name:<9}{:<17}", class.0);
        if is_landed {
            let [east, north] = [place.longitude, place.latitude].map(f64::to_degrees);
            println!("stands on {planet} at {north:.2}° north, {east:.2}° east");
        } else {
            let orbit = Orbit::from_state(seen, GRAVITATIONAL_CONSTANT * mass.0);
            let height = (place.radius - radius.0) / 1e3;
            let minutes = orbit.period().unwrap_or(f64::INFINITY) / 60.0;
            println!("{height:.1} km above {planet}, once around in {minutes:.1} min");
        }
    }
}

fn states(app: &mut App) -> Vec<(String, State)> {
    let mut ships = app
        .world_mut()
        .query_filtered::<(&Name, &State), With<Ship>>();
    let ships = ships.iter(app.world());
    let mut ships: Vec<_> = ships
        .map(|(name, state)| (name.to_string(), *state))
        .collect();
    ships.sort_by(|a, b| a.0.cmp(&b.0));
    ships
}

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    // ANCHOR: begin
    let world = |file: TextFile| -> Result<App> {
        let loaded = Loaded::from_file(&orbiter, file)?;
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 0.0 });
        loaded.spawn(app.world_mut(), 0.0);
        Ok(app)
    };
    let file = orbiter.read(PATH)?;
    let mut app = world(file.clone())?;
    // ANCHOR_END: begin
    println!(
        "{PATH}, MJD {:.4}\n",
        app.world().resource::<Clock>().date()
    );
    print_ships(&mut app);

    println!("\nAn hour later, saved:");
    // ANCHOR: hour
    for _ in 0..360 {
        advance(app.world_mut(), 10.0);
    }
    let text = save(app.world_mut())?;
    // ANCHOR_END: hour
    let (before, after): (Vec<_>, Vec<_>) =
        (file.text.lines().collect(), text.lines().collect());
    for line in before.iter().filter(|line| !after.contains(line)) {
        println!("- {line}");
    }
    println!();
    for line in after.iter().filter(|line| !before.contains(line)) {
        println!("+ {line}");
    }
    println!("{} lines before, {} after", before.len(), after.len());

    // ANCHOR: again
    let mut again = world(TextFile {
        text,
        ..file.clone()
    })?;
    let same = states(&mut again) == states(&mut app);
    // ANCHOR_END: again
    println!(
        "loaded again: {}",
        if same {
            "the same, to the last bit"
        } else {
            "different"
        }
    );

    println!("\nA flight that ends early:");
    // ANCHOR: stone
    let stone = StateVector {
        position: DVec3::new(6.771e6, 0.0, 0.0),
        velocity: DVec3::new(0.0, 0.0, 2e3),
    };
    let mut earth = app.world_mut().query::<(Entity, &Name)>();
    let earth = earth
        .iter(app.world())
        .find(|(_, name)| name.as_str() == "Earth");
    let earth = earth.map(|(entity, _)| entity).ok_or("no Earth")?;
    launch(app.world_mut(), "Stone", earth, stone).ok_or("no Earth")?;
    for _ in 0..60 {
        advance(app.world_mut(), 10.0);
    }
    let text = save(app.world_mut())?;
    // ANCHOR_END: stone
    let lines = text.lines().skip_while(|line| !line.starts_with("Stone"));
    lines.take(5).for_each(|line| println!("{line}"));

    println!("\nFlights that cannot begin:");
    for (from, to) in [
        ("6734914.2 ", "far away "),
        ("Orbiting Moon", "Orbiting Mond"),
        ("BASE Olympus:3", "BASE Olymp:3"),
        ("System Sol", "System Solaris"),
    ] {
        let text = file.text.replace(from, to);
        let broken = Loaded::from_file(
            &orbiter,
            TextFile {
                text,
                ..file.clone()
            },
        );
        if let Err(error) = broken {
            // Without the folder, which has a different name on every computer.
            let text = error.to_string();
            println!("{}", text.rsplit('/').next().unwrap_or(&text));
        }
    }
    Ok(())
}
