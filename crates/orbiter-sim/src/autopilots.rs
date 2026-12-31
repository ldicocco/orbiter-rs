//! Autopilots: programs that fire the thrusters of a ship.
//!
//! Port of: Src/Orbiter/Vessel.cpp
//! Not ported: modules that replace a program by their own (`clbkNavProcess`)
//!
//! The laws are in [`orbiter_core::autopilot`]. This module says when they work, and brings
//! them together with the ships.

use std::fmt;

use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use orbiter_core::autopilot::{Climbing, Direction, Hovering, Steering};
use orbiter_core::config::Mistake;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::rigid::Turning;
use orbiter_core::scenario::Notes;
use orbiter_core::vessel::Group;

use crate::celestials::{Mass, Orbits, Radius};
use crate::composites::Bodies;
use crate::engines::{Helm, Thrust};
use crate::ground::Landed;
use crate::pilot::Pilot;
use crate::playback::Playing;
use crate::turning::Attitude;
use crate::vessels::{Parts, Thruster, ThrusterGroup};
use crate::{Clock, SimStep, State};

// ANCHOR: program
/// The seven programs, as the pilot knows them. C++: `NAVMODE_KILLROT` and the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Program {
    /// Stops every turn, and ends by itself.
    KillRotation,
    /// Holds nose and wings level.
    HoldLevel,
    /// Turns the nose to a direction of the orbit, and holds it there.
    Toward(Direction),
    /// Holds the altitude with the engines below the ship.
    HoldAltitude,
}

impl Program {
    /// All of them, in the order of their numbers in the original, which begin with 1.
    pub const ALL: [Self; 7] = [
        Self::KillRotation,
        Self::HoldLevel,
        Self::Toward(Direction::Prograde),
        Self::Toward(Direction::Retrograde),
        Self::Toward(Direction::Normal),
        Self::Toward(Direction::Antinormal),
        Self::HoldAltitude,
    ];
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::KillRotation => "kill rotation",
            Self::HoldLevel => "level",
            Self::Toward(Direction::Prograde) => "prograde",
            Self::Toward(Direction::Retrograde) => "retrograde",
            Self::Toward(Direction::Normal) => "normal",
            Self::Toward(Direction::Antinormal) => "antinormal",
            Self::HoldAltitude => "hold altitude",
        })
    }
}
// ANCHOR_END: program

// ANCHOR: autopilot
/// The programs that are flying a ship. C++: `Vessel::navmode`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Autopilot {
    /// What the small thrusters do.
    turn: Option<Turn>,
    /// What the hover engines do.
    hover: Option<Hover>,
}

/// Only one program at a time can decide where the nose points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    /// Stop first. The program for a level flight can wait for its end.
    Stop {
        then_level: bool,
    },
    Level,
    Toward(Direction),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hover {
    /// At the altitude that the ship has at the next step.
    Here,
    At(Hovering),
}

impl Autopilot {
    /// Whether a program is working or waiting. C++: `Vessel::NavModeActive`.
    pub fn is_on(&self, program: Program) -> bool {
        match (program, self.turn) {
            (Program::HoldAltitude, _) => self.hover.is_some(),
            (Program::KillRotation, Some(Turn::Stop { .. })) => true,
            (
                Program::HoldLevel,
                Some(Turn::Level | Turn::Stop { then_level: true }),
            ) => true,
            (Program::Toward(wanted), Some(Turn::Toward(direction))) => {
                wanted == direction
            }
            _ => false,
        }
    }

    /// Starts a program. Others that want the same thrusters end.
    /// C++: `Vessel::SetNavMode`.
    pub fn start(&mut self, program: Program) {
        match program {
            Program::HoldAltitude => self.hover = Some(Hover::Here),
            Program::HoldLevel => self.turn = Some(Turn::Level),
            Program::Toward(direction) => self.turn = Some(Turn::Toward(direction)),
            Program::KillRotation => {
                // DIVERGES: in the original both work at the same time.
                let then_level = self.is_on(Program::HoldLevel);
                self.turn = Some(Turn::Stop { then_level });
            }
        }
    }

    /// Ends a program. C++: `Vessel::ClrNavMode`.
    pub fn end(&mut self, program: Program) {
        if !self.is_on(program) {
            return;
        }
        match (program, self.turn) {
            (Program::HoldAltitude, _) => self.hover = None,
            (Program::KillRotation, Some(Turn::Stop { then_level: true })) => {
                self.turn = Some(Turn::Level);
            }
            (Program::HoldLevel, Some(Turn::Stop { .. })) => {
                self.turn = Some(Turn::Stop { then_level: false });
            }
            _ => self.turn = None,
        }
    }

