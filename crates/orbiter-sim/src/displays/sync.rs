//! The Sync Orbit mode of a display.
//!
//! Port of: Src/Orbiter/MfdSync.cpp
//! Not ported: a length of the list that is typed as a number
//!
//! What it shows is decided in [`orbiter_core::mfd::sync`].

use std::f64::consts::TAU;

use bevy::prelude::*;
use orbiter_core::mfd::Button;
use orbiter_core::mfd::sync::{Axis, Settings, draw};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::Sketch;

use super::{About, Answer, Cockpit, Instrument, nothing};

// ANCHOR: mode
/// The Sync Orbit MFD. C++: `Instrument_OSync`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SyncMode {
    settings: Settings,
    target: Option<Entity>,
}

impl SyncMode {
    /// The screen, unless the ship is on its way through space between the bodies.
    fn screen(&self, cockpit: Cockpit) -> Option<Sketch> {
        let center = cockpit.center(cockpit.ship)?;
        let ship = cockpit.motion(cockpit.ship, center)?;
        // Only something that flies around the same body can be a target.
        let target = self.target.filter(|t| cockpit.center(*t) == Some(center));
        let target = target.and_then(|target| {
            Some((cockpit.name(target), cockpit.motion(target, center)?))
        });
        Some(draw(&self.settings, cockpit.mu(center)?, ship, target))
    }
}
// ANCHOR_END: mode

impl Instrument for SyncMode {
    fn about(&self) -> About {
        About {
            name: "Sync Orbit",
            kind: "OSync",
            key: 'Y',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 5] = [
            Button::new("TGT", 'T', ["Select target", ""]),
            Button::new("MOD", 'M', ["Toggle intersect", "mode"]),
            Button::new("LEN", 'N', ["Select # transit", "times"]),
            Button::new("R-", ',', ["Rot. manual axis", ""]).repeating(),
            Button::new("R+", '.', ["Rot. manual axis", ""]).repeating(),
        ];
        &BUTTONS
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        let screen = self.screen(cockpit);
        screen.unwrap_or_else(|| nothing("Sync Orbit"))
    }

    // ANCHOR: press
    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
        let Settings {
            axis,
            angle,
            length,
        } = &mut self.settings;
        match key {
            'T' => {
                let cockpit = Cockpit { world, ship };
                let center = cockpit.center(ship);
                let targets = center.map(|center| cockpit.around(center));
                return Answer::Ask("TARGET", targets.unwrap_or_default());
            }
            'M' => {
                let names = Axis::ALL.iter().map(|(axis, _)| *axis).cycle();
                let next = names.skip_while(|other| other != axis).nth(1);
                *axis = next.unwrap_or_default();
            }
            // DIVERGES: in the original the pilot types a number here.
            'N' => *length = *length % 15 + 5,
            ',' | '.' if *axis == Axis::Manual => {
                let step = if key == ',' { -1.0 } else { 1.0_f64 };
                *angle = (*angle + step.to_radians()).rem_euclid(TAU);
            }
            _ => return Answer::Ignored,
        }
        Answer::Done
    }
    // ANCHOR_END: press

    fn choose(&mut self, _key: char, choice: Entity) {
        self.target = Some(choice);
    }

    /// C++: `Instrument_OSync::ReadParams`.
    fn read(&mut self, notes: &Notes, find: &dyn Fn(&str) -> Option<Entity>) {
        self.target = notes.get("TARGET").and_then(find);
        let name = notes.get("MODE").unwrap_or_default();
        let axis = Axis::ALL
            .iter()
            .find(|(_, other)| other.eq_ignore_ascii_case(name));
        let number = |name| notes.get(name)?.trim().parse::<f64>().ok();
        let length = notes
            .get("LISTLEN")
            .and_then(|text| text.trim().parse().ok());
        self.settings = Settings {
            axis: axis.map(|(axis, _)| *axis).unwrap_or_default(),
            angle: number("MANUALREF").unwrap_or_default().to_radians(),
            length: length.map_or(5, |length: u32| length.clamp(1, 18)),
        };
    }
}
