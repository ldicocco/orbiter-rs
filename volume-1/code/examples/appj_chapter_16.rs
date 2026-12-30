// harness: run data
//! Appendix J: answers to the exercises of Chapter 16.

use bevy::prelude::*;
use orbiter_core::almanac::Almanac;
use orbiter_core::constants::{ASTRONOMICAL_UNIT, DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::Date;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::files::Installation;
use orbiter_core::system::System;
use orbiter_sim::celestials::{Celestial, Mass, Orbits, Satellites, Sky, spawn_system};
use orbiter_sim::{
    Clock, NextState, SimStep, SimulationPlugin, State, StepPhase, advance,
};

// ANCHOR: chain
fn chain(names: Query<(Entity, &Name)>, around: Query<&Orbits>) {
    let triton = names.iter().find(|(_, name)| name.as_str() == "Triton");
    let Some((triton, _)) = triton else { return };
    let mut chain = vec![triton];
    while let Ok(Orbits(next)) = around.get(chain[chain.len() - 1]) {
        chain.push(*next);
    }
    // Bevy's own way.
    let ancestors: Vec<Entity> = around.iter_ancestors(triton).collect();
    assert_eq!(chain[1..], ancestors);

    let chain: Vec<_> = chain
        .into_iter()
        .filter_map(|body| Some(names.get(body).ok()?.1.as_str()))
        .collect();
    println!("  {}", chain.join(" > "));
}
// ANCHOR_END: chain

// ANCHOR: families
fn families(
    sky: Res<Sky>,
    planets: Query<(&Name, &Mass, &Satellites)>,
    masses: Query<&Mass>,
) {
    for (name, own, satellites) in planets.iter_many(sky.entities()).flatten() {
        let sum: f64 = masses
            .iter_many(satellites.iter())
            .flatten()
            .map(|mass| mass.0)
            .sum();
        let (count, share) = (satellites.iter().count(), sum / own.0);
        println!("  {name:<9}{count:>2} with {share:.6} of its mass");
    }
}
// ANCHOR_END: families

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

// ANCHOR: order
fn order(bodies: Query<&Name, With<Celestial>>) {
    let names: Vec<_> = bodies.iter().take(12).map(Name::as_str).collect();
    println!("  {}", names.join(", "));
}
// ANCHOR_END: order

// ANCHOR: comet
/// A path that is an ellipse around the Sun, and the date of its perihelion.
#[derive(Component)]
struct Kepler {
    orbit: Orbit,
    perihelion: f64,
}

fn move_comets(
    clock: Res<Clock>,
    sun: Single<&NextState, (With<Celestial>, Without<Orbits>)>,
    mut comets: Query<(&Kepler, &mut NextState), Without<Celestial>>,
) {
    for (kepler, mut next) in &mut comets {
        let time = (clock.next_date() - kepler.perihelion) * DAY;
        next.0 = (kepler.orbit.state_at(time) + sun.0.into()).into();
    }
}
// ANCHOR_END: comet

// ANCHOR: tank
#[derive(Component)]
#[relationship(relationship_target = Tanks)]
struct PartOf(Entity);

#[derive(Component)]
#[relationship_target(relationship = PartOf, linked_spawn)]
struct Tanks(Vec<Entity>);
// ANCHOR_END: tank

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?.without_air();
    let almanac = Almanac::read(&orbiter, &system)?;
    let mut app = App::new();
    let start = Date::new(2026, 12, 29).mjd();
    app.add_plugins(SimulationPlugin { start });
    spawn_system(app.world_mut(), &system, almanac);

    println!("Exercise 1: from Triton to the Sun");
    app.world_mut().run_system_cached(chain)?;

    println!("\nExercise 2: families");
    app.world_mut().run_system_cached(families)?;

    println!("\nExercise 3: a satellite of the Moon");
    let (mut world, bodies) = only_the_bodies(app.world())?;
    world.run_system_cached(order)?;
    let is_moon = |body: &&Entity| {
        let name = world.get::<Name>(**body);
        name.is_some_and(|name| name.as_str() == "Moon")
    };
    let moon = *bodies.iter().find(is_moon).ok_or("no Moon")?;
    world.spawn(Orbits(moon));
    world.run_system_cached(order)?;

    println!("\nExercise 4: Halley's comet");
    // ANCHOR: halley
    let elements = Elements {
        semi_major_axis: 17.86 * ASTRONOMICAL_UNIT,
        eccentricity: 0.9679,
        ..default()
    };
    let sun = GRAVITATIONAL_CONSTANT * system.bodies[0].mass;
    let kepler = Kepler {
        orbit: Orbit::new(elements, sun),
        perihelion: Date::new(1986, 2, 9).mjd(),
    };
    let halley = app.world_mut().spawn((kepler, State::default())).id();
    app.add_systems(
        SimStep,
        move_comets
            .after(StepPhase::Celestials)
            .before(StepPhase::Publish),
    );
    advance(app.world_mut(), 1.0);
    // ANCHOR_END: halley
    let state = app.world().get::<State>(halley).ok_or("no comet")?;
    println!(
        "  {:.1} AU from the center, {:.2} km/s",
        state.position.length() / ASTRONOMICAL_UNIT,
        state.velocity.length() / 1e3
    );

    println!("\nExercise 5: a ship and its tanks");
    // ANCHOR: despawn
    let mut world = World::new();
    let ship = world.spawn_empty().id();
    let tanks = [(); 2].map(|()| world.spawn(PartOf(ship)).id());
    world.despawn(ship);
    let left = tanks.map(|tank| world.get_entity(tank).is_ok());
    // ANCHOR_END: despawn
    println!("  are the tanks still there? {left:?}");
    Ok(())
}
