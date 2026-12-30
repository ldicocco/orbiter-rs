//! What somebody can ask of a ship, whoever it is: the keyboard, a panel, a script or a
//! recording.
//!
//! Port of: Src/Vessel/DeltaGlider/DeltaGlider.cpp, Src/Orbiter/Vessel.cpp

use bevy::ecs::component::Mutable;
use bevy::prelude::*;
use orbiter_core::ball::{Aim, Angles, Yardstick};
use orbiter_core::hud::Mode;
use orbiter_core::lamps::Lamp;
use orbiter_core::vessel::Device;

use crate::air::Rudders;
use crate::air_pilot::{AirPilot, Goal};
use crate::animations::{AnimationStates, Turn, operate};
use crate::arm::{Arm, arrest, grapple, walk};
use crate::ascent::{AscentPilot, disengage, engage};
use crate::autopilots::{Autopilot, Program};
use crate::bay::{BaySwitch, flip, turn_on_motors};
use crate::cabin::LifeSupport;
use crate::cargo::{Clamps, switch_clamp};
use crate::cockpit_light::{CockpitLight, Flood};
use crate::docking::undock_first;
use crate::hud::HeadUp;
use crate::lamps::Lamps;
use crate::panels::{Axis, BallSettings, Dashboard};
use crate::pilot::SmallThrusters;
use crate::playback::is_playing;
use crate::pods::Pods;
use crate::stack::jettison;

// ANCHOR: order
/// Something that a ship can do at once. What takes a hand for longer is a
/// [`Control`](crate::pilot::Control).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Order {
    /// Small thrusters turn the ship, or move it. C++: `Vessel::ToggleAttMode`.
    ChangeThrusterMode,
    /// Small thrusters off, or on again.
    SwitchThrusters,
    /// Connects the rudders with the stick, or not. C++: `Vessel::ToggleADCtrlMode`.
    SwitchRudders,
    /// Opens or closes something.
    Operate(Device, Turn),
    /// Moves a switch on the panel for the payload bay up or down.
    Bay(BaySwitch, bool),
    /// Starts or ends a program. C++: `Vessel::TglNavMode`.
    Autopilot(Program),
    /// Lets the autopilot for the atmosphere hold something, or no longer.
    /// C++: `AAP::ToggleActive`.
    Follow(Goal),
    /// Lets a docked ship go. C++: `Vessel::UndockInteractive`.
    Undock,
    /// Turns a light on or off.
    Light(Lamp),
    /// The lights that others shall see, all together.
    Beacons,
    /// The next search light: none, that for docking, that for landing.
    SearchLight,
    /// Turns a dial to its next position. At the last one it stays.
    Next(Dial),
    /// Turns it to the position before.
    Previous(Dial),
    /// Puts a switch to its position for on or for off.
    Put(Toggle, bool),
    /// Shows a mode of the head-up display.
    HeadUp(Mode),
    /// Turns this display off.
    HeadUpOff,
    /// The next color of the head-up display.
    HeadUpColor,
    /// Confirms that the pilot has seen a warning.
    Silence,
    /// Turns one of the pods, or all, to an angle in degrees.
    /// C++: `ShuttleA::CommandPodAngle`.
    Tilt(Option<usize>, u8),
    /// Arms the clamps for cargo, or makes them safe again.
    Arm,
    /// Lets the load at a hold go, or takes one. C++: `ShuttleA::ToggleGrapple`.
    Clamp(usize),
    /// Changes an offset of the attitude ball by some degrees.
    Shift(Axis, i8),
    /// Sets this offset to zero.
    NoOffset,
    /// Throws away the boosters, the tank, or the load. C++: the key `J` of `Atlantis`.
    Jettison,
    /// Begins the countdown, or gives the shuttle back to its crew.
    Ascent,
    /// Closes the hand of the arm, or opens it. C++: `Atlantis::ToggleGrapple`.
    Grapple,
    /// Takes the load from the hand into the bay, or pushes it out of there.
    /// C++: `Atlantis::ToggleArrest`.
    Arrest,
    /// Folds the arm, or stops it. C++: `Atlantis::center_arm`.
    FoldArm,
    /// Lets somebody leave the shuttle, or come back. C++: `Atlantis::SeparateMMU`.
    Walk,
}

/// A knob with several positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dial {
    /// Small thrusters: off, turning, moving. C++: `RcsModeDial`.
    Thrusters,
    /// The rudders that listen to the stick: none, the elevator, all.
    /// C++: `AerodynSelectorDial`.
    Rudders,
    /// The same in the virtual cockpit, in another order: none, all, the elevator.
    RudderDial,
    /// The search lights: landing, none, docking. C++: `LandDockLightSwitch`.
    SearchLight,
    /// The lamp in the cockpit: red, none, white. C++: `CockpitLightSwitch`.
    Flood,
    /// The frame of the attitude ball, see [`Yardstick::ALL`].
    /// C++: `ShuttleA::SetAttrefMode`.
    Yardstick,
    /// Where its needles lead, see [`Aim::ALL`]. C++: `ShuttleA::SetAttrefTgtMode`.
    Aim,
}

