//! What the pilot of a ship wants, and how the ship obeys.
//!
//! Port of: Src/Orbiter/Orbiter.cpp, Src/Orbiter/Vessel.cpp

use std::{fmt, mem};

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use orbiter_core::config::Mistake;
use orbiter_core::glam::DVec3;
use orbiter_core::scenario::Notes;
use orbiter_core::stick::Hands;
use orbiter_core::vessel::Group;

use crate::air::Rudders;
use crate::animations::AnimationStates;
use crate::arm::{Arm, Joint};
use crate::engines::{Helm, Thrust};
use crate::feet::Brakes;
use crate::playback::Playing;
use crate::pods::Pods;
use crate::session::FlightResources;
use crate::stack::Shuttle;
use crate::{Clock, SimStep};

// ANCHOR: control
/// Something that a pilot does with a hand, as long as it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Control {
    /// Fires a group of thrusters.
    Fire(Group),
    /// Moves a lever up.
    Raise(Lever),
    /// Moves a lever down.
    Lower(Lever),
    /// Puts the levers of the main and the retro engines to zero.
    Cut,
    /// Pulls the brake of a wheel.
    Brake(Wheel),
    /// Puts the lever of the main engines where that of a joystick is.
    Throttle,
}

/// The wheels that have a brake.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "the names say it")]
pub enum Wheel {
    Left,
    Right,
}

/// The levers in the cockpit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lever {
    /// One lever for two groups of engines: the main engines in front of the middle, and
    /// the retro engines behind it.
    Main,
    /// The engines that carry the ship.
    Hover,
    /// The wheel that trims the elevator.
    Trim,
    /// The engines that breathe. C++: `ScramSubsystem::clbkConsumeDirectKey`.
    Ramjet,
    /// The engines that turn. C++: `ShuttleA::clbkConsumeDirectKey`.
    Pods,
    /// The angle of one of them, or of all: up is ahead.
    Tilt(Option<usize>),
    /// A joint of the arm of a shuttle. C++: `RMSDialog::OnDraw`.
    Joint(Joint),
}

/// The pilot of a ship. A ship without this component listens to nobody.
#[derive(Component, Clone, Debug, Default, PartialEq)]
#[require(SmallThrusters)]
pub struct Pilot {
    /// What the hands do during the next step, and how much, from 0 to 1.
    hands: Vec<(Control, f64)>,
}

impl Pilot {
    /// Does something during the next step, with a strength from 0 to 1.
    pub fn hold(&mut self, control: Control, strength: f64) {
        self.hands.push((control, strength.clamp(0.0, 1.0)));
    }

    /// Where the hands hold the stick for the next step: the nose up, to the left, and
    /// the right wing down, each from −1 to 1. A module that steers in its own way asks
    /// for this at the moment [`Steer`](crate::modules::Moment::Steer).
    pub fn stick(&self) -> DVec3 {
        let ways = self.hands.iter().map(|&(control, strength)| match control {
            Control::Fire(Group::PitchUp) => DVec3::X * strength,
            Control::Fire(Group::PitchDown) => DVec3::NEG_X * strength,
            Control::Fire(Group::YawLeft) => DVec3::Y * strength,
            Control::Fire(Group::YawRight) => DVec3::NEG_Y * strength,
            Control::Fire(Group::BankRight) => DVec3::Z * strength,
            Control::Fire(Group::BankLeft) => DVec3::NEG_Z * strength,
            _ => DVec3::ZERO,
        });
        ways.sum::<DVec3>().clamp(DVec3::NEG_ONE, DVec3::ONE)
    }

    /// Takes the hands off everything.
    pub fn let_go(&mut self) {
        self.hands.clear();
    }
}
// ANCHOR_END: control

// ANCHOR: steer
impl Pilot {
    /// Does during the next step what the hands do with a joystick. The same way of the
    /// stick turns the ship or shifts it. Its mode decides which of the thrusters obey.
    /// C++: `Orbiter::UserJoyInput_OnRunning`.
    pub fn steer(&mut self, hands: Hands) {
        use Group::*;
        let ways = [
            (hands.roll, &[BankLeft][..], &[BankRight][..]),
            (hands.pitch, &[PitchDown, Down], &[PitchUp, Up]),
            (hands.yaw, &[YawLeft, Left], &[YawRight, Right]),
        ];
        for (way, back, forward) in ways {
            let groups = if way < 0.0 { back } else { forward };
            if way != 0.0 {
                for group in groups {
                    self.hold(Control::Fire(*group), way.abs());
                }
            }
        }
        if let Some(level) = hands.throttle {
            self.hold(Control::Throttle, level);
        }
    }
}
// ANCHOR_END: steer

