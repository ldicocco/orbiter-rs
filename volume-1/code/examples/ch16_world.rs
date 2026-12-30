// harness: run data last-digits=40,41,44,45
//! Chapter 16: the solar system as a world of entities.

use bevy::prelude::*;
use orbiter_core::almanac::Almanac;
use orbiter_core::constants::{ASTRONOMICAL_UNIT, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::Date;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::pull;
use orbiter_core::system::System;
use orbiter_sim::celestials::{
    Celestial, Mass, Orbits, Radius, Satellites, Sky, spawn_system,
};
use orbiter_sim::{SimulationPlugin, State, advance};

// ANCHOR: world
/// A world with the solar system at a date, and without a window.
fn solar_system(orbiter: &Installation, date: f64) -> Result<App> {
    let system = System::read(orbiter, "Sol")?.without_air();
    let almanac = Almanac::read(orbiter, &system)?;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: date });
    spawn_system(app.world_mut(), &system, almanac);
    Ok(app)
}
// ANCHOR_END: world

/// A distance in the unit that suits it.
fn distance(meters: f64) -> String {
    if meters > 0.1 * ASTRONOMICAL_UNIT {
        format!("{:.4} AU", meters / ASTRONOMICAL_UNIT)
    } else {
        format!("{:.0} km", meters / 1e3)
    }
}

// ANCHOR: tree
/// Prints a body and everything that goes around it.
fn print_tree(world: &World, body: Entity, depth: usize) {
    let entity = world.entity(body);
    let (Some(name), Some(state)) = (entity.get::<Name>(), entity.get::<State>())
    else {
        return;
    };
    let name = format!("{:indent$}{name}", "", indent = 2 * depth);
    let parent = entity
        .get::<Orbits>()
        .and_then(|orbits| world.get::<State>(orbits.0));
    match parent {
        Some(parent) => {
            let away = distance((state.position - parent.position).length());
            let speed = (state.velocity - parent.velocity).length() / 1e3;
            println!("{name:<14}{away:>13}{speed:>7.2} km/s");
        }
        None => println!("{name}"),
    }
    let satellites = entity.get::<Satellites>();
    for satellite in satellites.into_iter().flat_map(Satellites::iter) {
        print_tree(world, satellite, depth + 1);
    }
}
// ANCHOR_END: tree

// ANCHOR: moons
/// Finds the moons that are larger than Mercury.
fn large_moons(
    bodies: Query<(&Name, &Radius, Option<&Orbits>)>,
    in_orbit: Query<(), With<Orbits>>,
) {
    let mercury = bodies
        .iter()
        .find(|(name, ..)| name.as_str() == "Mercury")
        .map_or(0.0, |(_, radius, _)| radius.0);
    for (name, radius, orbits) in &bodies {
        // A moon goes around something that goes around something.
        let is_moon = orbits.is_some_and(|orbits| in_orbit.contains(orbits.0));
        if is_moon && radius.0 > mercury {
            println!("{name} is larger than Mercury");
        }
    }
}
// ANCHOR_END: moons

// ANCHOR: copy
/// The names, the masses and the states of all bodies in a world where nothing else ever
/// was. The numbers of the bodies there are those of the catalogue.
fn only_the_bodies(world: &World) -> Result<(World, Vec<Entity>)> {
    let mut other = World::new();
    let mut bodies: Vec<Entity> = Vec::new();
    let originals = world.resource::<Sky>().entities();
    for (index, &original) in originals.iter().enumerate() {
        let original = world.entity(original);
        let (name, &mass, &state) =
            original.get_components::<(&Name, &Mass, &State)>()?;
        let copy = other.spawn((Celestial(index), name.clone(), mass, state));
        bodies.push(copy.id());
    }
    for (index, &original) in originals.iter().enumerate() {
        if let Some(Orbits(center)) = world.get(original)
            && let Some(center) = originals.iter().position(|other| other == center)
        {
            other
                .entity_mut(bodies[index])
                .insert(Orbits(bodies[center]));
        }
    }
    Ok((other, bodies))
}
// ANCHOR_END: copy

// ANCHOR: order
/// Adds up the pull of all bodies on a ship, in the order of the query and in that of the
/// catalogue.
fn add_up(
    (In(ship), In(catalogue)): (In<DVec3>, In<Vec<Entity>>),
    bodies: Query<(&Name, &Mass, &State), With<Celestial>>,
) {
    let sum = |sum: DVec3, (_, mass, state): (&Name, &Mass, &State)| {
        sum + pull(state.position - ship, GRAVITATIONAL_CONSTANT * mass.0)
    };
    let last: Vec<_> = bodies.iter().map(|(name, ..)| name.as_str()).collect();
    println!(
        "  query:     {} ... {}",
        last[..3].join(", "),
        last[last.len() - 1]
    );
    println!("             {:?}", bodies.iter().fold(DVec3::ZERO, sum).x);
    let in_order = bodies.iter_many(&catalogue).flatten();
    let in_order = in_order.fold(DVec3::ZERO, sum);
    println!("  catalogue: {:?}", in_order.x);
}
// ANCHOR_END: order

/// Something that a body can have or not.
#[derive(Component)]
struct Selected;

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let start = Date::new(2026, 12, 29).mjd();
    let mut app = solar_system(&orbiter, start)?;
    let world = app.world_mut();

    print_tree(world, world.resource::<Sky>().entities()[0], 0);

    println!();
    world.run_system_cached(large_moons)?;

    let named = |world: &mut World, wanted: &str| {
        let mut names = world.query::<(Entity, &Name)>();
        let found = names.iter(world).find(|(_, name)| name.as_str() == wanted);
        found.map(|(entity, _)| entity).ok_or("no such body")
    };
    let earth = named(world, "Earth")?;
    let moon = named(world, "Moon")?;
    let ship = DVec3::new(1.2e11, 3e9, -7e10);

    println!("\nThe pull on a ship, in m/s^2");
    let (mut other, catalogue) = only_the_bodies(world)?;
    other.run_system_cached_with(add_up, (ship, catalogue.clone()))?;
    println!("After the Sun got one more component");
    other.entity_mut(catalogue[0]).insert(Selected);
    other.run_system_cached_with(add_up, (ship, catalogue))?;

    // ANCHOR: gone
    let mut other = solar_system(&orbiter, start)?;
    app.world_mut().despawn(earth);
    for world in [app.world_mut(), other.world_mut()] {
        for _ in 0..30 {
            advance(world, 86_400.0);
        }
    }
    let [without, with] = [&app, &other].map(|app| app.world().get::<State>(moon));
    // ANCHOR_END: gone
    println!("\nThirty days without the Earth");
    println!("  the Moon orbits: {:?}", app.world().get::<Orbits>(moon));
    println!("  and is where it would have been: {}", without == with);
    Ok(())
}
