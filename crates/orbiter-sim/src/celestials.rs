//! Stars, planets and moons as entities, and the system that moves them.
//!
//! Port of: Src/Orbiter/Body.h, Src/Orbiter/Celbody.cpp, Src/Orbiter/Psys.cpp
//! Not ported: bodies that move by integration, which the original has planned and not
//!   finished

use std::sync::Arc;

use bevy::prelude::*;
use orbiter_core::almanac::{Almanac, Curves};
use orbiter_core::system::{Spin, System};

use crate::air::{Envelope, Terrain};
use crate::{Clock, NextState, SimStep, State, StepPhase};

// ANCHOR: components
/// A star, a planet or a moon, and its place in the catalogue
/// ([`System::bodies`](orbiter_core::system::System::bodies)).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[require(State)]
pub struct Celestial(pub usize);

/// The mass, in kilograms. C++: `Body::mass`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Mass(pub f64);

/// The mean radius, in meters. C++: `Body::size`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Radius(pub f64);

/// How a body turns. C++: `CelestialBody::rot_T` and its neighbors.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Rotation(pub Spin);
// ANCHOR_END: components

// ANCHOR: relation
/// The body that this one goes around. C++: `CelestialBody::cbody`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[relationship(relationship_target = Satellites)]
pub struct Orbits(pub Entity);

/// All bodies that go around this one. Bevy keeps the list; nobody else can change it.
/// C++: `CelestialBody::secondary`.
#[derive(Component, Debug)]
#[relationship_target(relationship = Orbits)]
pub struct Satellites(Vec<Entity>);

impl Satellites {
    /// The bodies, in the order in which they came.
    pub fn iter(&self) -> impl Iterator<Item = Entity> {
        self.0.iter().copied()
    }
}
// ANCHOR_END: relation

// ANCHOR: sky
/// The theories of all bodies, and the entities to which they belong.
///
/// The entities are in the order of the catalogue. Whoever adds up something about all
/// bodies goes through this list, because a query promises no order.
#[derive(Resource)]
pub struct Sky {
    entities: Vec<Entity>,
    almanac: Almanac,
}

/// The curves on which the bodies move during the flight.
#[derive(Resource)]
pub(crate) struct Paths(Curves);

impl Sky {
    /// All bodies in the order of the catalogue, also those that are gone.
    pub fn entities(&self) -> &[Entity] {
        &self.entities
    }

    /// All bodies and their states at a date, in the order of the catalogue.
    pub fn at(&self, date: f64) -> impl Iterator<Item = (Entity, State)> {
        let states = self.almanac.states_at(date).into_iter().map(State::from);
        self.entities.iter().copied().zip(states)
    }

    /// New curves for a way through time, on which [`Self::on`] is fast.
    pub fn curves(&self) -> Curves {
        self.almanac.curves()
    }

    /// Like [`Self::at`], but the curves know most of it, and the theories are asked only
    /// now and then.
    pub fn on(
        &self,
        curves: &mut Curves,
        date: f64,
    ) -> impl Iterator<Item = (Entity, State)> {
        let states = self.almanac.states_on(curves, date);
        let states = states.into_iter().map(State::from);
        self.entities.iter().copied().zip(states)
    }
}
// ANCHOR_END: sky

/// Where all bodies of the world are at a date, on the curves of the flight.
pub(crate) fn places_at(world: &mut World, date: f64) -> Vec<(Entity, State)> {
    let places = world.try_resource_scope(|world, mut paths: Mut<Paths>| {
        let sky = world.get_resource::<Sky>()?;
        Some(sky.on(&mut paths.0, date).collect())
    });
    places.flatten().unwrap_or_default()
}

// ANCHOR: reach
impl Sky {
    /// Whether some bodies should be where a kernel says, and it does not know this date.
    /// They follow a theory then, or an ellipse.
    pub fn is_outside(&self, date: f64) -> bool {
        let reach = self.almanac.reach();
        reach.is_some_and(|[begin, end]| !(begin..=end).contains(&date))
    }
}
// ANCHOR_END: reach

// ANCHOR: spawn
/// Fills the world with the bodies of a system, at the places where they are at the date
/// of the world's clock. C++: `PlanetarySystem::Read`.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
pub fn spawn_system(world: &mut World, system: &System, almanac: Almanac) {
    // On the curves, like everything later: a flight that is saved and loaded goes on
    // with the same bits.
    let mut curves = almanac.curves();
    let states = almanac.states_on(&mut curves, world.resource::<Clock>().date());
    let mut entities: Vec<Entity> = Vec::with_capacity(system.bodies.len());
    for (index, (body, state)) in system.bodies.iter().zip(states).enumerate() {
        let mut entity = world.spawn((
            Name::new(body.name.clone()),
            Celestial(index),
            State::from(state),
            Mass(body.mass),
            Radius(body.radius),
            Rotation(body.spin),
        ));
        // A parent comes before its children, so it has an entity already.
        if let Some(parent) = body.parent {
            entity.insert(Orbits(entities[parent]));
        }
        if let Some(air) = body.atmosphere() {
            entity.insert(Envelope(air));
        }
        if let Some(relief) = &body.relief {
            entity.insert(Terrain(Arc::clone(relief)));
        }
        entities.push(entity.id());
    }
    world.insert_resource(Paths(curves));
    world.insert_resource(Sky { entities, almanac });
}
// ANCHOR_END: spawn