    /// Starts a program, or ends it. C++: `Vessel::TglNavMode`.
    pub fn toggle(&mut self, program: Program) {
        if self.is_on(program) {
            self.end(program);
        } else {
            self.start(program);
        }
    }

    /// The programs that are on.
    pub fn programs(&self) -> impl Iterator<Item = Program> {
        Program::ALL
            .into_iter()
            .filter(|&program| self.is_on(program))
    }
}
// ANCHOR_END: autopilot

impl Autopilot {
    /// The altitude above the mean radius that the program for it holds, in meters.
    pub fn altitude(&self) -> Option<f64> {
        match self.hover {
            Some(Hover::At(hovering)) => Some(hovering.altitude),
            _ => None,
        }
    }

    /// Holds another altitude than that of this moment. C++: `VESSEL::SetHoverHoldAltitude`.
    pub fn hold(&mut self, altitude: f64, climb: f64) {
        self.hover = Some(Hover::At(Hovering { altitude, climb }));
    }

    /// Looks at the altitude of a ship and at its climb while somebody else flies it.
    pub(crate) fn watch(&mut self, altitude: f64, climb: f64) {
        if let Some(hover) = &mut self.hover {
            let altitude = match hover {
                Hover::Here => altitude,
                Hover::At(hovering) => hovering.altitude,
            };
            *hover = Hover::At(Hovering { altitude, climb });
        }
    }
}

// ANCHOR: engines
/// What groups of engines can do together.
#[derive(SystemParam)]
struct Engines<'w, 's> {
    ships: Query<'w, 's, &'static Parts>,
    groups: Query<'w, 's, &'static ThrusterGroup>,
    thrusters: Query<'w, 's, &'static Thruster>,
}

impl Engines<'_, '_> {
    /// The force and the torque of a group with full thrust, in N and N·m.
    fn strongest(&self, ship: Entity, group: Group) -> [f64; 2] {
        let parts = self.ships.get(ship).into_iter().flat_map(Parts::iter);
        let members = parts
            .filter_map(|part| self.groups.get(part).ok())
            .filter(|members| members.kind == group)
            .flat_map(|members| &members.thrusters);
        let [force, torque] = members
            .filter_map(|&thruster| self.thrusters.get(thruster).ok())
            .fold([DVec3::ZERO; 2], |[force, torque], Thruster(engine)| {
                let push = engine.force(1.0, 0.0);
                [force + push, torque + engine.torque(push)]
            });
        [force.length(), torque.length()]
    }
}
// ANCHOR_END: engines

/// A ship for an autopilot.
#[derive(QueryData)]
#[query_data(mutable)]
struct Flown {
    ship: Entity,
    autopilot: &'static mut Autopilot,
    state: &'static State,
    attitude: &'static Attitude,
    mass: &'static Mass,
    orbits: &'static Orbits,
    landed: Has<Landed>,
}

// ANCHOR: steer
/// Below this spin, in rad/s, a ship stands still.
const STILL: f64 = 1e-5;

/// The groups that turn a ship about its three axes, one way and the other.
pub(crate) const TURNS: [[Group; 2]; 3] = [
    [Group::PitchUp, Group::PitchDown],
    [Group::YawLeft, Group::YawRight],
    [Group::BankRight, Group::BankLeft],
];