// ANCHOR: strength
impl Pilot {
    /// How strongly the hands fire a group during the next step, from 0 to 1. A ship can
    /// ask for this although it has no such thrusters. C++: `Orbiter::ManCtrlLevel`.
    pub fn strength(&self, group: Group) -> f64 {
        let hands = self.hands.iter();
        let hands = hands.filter(|(control, _)| *control == Control::Fire(group));
        hands.map(|(_, strength)| strength).sum::<f64>().min(1.0)
    }
}
// ANCHOR_END: strength

// ANCHOR: mode
/// What the small thrusters are for at the moment. C++: `Vessel::attmode`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SmallThrusters {
    /// They do not work.
    Off,
    /// They turn the ship.
    #[default]
    Turn,
    /// They move the ship.
    Move,
}

impl SmallThrusters {
    /// Whether a pilot can fire a group in this mode. C++: `ApplyUserAttitudeControls`.
    fn allow(self, group: Group) -> bool {
        match self {
            Self::Off => !group.turns() && !group.moves(),
            Self::Turn => !group.moves(),
            Self::Move => !group.turns(),
        }
    }

    /// From turning to moving, or back. C++: `Vessel::ToggleAttMode`.
    pub fn change(&mut self) {
        *self = match self {
            Self::Off => Self::Off,
            Self::Turn => Self::Move,
            Self::Move => Self::Turn,
        };
    }

    /// Off, or on again.
    pub fn switch(&mut self) {
        *self = match self {
            Self::Off => Self::Turn,
            Self::Turn | Self::Move => Self::Off,
        };
    }

    /// Reads the notes of a ship.
    pub fn read(notes: &Notes) -> Result<Self, Mistake> {
        let mode = notes.read("RCSMODE", |line| line.number())?;
        Ok(match mode {
            Some(0.0) => Self::Off,
            Some(2.0) => Self::Move,
            _ => Self::Turn,
        })
    }

    /// Writes into the notes what has changed.
    pub fn write(self, notes: &mut Notes) {
        match self {
            Self::Off => notes.set("RCSMODE", 0),
            Self::Turn => notes.remove("RCSMODE"),
            Self::Move => notes.set("RCSMODE", 2),
        }
    }
}
// ANCHOR_END: mode

impl fmt::Display for SmallThrusters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Off => "off",
            Self::Turn => "turn",
            Self::Move => "move",
        })
    }
}

/// The ship that the person at the keyboard flies. C++: `g_focusobj`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Focus(pub Option<Entity>);

// ANCHOR: obey
/// A ship with a pilot, and what the hands can reach.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct Flown {
    ship: Entity,
    pilot: &'static mut Pilot,
    small: &'static SmallThrusters,
    rudders: Option<&'static mut Rudders>,
    brakes: Option<&'static mut Brakes>,
    pods: Option<(&'static Pods, &'static mut AnimationStates)>,
    shuttle: Option<&'static mut Shuttle>,
    arm: Option<&'static mut Arm>,
    is_playing: Has<Playing>,
}

impl FlownItem<'_, '_> {
    /// Moves a joint of the arm, if there is one.
    fn bend(&mut self, joint: Joint, way: f64) {
        if let Some(arm) = &mut self.arm {
            arm.push(joint, way);
        }
    }
}

/// Turns pods for some seconds, ahead or back.
fn tilt(
    pods: &mut Option<(&Pods, Mut<AnimationStates>)>,
    which: Option<usize>,
    seconds: f64,
) {
    if let Some((pods, states)) = pods {
        pods.push(states, which, seconds);
    }
}