// ANCHOR: move
/// Moves all bodies to the end of the step. C++: `CelestialBody::Update`.
pub(crate) fn move_celestials(
    sky: Res<Sky>,
    mut paths: ResMut<Paths>,
    clock: Res<Clock>,
    mut bodies: Query<&mut NextState, With<Celestial>>,
) {
    for (entity, state) in sky.on(&mut paths.0, clock.next_date()) {
        // A body that is gone needs no place.
        if let Ok(mut next) = bodies.get_mut(entity) {
            next.0 = state;
        }
    }
}
// ANCHOR_END: move

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        SimStep,
        move_celestials
            .in_set(StepPhase::Celestials)
            .run_if(resource_exists::<Sky>),
    );
}

#[cfg(test)]
mod tests {
    use orbiter_core::atmosphere::AirSource;
    use orbiter_core::constants::{GRAVITATIONAL_CONSTANT, MJD_J2000};
    use orbiter_core::elements::{Elements, Orbit};
    use orbiter_core::files::Installation;
    use orbiter_core::glam::DVec3;
    use orbiter_core::gravity::StateVector;
    use orbiter_core::system::{CelestialBody, EpochElements, OrbitSource, Shape};
    use orbiter_golden::assert_near;

    use super::*;
    use crate::{SimulationPlugin, advance};

    const SUN: f64 = 2e30;
    const PLANET: f64 = 6e24;
    const MOON: f64 = 7e22;

    /// A body on a circle, so that no file is needed.
    fn body(name: &str, mass: f64, circle: Option<(usize, f64)>) -> CelestialBody {
        let elements = circle.map(|(_, radius)| EpochElements {
            elements: Elements {
                semi_major_axis: radius,
                ..default()
            },
            epoch: MJD_J2000,
            parent_equator: false,
        });
        CelestialBody {
            name: name.to_owned(),
            parent: circle.map(|(parent, _)| parent),
            mass,
            radius: 1e6,
            orbit: OrbitSource {
                elements,
                ..default()
            },
            spin: Spin::default(),
            shape: Shape::default(),
            air: AirSource::default(),
            relief: None,
        }
    }

    /// A star with a planet and its moon, one day after J2000.
    fn world() -> App {
        let system = System {
            name: "Test".to_owned(),
            bodies: vec![
                body("Star", SUN, None),
                body("Planet", PLANET, Some((0, 1.5e11))),
                body("Moon", MOON, Some((1, 4e8))),
            ],
        };
        let no_files = Installation::new("nowhere");
        let almanac = Almanac::read(&no_files, &system).expect("no body has a theory");
        let mut app = App::new();
        app.add_plugins(SimulationPlugin {
            start: MJD_J2000 + 1.0,
        });
        spawn_system(app.world_mut(), &system, almanac);
        app
    }

    fn entities(app: &App) -> [Entity; 3] {
        let sky = app.world().resource::<Sky>();
        sky.entities().try_into().expect("three bodies")
    }

    fn state(app: &App, body: Entity) -> StateVector {
        (*app.world().get::<State>(body).expect("a body")).into()
    }

    // ANCHOR: test_clock
    #[test]
    fn bodies_move_with_the_clock() {
        let mut app = world();
        let [_, planet, moon] = entities(&app);
        for _ in 0..24 {
            advance(app.world_mut(), 3600.0);
        }
        let circle = Elements {
            semi_major_axis: 4e8,
            ..default()
        };
        let mu = GRAVITATIONAL_CONSTANT * (PLANET + MOON);
        let expected = Orbit::new(circle, mu).state_at(2.0 * 86_400.0);
        let seen = state(&app, moon) - state(&app, planet);
        assert_near(seen.position, expected.position.into(), 1e-12);
        assert_near(seen.velocity, expected.velocity.into(), 1e-12);
    }
    // ANCHOR_END: test_clock

    #[test]
    fn the_center_of_mass_rests() {
        let mut app = world();
        advance(app.world_mut(), 1e6);
        let center: DVec3 = entities(&app)
            .into_iter()
            .zip([SUN, PLANET, MOON])
            .map(|(body, mass)| state(&app, body).position * mass)
            .sum();
        assert!(center.length() / (SUN + PLANET + MOON) < 1e-5);
    }

    #[test]
    fn both_ends_of_a_relation_know_each_other() {
        let app = world();
        let [star, planet, moon] = entities(&app);
        let around = |body: Entity| -> Vec<Entity> {
            let list = app.world().get::<Satellites>(body);
            list.into_iter().flat_map(Satellites::iter).collect()
        };
        assert_eq!(app.world().get(moon), Some(&Orbits(planet)));
        assert_eq!(around(star), [planet]);
        assert_eq!(around(planet), [moon]);
        assert_eq!(around(moon), []);
    }

    #[test]
    fn a_moon_survives_its_planet() {
        let mut app = world();
        let mut other = world();
        let [_, planet, moon] = entities(&app);
        app.world_mut().despawn(planet);
        for app in [&mut app, &mut other] {
            advance(app.world_mut(), 86_400.0);
        }
        assert_eq!(app.world().get::<Orbits>(moon), None);
        // It moves as if nothing had happened: its path comes from a theory.
        let [.., same_moon] = entities(&other);
        assert_eq!(state(&app, moon), state(&other, same_moon));
    }
}
