//! The simulated world: bodies are entities, their states are components, and one
//! schedule moves them all from one instant to the next.
//!
//! Port of: Src/Orbiter/Psys.cpp, Src/Orbiter/Body.h
//!
//! The crate uses Bevy's ECS without a renderer, so a simulation can run in a test, on a
//! server or in a terminal.

pub mod air;
pub mod air_pilot;
pub mod animations;
pub mod arm;
pub mod ascent;
pub mod attachments;
pub mod autopilots;
pub mod bases;
pub mod bay;
pub mod cabin;
pub mod cargo;
pub mod celestials;
pub mod cockpit_light;
pub mod collisions;
pub mod composites;
mod cues;
pub mod damage;
pub mod displays;
pub mod docking;
pub mod editing;
pub mod engines;
pub mod facts;
pub mod feet;
pub mod forces;
pub mod ground;
pub mod hud;
pub mod jump;
pub mod lamps;
pub mod loading;
pub mod modules;
pub mod noises;
pub mod orders;
mod outfit;
pub mod panels;
pub mod parachutes;
pub mod pilot;
pub mod playback;
pub mod pods;
pub mod predictions;
pub mod radiation;
pub mod radio;
pub mod ramjets;
pub mod recorder;
pub mod session;
pub mod ships;
pub mod stack;
pub mod trial;
pub mod turning;
pub mod vessels;

use bevy::ecs::schedule::{ScheduleLabel, SingleThreadedExecutor};
use bevy::prelude::*;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::time::SimClock;

use crate::modules::LongestStep;
use crate::pilot::Pilot;
use crate::playback::Playing;

// ANCHOR: schedule
/// The schedule that computes one step of the simulation.
///
/// It is not one of Bevy's: its length is that of a frame multiplied by the time warp,
/// and a program without frames runs it as often as it likes. See [`advance`].
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SimStep;

/// The phases of a step, in the order of the original's `PlanetarySystem::Update`.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepPhase {
    /// Stars, planets and moons move to the end of the step.
    Celestials,
    /// Engines, air and ground act on every vessel.
    Forces,
    /// Vessels docked to each other move as one body.
    Composites,
    /// Single vessels move.
    Vessels,
    /// The new states become the current ones.
    Publish,
}
// ANCHOR_END: schedule

// ANCHOR: state
/// Where a body is and how fast it moves, in the global frame of the original
/// (left-handed, in meters, with the center of the solar system as its origin).
///
/// During a step this is the state at its beginning, and nobody changes it: all systems
/// see the same instant. C++: `S0`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
#[require(NextState)]
pub struct State {
    /// The position, in meters.
    pub position: DVec3,
    /// The velocity, in meters per second.
    pub velocity: DVec3,
}

/// The state at the end of the step, written by the system that moves the body.
/// C++: `S1`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct NextState(pub State);
// ANCHOR_END: state

impl From<StateVector> for State {
    fn from(StateVector { position, velocity }: StateVector) -> Self {
        Self { position, velocity }
    }
}

impl From<State> for StateVector {
    fn from(State { position, velocity }: State) -> Self {
        Self { position, velocity }
    }
}

/// The clock of the world.
#[derive(Resource, Deref, DerefMut, Clone, Debug)]
pub struct Clock(pub SimClock);

/// Sets up the clock, the phases of [`SimStep`] and the systems that move bodies. The
/// bodies themselves come from [`celestials::spawn_system`].
pub struct SimulationPlugin {
    /// The Modified Julian Date at which the simulation starts.
    pub start: f64,
}

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        use StepPhase::*;
        app.insert_resource(Clock(SimClock::new(self.start)))
            // ANCHOR: executor
            // Waking up a thread takes longer than most of the systems.
            .edit_schedule(SimStep, |step| {
                step.set_executor(SingleThreadedExecutor::new());
            })
            // ANCHOR_END: executor
            .configure_sets(
                SimStep,
                (Celestials, Forces, Composites, Vessels, Publish).chain(),
            )
            .add_systems(SimStep, publish.in_set(Publish))
            .add_observer(start_with_equal_states)
            .add_plugins((
                (
                    celestials::plugin,
                    ships::plugin,
                    ground::plugin,
                    feet::plugin,
                ),
                (turning::plugin, engines::plugin, air::plugin),
                (
                    (ramjets::plugin, damage::plugin, cabin::plugin),
                    (modules::plugin, radiation::plugin),
                ),
                composites::plugin,
                docking::plugin,
                (attachments::plugin, cargo::plugin, collisions::plugin),
                (pods::plugin, parachutes::plugin),
                (stack::plugin, ascent::plugin, arm::plugin),
                (session::plugin, loading::plugin, bases::plugin),
                (recorder::plugin, playback::plugin),
                pilot::plugin,
                autopilots::plugin,
                animations::plugin,
                displays::plugin,
                hud::plugin,
            ));
    }
}