/// Lets the autopilots fly. C++: the first half of `Vessel::UpdateThrustForces`.
fn steer(
    clock: Res<Clock>,
    mut helm: Helm,
    engines: Engines,
    bodies: Bodies,
    mut ships: Query<Flown, Without<Playing>>,
    centers: Query<(&State, &Radius)>,
) {
    for mut flown in &mut ships {
        if *flown.autopilot == Autopilot::default() {
            continue;
        }
        let Ok((center, radius)) = centers.get(flown.orbits.0) else {
            continue;
        };
        let ship = flown.ship;
        let course = StateVector::from(*flown.state) - StateVector::from(*center);
        let up = course.position.normalize();
        let Turning { attitude, spin } = flown.attitude.0;
        let Mass(mass) = *flown.mass;

        // The ground holds a ship better than any program.
        // DIVERGES: the original also turns ships that stand on the ground, in vain.
        if flown.landed {
            flown.autopilot.end(Program::KillRotation);
        } else if let Some(turn) = flown.autopilot.turn {
            let torques =
                TURNS.map(|pair| pair.map(|group| engines.strongest(ship, group)[1]));
            let steering = Steering {
                // With everything that is docked to the ship.
                inertia: bodies.inertia(ship),
                plus: torques.map(|[plus, _]| plus).into(),
                minus: torques.map(|[_, minus]| minus).into(),
                step: clock.step(),
            };
            let along = attitude.inverse();
            let levels = match turn {
                Turn::Stop { .. } => steering.stop(spin),
                Turn::Level => steering.level(along * up, spin),
                Turn::Toward(direction) => {
                    let course = StateVector {
                        position: along * course.position,
                        velocity: along * course.velocity,
                    };
                    steering.toward(direction, course, spin)
                }
            };
            for ([plus, minus], level) in TURNS.into_iter().zip(levels.to_array()) {
                let group = if level < 0.0 { minus } else { plus };
                helm.hold(ship, group, level.abs());
            }
            if spin.length() < STILL {
                flown.autopilot.end(Program::KillRotation);
            }
        }

        if let Some(hover) = &mut flown.autopilot.hover {
            let now = Climbing {
                altitude: course.position.length() - radius.0,
                climb: course.velocity.dot(up),
                strongest: engines.strongest(ship, Group::Hover)[0] / mass,
            };
            let mut hovering = match *hover {
                Hover::At(hovering) => hovering,
                Hover::Here => Hovering {
                    altitude: now.altitude,
                    climb: now.climb,
                },
            };
            let way = hovering.lever(now, clock.step());
            *hover = Hover::At(hovering);
            helm.shift(ship, Group::Hover, way);
        }
    }
}
// ANCHOR_END: steer

// ANCHOR: notes
/// New: the original forgets its autopilots when it saves a scenario, and it skips
/// these two lines when it reads one.
impl Autopilot {
    /// Reads the notes of a ship: the numbers of the programs, and the altitude to hold.
    pub fn read(notes: &Notes) -> Result<Self, Mistake> {
        let numbers =
            notes.read("NAVMODE", |line| Ok(line.all_numbers().collect::<Vec<_>>()))?;
        let numbers = numbers.unwrap_or_default();
        let mut autopilot = Self::default();
        // Level comes before "kill rotation", which leaves it waiting.
        for (number, program) in (1..=u8::MAX).zip(Program::ALL).rev() {
            if numbers.contains(&f64::from(number)) {
                autopilot.start(program);
            }
        }
        let altitude = notes.read("HOLDALT", |line| line.number())?;
        if let (Some(hover), Some(altitude)) = (&mut autopilot.hover, altitude) {
            *hover = Hover::At(Hovering {
                altitude,
                climb: 0.0,
            });
        }
        Ok(autopilot)
    }

    /// Writes into the notes what has changed.
    pub fn write(&self, notes: &mut Notes) {
        let numbers = (1..).zip(Program::ALL);
        let numbers = numbers.filter(|&(_, program)| self.is_on(program));
        let numbers: Vec<_> = numbers
            .map(|(number, _)| f64::from(number).to_string())
            .collect();
        if numbers.is_empty() {
            notes.remove("NAVMODE");
        } else {
            notes.set("NAVMODE", numbers.join(" "));
        }
        match self.hover {
            Some(Hover::At(hovering)) => notes.set("HOLDALT", hovering.altitude),
            _ => notes.remove("HOLDALT"),
        }
    }
}
// ANCHOR_END: notes

pub(crate) fn plugin(app: &mut App) {
    // Every ship with a pilot has autopilots.
    app.register_required_components::<Pilot, Autopilot>()
        .add_systems(
            SimStep,
            steer
                .in_set(Thrust::Command)
                .after(crate::pilot::obey)
                .after(crate::stack::burn)
                // They ask how fast something changes, and divide by the step.
                .run_if(|clock: Res<Clock>| clock.step() > 0.0),
        );
}

#[cfg(test)]
mod tests {
    use orbiter_core::glam::DQuat;
    use orbiter_core::ships::{delta_glider, shuttle_pb};
    use orbiter_core::vessel::Design;

