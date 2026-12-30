//! Rooms with air in them, and the ways between them.
//!
//! Port of: Src/Vessel/DeltaGlider/PressureSubsys.cpp
//! Not ported: the jet of air from a hatch that opens in space

use crate::vessel::Device;

// ANCHOR: cabin
/// The rooms of a ship and what connects them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CabinDesign {
    /// The volumes of the rooms, in m³.
    pub rooms: Vec<f64>,
    /// The ways for air between them.
    pub passages: Vec<Passage>,
    /// The volume between the locks of two docked ships, in m³. C++: `v_extdock`.
    pub tunnel: f64,
    /// The pressure that the crew wants, in pascals. C++: `p_target`.
    pub target: f64,
}

/// Something that has a pressure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space {
    /// A room of the ship, as an index.
    Room(usize),
    /// The world outside.
    Outside,
    /// The room in front of the docking port, which is closed when a ship is docked.
    Tunnel,
    /// The bottles with fresh air.
    Bottles,
}

/// A way for air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    /// What it connects.
    pub ends: [Space; 2],
    /// The air that its open valve lets through, in m³ per second.
    pub valve: f64,
    /// A door in it, and the air that this lets through when it is open.
    pub door: Option<(Device, f64)>,
}

/// The pressure in the bottles, in pascals.
pub const BOTTLES: f64 = 400e3;

/// The air in a ship at the moment.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cabin {
    /// The pressure in each room, in pascals.
    pub pressures: Vec<f64>,
    /// The pressure in front of the docking port. C++: `p_ext_lock`.
    pub tunnel: f64,
    /// Whether the valve in each passage is open.
    pub valves: Vec<bool>,
}

/// The air around the ship.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Weather {
    /// The pressure on its sides, in pascals.
    pub outside: f64,
    /// The pressure on its nose, where the air is stopped by it.
    pub ahead: f64,
    /// Whether another ship is docked to it.
    pub is_docked: bool,
}
// ANCHOR_END: cabin

impl From<&CabinDesign> for Cabin {
    fn from(design: &CabinDesign) -> Self {
        Self {
            pressures: vec![design.target; design.rooms.len()],
            tunnel: 0.0,
            valves: vec![false; design.passages.len()],
        }
    }
}

// ANCHOR: breathe
impl Cabin {
    /// Lets the air flow for some seconds; `opened` says how far a door is open.
    /// C++: `PressureSubsystem::clbkPostStep`.
    // DIVERGES: the original takes one step of Euler, and stops it where the pressures are
    // equal. Here every passage has the exact solution of its equation, and they take turns
    // so often that a long step gives the same pressures as many short ones.
    pub fn breathe(
        &mut self,
        design: &CabinDesign,
        weather: Weather,
        opened: impl Fn(Device) -> f64,
        seconds: f64,
    ) {
        /// The longest turn, in seconds, and the most turns in a step.
        const TURN: f64 = 0.1;
        const MOST: f64 = 200.0;
        if !weather.is_docked {
            self.tunnel = weather.ahead;
        }
        let turns = (seconds / TURN).ceil().min(MOST);
        for _ in 0..turns as u32 {
            self.take_turn(design, weather, &opened, seconds / turns);
        }
    }

