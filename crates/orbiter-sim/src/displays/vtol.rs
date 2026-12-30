//! The VOR/VTOL mode of a display.
//!
//! Port of: Src/Orbiter/MfdLanding.cpp
//!
//! What it shows is decided in [`orbiter_core::mfd::vtol`].

use bevy::prelude::*;
use orbiter_core::mfd::Button;
use orbiter_core::mfd::vtol::{Facts, Goal, draw};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::Sketch;
use orbiter_core::stations::Kind;

use super::{About, Answer, Cockpit, Instrument, nothing};

// ANCHOR: mode
/// The VOR/VTOL MFD. C++: `Instrument_Landing`.
#[derive(Clone, Copy, Debug, Default)]
pub struct VtolMode {
    /// The number of the receiver, beginning with 0.
    receiver: usize,
}

impl Instrument for VtolMode {
    fn about(&self) -> About {
        About {
            name: "VOR/VTOL",
            kind: "Launch",
            key: 'L',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 1] =
            [Button::new("NAV", 'N', ["NAV receiver", "select"])];
        &BUTTONS
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        let Some(around) = cockpit.nearby() else {
            return nothing("VOR/VTOL");
        };
        let channel = cockpit.receivers().get(self.receiver).copied();
        let station = channel
            .and_then(|channel| cockpit.signal(channel)?.sender.station(cockpit))
            .filter(|station| {
                matches!(station.kind, Kind::Beacon(_) | Kind::Pad { .. })
            });
        let station = station.map(|station| (station, station.kind.to_string()));
        draw(&Facts {
            receiver: channel.map(|channel| (self.receiver + 1, channel)),
            goal: station.as_ref().and_then(|(station, name)| {
                Some(Goal {
                    name,
                    fix: cockpit.fix(station.place)?,
                    is_pad: matches!(station.kind, Kind::Pad { .. }),
                })
            }),
            height: around.height(),
            heading: around.angles.heading,
            velocity: around.velocity,
        })
    }

    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
        let count = Cockpit { world, ship }.receivers().len();
        if key != 'N' || count == 0 {
            return Answer::Ignored;
        }
        self.receiver = (self.receiver + 1) % count;
        Answer::Done
    }

    /// C++: `Instrument_Landing::ReadParams`.
    fn read(&mut self, notes: &Notes, _find: &dyn Fn(&str) -> Option<Entity>) {
        let number = notes.get("NAV").and_then(|text| text.trim().parse().ok());
        self.receiver = number.unwrap_or(0);
    }

    fn write(&self, notes: &mut Notes, _name: &dyn Fn(Entity) -> String) {
        notes.set("NAV", self.receiver);
    }

    fn interval(&self) -> f64 {
        0.25
    }
}
// ANCHOR_END: mode

#[cfg(test)]
mod tests {
    use orbiter_core::sketch::Mark;

    use super::*;
    use crate::bases::tests::{airfield, tune};

    #[test]
    fn it_shows_a_pad_and_a_beacon_but_no_runway() {
        let (mut app, _, ship) = airfield(1.0);
        let world = app.world_mut();
        for (frequency, name) in [
            (130.0, "VTOL Pad-01 Field"),
            (112.7, "VOR FLD"),
            (134.2, "[no signal]"),
        ] {
            tune(world, ship, &[frequency]);
            let sketch = VtolMode::default().draw(Cockpit { world, ship });
            let is_there = sketch.marks().any(
                |(_, mark)| matches!(mark, Mark::Words(words) if words.text == name),
            );
            assert!(is_there, "{name}");
        }
    }
}
