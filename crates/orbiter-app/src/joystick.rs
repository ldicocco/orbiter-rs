//! Reads joysticks and gamepads.
//!
//! Port of: Src/Orbiter/Input.cpp, Src/Orbiter/Di7frame.cpp
//!
//! Bevy reads gamepads, too, but it forgets every axis that a gamepad does not have,
//! such as the lever of a joystick. So we ask the same library, `gilrs`, ourselves.

use bevy::prelude::*;
use gilrs::{Button, Gamepad, Gilrs, ev};
use orbiter_core::stick::{Hands, ThrottleLever};
use orbiter_sim::pilot::{Focus, Pilot};
use orbiter_view::input::Hat;

use crate::choices::Choices;
use crate::stage::Stage;

// ANCHOR: device
/// A joystick or a gamepad, as it is at the moment.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Device {
    /// Its name.
    pub(crate) name: String,
    /// The names of its axes, and where they are, from -1 to 1. An axis appears here when
    /// somebody has moved it for the first time.
    pub(crate) axes: Vec<(String, f64)>,
    /// The small cross on it: to the right and up.
    pub(crate) hat: [f64; 2],
}

/// All that are connected.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub(crate) struct Devices(pub(crate) Vec<Device>);

impl From<Gamepad<'_>> for Device {
    fn from(gamepad: Gamepad<'_>) -> Self {
        let axes = gamepad.state().axes().map(|(code, axis)| {
            let known = gamepad.axis_or_btn_name(code);
            let name = match known {
                Some(ev::AxisOrBtn::Axis(axis)) if axis != ev::Axis::Unknown => {
                    format!("{axis:?}")
                }
                // The system knows at least its number.
                _ => code.to_string(),
            };
            (name, f64::from(axis.value()))
        });
        let mut axes: Vec<_> = axes.collect();
        axes.sort_by(|one, other| one.0.cmp(&other.0));
        let way = |back, forward| {
            let [back, forward] = [back, forward].map(|b| gamepad.is_pressed(b));
            f64::from(i8::from(forward) - i8::from(back))
        };
        Self {
            name: gamepad.name().to_owned(),
            axes,
            hat: [
                way(Button::DPadLeft, Button::DPadRight),
                way(Button::DPadDown, Button::DPadUp),
            ],
        }
    }
}
// ANCHOR_END: device

/// The library, which watches the devices.
struct Watcher(Gilrs);

/// Asks for everything that has happened since the last frame.
fn read(
    mut watcher: NonSendMut<Watcher>,
    choices: Res<Choices>,
    mut devices: ResMut<Devices>,
    mut hat: ResMut<Hat>,
) {
    let Watcher(gilrs) = &mut *watcher;
    while gilrs.next_event().is_some() {
        // The library has noted it already.
    }
    let is_on = choices.now.controller.enabled;
    let connected = gilrs.gamepads().filter(|_| is_on);
    let now = connected.map(|(_, gamepad)| Device::from(gamepad));
    let now = Devices(now.collect());
    let hats = now.0.iter().map(|device| device.hat);
    let total = hats.fold([0.0; 2], |[x, y], [right, up]| [x + right, y + up]);
    hat.set_if_neq(Hat(total.map(|way: f64| way.clamp(-1.0, 1.0))));
    devices.set_if_neq(now);
}

// ANCHOR: steer
/// The lever of this flight.
#[derive(Resource)]
pub(crate) struct Lever(ThrottleLever);

/// Nobody has touched it yet.
fn release(choices: Res<Choices>, mut commands: Commands) {
    let waits = choices.now.controller.throttle_waits;
    commands.insert_resource(Lever(ThrottleLever::new(waits)));
}

/// Tells the pilot what the hands do with all devices together.
pub(crate) fn steer(
    devices: Res<Devices>,
    choices: Res<Choices>,
    lever: Option<ResMut<Lever>>,
    focus: Res<Focus>,
    mut pilots: Query<&mut Pilot>,
) {
    let pilot = focus.0.and_then(|ship| pilots.get_mut(ship).ok());
    let (Some(mut pilot), Some(mut lever)) = (pilot, lever) else {
        return;
    };
    let settings = &choices.now.controller;
    let mut hands = Hands::default();
    for (axis, value) in devices.0.iter().flat_map(|device| &device.axes) {
        hands.hold(*value, settings.assignment(axis), settings.dead_zone);
    }
    hands.throttle = hands.throttle.and_then(|level| lever.0.follow(level));
    if hands != Hands::default() {
        pilot.steer(hands);
    }
}
// ANCHOR_END: steer

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Devices>()
        .add_systems(OnEnter(Stage::Flight), release);
    match Gilrs::new() {
        Ok(gilrs) => {
            app.insert_non_send(Watcher(gilrs))
                .add_systems(PreUpdate, read);
        }
        Err(error) => warn!("joysticks do not work: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use orbiter_core::settings::Settings;

    use super::*;

    #[test]
    fn two_devices_steer_together() {
        let mut app = App::new();
        let device = |axis: &str, value| Device {
            axes: vec![(axis.to_owned(), value)],
            ..Device::default()
        };
        let ship = app.world_mut().spawn(Pilot::default()).id();
        app.insert_resource(Choices::unwritten(Settings::default()))
            .insert_resource(Lever(ThrottleLever::new(false)))
            .insert_resource(Focus(Some(ship)))
            .insert_resource(Devices(vec![
                device("LeftStickX", -1.0),
                device("LeftZ", -1.0),
            ]))
            .add_systems(Update, steer);
        app.update();
        let mut expected = Pilot::default();
        expected.steer(Hands {
            roll: -1.0,
            throttle: Some(1.0),
            ..Hands::default()
        });
        assert_eq!(app.world().get(ship), Some(&expected));
    }
}
