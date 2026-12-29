//! Ships as entities, and the system that lets them fall.
//!
//! Port of: Src/Orbiter/Rigidbody.cpp, Src/Orbiter/Vesselbase.cpp, Src/Orbiter/Psys.cpp
//! Not ported: everything that a ship can do by itself (Volume 2)

use std::sync::Arc;

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::encke::LongSteps;
use orbiter_core::flight::{Attractor, Field, Flight, Lumps};
use orbiter_core::gravity::StateVector;
use orbiter_core::harmonics::Harmonics;

use crate::celestials::{
    Celestial, Mass, Orbits, Radius, Rotation, Sky, move_celestials,
};
use crate::ground::Landed;
use crate::{Clock, NextState, SimStep, State, StepPhase};

// ANCHOR: ship
/// Something that falls, and pulls nobody.
#[derive(Component, Clone, Copy, Debug, Default)]
#[require(State, Course)]
pub struct Ship;

/// The state of a ship as seen from the body that it [`Orbits`].
///
/// This is what the ship really remembers, and its [`State`] follows from it. Near the
/// Earth it keeps four more digits. Nobody but the system that moves the ship needs it.
/// C++: `RigidBody::cpos`, `cvel`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Course(pub(crate) StateVector);
// ANCHOR_END: ship

// ANCHOR: launch
/// Puts a ship into the world, with a state as seen from a body. Returns `None` if there is
/// no such body.
pub fn launch(
    world: &mut World,
    name: impl Into<Name>,
    body: Entity,
    state: StateVector,
) -> Option<Entity> {
    let center = StateVector::from(*world.get::<State>(body)?);
    let ship = world.spawn((
        name.into(),
        Ship,
        Course(state),
        State::from(center + state),
        Orbits(body),
    ));
    Some(ship.id())
}
// ANCHOR_END: launch

/// The field of a body that is not a ball. Without this component, a body pulls as if all
/// its mass were in its center.
#[derive(Component, Clone, Debug)]
pub struct Uneven(pub Arc<Harmonics>);

// ANCHOR: integration
/// How ships are moved when a step covers a large part of their orbit.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Integration(pub LongSteps);
// ANCHOR_END: integration

// ANCHOR: gravity
/// Everything that pulls during the current step.
#[derive(Resource, Default)]
pub(crate) struct Gravity {
    /// The bodies, in the order in which `field` has them.
    entities: Vec<Entity>,
    field: Field,
}

impl Gravity {
    /// Where a body is at the end of the step.
    pub(crate) fn next_state(&self, body: Entity) -> Option<StateVector> {
        let index = self.entities.iter().position(|&other| other == body)?;
        Some(self.field.bodies[index].ends[1])
    }
}

/// What the gravity of a body needs.
#[derive(QueryData)]
struct Attracting {
    entity: Entity,
    mass: &'static Mass,
    state: &'static State,
    next: &'static NextState,
    rotation: &'static Rotation,
    uneven: Option<&'static Uneven>,
}

/// Notes from where to where all bodies move in this step.
fn collect_gravity(
    sky: Res<Sky>,
    clock: Res<Clock>,
    mut gravity: ResMut<Gravity>,
    bodies: Query<Attracting, With<Celestial>>,
) {
    let present = bodies.iter_many(sky.entities()).flatten();
    let (entities, bodies) = present
        .map(|body| {
            let attractor = Attractor {
                mu: GRAVITATIONAL_CONSTANT * body.mass.0,
                ends: [(*body.state).into(), body.next.0.into()],
                lumps: body.uneven.map(|uneven| Lumps {
                    field: Arc::clone(&uneven.0),
                    spin: body.rotation.0,
                }),
            };
            (body.entity, attractor)
        })
        .unzip();
    *gravity = Gravity {
        entities,
        field: Field {
            date: clock.date(),
            step: clock.step(),
            bodies,
        },
    };
}
// ANCHOR_END: gravity

// ANCHOR: fall
/// A ship that does not stand on the ground.
type Flying = (With<Ship>, Without<Landed>);

/// Moves all flying ships to the end of the step.
fn fall(
    gravity: Res<Gravity>,
    integration: Res<Integration>,
    bodies: Query<(&Radius, &Rotation)>,
    mut ships: Query<
        (Entity, &State, &mut Course, &mut NextState, Option<&Orbits>),
        Flying,
    >,
    mut commands: Commands,
) {
    let Gravity { entities, field } = &*gravity;
    for (ship, state, mut course, mut next, orbits) in &mut ships {
        let known = orbits.and_then(|orbits| {
            let center = entities.iter().position(|&body| body == orbits.0)?;
            let state = course.0;
            Some(Flight { center, state })
        });
        // A ship that has just come, or whose planet is gone, looks around.
        let Some(flight) = known.or_else(|| Flight::new((*state).into(), field)) else {
            continue;
        };
        if let Ok((radius, Rotation(spin))) = bodies.get(entities[flight.center])
            && let Some((time, state)) = flight.touchdown(field, radius.0)
        {
            let date = field.date + time / DAY;
            let landed = Landed::touching(state, spin, radius.0, date);
            course.0 = landed.state_at(spin, field.date + field.step / DAY);
            next.0 = (field.bodies[flight.center].ends[1] + course.0).into();
            let ground = Orbits(entities[flight.center]);
            commands.entity(ship).insert((landed, ground));
            continue;
        }
        let flight = flight.after_any(field, integration.0).from_strongest(field);
        let center = field.bodies[flight.center].ends[1];
        course.0 = flight.state;
        next.0 = (center + flight.state).into();
        let strongest = Orbits(entities[flight.center]);
        if orbits != Some(&strongest) {
            commands.entity(ship).insert(strongest);
        }
    }
}
// ANCHOR_END: fall

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Gravity>()
        .init_resource::<Integration>()
        .add_systems(
            SimStep,
            collect_gravity
                .in_set(StepPhase::Celestials)
                .after(move_celestials)
                .run_if(resource_exists::<Sky>),
        )
        .add_systems(SimStep, fall.in_set(StepPhase::Vessels));
}

