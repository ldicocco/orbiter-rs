//! What a ship looks like, and the parts of it that move by themselves once they have
//! begun.
//!
//! Port of: Src/Vessel/Common/Instrument.cpp
//!
//! The simulation knows only the names of the meshes. Drawing them is the business of
//! `orbiter-view`.

use std::collections::BTreeSet;

use bevy::prelude::*;
use orbiter_core::animation::{Animation, Animations, Word};
use orbiter_core::config::Mistake;
use orbiter_core::glam::DVec3;
use orbiter_core::scenario::Notes;
use orbiter_core::vessel::{Device, Need, Switch};

use crate::{Clock, SimStep, StepPhase};

// ANCHOR: shape
/// How a ship looks.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Shape {
    /// The names of its meshes, and where they are.
    pub meshes: Vec<(String, DVec3)>,
    /// What moves on them.
    pub animations: Animations,
}

/// How far the animations of a [`Shape`] are. A program that wants to move something
/// changes only these numbers, and the picture follows.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct AnimationStates(pub Vec<Progress>);

/// The state of one animation. C++: `AnimState2`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Progress {
    /// From 0 to 1.
    pub state: f64,
    /// How much it changes in a second.
    pub speed: f64,
    /// Where it stops, if that is not one of its ends.
    pub goal: Option<f64>,
}
// ANCHOR_END: shape

/// The groups of the meshes that are not there, such as a passenger who stayed at home:
/// each with its mesh.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct Hidden(BTreeSet<[usize; 2]>);

impl Hidden {
    /// Hides groups, or shows them again.
    pub fn set(&mut self, groups: &[[usize; 2]], is_hidden: bool) {
        for group in groups {
            if is_hidden {
                self.0.insert(*group);
            } else {
                self.0.remove(group);
            }
        }
    }

    /// Whether a group is hidden.
    pub fn contains(&self, group: [usize; 2]) -> bool {
        self.0.contains(&group)
    }
}

impl From<&Animations> for AnimationStates {
    fn from(animations: &Animations) -> Self {
        let begin = animations.list.iter().map(|animation| Progress {
            state: animation.start,
            ..default()
        });
        Self(begin.collect())
    }
}

// ANCHOR: run
/// Moves what has begun to move, until it arrives. C++: `AnimState2::Process`.
pub(crate) fn run(clock: Res<Clock>, mut ships: Query<&mut AnimationStates>) {
    let seconds = clock.step();
    for mut states in &mut ships {
        if states.0.iter().all(|progress| progress.speed == 0.0) {
            continue;
        }
        for progress in &mut states.0 {
            let state = progress.state + progress.speed * seconds;
            progress.state = match progress.goal {
                Some(goal) if progress.speed > 0.0 => state.min(goal),
                Some(goal) => state.max(goal),
                None => state.clamp(0.0, 1.0),
            };
            if state != progress.state {
                progress.speed = 0.0;
                progress.goal = None;
            }
        }
    }
}
// ANCHOR_END: run

// ANCHOR: switches
/// What the pilot can open and close.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Switches(pub Vec<Switch>);

impl Switches {
    /// How far a device is open, from 0 to 1, if the ship has it.
    pub fn state(&self, device: Device, states: &AnimationStates) -> Option<f64> {
        let switch = self.0.iter().find(|switch| switch.device == device)?;
        Some(states.0.get(switch.animation)?.state)
    }
}

/// Devices that do not move whatever the pilot does, such as the wheels of a shuttle that
/// still carries its tank.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct Locked(pub Vec<Device>);

/// What a pilot does with a switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Turn {
    /// To the next rest in the direction of the open state.
    Open,
    /// To the next rest in the direction of the closed state.
    Close,
    /// Close what is open or opening, and open what is not.
    /// C++: `GearControl::RevertGear`.
    Other,
    /// Stay where it is, between two rests.
    Stop,
}

impl Progress {
    /// Whether it rests at a state.
    pub fn rests_at(&self, state: f64) -> bool {
        self.speed == 0.0 && self.state == state
    }

    /// Whether it is on its way to a smaller state.
    pub fn is_closing(&self) -> bool {
        self.speed < 0.0
    }

    /// Where it will stop: at its goal, or at the end of its way.
    pub fn bound(&self) -> f64 {
        match self.goal {
            Some(goal) => goal,
            None if self.speed > 0.0 => 1.0,
            None if self.speed < 0.0 => 0.0,
            None => self.state,
        }
    }

