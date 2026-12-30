//! A ship and somebody who flies it, for the examples of this volume.

use bevy::ecs::system::SystemState;
use bevy::prelude::*;
use orbiter_core::aerodynamics::{AirControl, AirControls};
use orbiter_core::attitude::Leveled;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::elements::Orbit;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::rigid::Turning;
use orbiter_core::surroundings::Surroundings;
use orbiter_core::system::System;
use orbiter_core::vessel::Group;
use orbiter_sim::air::{Nearby, Rudders, look_around};
use orbiter_sim::bases::RefuelOnPad;
use orbiter_sim::celestials::{Orbits, Rotation};
use orbiter_sim::displays::Cockpit;
use orbiter_sim::engines::Helm;
use orbiter_sim::loading::{Loaded, save};
use orbiter_sim::pilot::Focus;
use orbiter_sim::turning::Attitude;
use orbiter_sim::{SimulationPlugin, advance};

/// What goes wrong if a file is missing.
pub type Failure = Box<dyn std::error::Error>;

// ANCHOR: flight
/// A ship in a world of its own.
pub struct Flight {
    /// The simulation.
    pub app: App,
    /// The ship of the pilot.
    pub ship: Entity,
}

impl Flight {
    /// Loads a scenario.
    pub fn begin(orbiter: &Installation, scenario: &str) -> Result<Self, Failure> {
        Self::begin_in(orbiter, scenario, |system| system)
    }

    /// Loads a scenario in a solar system that is a little different.
    pub fn begin_in(
        orbiter: &Installation,
        scenario: &str,
        change: impl FnOnce(System) -> System,
    ) -> Result<Self, Failure> {
        let file = TextFile {
            path: "scenario".into(),
            text: scenario.to_owned(),
        };
        let mut loaded = Loaded::from_file(orbiter, file)?;
        loaded.system = change(loaded.system);
        let start = loaded.scenario.date.ok_or("a date")?;
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start });
        // Whoever counts the fuel gets none for nothing.
        app.insert_resource(RefuelOnPad(false));
        loaded.spawn(app.world_mut(), start);
        let ship = app.world().resource::<Focus>().0.ok_or("a ship")?;
        Ok(Self { app, ship })
    }

    /// What the instruments of the ship see.
    pub fn cockpit(&self) -> Cockpit<'_> {
        Cockpit {
            world: self.app.world(),
            ship: self.ship,
        }
    }

    /// What the ship finds around itself.
    pub fn around(&self) -> Surroundings {
        let nearby = self.app.world().get::<Nearby>(self.ship);
        nearby.and_then(|nearby| nearby.0).expect("a body below")
    }

    /// Its velocity as seen from a center that does not turn: to the east, up, and to the
    /// north, in m/s.
    pub fn velocity(&self) -> DVec3 {
        let world = self.app.world();
        let body = world.get::<Orbits>(self.ship).map(|orbits| orbits.0);
        let rotation = body.and_then(|body| world.get::<Rotation>(body));
        let Rotation(spin) = rotation.expect("a body below");
        let around = self.around();
        let ground = spin.velocity_of_ground(around.place.into());
        let horizon = around.place.horizon();
        around.velocity + horizon.direction_from_parent(ground)
    }

    /// Its motion around the body in the middle, and the pull of this body.
    pub fn motion(&self) -> (StateVector, f64) {
        let cockpit = self.cockpit();
        let center = cockpit.center(self.ship);
        let motion = center.and_then(|center| {
            Some((cockpit.motion(self.ship, center)?, cockpit.mu(center)?))
        });
        motion.expect("a body in the middle")
    }

    /// Its orbit.
    pub fn orbit(&self) -> Orbit {
        let (state, mu) = self.motion();
        Orbit::from_state(state, mu)
    }

    /// Its mass with all fuel, in kilograms.
    pub fn mass(&self) -> f64 {
        self.cockpit().mass(self.ship).expect("a mass")
    }

    /// Puts the lever of some engines to a level.
    pub fn throttle(&mut self, group: Group, level: f64) {
        let mut state = SystemState::<Helm>::new(self.app.world_mut());
        let mut helm = state.get_mut(self.app.world_mut()).expect("a valid world");
        helm.set(self.ship, group, level);
    }

    /// Puts a rudder to a level, where it stays.
    pub fn steer(&mut self, control: AirControl, level: f64) {
        let rudders = self.app.world_mut().get_mut::<Rudders>(self.ship);
        rudders.expect("a ship with wings").set.set(control, level);
    }

    /// Where the program or the pilot wants the rudders to be.
    pub fn rudders(&self) -> AirControls {
        let rudders = self.app.world().get::<Rudders>(self.ship);
        rudders.map_or_else(default, |rudders| rudders.set)
    }

    /// Changes the attitude and the spin.
    pub fn turn(&mut self, change: impl FnOnce(&mut Attitude)) {
        let attitude = self.app.world_mut().get_mut::<Attitude>(self.ship);
        change(&mut attitude.expect("a ship"));
    }

    /// This moment as a scenario for the simulator.
    pub fn save(&mut self) -> Result<String, Failure> {
        Ok(save(self.app.world_mut())?)
    }

    /// Lets the time pass in steps of the same length.
    pub fn wait(&mut self, seconds: f64, step: f64) {
        for _ in 0..(seconds / step).round() as u32 {
            advance(self.app.world_mut(), step);
        }
    }
}
// ANCHOR_END: flight

