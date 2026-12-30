//! Air around planets, and what a ship notices of it: its surroundings, its wings and its
//! rudders.
//!
//! Port of: Src/Orbiter/Vessel.cpp, Src/Orbiter/Vesselbase.cpp, Src/Orbiter/Planet.cpp
//!
//! The forces of the air are computed in [`orbiter_core::aerodynamics`], while the ship
//! moves ([`turning`](crate::turning)).

use std::sync::Arc;

use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use orbiter_core::aerodynamics::{AirControl, AirControls, Airframe};
use orbiter_core::atmosphere::Atmosphere;
use orbiter_core::composite::Member;
use orbiter_core::config::Mistake;
use orbiter_core::elevation::Relief;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::scenario::Notes;
use orbiter_core::surroundings::{Exposure, Neighborhood, Surroundings};
use orbiter_core::vessel::Group;

use crate::animations::AnimationStates;
use crate::celestials::{Orbits, Radius, Rotation, Sky};
use crate::engines::Thrust;
use crate::modules::Moment;
use crate::ships::Course;
use crate::turning::{self, Attitude};
use crate::vessels::Hull;
use crate::{Clock, SimStep, State, StepPhase, publish};

// ANCHOR: components
/// The air of a body. Without this component there is vacuum.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Envelope(pub Atmosphere);

/// The mountains of a body. Without this component it is a ball.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Terrain(pub Arc<Relief>);

/// What a ship offers to the air.
#[derive(Component, Clone, Debug, Default, PartialEq)]
#[require(Rudders, Nearby)]
pub struct Wings(pub Airframe);

/// Where a ship is and how it moves as seen from the ground, at the beginning of a step.
/// `None` far away from all bodies. C++: `VesselBase::sp`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Nearby(pub Option<Surroundings>);
// ANCHOR_END: components

impl Nearby {
    /// The pressure of the air, in pascals.
    pub fn pressure(&self) -> f64 {
        self.0.as_ref().map_or(0.0, Surroundings::pressure)
    }
}

// ANCHOR: worlds
/// Everything that a ship can find on the bodies around it.
#[derive(SystemParam)]
pub(crate) struct Worlds<'w, 's> {
    sky: Option<Res<'w, Sky>>,
    bodies: Query<'w, 's, Visited>,
}

/// What a body offers to its visitors.
#[derive(QueryData)]
pub(crate) struct Visited {
    state: &'static State,
    radius: &'static Radius,
    rotation: &'static Rotation,
    air: Option<&'static Envelope>,
    terrain: Option<&'static Terrain>,
}

impl Worlds<'_, '_> {
    /// A body as its visitors know it.
    pub(crate) fn neighborhood(&self, body: Entity) -> Option<Neighborhood<'_>> {
        let body = self.bodies.get(body).ok()?;
        let star = self.sky.as_ref().and_then(|sky| sky.entities().first());
        let star = star.and_then(|&star| self.bodies.get(star).ok());
        let sun = star.map_or(DVec3::ZERO, |star| star.state.position);
        Some(Neighborhood {
            radius: body.radius.0,
            spin: &body.rotation.0,
            atmosphere: body.air.map(|air| &air.0),
            relief: body.terrain.map(|terrain| &*terrain.0),
            sun: sun - body.state.position,
        })
    }
}
// ANCHOR_END: worlds

// ANCHOR: sense
/// Lets every ship look around. C++: `VesselBase::UpdateSurfParams`.
fn sense(
    date: In<f64>,
    worlds: Worlds,
    mut ships: Query<(&Course, &Orbits, &Attitude, &mut Nearby)>,
) {
    for (course, orbits, attitude, mut nearby) in &mut ships {
        let around = worlds
            .neighborhood(orbits.0)
            .map(|body| Surroundings::new(course.0, attitude.0.attitude, &body, *date));
        nearby.set_if_neq(Nearby(around));
    }
}

/// The same at any moment, for a world that has just been made or changed.
pub fn look_around(world: &mut World) {
    let date = world.resource::<Clock>().date();
    world.run_system_cached_with(sense, date).ok();
}

/// The date before and after a step.
fn now(clock: Res<Clock>) -> f64 {
    clock.date()
}

fn then(clock: Res<Clock>) -> f64 {
    clock.next_date()
}
// ANCHOR_END: sense