    /// Sends it to a state, with a speed. If it is on its way, it changes its mind.
    pub fn send(&mut self, goal: f64, speed: f64) {
        *self = Self {
            state: self.state,
            speed: if goal == self.state {
                0.0
            } else {
                speed * (goal - self.state).signum()
            },
            goal: (goal != self.state).then_some(goal),
        };
    }

    /// Starts a device. A second command before it arrives sends it further.
    fn start(&mut self, switch: &Switch, turn: Turn) {
        let ahead = |from: f64| switch.rests.iter().find(|&&rest| rest > from);
        let behind = |from: f64| switch.rests.iter().rfind(|&&rest| rest < from);
        // Where it is going at the moment.
        let bound = match self.goal {
            Some(goal) => goal,
            None if self.speed > 0.0 => ahead(self.state).copied().unwrap_or(1.0),
            None if self.speed < 0.0 => behind(self.state).copied().unwrap_or(0.0),
            None => self.state,
        };
        let goal = match turn {
            Turn::Open => ahead(bound),
            Turn::Close => behind(bound),
            Turn::Other if bound > 0.5 => switch.rests.first(),
            Turn::Other => switch.rests.last(),
            Turn::Stop => {
                self.speed = 0.0;
                self.goal = None;
                None
            }
        };
        if let Some(&goal) = goal {
            self.goal = Some(goal);
            self.speed = switch.speed * (goal - self.state).signum();
        }
    }
}

/// Opens or closes a device of a ship, if the other devices are where it needs them. A
/// ship without this device does nothing.
pub fn operate(world: &mut World, ship: Entity, device: Device, turn: Turn) {
    let Some(Switches(switches)) = world.get(ship).cloned() else {
        return;
    };
    let is_locked = |Locked(devices): &Locked| devices.contains(&device);
    if world.get(ship).is_some_and(is_locked) {
        return;
    }
    let Some(mut states) = world.get_mut::<AnimationStates>(ship) else {
        return;
    };
    let find = |device| switches.iter().find(|switch| switch.device == device);
    let rests = |device, end| {
        let progress = find(device).and_then(|other| states.0.get(other.animation));
        progress.is_some_and(|progress| progress.rests_at(end))
    };
    let Some(switch) = find(device) else { return };
    let mut turn = turn;
    for need in &switch.needs {
        match *need {
            Need::Follow(other) if !rests(other, 1.0) => turn = Turn::Close,
            Need::Open(other) if !rests(other, 1.0) => return,
            Need::Closed(other) if !rests(other, 0.0) => return,
            Need::OpenToLeave(other) if rests(device, 0.0) && !rests(other, 1.0) => {
                return;
            }
            _ => {}
        }
    }
    let Some(progress) = states.0.get_mut(switch.animation) else {
        return;
    };
    progress.start(switch, turn);
    if progress.is_closing() {
        let followers = switches
            .iter()
            .filter(|other| other.needs.contains(&Need::Follow(device)));
        for other in followers {
            if let Some(progress) = states.0.get_mut(other.animation) {
                progress.start(other, Turn::Close);
            }
        }
    }
}

/// Opens a device at once, before a flight begins.
pub fn leave_open(world: &mut World, ship: Entity, device: Device) {
    let switches = world.get::<Switches>(ship).cloned().unwrap_or_default();
    let switch = switches.0.iter().find(|switch| switch.device == device);
    let progress = switch.and_then(|switch| {
        let states = world.get_mut::<AnimationStates>(ship)?.into_inner();
        states.0.get_mut(switch.animation)
    });
    if let Some(progress) = progress {
        *progress = Progress {
            state: 1.0,
            ..default()
        };
    }
}
// ANCHOR_END: switches

// ANCHOR: notes
impl AnimationStates {
    /// The states that a scenario gives, such as `GEAR 1 0`. What it does not mention
    /// begins as the design says. C++: `AnimState2::ParseScenarioLine`.
    pub fn read(animations: &Animations, notes: &Notes) -> Result<Self, Mistake> {
        let mut states = Self::from(animations);
        for (progress, animation) in states.0.iter_mut().zip(&animations.list) {
            let Some(word) = &animation.word else {
                continue;
            };
            let numbers = notes.read(word.key(), |item| {
                item.number()?;
                Ok(item.all_numbers().collect::<Vec<_>>())
            });
            if let Some((state, speed)) = numbers?.and_then(|line| word.meaning(&line))
            {
                progress.state = state.clamp(0.0, 1.0);
                // At its end, an animation cannot go on.
                let is_over =
                    (speed > 0.0 && state >= 1.0) || (speed < 0.0 && state <= 0.0);
                progress.speed = if is_over { 0.0 } else { speed };
            }
        }
        Ok(states)
    }