// ANCHOR: start
/// A flight that begins somewhere in the air, with all angles in degrees.
#[derive(Clone, Copy, Debug)]
pub struct Start {
    /// The date, as a modified Julian day.
    pub date: f64,
    /// The class of the ship.
    pub class: &'static str,
    /// The body below it.
    pub body: &'static str,
    /// The longitude and the latitude.
    pub place: [f64; 2],
    /// The altitude above the mean radius, in meters.
    pub altitude: f64,
    /// The direction over the ground, from the north to the east.
    pub heading: f64,
    /// The speed through the air, in m/s.
    pub speed: f64,
    /// The angle of the path above the horizon.
    pub climb: f64,
    /// The angle of the nose above the path.
    pub attack: f64,
    /// More lines for the ship, as in a scenario.
    pub notes: &'static str,
}

/// Over the Atlantic Ocean, to the east.
impl Default for Start {
    fn default() -> Self {
        Self {
            date: MJD_J2000,
            class: "DeltaGlider",
            body: "Earth",
            place: [-75.0, 28.6],
            altitude: 5e3,
            heading: 90.0,
            speed: 200.0,
            climb: 0.0,
            attack: 0.0,
            notes: "",
        }
    }
}

impl Start {
    /// The world at the beginning.
    pub fn begin(&self, orbiter: &Installation) -> Result<Flight, Failure> {
        let system = System::read(orbiter, "Sol")?;
        let body = system.bodies.iter().find(|body| body.name == self.body);
        let body = body.ok_or("a body of the solar system")?;
        let axes = body.spin.attitude_at(self.date);
        let [longitude, latitude] = self.place.map(f64::to_radians);
        let place = Place {
            longitude,
            latitude,
            radius: body.radius + self.altitude,
        };
        let horizon = axes * place.horizon().rotation;
        let to = |up: f64| {
            let angles = Leveled {
                heading: self.heading.to_radians(),
                pitch: up.to_radians(),
                bank: 0.0,
            };
            horizon * DQuat::from(angles)
        };
        let position = DVec3::from(place);
        let ground = axes * body.spin.velocity_of_ground(position);
        let velocity = ground + to(self.climb) * DVec3::Z * self.speed;
        let [position, velocity] = [axes * position, velocity]
            .map(|vector| format!("{} {} {}", vector.x, vector.y, vector.z));
        let mut flight = Flight::begin(
            orbiter,
            &format!(
                "BEGIN_ENVIRONMENT\nSystem Sol\nDate MJD {}\nEND_ENVIRONMENT\n\
                 BEGIN_FOCUS\nShip Ship\nEND_FOCUS\n\
                 BEGIN_HUD\nTYPE Surface\nEND_HUD\n\
                 BEGIN_MFD Left\nTYPE Surface\nEND_MFD\n\
                 BEGIN_MFD Right\nTYPE Orbit\nPROJ Ship\nREF {}\nEND_MFD\n\
                 BEGIN_SHIPS\nShip:{}\nSTATUS Orbiting {}\n\
                 RPOS {position}\nRVEL {velocity}\n{}\nEND\nEND_SHIPS\n",
                self.date, self.body, self.class, self.body, self.notes
            ),
        )?;
        let attitude = to(self.climb + self.attack);
        flight.turn(|turning| {
            *turning = Attitude(Turning {
                attitude,
                ..Turning::default()
            });
        });
        look_around(flight.app.world_mut());
        Ok(flight)
    }
}
// ANCHOR_END: start