// ANCHOR: winged
/// What the air has to know about a ship.
#[derive(QueryData)]
pub(crate) struct Winged {
    wings: Option<&'static Wings>,
    rudders: Option<&'static Rudders>,
    states: Option<&'static AnimationStates>,
    hull: Option<&'static Hull>,
}

impl WingedItem<'_, '_> {
    /// The ship in the air of a body, or `None` if it does not meet any during a step
    /// of so many seconds.
    pub(crate) fn exposure<'a>(
        &'a self,
        ship: &Member,
        course: StateVector,
        body: Neighborhood<'a>,
        [date, step]: [f64; 2],
    ) -> Option<Exposure<'a>> {
        let Wings(frame) = self.wings?;
        let air = body.atmosphere?;
        let altitude = course.position.length() - body.radius;
        let lowest = altitude - course.velocity.length() * step;
        if frame.is_empty() || lowest > air.limit {
            return None;
        }
        Some(Exposure {
            body,
            date,
            frame,
            mass: ship.mass,
            inertia: ship.body.inertia,
            size: self.hull.map_or(0.0, |hull| hull.size),
            controls: self.rudders.map_or_else(default, |rudders| rudders.levels),
            states: self.states.map_or_else(Vec::new, AnimationStates::states),
        })
    }
}
// ANCHOR_END: winged

// ANCHOR: rudders
/// The rudders of a ship, and who moves them.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Rudders {
    /// Whether the elevator, the rudder and the ailerons listen to the pilot.
    /// C++: `Vessel::ctrlsurfmode`.
    pub listening: [bool; 3],
    /// Where they stay when nobody touches them, such as a trim. C++: `ptgt`.
    pub set: AirControls,
    /// What the hands do during this step. C++: `ttgt`.
    held: AirControls,
    /// Where they are. C++: `curr`.
    levels: AirControls,
}

impl Rudders {
    /// The three controls that the stick and the pedals move, in the order of the
    /// original's bits.
    const STICK: [AirControl; 3] = [
        AirControl::Elevator,
        AirControl::Rudder,
        AirControl::Aileron,
    ];
    const BITS: [u8; 3] = [1, 2, 4];

    /// Where a control is, from −1 to 1.
    pub fn level(&self, control: AirControl) -> f64 {
        self.levels.level(control)
    }

    /// Where all of them are.
    pub fn levels(&self) -> AirControls {
        self.levels
    }

    /// The controls that listen, as a number with a bit for each.
    pub fn mode_of(listening: [bool; 3]) -> u8 {
        let bits = listening.iter().zip(Self::BITS);
        bits.map(|(&listens, bit)| u8::from(listens) * bit).sum()
    }

    /// The way back.
    pub fn listening_in(mode: u8) -> [bool; 3] {
        Self::BITS.map(|bit| mode & bit != 0)
    }

    /// Connects all of them with the stick, or none. C++: `Vessel::ToggleADCtrlMode`.
    pub fn switch(&mut self) {
        let is_on = self.listening.contains(&true);
        self.listening = [!is_on; 3];
    }

    /// Moves the stick or the pedals during the next step, to where a group of thrusters
    /// turns the ship, too. C++: `Vessel::ApplyUserAttitudeControls`.
    pub fn hold(&mut self, group: Group, strength: f64) {
        let (axis, way) = match group {
            Group::PitchUp => (0, 1.0),
            Group::PitchDown => (0, -1.0),
            Group::YawRight => (1, 1.0),
            Group::YawLeft => (1, -1.0),
            Group::BankRight => (2, 1.0),
            Group::BankLeft => (2, -1.0),
            _ => return,
        };
        if self.listening[axis] {
            let control = Self::STICK[axis];
            self.held
                .set(control, self.held.level(control) + way * strength);
        }
    }

    /// Turns the wheel of the trim a little. C++: `Vessel::IncTrim`.
    pub fn trim(&mut self, way: f64) {
        let trim = AirControl::ElevatorTrim;
        self.set.set(trim, self.set.level(trim) + way);
    }
}

