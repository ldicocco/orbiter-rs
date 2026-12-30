//! The HSI mode of a display.
//!
//! Port of: Src/Orbiter/MfdHsi.cpp
//!
//! What it shows is decided in [`orbiter_core::mfd::hsi`].

use std::f64::consts::TAU;

use bevy::prelude::*;
use orbiter_core::mfd::Button;
use orbiter_core::mfd::hsi::{self, Facts, draw};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::Sketch;
use orbiter_core::stations::{Kind, Station};

use super::{About, Answer, Cockpit, Instrument, nothing};

// ANCHOR: mode
/// The HSI MFD. C++: `Instrument_HSI`.
#[derive(Clone, Copy, Debug, Default)]
pub struct HsiMode {
    dials: [Dial; 2],
    /// The dial on which the buttons work.
    focus: usize,
}

/// The settings of a dial. C++: `HSIspec`.
#[derive(Clone, Copy, Debug, Default)]
struct Dial {
    /// The number of its receiver, beginning with 0.
    receiver: usize,
    /// The course that the pilot has chosen, in radians. C++: `obs`.
    course: f64,
}

impl Dial {
    /// The beacon or the runway that the dial hears.
    fn station(self, cockpit: Cockpit<'_>) -> Option<&Station> {
        let channel = *cockpit.receivers().get(self.receiver)?;
        let station = cockpit.signal(channel)?.sender.station(cockpit)?;
        let is_on_it = matches!(station.kind, Kind::Beacon(_) | Kind::Runway { .. });
        is_on_it.then_some(station)
    }

    /// The course. A runway has its own.
    fn course(self, station: Option<&Station>) -> f64 {
        match station.map(|station| &station.kind) {
            Some(&Kind::Runway { course, .. }) => course,
            _ => self.course,
        }
    }
}

impl Instrument for HsiMode {
    fn about(&self) -> About {
        About {
            name: "HSI",
            kind: "HSI",
            key: 'H',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 4] = [
            Button::new("L/R", 'F', ["Switch HSI focus", ""]),
            Button::new("NAV", 'N', ["NAV receiver", "select"]),
            Button::new("OB-", '[', ["OBS indicator", "left"]).speeding_up(),
            Button::new("OB+", ']', ["OBS indicator", "right"]).speeding_up(),
        ];
        &BUTTONS
    }

    /// The beam of a runway turns the arrow, and there it stays when the pilot changes
    /// the channel.
    fn observe(&mut self, cockpit: Cockpit) {
        for dial in &mut self.dials {
            dial.course = dial.course(dial.station(cockpit));
        }
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        let Some(around) = cockpit.nearby() else {
            return nothing("HSI");
        };
        let stations = self.dials.map(|dial| dial.station(cockpit));
        let names =
            stations.map(|station| station.map(|station| station.kind.to_string()));
        let dial = |number: usize| {
            let dial = self.dials[number];
            let station = stations[number].zip(names[number].as_deref());
            let channel = cockpit.receivers().get(dial.receiver);
            hsi::Dial {
                receiver: channel.map(|channel| (dial.receiver + 1, *channel)),
                course: dial.course(stations[number]),
                station: station.and_then(|(station, name)| {
                    Some(hsi::Station {
                        name,
                        fix: cockpit.fix(station.place)?,
                        has_glide_slope: matches!(station.kind, Kind::Runway { .. }),
                    })
                }),
            }
        };
        draw(&Facts {
            heading: around.angles.heading,
            height: around.height(),
            dials: [dial(0), dial(1)],
            focus: self.focus,
        })
    }

    /// C++: `Instrument_HSI::KeyBuffered`, `KeyImmediate`.
    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
        let count = Cockpit { world, ship }.receivers().len();
        let dial = &mut self.dials[self.focus];
        let turned = |angle: f64| (dial.course + angle.to_radians()).rem_euclid(TAU);
        match key {
            'F' => self.focus = 1 - self.focus,
            'N' if count > 0 => dial.receiver = (dial.receiver + 1) % count,
            '[' => dial.course = turned(-1.0),
            ']' => dial.course = turned(1.0),
            _ => return Answer::Ignored,
        }
        Answer::Done
    }

    /// C++: `Instrument_HSI::ReadParams`.
    fn read(&mut self, notes: &Notes, _find: &dyn Fn(&str) -> Option<Entity>) {
        let numbers = |key| {
            let words = notes.get(key).unwrap_or_default().split_whitespace();
            words.map_while(|word| word.parse::<f64>().ok())
        };
        for (dial, receiver) in self.dials.iter_mut().zip(numbers("NAV")) {
            // `as` ends at the limits of the type.
            dial.receiver = receiver as usize;
        }
        for (dial, course) in self.dials.iter_mut().zip(numbers("OBS")) {
            dial.course = course;
        }
    }

    fn write(&self, notes: &mut Notes, _name: &dyn Fn(Entity) -> String) {
        let [one, other] = &self.dials;
        notes.set("NAV", format_args!("{} {}", one.receiver, other.receiver));
        notes.set("OBS", format_args!("{} {}", one.course, other.course));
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
    use crate::bases::tests::{airfield, notes, tune};

    fn texts(mode: &HsiMode, world: &World, ship: Entity) -> Vec<String> {
        let sketch = mode.draw(Cockpit { world, ship });
        let words = sketch.marks().filter_map(|(_, mark)| match mark {
            Mark::Words(words) => Some(words.text.clone()),
            _ => None,
        });
        words.collect()
    }

    #[test]
    fn a_runway_turns_the_arrow_and_a_beacon_does_not() {
        let (mut app, _, ship) = airfield(-9.0);
        let world = app.world_mut();
        tune(world, ship, &[112.7, 134.2]);
        let mut mode = HsiMode::default();
        for _ in 0..20 {
            assert_eq!(mode.press('[', world, ship), Answer::Done);
        }
        assert_eq!(mode.press('F', world, ship), Answer::Done);
        assert_eq!(mode.press('N', world, ship), Answer::Done);
        mode.observe(Cockpit { world, ship });
        let seen = texts(&mode, world, ship);
        // North of the field, both stations are in the south.
        for text in [
            "VOR FLD",
            "CRS 340°",
            "FROM",
            "ILS Rwy 18 Field",
            "CRS 180°",
            "TO",
        ] {
            assert!(seen.iter().any(|other| other == text), "{text}: {seen:?}");
        }
        // The course of the runway stays when nobody can hear it any more.
        tune(world, ship, &[112.7, 108.0]);
        let seen = texts(&mode, world, ship);
        for text in ["[no signal]", "CRS 180°"] {
            assert!(seen.iter().any(|other| other == text), "{text}: {seen:?}");
        }
    }

    #[test]
    fn a_scenario_sets_both_dials() {
        let mut mode = HsiMode::default();
        mode.read(&notes("NAV 1 0\nOBS 0.5 2"), &|_| None);
        let dials = mode.dials.map(|dial| (dial.receiver, dial.course));
        assert_eq!(dials, [(1, 0.5), (0, 2.0)]);
    }
}