    /// Lets air through one passage after the other.
    fn take_turn(
        &mut self,
        design: &CabinDesign,
        weather: Weather,
        opened: impl Fn(Device) -> f64,
        seconds: f64,
    ) {
        for (passage, &valve) in design.passages.iter().zip(&self.valves) {
            let door = passage
                .door
                .map_or(0.0, |(door, width)| width * opened(door));
            let flow = door + if valve { passage.valve } else { 0.0 };
            if flow == 0.0 {
                continue;
            }
            // The larger a room, the less its pressure changes. Bottles and the world
            // outside are so large that nothing changes them.
            let [one, two] = passage.ends.map(|space| match space {
                Space::Room(room) => (self.pressures[room], 1.0 / design.rooms[room]),
                Space::Tunnel if weather.is_docked => {
                    (self.tunnel, 1.0 / design.tunnel)
                }
                Space::Tunnel => (self.tunnel, 0.0),
                Space::Outside => (weather.outside, 0.0),
                Space::Bottles => (BOTTLES, 0.0),
            });
            let changes = one.1 + two.1;
            // How much of the difference has disappeared at the end.
            let gone = (one.0 - two.0) * -(-flow * changes * seconds).exp_m1();
            let after = [
                one.0 - gone * one.1 / changes,
                two.0 + gone * two.1 / changes,
            ];
            let from_bottles = passage.ends.contains(&Space::Bottles);
            for (space, pressure) in passage.ends.into_iter().zip(after) {
                match space {
                    Space::Room(room) if from_bottles => {
                        // The supply stops by itself.
                        let most = design.target.max(self.pressures[room]);
                        self.pressures[room] = pressure.min(most);
                    }
                    Space::Room(room) => self.pressures[room] = pressure,
                    Space::Tunnel => self.tunnel = pressure,
                    Space::Outside | Space::Bottles => {}
                }
            }
        }
    }
}
// ANCHOR_END: breathe

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_close;

    use super::*;
    use crate::ships::delta_glider;

    const SPACE: Weather = Weather {
        outside: 0.0,
        ahead: 0.0,
        is_docked: false,
    };

    /// The Delta-glider in space, with some doors open, after some seconds.
    fn after(doors: &[Device], valves: &[usize], seconds: f64, steps: u32) -> [f64; 2] {
        let design = delta_glider(false).cabin.expect("a cabin");
        let mut cabin = Cabin::from(&design);
        for &valve in valves {
            cabin.valves[valve] = true;
        }
        for _ in 0..steps {
            let opened = |door| f64::from(u8::from(doors.contains(&door)));
            cabin.breathe(&design, SPACE, opened, seconds / f64::from(steps));
        }
        [cabin.pressures[0], cabin.pressures[1]]
    }

    // ANCHOR: test_locks
    #[test]
    fn an_open_door_is_an_emergency() {
        // Closed doors hold.
        assert_eq!(after(&[], &[], 1e6, 1), [100e3; 2]);
        // The hatch: nine tenths of the air are gone after half a second.
        let [cabin, lock] = after(&[Device::Hatch], &[], 0.553, 1);
        assert_close(cabin, 10e3, 2e-3);
        assert_eq!(lock, 100e3);
        // The outer door empties only the lock.
        let [cabin, lock] = after(&[Device::OuterLock], &[], 1.0, 1);
        assert_eq!(cabin, 100e3);
        assert!(lock < 1e-9);
        // A valve does the same in minutes.
        let [_, lock] = after(&[], &[3], 60.0, 1);
        assert_close(lock, 100e3 * f64::exp(-3.0), 1e-12);
    }

    #[test]
    fn the_size_of_a_step_does_not_matter() {
        let doors = [Device::InnerLock];
        let one = after(&doors, &[3], 5.0, 1);
        let many = after(&doors, &[3], 5.0, 1000);
        // Only the length of the turns makes a difference.
        assert_close(one[0], many[0], 2e-3);
        let one = after(&[], &[3], 5.0, 1);
        let many = after(&[], &[3], 5.0, 1000);
        assert_close(one[1], many[1], 1e-12);
    }
    // ANCHOR_END: test_locks

    #[test]
    fn the_tunnel_between_two_ships_fills() {
        let design = delta_glider(false).cabin.expect("a cabin");
        let mut cabin = Cabin::from(&design);
        let docked = Weather {
            is_docked: true,
            ..SPACE
        };
        let open = |door| f64::from(u8::from(door == Device::OuterLock));
        cabin.breathe(&design, docked, open, 10.0);
        // The air of four cubic meters is in six now.
        assert_close(cabin.pressures[1], 100e3 * 4.0 / 6.0, 1e-12);
        assert_close(cabin.tunnel, cabin.pressures[1], 1e-12);
        assert_eq!(cabin.pressures[0], 100e3);
    }

    #[test]
    fn two_rooms_share_their_air_and_bottles_fill_them() {
        let design = delta_glider(false).cabin.expect("a cabin");
        let mut cabin = Cabin::from(&design);
        cabin.pressures[1] = 0.0;
        let open = |door| f64::from(u8::from(door == Device::InnerLock));
        cabin.breathe(&design, SPACE, open, 100.0);
        // 24 of 28 cubic meters were full.
        assert_close(cabin.pressures[0], 100e3 * 24.0 / 28.0, 1e-12);
        assert_close(cabin.pressures[1], cabin.pressures[0], 1e-12);
        cabin.valves[0] = true;
        cabin.breathe(&design, SPACE, open, 100.0);
        assert_close(cabin.pressures[1], 100e3, 1e-3);
        cabin.breathe(&design, SPACE, |_| 0.0, 1000.0);
        assert_eq!(cabin.pressures[0], 100e3);
    }
}