/// Moves the rudders toward where they shall be, and the pictures of their flaps.
/// C++: `Vessel::ApplyControlSurfaceLevels`.
pub(crate) fn steer(
    clock: Res<Clock>,
    mut ships: Query<(&Wings, &mut Rudders, Option<&mut AnimationStates>)>,
) {
    for (Wings(frame), mut rudders, states) in &mut ships {
        let Rudders {
            set, held, levels, ..
        } = *rudders;
        let targets = set + held;
        let mut next = levels;
        next.follow(&targets, clock.step() / frame.delay);
        if next == levels && held == AirControls::default() {
            continue;
        }
        rudders.levels = next;
        rudders.held = AirControls::default();
        let Some(mut states) = states else { continue };
        for surface in &frame.surfaces {
            let flap = surface.animation.and_then(|flap| states.0.get_mut(flap));
            if let Some(flap) = flap {
                flap.state = (next.level(surface.control) + 1.0) / 2.0;
            }
        }
    }
}
// ANCHOR_END: rudders

// ANCHOR: notes
impl Rudders {
    /// Reads the notes of a ship.
    pub(crate) fn read(notes: &Notes) -> Result<Self, Mistake> {
        let number = |key| notes.read(key, |line| line.number());
        let mode = number("AFCMODE")?.unwrap_or(0.0) as u8;
        let mut set = AirControls::default();
        set.set(AirControl::ElevatorTrim, number("TRIM")?.unwrap_or(0.0));
        Ok(Self {
            listening: Self::listening_in(mode),
            set,
            levels: set,
            held: AirControls::default(),
        })
    }

    /// Writes into the notes what has changed.
    pub(crate) fn write(&self, notes: &mut Notes) {
        match Self::mode_of(self.listening) {
            0 => notes.remove("AFCMODE"),
            mode => notes.set("AFCMODE", mode),
        }
        let trim = self.set.level(AirControl::ElevatorTrim);
        if trim == 0.0 {
            notes.remove("TRIM");
        } else {
            notes.set("TRIM", format_args!("{trim:.6}"));
        }
    }
}
// ANCHOR_END: notes

/// The look around at the end of a step.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct LookAround;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        SimStep,
        (
            now.pipe(sense)
                .in_set(StepPhase::Forces)
                .before(Moment::Steer),
            steer.in_set(StepPhase::Forces).after(Thrust::Command),
            then.pipe(sense)
                .in_set(StepPhase::Publish)
                .in_set(LookAround)
                .after(publish)
                .after(turning::publish),
        ),
    );
}

#[cfg(test)]
pub(crate) mod tests {
    use orbiter_core::atmosphere::{Model, US_STANDARD_1976};
    use orbiter_core::ships::delta_glider;

    use bevy::ecs::system::SystemState;

