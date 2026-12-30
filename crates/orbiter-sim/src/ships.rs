//! Ships as entities, and the system that lets them fall.
//!
//! Port of: Src/Orbiter/Rigidbody.cpp, Src/Orbiter/Vesselbase.cpp, Src/Orbiter/Psys.cpp
//!
//! What a ship can do by itself begins in `vessels.rs`.

use std::sync::Arc;

use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::encke::LongSteps;
use orbiter_core::flight::{Attractor, Field, Flight, Lumps};
use orbiter_core::gravity::StateVector;
use orbiter_core::harmonics::Harmonics;
use orbiter_core::surroundings::Neighborhood;
use orbiter_core::system::Spin;

use crate::air::Worlds;
use crate::celestials::{Celestial, Mass, Orbits, Rotation, Sky, move_celestials};
use crate::ground::Landed;
use crate::session::FlightResources;
use crate::turning::Attitude;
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
/// Puts a ship into the world, with a state as seen from a body. Returns `None` if
/// there is no such body.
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

/// How a body pulls while it stands still.
pub(crate) fn attractor(
    world: &World,
    body: Entity,
    state: StateVector,
) -> Option<Attractor> {
    let Rotation(spin) = world.get(body)?;
    let lumps = world.get::<Uneven>(body).map(|uneven| Lumps {
        field: Arc::clone(&uneven.0),
        spin: *spin,
    });
    Some(Attractor {
        mu: GRAVITATIONAL_CONSTANT * world.get::<Mass>(body)?.0,
        ends: [state; 2],
        lumps,
    })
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

// ANCHOR: voyage
/// A ship on its way, and what changes when it moves.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct Traveler {
    pub(crate) ship: Entity,
    state: &'static State,
    course: &'static mut Course,
    next: &'static mut NextState,
    orbits: Option<&'static Orbits>,
}

/// What a system needs to move ships.
#[derive(SystemParam)]
pub(crate) struct Voyage<'w, 's> {
    gravity: Res<'w, Gravity>,
    worlds: Worlds<'w, 's>,
    commands: Commands<'w, 's>,
}

impl Voyage<'_, '_> {
    /// Everything that pulls during the step.
    pub(crate) fn field(&self) -> &Field {
        &self.gravity.field
    }

    /// The flight of a ship at the beginning of the step. `None` if there is no body at
    /// all.
    pub(crate) fn flight_of(&self, ship: &TravelerItem) -> Option<Flight> {
        let Gravity { entities, field } = &*self.gravity;
        let known = ship.orbits.and_then(|orbits| {
            let center = entities.iter().position(|&body| body == orbits.0)?;
            let state = ship.course.0;
            Some(Flight { center, state })
        });
        // A ship that has just come, or whose planet is gone, looks around.
        known.or_else(|| Flight::new((*ship.state).into(), field))
    }

    /// The flight of a ship that has a state, as seen from a body.
    pub(crate) fn flight_around(
        &self,
        body: Entity,
        state: StateVector,
    ) -> Option<Flight> {
        let center = self.gravity.entities.iter().position(|&it| it == body)?;
        Some(Flight { center, state })
    }

    /// The body around which a ship flies.
    pub(crate) fn neighborhood(&self, flight: &Flight) -> Option<Neighborhood<'_>> {
        self.worlds
            .neighborhood(self.gravity.entities[flight.center])
    }

    /// Notes where a ship is at the end of the step.
    pub(crate) fn end(&mut self, ship: &mut TravelerItem, flight: Flight) {
        let Gravity { entities, field } = &*self.gravity;
        let center = field.bodies[flight.center].ends[1];
        ship.course.0 = flight.state;
        ship.next.0 = (center + flight.state).into();
        let body = Orbits(entities[flight.center]);
        if ship.orbits != Some(&body) {
            self.commands.entity(ship.ship).insert(body);
        }
    }
}
// ANCHOR_END: voyage

// ANCHOR: contact
/// The moment in which a flight ends on the ground.
pub(crate) struct Contact {
    center: usize,
    /// The state then, as seen from the body.
    pub(crate) state: StateVector,
    pub(crate) date: f64,
    /// The distance of the ground from the center of the body.
    pub(crate) radius: f64,
    pub(crate) spin: Spin,
}

