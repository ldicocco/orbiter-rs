//! A small world in which somebody can try a ship, without the files of the original.
//!
//! New: the original has no tests, and its plugins cannot be tried without the program.

use bevy::prelude::*;
use orbiter_core::almanac::Almanac;
use orbiter_core::atmosphere::AirSource;
use orbiter_core::constants::{ASTRONOMICAL_UNIT, GRAVITATIONAL_CONSTANT, MJD_J2000};
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::scenario::{self, Notes, Relative, Whereabouts};
use orbiter_core::system::{CelestialBody, OrbitSource, Shape, Spin, System};
use orbiter_core::vessel::FlightModel;

use crate::loading::{self, LoadError, Shipyard};
use crate::modules::Programs;
use crate::{SimulationPlugin, advance};

// ANCHOR: trial
/// A star like the Sun, and a ship that flies around it as far away as the Earth, with its
/// back to the light.
pub struct Trial {
    /// The program, without a window.
    pub app: App,
    /// The ship.
    pub ship: Entity,
}

impl Trial {
    /// Makes this world, with a plugin and a ship. The folder is that of an add-on. The
    /// notes are what a scenario says about the ship.
    pub fn new(
        plugin: fn(&mut App),
        folder: &str,
        class: &str,
        notes: Notes,
    ) -> Result<Self, LoadError> {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: MJD_J2000 });
        plugin(&mut app);
        let world = app.world_mut();
        let orbiter = Installation::new(folder);
        let system = lonely_star();
        let almanac = Almanac::read(&orbiter, &system)?;
        crate::celestials::spawn_system(world, &system, almanac);
        world.insert_resource(Shipyard {
            orbiter: world.resource::<Programs>().install(orbiter),
            model: FlightModel::default(),
        });
        let sun = &system.bodies[0];
        let speed = (GRAVITATIONAL_CONSTANT * sun.mass / ASTRONOMICAL_UNIT).sqrt();
        let circle = StateVector {
            position: DVec3::Z * ASTRONOMICAL_UNIT,
            velocity: DVec3::X * speed,
        };
        let ship = scenario::Ship {
            name: class.to_owned(),
            class: class.to_owned(),
            place: Whereabouts::Orbiting {
                body: sun.name.clone(),
                relative: Some(Relative::State(circle)),
            },
            partners: Vec::new(),
            notes,
        };
        let ship = loading::add(world, ship)?;
        Ok(Self { app, ship })
    }

    /// Lets time pass, in steps of so many seconds.
    pub fn fly(&mut self, steps: usize, step: f64) {
        for _ in 0..steps {
            advance(self.app.world_mut(), step);
        }
    }

    /// A part of the ship.
    ///
    /// # Panics
    ///
    /// If the ship does not have it. This is a test, after all.
    #[track_caller]
    pub fn part<T: Component>(&self) -> &T {
        let part = self.app.world().get(self.ship);
        part.expect("the ship has this part")
    }
}
// ANCHOR_END: trial

fn lonely_star() -> System {
    let sun = CelestialBody {
        name: "Sun".to_owned(),
        parent: None,
        mass: 1.989e30,
        radius: 6.96e8,
        orbit: OrbitSource::default(),
        spin: Spin::default(),
        shape: Shape::default(),
        air: AirSource::default(),
        relief: None,
    };
    System {
        name: "Trial".to_owned(),
        bodies: vec![sun],
    }
}
