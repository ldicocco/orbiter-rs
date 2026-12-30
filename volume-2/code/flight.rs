//! A ship with a program as its pilot, for the examples from Chapter 12 on.

use bevy::prelude::*;
use orbiter_core::autopilot::Direction;
use orbiter_core::elements::Orbit;
use orbiter_core::engine::gain;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::rigid::Turning;
use orbiter_core::vessel::Group;
use orbiter_sim::autopilots::{Autopilot, Program};
use orbiter_sim::collisions::Collisions;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::loading::Loaded;
use orbiter_sim::pilot::{Control, Focus, Pilot, SmallThrusters};
use orbiter_sim::turning::Attitude;
use orbiter_sim::{SimulationPlugin, advance};

/// What goes wrong if a file is missing.
pub type Failure = Box<dyn std::error::Error>;

/// The exhaust of the ShuttlePB, in m/s.
pub const EXHAUST: f64 = 50e3;

// ANCHOR: flight
/// A ship with a program as its pilot.
pub struct Flight {
    /// The simulation.
    pub app: App,
    /// The ship of the pilot.
    pub ship: Entity,
    /// The other ship in the scenario. If there is none, it is the ship itself.
    pub station: Entity,
}

impl Flight {
    /// Loads a scenario with one ship or two.
    pub fn begin(orbiter: &Installation, scenario: &str) -> Result<Self, Failure> {
        let file = TextFile {
            path: "scenario".into(),
            text: scenario.to_owned(),
        };
        let mut loaded = Loaded::from_file(orbiter, file)?;
        // Air and collisions are the business of Volume 3.
        loaded.system = loaded.system.without_air();
        let start = loaded.scenario.date.ok_or("a date")?;
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start })
            .insert_resource(Collisions::none());
        loaded.spawn(app.world_mut(), start);
        let ship = app.world().resource::<Focus>().0.ok_or("a ship")?;
        let world = app.world();
        let others = Cockpit { world, ship }.ships();
        let station = others.first().copied().unwrap_or(ship);
        Ok(Self { app, ship, station })
    }

    /// What the instruments of the ship see.
    pub fn cockpit(&self) -> Cockpit<'_> {
        Cockpit {
            world: self.app.world(),
            ship: self.ship,
        }
    }

    /// The body with this name.
    pub fn body(&self, name: &str) -> Option<Entity> {
        let cockpit = self.cockpit();
        let mut bodies = cockpit.bodies().into_iter();
        bodies.find(|body| cockpit.name(*body) == name)
    }

    /// The motion of the ship or of the station around the Earth, and the pull of the
    /// Earth.
    pub fn motion(&self, thing: Entity) -> (StateVector, f64) {
        let cockpit = self.cockpit();
        let center = cockpit.center(self.ship);
        let motion = center.and_then(|center| {
            Some((cockpit.motion(thing, center)?, cockpit.mu(center)?))
        });
        motion.expect("a body in the middle")
    }

    /// The orbit of the ship.
    pub fn orbit(&self) -> Orbit {
        let (state, mu) = self.motion(self.ship);
        Orbit::from_state(state, mu)
    }

    /// Its mass with all fuel, in kilograms.
    pub fn mass(&self) -> f64 {
        self.cockpit().mass(self.ship).expect("a mass")
    }

    /// Turns the nose to a direction, and holds it there.
    pub fn point(&mut self, direction: Direction) {
        let autopilot = self.app.world_mut().get_mut::<Autopilot>(self.ship);
        let mut autopilot = autopilot.expect("an autopilot");
        let program = Program::Toward(direction);
        if autopilot.programs().all(|running| running != program) {
            autopilot.toggle(program);
        }
    }

    /// Lets the ship fly by itself.
    pub fn wait(&mut self, seconds: f64) {
        let steps = seconds.max(0.0).ceil();
        for _ in 0..steps as u32 {
            advance(self.app.world_mut(), seconds / steps);
        }
    }

    /// Burns with a part of the thrust until `is_enough`, and returns the change of
    /// velocity that the fuel was worth, and the seconds.
    pub fn burn(&mut self, thrust: f64, is_enough: impl Fn(&Self) -> bool) -> [f64; 2] {
        // Every step changes the velocity by about 0.1 m/s.
        let step = 0.005 / thrust;
        let before = self.mass();
        let mut time = 0.0;
        while !is_enough(self) {
            let mut pilot = self.app.world_mut().get_mut::<Pilot>(self.ship);
            let pilot = pilot.as_mut().expect("a pilot");
            pilot.hold(Control::Fire(Group::Main), thrust);
            advance(self.app.world_mut(), step);
            time += step;
        }
        [gain(EXHAUST, before, self.mass()), time]
    }
}
// ANCHOR_END: flight

// ANCHOR: push
impl Flight {
    /// Changes the velocity with the small thrusters, which push in all directions. The
    /// ship can point anywhere while they do it.
    pub fn push(&mut self, change: DVec3) {
        let attitude = self.app.world().get::<Attitude>(self.ship);
        let Attitude(Turning { attitude, .. }) = attitude.expect("a ship");
        let [x, y, z] = (attitude.inverse() * change).to_array();
        let mass = self.mass();
        let mut orders = [
            (x, [Group::Right, Group::Left]),
            (y, [Group::Up, Group::Down]),
            (z, [Group::Forward, Group::Back]),
        ]
        .map(|(speed, [plus, minus])| {
            let group = if speed < 0.0 { minus } else { plus };
            // The seconds for which this group has to burn.
            (group, speed.abs() * mass / self.cockpit().thrust(group))
        });
        // As the pilot does with a key: now the small thrusters move the ship.
        let mut ship = self.app.world_mut().entity_mut(self.ship);
        ship.insert(SmallThrusters::Move);
        const STEP: f64 = 0.1;
        while orders.iter().any(|(_, rest)| *rest > 0.0) {
            let pilot = self.app.world_mut().get_mut::<Pilot>(self.ship);
            let mut pilot = pilot.expect("a pilot");
            for (group, rest) in &mut orders {
                pilot.hold(Control::Fire(*group), (*rest / STEP).clamp(0.0, 1.0));
                *rest -= STEP;
            }
            advance(self.app.world_mut(), STEP);
        }
    }
}
// ANCHOR_END: push

impl Flight {
    /// Switches the autopilot off.
    pub fn take_over(&mut self) {
        let autopilot = self.app.world_mut().get_mut::<Autopilot>(self.ship);
        *autopilot.expect("an autopilot") = Autopilot::default();
    }
}