    use super::*;
    use crate::advance;
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, world};
    use crate::vessels::{Throttle, equip};

    /// A ship in a low orbit, some time after a program has started.
    fn fly(
        design: &Design,
        spin: DVec3,
        program: Program,
        time: f64,
        step: f64,
    ) -> App {
        let (mut app, [_, planet, _]) = world();
        let world = app.world_mut();
        world.entity_mut(planet).insert(Radius(6.4e6));
        let ship = launch(world, "PB-01", planet, circle(MU, 7e6)).expect("a planet");
        equip(world, ship, design);
        let attitude = DQuat::from_rotation_x(1.0) * DQuat::from_rotation_y(2.5);
        world
            .entity_mut(ship)
            .insert(Attitude(Turning { attitude, spin }));
        let mut autopilot = world.get_mut::<Autopilot>(ship).expect("a pilot");
        autopilot.start(program);
        for _ in 0..(time / step) as u32 {
            advance(world, step);
        }
        app
    }

    fn result(app: &mut App) -> (Autopilot, Turning) {
        let mut ships = app.world_mut().query::<(&Autopilot, &Attitude)>();
        let (autopilot, attitude) = ships.single(app.world()).expect("one ship");
        (*autopilot, attitude.0)
    }

    // ANCHOR: test_stop
    #[test]
    fn kill_rotation_stops_the_ship_and_goes_home() {
        for design in [shuttle_pb(), delta_glider(false)] {
            let spin = DVec3::new(0.5, -0.3, 0.8);
            let mut app = fly(&design, spin, Program::KillRotation, 60.0, 0.02);
            let (autopilot, turning) = result(&mut app);
            assert!(turning.spin.length() < STILL);
            assert_eq!(autopilot, Autopilot::default());
        }
    }
    // ANCHOR_END: test_stop

    #[test]
    fn steps_without_time_move_no_lever() {
        let still = DVec3::ZERO;
        let mut app = fly(&delta_glider(false), still, Program::HoldAltitude, 1.0, 0.1);
        let world = app.world_mut();
        let mut engines = world.query::<&Throttle>();
        let mut levers = |world: &World| -> Vec<f64> {
            let levers = engines.iter(world).map(|throttle| throttle.lever);
            levers.collect()
        };
        let before = levers(world);
        // After the first one, nothing has changed any more.
        for _ in 0..2 {
            advance(world, 0.0);
        }
        assert_eq!(levers(world), before);
    }

    // ANCHOR: test_warp
    #[test]
    fn the_nose_finds_its_way_also_at_a_high_time_warp() {
        for (step, limit) in [(0.02, 1e-3), (1.0, 1e-3), (15.0, 1e-3)] {
            let program = Program::Toward(Direction::Normal);
            let mut app = fly(&shuttle_pb(), DVec3::ZERO, program, 600.0, step);
            let (_, turning) = result(&mut app);
            let nose = turning.attitude * DVec3::Z;
            // North, because the ship flies to the east.
            assert!(nose.angle_between(DVec3::Y) < limit, "{step}: {nose}");
        }
    }
    // ANCHOR_END: test_warp

    #[test]
    fn programs_share_the_ship_as_in_the_original() {
        let prograde = Program::Toward(Direction::Prograde);
        let list = |autopilot: Autopilot| autopilot.programs().collect::<Vec<_>>();
        let mut autopilot = Autopilot::default();
        autopilot.toggle(Program::HoldAltitude);
        autopilot.toggle(prograde);
        assert_eq!(list(autopilot), [prograde, Program::HoldAltitude]);
        autopilot.toggle(Program::HoldLevel);
        autopilot.toggle(Program::KillRotation);
        assert_eq!(
            list(autopilot),
            [
                Program::KillRotation,
                Program::HoldLevel,
                Program::HoldAltitude
            ]
        );
        // What waits comes back.
        autopilot.toggle(Program::KillRotation);
        assert_eq!(list(autopilot), [Program::HoldLevel, Program::HoldAltitude]);
        autopilot.toggle(Program::HoldLevel);
        autopilot.toggle(Program::HoldAltitude);
        assert_eq!(autopilot, Autopilot::default());
    }

    #[test]
    fn the_notes_bring_the_programs_back() {
        let mut autopilot = Autopilot::default();
        autopilot.start(Program::HoldLevel);
        autopilot.start(Program::KillRotation);
        autopilot.hover = Some(Hover::At(Hovering {
            altitude: 1234.5,
            climb: 0.0,
        }));
        let mut notes = Notes::default();
        autopilot.write(&mut notes);
        assert_eq!(notes.get("NAVMODE"), Some("1 2 7"));
        assert_eq!(notes.get("HOLDALT"), Some("1234.5"));
        assert_eq!(Autopilot::read(&notes), Ok(autopilot));
        Autopilot::default().write(&mut notes);
        assert_eq!(notes, Notes::default());
    }
}
