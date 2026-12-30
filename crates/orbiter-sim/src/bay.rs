//! The switches for the payload bay of a Space Shuttle, on the panel R13L.
//!
//! Port of: Src/Vessel/Atlantis/Atlantis/PlBayOp.cpp
//! Not ported: the window with a picture of the panel
//!
//! What must be open or closed before something moves is part of the design of the
//! ship, see [`orbiter_core::ships::atlantis`]. This module knows only what the
//! switches ask for.

use bevy::prelude::*;
use orbiter_core::vessel::Device;

use crate::animations::{Turn, operate};

// ANCHOR: switches
/// A switch on the panel R13L. Those with a number are there twice, for two systems that
/// have to agree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BaySwitch {
    /// Enables one of the two motors of the doors. C++: `BayDoor`.
    Motor(usize),
    /// Gives power to one of the two systems for latches and radiators. C++: `MechPwr`.
    Power(usize),
    /// Opens the doors, stops or closes them. C++: `BayDoorOp`.
    Doors,
    /// Releases the radiators from the doors, or latches them. C++: `RadLatchCtrl`.
    Latches(usize),
    /// Deploys the radiators, or stows them. C++: `RadiatorCtrl`.
    Radiators(usize),
    /// Stows the antenna, whatever its other switch says. C++: `KuDirectCtrl`.
    StowAntenna,
    /// Deploys the antenna, or stows it. C++: `KuCtrl`.
    Antenna,
}

impl BaySwitch {
    /// All of them, from the upper left to the lower right.
    pub const ALL: [Self; 11] = [
        Self::Motor(0),
        Self::Motor(1),
        Self::Power(0),
        Self::Power(1),
        Self::Doors,
        Self::Latches(0),
        Self::Latches(1),
        Self::Radiators(0),
        Self::Radiators(1),
        Self::StowAntenna,
        Self::Antenna,
    ];

    /// Whether it can rest in the middle.
    fn has_middle(self) -> bool {
        !matches!(self, Self::Motor(_) | Self::Power(_) | Self::StowAntenna)
    }
}

/// How a switch stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Position {
    /// On, open or released.
    Up,
    /// In between, where the device stops.
    Middle,
    /// Off, closed or latched.
    Down,
}
// ANCHOR_END: switches

// ANCHOR: panel
/// How the switches of a shuttle stand.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BayPanel([Position; BaySwitch::ALL.len()]);

/// Everything is off.
impl Default for BayPanel {
    fn default() -> Self {
        Self(BaySwitch::ALL.map(|switch| {
            if switch.has_middle() {
                Position::Middle
            } else {
                Position::Down
            }
        }))
    }
}

impl BayPanel {
    /// How one of them stands.
    pub fn position(&self, switch: BaySwitch) -> Position {
        let mut all = BaySwitch::ALL.into_iter().zip(self.0);
        let found =
            all.find_map(|(other, position)| (other == switch).then_some(position));
        found.unwrap_or(Position::Middle)
    }

    fn put(&mut self, switch: BaySwitch, position: Position) {
        for (other, place) in BaySwitch::ALL.into_iter().zip(&mut self.0) {
            if other == switch {
                *place = position;
            }
        }
    }

    /// Whether both of a pair stand so.
    fn agree(&self, pair: fn(usize) -> BaySwitch, position: Position) -> bool {
        [0, 1]
            .map(pair)
            .iter()
            .all(|&one| self.position(one) == position)
    }

    /// What a switch asks for that has just been moved: a device, and what it shall do. A
    /// single switch can stop something. To start it, everything has to agree.
    /// C++: `PayloadBayOp::VCMouseEvent`, `SetDoorAction` and its neighbors.
    fn asks_for(&self, switch: BaySwitch) -> Vec<(Device, Turn)> {
        let position = self.position(switch);
        let turn = match position {
            Position::Up => Turn::Open,
            Position::Middle => Turn::Stop,
            Position::Down => Turn::Close,
        };
        // Without power, or while the two of a pair do not agree, something can only stop.
        let agree = |pair| self.agree(pair, position);
        let is_ready = match switch {
            BaySwitch::Doors => self.agree(BaySwitch::Motor, Position::Up),
            BaySwitch::Latches(_) | BaySwitch::Radiators(_)
                if !self.agree(BaySwitch::Power, Position::Up) =>
            {
                false
            }
            BaySwitch::Latches(_) => agree(BaySwitch::Latches),
            BaySwitch::Radiators(_) => agree(BaySwitch::Radiators),
            _ => true,
        };
        if turn != Turn::Stop && !is_ready {
            return vec![];
        }
        match (switch, position) {
            (BaySwitch::Motor(_) | BaySwitch::Power(_), Position::Up) => vec![],
            (BaySwitch::Motor(_), _) => vec![(Device::CargoDoors, Turn::Stop)],
            (BaySwitch::Power(_), _) => [Device::Radiator, Device::RadiatorLatches]
                .map(|device| (device, Turn::Stop))
                .into(),
            (BaySwitch::Doors, _) => vec![(Device::CargoDoors, turn)],
            (BaySwitch::Latches(_), _) => vec![(Device::RadiatorLatches, turn)],
            (BaySwitch::Radiators(_), _) => vec![(Device::Radiator, turn)],
            (BaySwitch::StowAntenna, Position::Up) => {
                vec![(Device::Antenna, Turn::Close)]
            }
            (BaySwitch::StowAntenna, _) => vec![],
            (BaySwitch::Antenna, _) => vec![(Device::Antenna, turn)],
        }
    }
}

