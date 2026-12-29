//! The COM/NAV mode of a display, with which the pilot tunes the radios.
//!
//! Port of: Src/Orbiter/MfdComms.cpp
//!
//! What it shows is decided in [`orbiter_core::mfd::radios`].

use bevy::prelude::*;
use orbiter_core::mfd::Button;
use orbiter_core::mfd::radios::draw;
use orbiter_core::radio::Channel;
use orbiter_core::sketch::Sketch;

use super::{About, Answer, Cockpit, Instrument};
use crate::radio::{Receivers, Transponder};

// ANCHOR: mode
/// The COM/NAV MFD. C++: `Instrument_Comms`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RadiosMode {
    /// The line that the buttons change.
    selected: usize,
}

impl RadiosMode {
    /// The channel in the selected line, as something that can be changed.
    fn channel(self, world: &mut World, ship: Entity) -> Option<Mut<'_, Channel>> {
        let count = Cockpit { world, ship }.receivers().len();
        if self.selected < count {
            let receivers = world.get_mut::<Receivers>(ship)?;
            receivers.filter_map_unchanged(|all| all.0.get_mut(self.selected))
        } else {
            let transponder = world.get_mut::<Transponder>(ship)?;
            Some(transponder.map_unchanged(|transponder| &mut transponder.0))
        }
    }

    /// The next channel, in steps of `step`, on which the ship hears something.
    // DIVERGES: in the original the pilot watches the numbers run, twenty in a second.
    fn scan(self, world: &World, ship: Entity, step: i32) -> Option<Channel> {
        let cockpit = Cockpit { world, ship };
        let start = *cockpit.receivers().get(self.selected)?;
        let channels = std::iter::successors(Some(start.stepped(step)), |channel| {
            Some(channel.stepped(step)).filter(|next| *next != start)
        });
        channels
            .into_iter()
            .find(|&channel| cockpit.signal(channel).is_some())
    }
}
// ANCHOR_END: mode

impl Instrument for RadiosMode {
    fn about(&self) -> About {
        About {
            name: "COM/NAV",
            kind: "COM/NAV",
            key: 'C',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 8] = [
            Button::new("SL-", ',', ["Select receiver", "(up)"]),
            Button::new("SL+", '.', ["Select receiver", "(down)"]),
            Button::new("<", '[', ["Dec frequency", "(step 0.05)"]).repeating(),
            Button::new("<<", '-', ["Dec frequency", "(step 1.0)"]).repeating(),
            Button::new(">", ']', ["Inc frequency", "(step 0.05)"]).repeating(),
            Button::new(">>", '=', ["Inc frequency", "(step 1.0)"]).repeating(),
            Button::new("SC<", 'Z', ["Scan down", ""]),
            Button::new("SC>", 'X', ["Scan up", ""]),
        ];
        &BUTTONS
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        let receivers = cockpit.receivers().iter().map(|&channel| {
            let signal = cockpit.signal(channel);
            (
                channel,
                signal.map(|s| (s.sender.name(cockpit), s.strength)),
            )
        });
        let transponder = cockpit.world.get::<Transponder>(cockpit.ship);
        let receivers: Vec<_> = receivers.collect();
        draw(
            &receivers,
            transponder.map(|sender| sender.0),
            self.selected,
        )
    }

    // ANCHOR: press
    /// C++: `Instrument_Comms::KeyBuffered`.
    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
        let lines = Cockpit { world, ship }.receivers().len()
            + usize::from(world.get::<Transponder>(ship).is_some());
        let new = match key {
            ',' => {
                self.selected = self.selected.saturating_sub(1);
                return Answer::Done;
            }
            '.' => {
                self.selected = (self.selected + 1).min(lines.saturating_sub(1));
                return Answer::Done;
            }
            'Z' => self.scan(world, ship, -1),
            'X' => self.scan(world, ship, 1),
            _ => self.channel(world, ship).and_then(|channel| {
                Some(match key {
                    '[' => channel.stepped_fine(-1),
                    ']' => channel.stepped_fine(1),
                    '-' => channel.stepped(-20),
                    '=' => channel.stepped(20),
                    _ => return None,
                })
            }),
        };
        match (new, self.channel(world, ship)) {
            (Some(new), Some(mut channel)) => {
                *channel = new;
                Answer::Done
            }
            _ => Answer::Ignored,
        }
    }
    // ANCHOR_END: press
}

#[cfg(test)]
mod tests {
    use orbiter_core::glam::DVec3;
    use orbiter_core::ships::shuttle_pb;

    use super::*;
    use crate::docking::tests::{before, glider};
    use crate::radio::Beacon;

    // ANCHOR: test_scan
    #[test]
    fn a_scan_stops_only_where_somebody_sends() {
        let (mut app, _, target) = glider();
        let place = DVec3::new(0.0, 0.0, 60.0);
        let ship = before(&mut app, &shuttle_pb(), target, place, DVec3::ZERO);
        let world = app.world_mut();
        let channel = |number| Channel::new(number).expect("it exists");
        let port = Cockpit { world, ship }
            .ports(target)
            .next()
            .expect("a port");
        world.entity_mut(port).insert(Beacon {
            channel: channel(588),
            range: 20e3,
        });
        world.entity_mut(target).insert(Transponder(channel(466)));

        let mut mode = RadiosMode::default();
        let mut heard = |key| {
            assert_eq!(mode.press(key, world, ship), Answer::Done);
            world.get::<Receivers>(ship).expect("radios").0[0].number()
        };
        assert_eq!([heard('X'), heard('X'), heard('X')], [466, 588, 466]);
        assert_eq!([heard('Z'), heard('Z')], [588, 466]);
        // One megahertz up, and a twentieth of it down.
        assert_eq!([heard('='), heard('[')], [486, 485]);
    }
    // ANCHOR_END: test_scan
}
