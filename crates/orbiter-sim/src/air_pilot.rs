//! What the pilot wants from the autopilot for the atmosphere: an altitude, a speed and a
//! heading.
//!
//! Port of: Src/Vessel/DeltaGlider/AAPSubsys.cpp
//!
//! This is only the switchboard. What moves the rudders is a script of the original,
//! `Script/DG/aap.lua`, and the crate `orbiter-script` runs it.

use std::f64::consts::TAU;

use bevy::prelude::*;
use orbiter_core::config::Mistake;
use orbiter_core::panel::short;
use orbiter_core::scenario::Notes;

use crate::engines::levels;
use crate::panels::Dashboard;
use crate::playback::is_playing;

// ANCHOR: wishes
/// Something that this autopilot can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Goal {
    /// The altitude, in meters.
    Altitude,
    /// The speed through the air, in m/s.
    Speed,
    /// Where the nose points, in radians clockwise from north.
    Heading,
}

impl Goal {
    /// All of them, from the top of the instrument to its lower end.
    pub const ALL: [Self; 3] = [Self::Altitude, Self::Speed, Self::Heading];
}

/// The autopilot for the atmosphere, as its instrument shows it. C++: `AAP`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct AirPilot {
    /// The numbers on the instrument, in the order of [`Goal::ALL`].
    values: [f64; 3],
    /// Which of them the autopilot holds.
    is_on: [bool; 3],
}

impl AirPilot {
    /// The number on the instrument.
    pub fn value(&self, goal: Goal) -> f64 {
        self.values[goal as usize]
    }

    /// Whether the autopilot holds it.
    pub fn is_on(&self, goal: Goal) -> bool {
        self.is_on[goal as usize]
    }

    /// Changes the number.
    pub fn set(&mut self, goal: Goal, value: f64) {
        self.values[goal as usize] = value;
    }

    /// Turns this part of it on or off. C++: `AAP::ToggleActive`.
    pub fn switch(&mut self, goal: Goal) {
        let is_on = &mut self.is_on[goal as usize];
        *is_on = !*is_on;
    }

    /// The number as the instrument writes it, in at most six letters.
    /// C++: `AAP::Redraw2D`.
    pub fn text(&self, goal: Goal) -> String {
        let value = self.value(goal);
        match goal {
            Goal::Altitude | Goal::Speed => short(value).split_off(1),
            Goal::Heading => format!("{:03}", value.to_degrees().round() as u32 % 360),
        }
    }
}
// ANCHOR_END: wishes

// ANCHOR: turn
/// The seconds from one step to the next one, for a hand that has been there for some time,
/// and the size of the step as a part of the first digit.
fn pace(held: f64) -> (f64, f64) {
    match held {
        _ if held < 1.0 => (0.1, 0.01),
        _ if held < 2.0 => (0.3, 0.1),
        _ => (0.5, 1.0),
    }
}

/// How long a hand has to wait until the number moves by a step.
pub(crate) fn pause(held: f64) -> f64 {
    pace(held).0
}

impl AirPilot {
    /// The next number for the altitude or for the speed, up for 1 and down for −1.
    fn step(&mut self, goal: Goal, way: f64, held: f64) {
        let value = &mut self.values[goal as usize];
        let digit = 10_f64.powf(value.max(1.0).log10().floor());
        let step = (digit * pace(held).1).clamp(1.0, 1e4);
        *value = ((*value / step).floor() * step + way * step).max(0.0);
    }

    /// Turns the heading, faster and faster.
    fn turn(&mut self, way: f64, held: f64, frame: f64) {
        let speed = (held.sqrt() * 0.2).min(0.8);
        let value = &mut self.values[Goal::Heading as usize];
        *value = (*value + way * speed * frame).rem_euclid(TAU);
    }
}

/// A hand on the switch below a number, `held` seconds after it has come there. The heading
/// follows it in every frame, and the others when it `counts`.
/// C++: `AAP::ProcessMouse2D`.
pub(crate) fn change(
    world: &mut World,
    ship: Entity,
    (goal, way): (Goal, f64),
    (held, frame, counts): (f64, f64, bool),
) {
    if is_playing(world, ship) {
        return;
    }
    let Some(mut pilot) = world.get_mut::<AirPilot>(ship) else {
        return;
    };
    match goal {
        Goal::Heading => {
            pilot.turn(way, held, frame);
            let course = pilot.value(Goal::Heading);
            // The needle of the compass shows it as well.
            if let Some(mut dashboard) = world.get_mut::<Dashboard>(ship) {
                dashboard.set_course(course);
            }
        }
        Goal::Altitude | Goal::Speed if counts => pilot.step(goal, way, held),
        Goal::Altitude | Goal::Speed => {}
    }
}
// ANCHOR_END: turn

impl AirPilot {
    /// Reads `AAP 1:5000 0:250 0:1.57`: whether it is on, and the number.
    /// C++: `AAP::SetState`.
    pub(crate) fn read(notes: &Notes) -> Result<Self, Mistake> {
        let mut pilot = Self::default();
        let pairs = notes.read("AAP", levels)?.unwrap_or_default();
        // The original takes all of it or nothing.
        if let &[altitude, speed, heading] = pairs.as_slice() {
            let pairs = [altitude, speed, heading];
            pilot.values = pairs.map(|(_, value)| value);
            pilot.is_on = pairs.map(|(is_on, _)| is_on != 0);
        }
        Ok(pilot)
    }

    /// Writes the line, if the ship has this autopilot. C++: `AAP::WriteScenario`.
    pub(crate) fn write(world: &World, ship: Entity, notes: &mut Notes) {
        let Some(pilot) = world.get::<Self>(ship) else {
            return;
        };
        let pairs = pilot.is_on.iter().zip(pilot.values);
        let pairs = pairs.map(|(is_on, value)| format!("{}:{value}", u8::from(*is_on)));
        notes.set("AAP", pairs.collect::<Vec<_>>().join(" "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_read_and_written() {
        let mut notes = Notes::default();
        assert_eq!(AirPilot::read(&notes).unwrap(), AirPilot::default());
        notes.set("AAP", "1:5000 0:250 1:1.57");
        let pilot = AirPilot::read(&notes).unwrap();
        assert_eq!(Goal::ALL.map(|goal| pilot.is_on(goal)), [true, false, true]);
        assert_eq!(
            Goal::ALL.map(|goal| pilot.text(goal)),
            ["5.000k", "250.0 ", "090"]
        );
        let mut world = World::new();
        let ship = world.spawn(pilot).id();
        let mut now = Notes::default();
        AirPilot::write(&world, ship, &mut now);
        assert_eq!(now.get("AAP"), notes.get("AAP"));
    }

    #[test]
    fn a_hand_makes_larger_and_larger_steps() {
        let mut pilot = AirPilot::default();
        let mut numbers = Vec::new();
        for held in [0.5, 0.5, 1.5, 3.0, 3.0] {
            pilot.step(Goal::Altitude, 1.0, held);
            numbers.push(pilot.value(Goal::Altitude));
        }
        assert_eq!(numbers, [1.0, 2.0, 3.0, 4.0, 5.0]);
        pilot.values[0] = 5234.0;
        for (way, held, expected) in [
            (1.0, 0.5, 5240.0),
            (1.0, 1.5, 5300.0),
            (-1.0, 3.0, 4000.0),
            (-1.0, 0.5, 3990.0),
        ] {
            pilot.step(Goal::Altitude, way, held);
            assert_eq!(pilot.value(Goal::Altitude), expected);
        }
        pilot.turn(-1.0, 1.0, 0.5);
        assert_eq!(pilot.text(Goal::Heading), "354");
    }
}