/// A switch that stays where it is put.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Toggle {
    /// That of a light.
    Lamp(Lamp),
    /// That of a valve for air.
    Valve(usize),
    /// That of the light behind the labels in the cockpit. C++: `InstrumentLightSwitch`.
    Labels,
    /// The safety of the clamps. C++: `PayloadArmSwitch`.
    Clamps,
    /// Whether an offset of the attitude ball is for its aim, and not for the ship.
    /// C++: `ShuttleA::SetAttOffsetMode`.
    AimOffset,
    /// Whether the marks beside the ball show how its angles change, and not how the ship
    /// turns. C++: `ShuttleA::SetAtttgtFrameMode`.
    AngleRates,
}

impl Order {
    /// Whether it changes only what the pilot sees. Everything else belongs to whoever flew
    /// a recorded flight. C++: `PANEL_MOUSE_ONREPLAY`.
    fn is_harmless(self) -> bool {
        match self {
            Self::HeadUp(_) | Self::HeadUpOff | Self::HeadUpColor => true,
            Self::Silence | Self::Shift(..) | Self::NoOffset => true,
            Self::Next(dial) | Self::Previous(dial) => {
                matches!(dial, Dial::Flood | Dial::Yardstick | Dial::Aim)
            }
            Self::Put(toggle, _) => matches!(
                toggle,
                Toggle::Labels | Toggle::AimOffset | Toggle::AngleRates
            ),
            _ => false,
        }
    }
}

/// Lets a ship do it. A ship that has no such thing does nothing, and neither does one that
/// follows a recording.
pub fn obey(world: &mut World, ship: Entity, order: Order) {
    if is_playing(world, ship) && !order.is_harmless() {
        return;
    }
    match order {
        Order::ChangeThrusterMode => change(world, ship, SmallThrusters::change),
        Order::SwitchThrusters => change(world, ship, SmallThrusters::switch),
        Order::SwitchRudders => change(world, ship, Rudders::switch),
        Order::Operate(device, turn) => {
            if device == Device::CargoDoors {
                turn_on_motors(world, ship);
            }
            operate(world, ship, device, turn);
        }
        Order::Bay(switch, is_up) => flip(world, ship, switch, is_up),
        Order::Autopilot(program) => {
            change(world, ship, |autopilot: &mut Autopilot| {
                autopilot.toggle(program);
            });
        }
        Order::Follow(goal) => {
            change(world, ship, |pilot: &mut AirPilot| pilot.switch(goal));
        }
        Order::Undock => {
            undock_first(world, ship);
        }
        Order::Light(lamp) => change(world, ship, |lamps: &mut Lamps| {
            lamps.toggle(lamp);
        }),
        Order::Beacons => change(world, ship, Lamps::toggle_beacons),
        Order::SearchLight => change(world, ship, Lamps::next_search_light),
        Order::Next(dial) => turn(world, ship, dial, 1),
        Order::Previous(dial) => turn(world, ship, dial, -1),
        Order::Put(Toggle::Lamp(lamp), is_on) => {
            change(world, ship, |lamps: &mut Lamps| lamps.switch(lamp, is_on));
        }
        Order::Put(Toggle::Valve(number), is_open) => {
            change(world, ship, |life: &mut LifeSupport| {
                if let Some(valve) = life.cabin.valves.get_mut(number) {
                    *valve = is_open;
                }
            });
        }
        Order::Put(Toggle::Labels, is_on) => {
            change(world, ship, |light: &mut CockpitLight| light.labels = is_on);
        }
        Order::Put(Toggle::Clamps, is_on) => {
            change(world, ship, |clamps: &mut Clamps| clamps.is_armed = is_on);
        }
        Order::Put(Toggle::AimOffset, is_on) => {
            change(world, ship, |ball: &mut BallSettings| ball.sets_aim = is_on);
        }
        Order::Put(Toggle::AngleRates, is_on) => {
            change(world, ship, |ball: &mut BallSettings| {
                ball.shows_change = is_on
            });
        }
        Order::Shift(axis, degrees) => {
            change(world, ship, |ball: &mut BallSettings| {
                ball.shift(axis, f64::from(degrees).to_radians());
            })
        }
        Order::NoOffset => change(world, ship, |ball: &mut BallSettings| {
            *ball.offset() = Angles::default();
        }),
        Order::Arm => change(world, ship, |clamps: &mut Clamps| {
            clamps.is_armed = !clamps.is_armed;
        }),
        Order::Clamp(number) => {
            switch_clamp(world, ship, number);
        }
        Order::Tilt(which, degrees) => {
            if let Ok((pods, mut states)) = world
                .entity_mut(ship)
                .get_components_mut::<(&Pods, &mut AnimationStates)>()
            {
                let angle = f64::from(degrees).to_radians();
                pods.turn_to(&mut states, which, angle);
            }
        }
        Order::HeadUpColor => {
            if let Some(mut display) = world.get_resource_mut::<HeadUp>() {
                display.change_color();
            }
        }
        Order::HeadUpOff => {
            if let Some(mut display) = world.get_resource_mut::<HeadUp>() {
                display.is_on = false;
            }
        }
        Order::HeadUp(mode) => {
            if let Some(mut display) = world.get_resource_mut::<HeadUp>() {
                display.is_on = true;
                display.mode = mode;
            }
        }
        Order::Silence => change(world, ship, Dashboard::silence),
        Order::Jettison => jettison(world, ship),
        Order::Ascent => {
            let pilot = world.get::<AscentPilot>(ship);
            if pilot.is_some_and(|pilot| pilot.is_on) {
                disengage(world, ship);
            } else {
                engage(world, ship);
            }
        }
        Order::Grapple => grapple(world, ship),
        Order::Arrest => arrest(world, ship),
        Order::FoldArm => change(world, ship, |arm: &mut Arm| arm.folds = !arm.folds),
        Order::Walk => walk(world, ship),
    }
}