/// Where a ship is during a step, for everything outside that may push it.
#[derive(Clone, Copy)]
pub(crate) struct Passage<'a> {
    pub(crate) course: StateVector,
    pub(crate) body: Neighborhood<'a>,
    /// The date at the beginning of the step, and its length in seconds.
    pub(crate) times: [f64; 2],
    /// Whether the ship can reach the ground.
    pub(crate) is_low: bool,
}

impl Voyage<'_, '_> {
    /// The way of a ship that is pushed with an acceleration at most, in m/s².
    pub(crate) fn passage(
        &self,
        flight: &Flight,
        acceleration: f64,
    ) -> Option<Passage<'_>> {
        /// No ship is larger than this, in meters.
        const LARGEST: f64 = 1e3;
        let field = self.field();
        let body = self.neighborhood(flight)?;
        let aside = acceleration * field.step.powi(2) / 2.0;
        let highest = body.radius + body.highest() + aside + LARGEST;
        Some(Passage {
            course: flight.state,
            body,
            times: [field.date, field.step],
            is_low: flight.touchdown(field, highest).is_some(),
        })
    }

    /// Where a ship is at the end of the step, if its center is in the ground then.
    pub(crate) fn buried(&self, flight: &Flight) -> Option<Contact> {
        let field = self.field();
        let body = self.neighborhood(flight)?;
        let date = field.date + field.step / DAY;
        let place = body.spin.attitude_at(date).inverse() * flight.state.position;
        let radius = body.radius + body.ground(place.into()).elevation;
        (place.length() < radius).then_some(Contact {
            center: flight.center,
            state: flight.state,
            date,
            radius,
            spin: *body.spin,
        })
    }

    /// The flight of a ship at the beginning of the step. If the ship reaches the
    /// ground in this step, it stands there, and the answer is `None`.
    pub(crate) fn begin(&mut self, ship: &mut TravelerItem) -> Option<Flight> {
        let flight = self.flight_of(ship)?;
        let Some(contact) = self.contact(&flight) else {
            return Some(flight);
        };
        let Contact { state, spin, .. } = contact;
        let landed = Landed::touching(state, &spin, contact.radius, contact.date);
        self.stop(ship, &contact, landed);
        None
    }

    /// Where a flight reaches the ground in this step.
    pub(crate) fn contact(&self, flight: &Flight) -> Option<Contact> {
        let field = self.field();
        let body = self.neighborhood(flight)?;
        let ground = |time: f64, state: StateVector| {
            let to_body = body.spin.attitude_at(field.date + time / DAY).inverse();
            let place = (to_body * state.position).into();
            body.radius + body.ground(place).elevation
        };
        // The ground is as high as below the ship, or rather as where it would come down.
        let (time, state) = flight.touchdown(field, ground(0.0, flight.state))?;
        let radius = ground(time, state);
        let (time, state) = flight.touchdown(field, radius)?;
        Some(Contact {
            center: flight.center,
            state,
            date: field.date + time / DAY,
            radius,
            spin: *body.spin,
        })
    }

    /// Lets a ship stand on the ground from now on.
    pub(crate) fn stop(
        &mut self,
        ship: &mut TravelerItem,
        contact: &Contact,
        landed: Landed,
    ) {
        let field = &self.gravity.field;
        let state = landed.state_at(&contact.spin, field.date + field.step / DAY);
        let center = contact.center;
        self.end(ship, Flight { center, state });
        self.commands.entity(ship.ship).insert(landed);
    }
}
// ANCHOR_END: contact

// ANCHOR: fall
/// A ship that does not stand on the ground, and is no more than a point.
type Flying = (With<Ship>, Without<Landed>, Without<Attitude>);

/// Moves all flying ships to the end of the step.
fn fall(
    integration: Res<Integration>,
    mut voyage: Voyage,
    mut ships: Query<Traveler, Flying>,
) {
    for mut ship in &mut ships {
        if let Some(flight) = voyage.begin(&mut ship) {
            let field = voyage.field();
            let flight = flight.after_any(field, integration.0).from_strongest(field);
            voyage.end(&mut ship, flight);
        }
    }
}
// ANCHOR_END: fall

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<Gravity>()
        .init_flight_resource::<Integration>()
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
    use orbiter_core::atmosphere::AirSource;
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
                air: AirSource::default(),
                relief: None,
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