/// Lets every ship do what its pilot wants. C++: `Orbiter::KbdInputImmediate_OnRunning`.
pub(crate) fn obey(clock: Res<Clock>, mut helm: Helm, mut ships: Query<Flown>) {
    /// How far a lever moves in a second, as a part of its way.
    const SPEED: f64 = 0.2;
    /// The same for the wheel of the trim, whose way is from −1 to 1.
    const TRIM_SPEED: f64 = 0.25;
    for mut flown in &mut ships {
        let ship = flown.ship;
        let hands = mem::take(&mut flown.pilot.hands);
        if flown.is_playing {
            // Another pilot has flown this flight already.
            continue;
        }
        for (control, strength) in hands {
            let way = SPEED * strength * clock.step();
            if let Some(rudders) = &mut flown.rudders {
                let way = TRIM_SPEED * strength * clock.step();
                match control {
                    Control::Fire(group) => rudders.hold(group, strength),
                    Control::Raise(Lever::Trim) => rudders.trim(way),
                    Control::Lower(Lever::Trim) => rudders.trim(-way),
                    _ => {}
                }
            }
            if let (Some(shuttle), Control::Fire(group)) = (&mut flown.shuttle, control)
            {
                shuttle.hold(group, strength);
            }
            match control {
                Control::Fire(group) if flown.small.allow(group) => {
                    helm.hold(ship, group, strength);
                    // Main and retro engines never work against each other.
                    match group {
                        Group::Main => helm.hold(ship, Group::Retro, -1.0),
                        Group::Retro => helm.hold(ship, Group::Main, -1.0),
                        _ => {}
                    }
                }
                Control::Fire(_) => {}
                Control::Raise(Lever::Main) => helm.shift_main(ship, way),
                Control::Lower(Lever::Main) => helm.shift_main(ship, -way),
                Control::Raise(Lever::Hover) => helm.shift(ship, Group::Hover, way),
                Control::Lower(Lever::Hover) => helm.shift(ship, Group::Hover, -way),
                Control::Raise(Lever::Trim) | Control::Lower(Lever::Trim) => {}
                Control::Raise(Lever::Joint(joint)) => flown.bend(joint, strength),
                Control::Lower(Lever::Joint(joint)) => flown.bend(joint, -strength),
                Control::Raise(Lever::Pods) => helm.shift(ship, Group::Pods, way),
                Control::Lower(Lever::Pods) => helm.shift(ship, Group::Pods, -way),
                Control::Raise(Lever::Tilt(which)) => {
                    tilt(&mut flown.pods, which, strength * clock.step());
                }
                Control::Lower(Lever::Tilt(which)) => {
                    tilt(&mut flown.pods, which, -strength * clock.step());
                }
                Control::Raise(Lever::Ramjet) => {
                    helm.shift(ship, Group::Ramjet, 1.5 * way);
                }
                Control::Lower(Lever::Ramjet) => {
                    helm.shift(ship, Group::Ramjet, -1.5 * way);
                }
                Control::Throttle => {
                    helm.set(ship, Group::Main, strength);
                    helm.set(ship, Group::Retro, 0.0);
                }
                Control::Cut => {
                    helm.set(ship, Group::Main, 0.0);
                    helm.set(ship, Group::Retro, 0.0);
                }
                Control::Brake(wheel) => {
                    if let Some(brakes) = &mut flown.brakes {
                        brakes.hold(wheel, strength);
                    }
                }
            }
        }
    }
}
// ANCHOR_END: obey

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<Focus>()
        .add_systems(SimStep, obey.in_set(Thrust::Command));
}

#[cfg(test)]
mod tests {
    use orbiter_core::ships::delta_glider;