    /// Writes them as they are now. An animation that is as in the design is not
    /// mentioned.
    /// C++: `AnimState2::SaveState`.
    pub fn write(&self, animations: &Animations, notes: &mut Notes) {
        let design = Self::from(animations);
        let states = self.0.iter().zip(&design.0);
        for ((progress, usual), animation) in states.zip(&animations.list) {
            match &animation.word {
                Some(word) if progress != usual => {
                    notes.set(word.key(), self.line(word, progress, animations));
                }
                // The others in its line keep it.
                None | Some(Word::Angle { place: 1.., .. }) => {}
                Some(word) => notes.remove(word.key()),
            }
        }
    }

    /// What stands behind the word of an animation.
    fn line(
        &self,
        word: &Word,
        progress: &Progress,
        animations: &Animations,
    ) -> String {
        let Progress { state, speed, .. } = *progress;
        match word {
            Word::Speed(_) => format!("{state:.4} {speed:.4}"),
            Word::Door { is_reversed, .. } => {
                let (state, speed) = if *is_reversed {
                    (1.0 - state, -speed)
                } else {
                    (state, speed)
                };
                let status = match speed {
                    speed if speed < 0.0 => 2,
                    speed if speed > 0.0 => 3,
                    _ => u8::from(state > 0.5),
                };
                format!("{status} {state:.4}")
            }
            Word::Angle { word, .. } => {
                let is_beside =
                    |(progress, animation): (&Progress, &Animation)| match &animation
                        .word
                    {
                        Some(Word::Angle {
                            word: other, whole, ..
                        }) if other == word => {
                            Some(format!("{:.4}", progress.state * whole))
                        }
                        _ => None,
                    };
                let all = self.0.iter().zip(&animations.list);
                all.filter_map(is_beside).collect::<Vec<_>>().join(" ")
            }
        }
    }

    /// The states alone, without their speeds.
    pub fn states(&self) -> Vec<f64> {
        self.0.iter().map(|progress| progress.state).collect()
    }
}
// ANCHOR_END: notes

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(SimStep, run.in_set(StepPhase::Publish));
}

#[cfg(test)]
mod tests {
    use orbiter_core::ships::delta_glider;

    use super::*;
    use crate::{SimulationPlugin, advance};

