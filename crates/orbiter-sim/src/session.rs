//! The beginning and the end of a flight, for a program that does more than one.
//!
//! Port of: Src/Orbiter/Orbiter.cpp
//!
//! The original creates everything for a flight in `CreateRenderWindow` and destroys it in
//! `CloseSession`. Whoever adds something has to think of both places. Here everybody says
//! only what belongs to a flight.

use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;
use orbiter_core::docking::Capture;
use orbiter_core::settings::{Physics, Rules};

use crate::bases::{RefuelOnPad, SurfaceBase};
use crate::cargo::CargoInPlace;
use crate::celestials::Celestial;
use crate::collisions::Collisions;
use crate::damage::Failures;
use crate::docking::DockingRules;
use crate::engines::UnlimitedFuel;
use crate::loading::Loaded;
use crate::modules::Complaints;
use crate::radiation::RadiationPressure;
use crate::ships::{Integration, Ship};
use crate::turning::Tides;

// ANCHOR: session
// ANCHOR: labels
/// Something that disappears when the flight ends, with everything that belongs to it.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct OfFlight;

/// Runs once when a flight begins. Its ships and planets are there already.
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BeginFlight;

/// Runs once after a flight. Its ships and planets have gone.
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EndFlight;
// ANCHOR_END: labels

// ANCHOR: renew
/// What a plugin says about its resources.
pub trait FlightResources {
    /// Adds a resource that is as good as new for every flight.
    fn init_flight_resource<R: Resource + FromWorld>(&mut self) -> &mut Self;
}

impl FlightResources for App {
    fn init_flight_resource<R: Resource + FromWorld>(&mut self) -> &mut Self {
        fn renew<R: Resource + FromWorld>(world: &mut World) {
            let new = R::from_world(world);
            world.insert_resource(new);
        }
        self.init_resource::<R>().add_systems(EndFlight, renew::<R>)
    }
}
// ANCHOR_END: renew

// ANCHOR: begin
/// Begins a flight with the rules for which it was loaded. If the scenario has no date, it
/// is `now`. C++: `Orbiter::CreateRenderWindow`.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
pub fn begin(world: &mut World, loaded: Loaded, now: f64) {
    end(world);
    choose(world, &loaded.rules, &loaded.physics);
    world.resource_mut::<Complaints>().0.clear();
    loaded.spawn(world, now);
    world.run_schedule(BeginFlight);
}

/// Ends the flight, if there is one. C++: `Orbiter::CloseSession`.
pub fn end(world: &mut World) {
    clear(world);
    world.run_schedule(EndFlight);
}

/// Takes everything out of the world that belongs to a flight.
pub(crate) fn clear(world: &mut World) {
    let mut gone = world.query_filtered::<Entity, With<OfFlight>>();
    let gone: Vec<_> = gone.iter(world).collect();
    for entity in gone {
        // Perhaps it has gone with something else already.
        if let Ok(entity) = world.get_entity_mut(entity) {
            entity.despawn();
        }
    }
}
// ANCHOR_END: begin
// ANCHOR_END: session

// ANCHOR: choose
/// Tells every part of the simulation what somebody has chosen, before a flight or during
/// it. The flight model and the uneven gravity are read with the ships and the planets, and
/// stay as they were.
pub fn choose(world: &mut World, rules: &Rules, physics: &Physics) {
    let capture = if rules.strict_docking {
        Capture::Strict
    } else {
        Capture::default()
    };
    world.insert_resource(DockingRules(capture));
    world.insert_resource(UnlimitedFuel(rules.unlimited_fuel));
    world.insert_resource(RefuelOnPad(rules.refuel_on_pad));
    world.resource_mut::<Failures>().is_on = rules.damage;
    world.resource_mut::<Collisions>().enabled = physics.collisions;
    world.insert_resource(Tides(physics.tides));
    world.insert_resource(CargoInPlace(physics.cargo_in_place));
    world.insert_resource(RadiationPressure(physics.radiation));
    world.insert_resource(Integration(physics.long_steps));
}
// ANCHOR_END: choose

pub(crate) fn plugin(app: &mut App) {
    app.init_schedule(BeginFlight)
        .init_schedule(EndFlight)
        .register_required_components::<Ship, OfFlight>()
        .register_required_components::<Celestial, OfFlight>()
        .register_required_components::<SurfaceBase, OfFlight>();
}