#[cfg(test)]
pub(crate) mod tests {
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};
    use orbiter_core::almanac::Almanac;
    use orbiter_core::constants::MJD_J2000;
    use orbiter_core::elements::{Elements, Orbit};
    use orbiter_core::files::Installation;
    use orbiter_core::glam::DVec3;
    use orbiter_core::system::{
        CelestialBody, EpochElements, OrbitSource, Shape, Spin, System,
    };

    use super::*;
    use crate::celestials::{Satellites, spawn_system};
    use crate::{SimulationPlugin, advance};

    const EARTH: f64 = 5.97e24;
    pub(crate) const MU: f64 = GRAVITATIONAL_CONSTANT * EARTH;

    /// A star, a planet and a moon, on circles.
    pub(crate) fn world() -> (App, [Entity; 3]) {
        let body =
            |name: &str, mass: f64, circle: Option<(usize, f64)>| CelestialBody {
                name: name.to_owned(),
                parent: circle.map(|(parent, _)| parent),
                mass,
                radius: 1e6,
                orbit: OrbitSource {
                    elements: circle.map(|(_, radius)| EpochElements {
                        elements: Elements {
                            semi_major_axis: radius,
                            ..default()
                        },
                        epoch: MJD_J2000,
                        parent_equator: false,
                    }),
                    ..default()
                },
                spin: Spin::default(),
                shape: Shape::default(),
            };
        let system = System {
            name: "Test".to_owned(),
            bodies: vec![
                body("Star", 2e30, None),
                body("Planet", EARTH, Some((0, 1.5e11))),
                body("Moon", 7.3e22, Some((1, 3.8e8))),
            ],
        };
        let no_files = Installation::new("nowhere");
        let almanac = Almanac::read(&no_files, &system).expect("no body has a theory");
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: MJD_J2000 });
        spawn_system(app.world_mut(), &system, almanac);
        let sky = app.world().resource::<Sky>();
        let entities = sky.entities().try_into().expect("three bodies");
        (app, entities)
    }

    pub(crate) fn circle(mu: f64, radius: f64) -> StateVector {
        StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::Z * (mu / radius).sqrt(),
        }
    }

    pub(crate) fn seen(app: &App, body: Entity, center: Entity) -> StateVector {
        let state = |body: Entity| -> StateVector {
            (*app.world().get::<State>(body).expect("a body")).into()
        };
        state(body) - state(center)
    }

    #[test]
    fn a_ship_falls_around_a_planet_that_moves() {
        let (mut app, [_, planet, _]) = world();
        let start = circle(MU, 7e6);
        let ship = launch(app.world_mut(), "GL-01", planet, start).expect("a planet");
        for _ in 0..600 {
            advance(app.world_mut(), 10.0);
        }
        // Star and moon pull it only a few meters away from Kepler's orbit.
        let expected = Orbit::from_state(start, MU).state_at(6000.0).position;
        let error = (seen(&app, ship, planet).position - expected).length();
        assert!((0.1..20.0).contains(&error), "{error}");
        assert_eq!(app.world().get(ship), Some(&Orbits(planet)));
    }

    #[test]
    fn a_ship_finds_its_planet_by_itself() {
        let (mut app, [star, planet, moon]) = world();
        let mut state = *app.world().get::<State>(moon).expect("a moon");
        state.position.y += 3e6;
        let near_moon = app.world_mut().spawn((Ship, state)).id();
        let ship = launch(app.world_mut(), "GL-01", planet, circle(MU, 7e6))
            .expect("a planet");
        advance(app.world_mut(), 0.1);
        assert_eq!(app.world().get(near_moon), Some(&Orbits(moon)));

        // Without the planet, the star is the strongest.
        app.world_mut().despawn(planet);
        advance(app.world_mut(), 0.1);
        assert_eq!(app.world().get(ship), Some(&Orbits(star)));
        let around: Vec<_> = app
            .world()
            .get::<Satellites>(star)
            .into_iter()
            .flat_map(Satellites::iter)
            .collect();
        assert_eq!(around, [ship]);
    }

    // ANCHOR: test_order
    #[test]
    fn no_two_systems_race() {
        let (mut app, [_, planet, _]) = world();
        launch(app.world_mut(), "GL-01", planet, circle(MU, 7e6));
        app.edit_schedule(SimStep, |schedule| {
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
        });
        advance(app.world_mut(), 1.0);
    }
    // ANCHOR_END: test_order

    #[test]
    fn the_same_steps_give_the_same_flight() {
        let fly = || {
            let (mut app, [_, planet, _]) = world();
            let ship = launch(app.world_mut(), "GL-01", planet, circle(MU, 7e6));
            for number in 0..100 {
                advance(app.world_mut(), f64::from(number % 7) + 0.1);
            }
            seen(&app, ship.expect("a planet"), planet)
        };
        assert_eq!(fly(), fly());
    }
}