    // ANCHOR: test_gear
    #[test]
    fn the_gear_comes_out_and_stops() {
        let animations = delta_glider(false).animations;
        let mut notes = Notes::default();
        notes.set("GEAR", "0.4 0.15");
        let states = AnimationStates::read(&animations, &notes).expect("numbers");
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 60_000.0 });
        let ship = app.world_mut().spawn(states).id();
        let gear = |app: &App| app.world().get::<AnimationStates>(ship).unwrap().0[0];

        advance(app.world_mut(), 2.0);
        assert!((gear(&app).state - 0.7).abs() < 1e-12);
        advance(app.world_mut(), 3.0);
        let arrived = Progress {
            state: 1.0,
            ..default()
        };
        assert_eq!(gear(&app), arrived);

        let states = app.world().get::<AnimationStates>(ship).unwrap();
        states.write(&animations, &mut notes);
        assert_eq!(notes.get("GEAR"), Some("1.0000 0.0000"));
        assert_eq!(notes.get("NOSECONE"), None);
    }
    // ANCHOR_END: test_gear

    // ANCHOR: test_brake
    #[test]
    fn the_air_brake_rests_in_the_middle() {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 60_000.0 });
        let world = app.world_mut();
        let ship = world.spawn_empty().id();
        crate::vessels::equip(world, ship, &delta_glider(false));
        let mut wait = |orders: &[Turn], seconds| {
            for &turn in orders {
                operate(world, ship, Device::AirBrake, turn);
            }
            advance(world, seconds);
            world.get::<AnimationStates>(ship).unwrap().0[2].state
        };
        assert!((wait(&[Turn::Open], 1.0) - 0.3).abs() < 1e-12);
        assert_eq!(wait(&[], 1.0), 0.5);
        assert_eq!(wait(&[Turn::Open], 5.0), 1.0);
        // Two commands at once go all the way.
        assert_eq!(wait(&[Turn::Close, Turn::Close], 5.0), 0.0);
        assert_eq!(wait(&[Turn::Close], 5.0), 0.0);
        assert_eq!(wait(&[Turn::Other], 5.0), 1.0);
    }
    // ANCHOR_END: test_brake

    // ANCHOR: test_ladder
    #[test]
    fn the_ladder_needs_an_open_nose() {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 60_000.0 });
        let world = app.world_mut();
        let ship = world.spawn_empty().id();
        crate::vessels::equip(world, ship, &delta_glider(false));
        let mut wait = |orders: &[(Device, Turn)], seconds| {
            for &(device, turn) in orders {
                operate(world, ship, device, turn);
            }
            advance(world, seconds);
            let states = world.get::<AnimationStates>(ship).unwrap();
            let switches = world.get::<Switches>(ship).unwrap();
            [Device::NoseCone, Device::Ladder]
                .map(|device| switches.state(device, states).unwrap())
        };
        assert_eq!(wait(&[(Device::Ladder, Turn::Open)], 10.0), [0.0, 0.0]);
        assert_eq!(wait(&[(Device::NoseCone, Turn::Open)], 21.0), [1.0, 0.0]);
        assert_eq!(wait(&[(Device::Ladder, Turn::Other)], 11.0), [1.0, 1.0]);
        // The cone takes the ladder back.
        let [nose, ladder] = wait(&[(Device::NoseCone, Turn::Other)], 5.0);
        assert!((nose - 0.75).abs() < 1e-12 && (ladder - 0.5).abs() < 1e-12);
    }
    // ANCHOR_END: test_ladder

    // ANCHOR: test_bay
    #[test]
    fn nothing_in_the_bay_hits_a_door() {
        use Device::{Antenna, CargoDoors, Radiator, RadiatorLatches};
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 60_000.0 });
        let world = app.world_mut();
        let ship = world.spawn_empty().id();
        crate::vessels::equip(world, ship, &orbiter_core::ships::atlantis::orbiter());
        let mut wait = |device, turn, seconds| {
            operate(world, ship, device, turn);
            advance(world, seconds);
            let states = world.get::<AnimationStates>(ship).unwrap();
            let switches = world.get::<Switches>(ship).unwrap();
            [CargoDoors, RadiatorLatches, Radiator, Antenna]
                .map(|device| switches.state(device, states).unwrap())
        };
        // Behind closed doors, only the latches move.
        assert_eq!(wait(Antenna, Turn::Open, 40.0), [0.0; 4]);
        assert_eq!(wait(Radiator, Turn::Open, 40.0), [0.0; 4]);
        let [doors, ..] = wait(CargoDoors, Turn::Open, 10.0);
        assert!(doors > 0.0 && doors < 1.0);
        assert_eq!(wait(CargoDoors, Turn::Stop, 10.0)[0], doors);
        assert_eq!(wait(Antenna, Turn::Open, 40.0)[3], 0.0);
        assert_eq!(wait(CargoDoors, Turn::Open, 150.0), [1.0, 0.0, 0.0, 0.0]);
        // The radiators stay until their latches are open, and the doors until everything
        // is back.
        assert_eq!(wait(Radiator, Turn::Open, 40.0), [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(
            wait(RadiatorLatches, Turn::Open, 40.0),
            [1.0, 1.0, 0.0, 0.0]
        );
        assert_eq!(wait(Radiator, Turn::Open, 150.0), [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(wait(Antenna, Turn::Open, 150.0), [1.0; 4]);
        assert_eq!(wait(CargoDoors, Turn::Close, 150.0), [1.0; 4]);
        assert_eq!(wait(Radiator, Turn::Close, 150.0), [1.0, 1.0, 0.0, 1.0]);
        assert_eq!(wait(CargoDoors, Turn::Close, 150.0), [1.0, 1.0, 0.0, 1.0]);
        assert_eq!(wait(Antenna, Turn::Close, 150.0), [1.0, 1.0, 0.0, 0.0]);
        assert_eq!(wait(CargoDoors, Turn::Close, 150.0), [0.0, 1.0, 0.0, 0.0]);
    }
    // ANCHOR_END: test_bay
}