/// Moves a switch up or down by one position, and does what it asks for.
pub(crate) fn flip(world: &mut World, ship: Entity, switch: BaySwitch, is_up: bool) {
    let Some(mut panel) = world.get_mut::<BayPanel>(ship) else {
        return;
    };
    let position = match (panel.position(switch), is_up) {
        (Position::Down, true) | (Position::Up, false) if switch.has_middle() => {
            Position::Middle
        }
        (_, true) => Position::Up,
        (_, false) => Position::Down,
    };
    panel.put(switch, position);
    for (device, turn) in panel.asks_for(switch) {
        operate(world, ship, device, turn);
    }
}

/// Whoever uses the key for the doors turns on both motors with it.
/// C++: `PayloadBayOp::RevertDoorAction`.
pub(crate) fn turn_on_motors(world: &mut World, ship: Entity) {
    if let Some(mut panel) = world.get_mut::<BayPanel>(ship) {
        for motor in [0, 1] {
            panel.put(BaySwitch::Motor(motor), Position::Up);
        }
    }
}
// ANCHOR_END: panel

#[cfg(test)]
mod tests {
    use super::*;
    use crate::advance;
    use crate::animations::{AnimationStates, Switches};
    use crate::orders::{Order, obey};
    use crate::stack::Stage;
    use crate::stack::tests::shuttle;

    // ANCHOR: test_panel
    #[test]
    fn a_crew_opens_the_bay_step_by_step() {
        use BaySwitch::*;
        let (mut app, [ship, ..]) = shuttle(Stage::Orbit);
        let world = app.world_mut();
        let state = |world: &World, device| {
            let states = world.get::<AnimationStates>(ship).expect("states");
            let switches = world.get::<Switches>(ship).expect("switches");
            switches.state(device, states).expect("this device")
        };
        let flip = |world: &mut World, switches: &[(BaySwitch, bool)]| {
            for &(switch, is_up) in switches {
                obey(world, ship, Order::Bay(switch, is_up));
            }
        };
        let wait = |world: &mut World, seconds: f64| {
            for _ in 0..(seconds * 4.0) as usize {
                advance(world, 0.25);
            }
        };
        // With one motor, nothing moves.
        flip(world, &[(Motor(0), true), (Doors, true)]);
        wait(world, 5.0);
        assert_eq!(state(world, Device::CargoDoors), 0.0);
        // Now with both of them. The switch has to be moved again.
        flip(world, &[(Motor(1), true), (Doors, false), (Doors, true)]);
        wait(world, 60.0);
        let half = state(world, Device::CargoDoors);
        assert!((0.4..0.5).contains(&half), "{half}");
        // One motor off, and the doors stand still.
        flip(world, &[(Motor(0), false)]);
        wait(world, 10.0);
        assert_eq!(state(world, Device::CargoDoors), half);
        flip(world, &[(Motor(0), true), (Doors, false), (Doors, true)]);
        wait(world, 80.0);
        assert_eq!(state(world, Device::CargoDoors), 1.0);

        // The latches hold the radiators, and both systems have to agree.
        flip(world, &[(Power(0), true), (Power(1), true)]);
        flip(world, &[(Radiators(0), true), (Radiators(1), true)]);
        wait(world, 5.0);
        assert_eq!(state(world, Device::Radiator), 0.0);
        flip(world, &[(Latches(0), true)]);
        wait(world, 5.0);
        assert_eq!(state(world, Device::RadiatorLatches), 0.0);
        flip(world, &[(Latches(1), true)]);
        wait(world, 6.0);
        assert_eq!(state(world, Device::RadiatorLatches), 1.0);
        flip(world, &[(Radiators(1), false), (Radiators(1), true)]);
        wait(world, 45.0);
        assert_eq!(state(world, Device::Radiator), 1.0);

        // As long as they are out, the doors stay open.
        obey(world, ship, Order::Operate(Device::CargoDoors, Turn::Other));
        wait(world, 5.0);
        assert_eq!(state(world, Device::CargoDoors), 1.0);
    }
    // ANCHOR_END: test_panel

    #[test]
    fn a_direct_line_stows_the_antenna() {
        let (mut app, [ship, ..]) = shuttle(Stage::Orbit);
        let world = app.world_mut();
        crate::animations::leave_open(world, ship, Device::CargoDoors);
        let state = |world: &World| {
            let states = world.get::<AnimationStates>(ship).expect("states");
            let switches = world.get::<Switches>(ship).expect("switches");
            switches.state(Device::Antenna, states).expect("an antenna")
        };
        flip(world, ship, BaySwitch::Antenna, true);
        for _ in 0..100 {
            advance(world, 0.25);
        }
        assert_eq!(state(world), 1.0);
        flip(world, ship, BaySwitch::StowAntenna, true);
        for _ in 0..100 {
            advance(world, 0.25);
        }
        assert_eq!(state(world), 0.0);
        let panel = world.get::<BayPanel>(ship).expect("a panel");
        assert_eq!(panel.position(BaySwitch::Antenna), Position::Up);
    }
}