// ANCHOR: advance
/// Computes one step, for a frame that took `frame` seconds of real time.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`].
pub fn advance(world: &mut World, frame: f64) {
    world.resource_mut::<Clock>().begin_step(frame);
    world.run_schedule(SimStep);
    world.resource_mut::<Clock>().end_step();
    playback::leap(world);
}
// ANCHOR_END: advance

// ANCHOR: frame
/// Computes everything that happens during a frame. This is one step, except if a ship
/// needs shorter ones.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`].
pub fn advance_frame(world: &mut World, frame: f64) {
    /// So many steps fit into a frame. If this is not enough, they become longer.
    const MOST: f64 = 100.0;
    let seconds = frame * world.resource::<Clock>().warp();
    let mut own = world.query_filtered::<&LongestStep, Without<Playing>>();
    let own = own.iter(world).map(|LongestStep(longest)| *longest);
    let longest = own.fold(f64::INFINITY, f64::min);
    let longest =
        stack::longest_step(world).map_or(longest, |other| longest.min(other));
    let steps = (seconds / longest).ceil().clamp(1.0, MOST);
    let mut pilots = world.query::<(Entity, &Pilot)>();
    let pilots: Vec<_> = pilots
        .iter(world)
        .map(|(ship, pilot)| (ship, pilot.clone()))
        .collect();
    for _ in 0..steps as usize {
        // The hands stay on the stick during the whole frame.
        for (ship, hands) in &pilots {
            if let Some(mut pilot) = world.get_mut::<Pilot>(*ship) {
                pilot.clone_from(hands);
            }
        }
        advance(world, frame / steps);
    }
}
// ANCHOR_END: frame

fn publish(mut bodies: Query<(&mut State, &NextState)>) {
    for (mut state, next) in &mut bodies {
        state.set_if_neq(next.0);
    }
}

/// A body that no system moves stays where it was put.
fn start_with_equal_states(
    added: On<Insert<State>>,
    mut bodies: Query<(&State, &mut NextState)>,
) {
    if let Ok((state, mut next)) = bodies.get_mut(added.entity) {
        next.0 = *state;
    }
}

#[cfg(test)]
mod tests {
    use orbiter_core::constants::MJD_J2000;
    use orbiter_golden::assert_close;

    use super::*;

    /// Two bodies that pull each other together, each looking at the other.
    #[derive(Component)]
    struct Attracted;

    fn attract(
        clock: Res<Clock>,
        mut bodies: Query<(Entity, &mut NextState), With<Attracted>>,
        others: Query<(Entity, &State), With<Attracted>>,
    ) {
        for (entity, mut next) in &mut bodies {
            let own = others.get(entity).unwrap().1;
            let pull: DVec3 = others
                .iter()
                .filter(|(other, _)| *other != entity)
                .map(|(_, other)| other.position - own.position)
                .sum();
            next.0.velocity = own.velocity + pull * clock.step();
            next.0.position = own.position + next.0.velocity * clock.step();
        }
    }

    fn world() -> App {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: MJD_J2000 });
        app
    }

    #[test]
    fn all_systems_see_the_same_instant() {
        let mut app = world();
        app.add_systems(SimStep, attract.in_set(StepPhase::Vessels));
        for x in [-1.0, 1.0] {
            let position = DVec3::X * x;
            app.world_mut().spawn((
                Attracted,
                State {
                    position,
                    ..default()
                },
            ));
        }
        for _ in 0..10 {
            advance(app.world_mut(), 0.01);
        }
        // If the second body saw the first one's new place, the symmetry would be lost.
        let mut states = app.world_mut().query::<&State>();
        let center: DVec3 = states.iter(app.world()).map(|s| s.position).sum();
        assert_eq!(center, DVec3::ZERO);
    }

    #[test]
    fn the_phases_run_in_the_order_of_the_original() {
        #[derive(Resource, Default)]
        struct Log(Vec<StepPhase>);

        use StepPhase::*;
        let order = [Celestials, Forces, Composites, Vessels, Publish];
        let mut app = world();
        app.init_resource::<Log>();
        for phase in order.into_iter().rev() {
            let note = move |mut log: ResMut<Log>| log.0.push(phase);
            app.add_systems(SimStep, note.in_set(phase));
        }
        advance(app.world_mut(), 1.0);
        assert_eq!(app.world().resource::<Log>().0, order);
    }

    #[test]
    fn a_body_that_nothing_moves_stays() {
        let mut app = world();
        let state = State {
            position: DVec3::splat(7.0),
            velocity: DVec3::X,
        };
        let body = app.world_mut().spawn(state).id();
        advance(app.world_mut(), 1.0);
        assert_eq!(app.world().get::<State>(body), Some(&state));
    }

    #[test]
    fn time_warp_lengthens_the_step() {
        let mut app = world();
        app.world_mut()
            .resource_mut::<Clock>()
            .set_warp(1000.0, 0.0);
        advance(app.world_mut(), 0.02);
        assert_close(app.world().resource::<Clock>().now(), 20.0, 1e-14);
    }
}