/// Turns a dial by one position, but not beyond its ends.
fn turn(world: &mut World, ship: Entity, dial: Dial, way: isize) {
    /// The neighbor of a position, or the position itself at the end.
    fn after<T: Copy + PartialEq>(positions: &[T], now: T, way: isize) -> T {
        let place = positions.iter().position(|other| *other == now);
        let next = place.and_then(|place| place.checked_add_signed(way));
        next.and_then(|next| positions.get(next).copied())
            .unwrap_or(now)
    }
    match dial {
        Dial::Thrusters => change(world, ship, |mode: &mut SmallThrusters| {
            use SmallThrusters::{Move, Off, Turn};
            *mode = after(&[Off, Turn, Move], *mode, way);
        }),
        Dial::Rudders | Dial::RudderDial => {
            change(world, ship, |rudders: &mut Rudders| {
                let elevator = [true, false, false];
                let positions = match dial {
                    Dial::Rudders => [[false; 3], elevator, [true; 3]],
                    _ => [[false; 3], [true; 3], elevator],
                };
                rudders.listening = after(&positions, rudders.listening, way);
            });
        }
        Dial::SearchLight => change(world, ship, |lamps: &mut Lamps| {
            let positions = [Some(Lamp::Landing), None, Some(Lamp::Docking)];
            let is_on = |lamp: &&Option<Lamp>| {
                lamp.is_some_and(|lamp| lamps.lit.contains(&lamp))
            };
            let now = positions.iter().find(is_on).copied().flatten();
            match after(&positions, now, way) {
                Some(lamp) => lamps.switch(lamp, true),
                None => now.into_iter().for_each(|lamp| lamps.switch(lamp, false)),
            }
        }),
        Dial::Flood => change(world, ship, |light: &mut CockpitLight| {
            let positions = [Some(Flood::Red), None, Some(Flood::White)];
            light.lamp = after(&positions, light.lamp, way);
        }),
        Dial::Yardstick => change(world, ship, |ball: &mut BallSettings| {
            ball.yardstick = after(&Yardstick::ALL, ball.yardstick, way);
        }),
        Dial::Aim => change(world, ship, |ball: &mut BallSettings| {
            ball.aim = after(&Aim::ALL, ball.aim, way);
        }),
    }
}

/// Changes a component of a ship, if it has this one.
fn change<C: Component<Mutability = Mutable>>(
    world: &mut World,
    ship: Entity,
    change: impl FnOnce(&mut C),
) {
    if let Some(mut part) = world.get_mut::<C>(ship) {
        change(&mut part);
    }
}
// ANCHOR_END: order

#[cfg(test)]
mod tests {
    use orbiter_core::ships::{delta_glider, shuttle_pb};

    use super::*;
    use crate::vessels::equip;

    #[test]
    fn a_ship_does_what_it_can() {
        let mut world = World::new();
        let ship = world.spawn_empty().id();
        equip(&mut world, ship, &delta_glider(false));
        let lit = |world: &World| world.get::<Lamps>(ship).map(|lamps| lamps.lit.len());
        obey(&mut world, ship, Order::Beacons);
        assert_eq!(lit(&world), Some(3));
        obey(&mut world, ship, Order::SearchLight);
        assert_eq!(lit(&world), Some(4));
        obey(&mut world, ship, Order::SearchLight);
        obey(&mut world, ship, Order::Beacons);
        assert_eq!(lit(&world), Some(1));
        obey(&mut world, ship, Order::SearchLight);
        assert_eq!(lit(&world), Some(0));

        // This one has no landing gear, and nobody minds.
        equip(&mut world, ship, &shuttle_pb());
        obey(&mut world, ship, Order::Operate(Device::Gear, Turn::Other));
        obey(&mut world, ship, Order::Undock);
    }
}