    use super::*;
    use crate::advance;
    use crate::engines::Helm;
    use crate::pilot::{Control, Lever, Pilot};
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, world};
    use crate::vessels::equip;

    /// A Delta-glider that flies level above a planet with the air of the Earth.
    pub(crate) fn flight(altitude: f64, speed: f64) -> (App, Entity) {
        let (mut app, [_, planet, _]) = world();
        let air = Atmosphere {
            gas_constant: 287.05,
            gamma: 1.4,
            limit: 86e3,
            model: Model::Layered(US_STANDARD_1976),
        };
        let mut body = app.world_mut().entity_mut(planet);
        // A radius with which the ground pulls as strongly as at home.
        body.insert((Envelope(air), Radius(6.371e6)));
        let mut start = circle(MU, 6.371e6 + altitude);
        start.velocity = DVec3::Z * speed;
        let ship = launch(app.world_mut(), "GL-01", planet, start).expect("a planet");
        equip(app.world_mut(), ship, &delta_glider(false));
        // Up is x, and the nose points to z.
        let attitude = orbiter_core::glam::DQuat::from_rotation_z(-90f64.to_radians());
        let turning = orbiter_core::rigid::Turning {
            attitude,
            ..default()
        };
        app.world_mut().entity_mut(ship).insert(Attitude(turning));
        look_around(app.world_mut());
        (app, ship)
    }

    fn nearby(app: &App, ship: Entity) -> Surroundings {
        let nearby = app.world().get::<Nearby>(ship).expect("a ship");
        nearby.0.expect("a planet")
    }

    // ANCHOR: test_glide
    #[test]
    fn a_glider_glides_and_a_stone_falls() {
        let (mut app, ship) = flight(5e3, 200.0);
        let mut rudders = app.world_mut().get_mut::<Rudders>(ship).expect("wings");
        rudders.trim(1.0);
        let fly = |app: &mut App| {
            let before = nearby(app, ship);
            for _ in 0..100 {
                advance(app.world_mut(), 0.1);
            }
            let after = nearby(app, ship);
            [
                after.altitude - before.altitude,
                after.velocity.y - before.velocity.y,
            ]
        };
        let [height, speed] = fly(&mut app);
        assert!((-110.0..-90.0).contains(&height), "{height}");
        assert!((-20.0..-17.0).contains(&speed), "{speed}");

        // Without its wings the same ship falls as fast as Galileo says.
        app.world_mut().entity_mut(ship).insert(Wings::default());
        let [_, speed] = fly(&mut app);
        assert!((speed + 98.0).abs() < 1.0, "{speed}");
    }
    // ANCHOR_END: test_glide

    #[test]
    fn long_steps_give_the_same_glide() {
        let [short, long] = [(0.02, 1000), (2.0, 10)].map(|(step, count)| {
            let (mut app, ship) = flight(8e3, 250.0);
            for _ in 0..count {
                advance(app.world_mut(), step);
            }
            nearby(&app, ship)
        });
        assert!((short.altitude - long.altitude).abs() < 0.5);
        assert!((short.velocity - long.velocity).length() < 0.05);
    }

    // ANCHOR: test_thrust
    #[test]
    fn air_takes_a_part_of_the_thrust() {
        let [low, high] = [1e3, 90e3].map(|altitude| {
            let (mut app, ship) = flight(altitude, 0.0);
            let mut state = SystemState::<Helm>::new(app.world_mut());
            let mut helm = state.get_mut(app.world_mut()).expect("a valid world");
            helm.set(ship, Group::Main, 1.0);
            let before = nearby(&app, ship);
            advance(app.world_mut(), 0.01);
            // The nose points along the equator.
            let gain = nearby(&app, ship).velocity.x - before.velocity.x;
            (gain, before.pressure())
        });
        assert_eq!(high.1, 0.0);
        let glider = delta_glider(false);
        let engine = &glider.thrusters[glider.groups[0].1[0]].engine;
        let left = engine.force(1.0, low.1).length() / engine.thrust;
        assert!((low.0 / high.0 / left - 1.0).abs() < 1e-3);
        assert!((0.80..0.83).contains(&left), "{left}");
    }
    // ANCHOR_END: test_thrust

    // ANCHOR: test_rudders
    #[test]
    fn rudders_listen_only_if_they_are_connected() {
        let (mut app, ship) = flight(5e3, 200.0);
        let level = |app: &App| {
            let rudders = app.world().get::<Rudders>(ship).expect("a ship with wings");
            rudders.level(AirControl::Elevator)
        };
        let pull = |app: &mut App, control| {
            let mut pilot = app.world_mut().get_mut::<Pilot>(ship).expect("a pilot");
            pilot.hold(control, 1.0);
            advance(app.world_mut(), 0.25);
        };
        let pitch = Control::Fire(Group::PitchUp);
        pull(&mut app, pitch);
        assert_eq!(level(&app), 0.0);
        app.world_mut()
            .get_mut::<Rudders>(ship)
            .expect("wings")
            .switch();
        // The way from the middle to the end takes a second.
        pull(&mut app, pitch);
        pull(&mut app, pitch);
        assert_eq!(level(&app), 0.5);
        pull(&mut app, Control::Raise(Lever::Trim));
        assert_eq!(level(&app), 0.25);
        let rudders = *app.world().get::<Rudders>(ship).expect("wings");
        assert_eq!(rudders.level(AirControl::ElevatorTrim), 0.0625);

        let mut notes = Notes::default();
        rudders.write(&mut notes);
        assert_eq!(notes.get("AFCMODE"), Some("7"));
        assert_eq!(notes.get("TRIM"), Some("0.062500"));
        let read = Rudders::read(&notes).expect("numbers");
        assert_eq!(
            (read.listening, read.set.level(AirControl::ElevatorTrim)),
            ([true; 3], 0.0625)
        );
    }
    // ANCHOR_END: test_rudders
}