    use super::*;
    use crate::animations::leave_open;
    use crate::engines::parts_with;
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, world};
    use crate::vessels::{Throttle, equip};
    use crate::{SimulationPlugin, advance};
    use orbiter_core::vessel::Device;

    /// A Delta-glider, and what its main, retro and hover levers show.
    fn glider() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 0.0 });
        let ship = app.world_mut().spawn_empty().id();
        equip(app.world_mut(), ship, &delta_glider(false));
        leave_open(app.world_mut(), ship, Device::RetroDoors);
        (app, ship)
    }

    fn levers(app: &mut App, ship: Entity) -> [f64; 3] {
        let mut state = bevy::ecs::system::SystemState::<Helm>::new(app.world_mut());
        let helm = state.get_mut(app.world_mut()).expect("a valid world");
        [Group::Main, Group::Retro, Group::Hover].map(|group| {
            let lever = helm.lever(ship, group);
            (lever * 1e6).round() / 1e6
        })
    }

    fn hold(app: &mut App, ship: Entity, control: Control, seconds: u32) {
        for _ in 0..seconds * 10 {
            let mut pilot = app.world_mut().get_mut::<Pilot>(ship).expect("a pilot");
            pilot.hold(control, 1.0);
            advance(app.world_mut(), 0.1);
        }
    }

    // ANCHOR: test_lever
    #[test]
    fn one_lever_moves_two_engines() {
        let (mut app, ship) = glider();
        for (control, seconds, expected) in [
            (Control::Raise(Lever::Main), 2, [0.4, 0.0, 0.0]),
            // Back to the middle, and not beyond it in the same step.
            (Control::Lower(Lever::Main), 2, [0.0, 0.0, 0.0]),
            (Control::Lower(Lever::Main), 1, [0.0, 0.2, 0.0]),
            (Control::Raise(Lever::Hover), 9, [0.0, 0.2, 1.0]),
            (Control::Cut, 1, [0.0, 0.0, 1.0]),
        ] {
            hold(&mut app, ship, control, seconds);
            assert_eq!(levers(&mut app, ship), expected, "{control:?}");
        }
    }
    // ANCHOR_END: test_lever

    /// Hold the key of the engines, touch that of the lever, and let go of both.
    #[test]
    fn the_lever_takes_over_from_a_key() {
        let (mut app, ship) = glider();
        for (group, way, expected) in [
            (Group::Main, Control::Raise(Lever::Main), [1.0, 0.0, 0.0]),
            (Group::Retro, Control::Lower(Lever::Main), [0.0, 1.0, 0.0]),
        ] {
            hold(&mut app, ship, Control::Cut, 1);
            hold(&mut app, ship, Control::Fire(group), 1);
            assert_eq!(levers(&mut app, ship), [0.0; 3], "the key moves no lever");
            hold(&mut app, ship, way, 1);
            assert_eq!(levers(&mut app, ship), expected, "{group:?}");
        }
        // Off is off, even for somebody who does not let go of the lever.
        let mut pilot = app.world_mut().get_mut::<Pilot>(ship).expect("a pilot");
        pilot.hold(Control::Cut, 1.0);
        pilot.hold(Control::Lower(Lever::Main), 1.0);
        advance(app.world_mut(), 0.1);
        assert!(levers(&mut app, ship)[1] < 0.03);
    }

    #[test]
    fn a_joystick_turns_and_opens_the_engines() {
        let (mut app, [_, planet, _]) = world();
        let start = circle(MU, 7e6);
        let ship = launch(app.world_mut(), "GL-01", planet, start).expect("a planet");
        equip(app.world_mut(), ship, &delta_glider(false));
        let mut steer = |hands| {
            let mut pilot = app.world_mut().get_mut::<Pilot>(ship).expect("a pilot");
            pilot.let_go();
            pilot.steer(hands);
            advance(app.world_mut(), 0.1);
            let spin = app.world().get::<crate::turning::Attitude>(ship);
            (spin.expect("a ship").0.spin, levers(&mut app, ship))
        };
        let (spin, engines) = steer(Hands {
            pitch: 0.5,
            throttle: Some(0.75),
            ..Hands::default()
        });
        assert_eq!(engines, [0.75, 0.0, 0.0]);
        assert!(spin.x != 0.0 && spin.y == 0.0 && spin.z == 0.0, "{spin}");
        // Twice as far to the other side: back to where it was, and as fast once more.
        let (back, engines) = steer(Hands {
            pitch: -1.0,
            ..Hands::default()
        });
        assert_eq!(engines, [0.75, 0.0, 0.0], "the lever stays");
        assert!((back.x / spin.x + 1.0).abs() < 1e-2, "{back} after {spin}");
    }

    #[test]
    fn a_key_for_one_engine_silences_the_other() {
        let (mut app, ship) = glider();
        hold(&mut app, ship, Control::Raise(Lever::Main), 3);
        let levels = |app: &App| {
            let engines = parts_with::<Throttle>(app.world(), ship);
            // Two main engines, and behind them two retro engines.
            [0, 2].map(|number| {
                app.world()
                    .get::<Throttle>(engines[number])
                    .map(|one| (one.level * 1e6).round() / 1e6)
            })
        };
        assert_eq!(levels(&app), [Some(0.6), Some(0.0)]);
        hold(&mut app, ship, Control::Fire(Group::Retro), 1);
        assert_eq!(levels(&app), [Some(0.0), Some(1.0)]);
        advance(app.world_mut(), 0.1);
        assert_eq!(levels(&app), [Some(0.6), Some(0.0)]);
    }

    #[test]
    fn the_mode_decides_what_small_thrusters_do() {
        use SmallThrusters::{Move, Off, Turn};
        for (mode, [turn, shift]) in [
            (Off, [false, false]),
            (Turn, [true, false]),
            (Move, [false, true]),
        ] {
            assert_eq!(mode.allow(Group::PitchUp), turn);
            assert_eq!(mode.allow(Group::Up), shift);
            assert!(
                mode.allow(Group::Main),
                "a key for full thrust always works"
            );
        }
        let mut mode = Turn;
        mode.change();
        assert_eq!(mode, Move);
        mode.switch();
        mode.change();
        assert_eq!(mode, Off);
    }
}
