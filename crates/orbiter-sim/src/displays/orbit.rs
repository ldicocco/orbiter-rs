//! The Orbit mode of a display.
//!
//! Port of: Src/Orbiter/MfdOrbit.cpp
//!
//! What it shows is decided in [`orbiter_core::mfd::orbit`].

use bevy::prelude::*;
use orbiter_core::mfd::Button;
use orbiter_core::mfd::orbit::{Facts, Frame, From, Settings, Share, Show, View, draw};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::Sketch;

use super::{About, Answer, Cockpit, Instrument, nothing};
use crate::celestials::{Rotation, Sky};
use crate::hud::HeadUp;

// ANCHOR: mode
/// The Orbit MFD. C++: `Instrument_Orbit`.
#[derive(Clone, Copy, Debug, Default)]
pub struct OrbitMode {
    settings: Settings,
    /// The body that the pilot has chosen, or none for the one around which the ship flies.
    // DIVERGES: the original keeps the body of the first moment until somebody presses
    // `AR`.
    reference: Option<Entity>,
    target: Option<Entity>,
}

impl OrbitMode {
    fn reference(&self, cockpit: Cockpit) -> Option<Entity> {
        self.reference.or_else(|| cockpit.center(cockpit.ship))
    }

    /// Looks up everything that the drawing needs.
    fn facts<'w>(&self, cockpit: Cockpit<'w>) -> Option<Facts<'w>> {
        let reference = self.reference(cockpit)?;
        let Rotation(spin) = cockpit.world.get(reference)?;
        let target = self.target.and_then(|target| {
            let state = cockpit.motion(target, reference)?;
            Some((cockpit.name(target), state))
        });
        Some(Facts {
            reference: cockpit.name(reference),
            radius: cockpit.radius(reference)?,
            mu: cockpit.mu(reference)?,
            equator: spin.equator_at(cockpit.clock().date()).rotation(),
            share: share(cockpit, reference),
            ship: cockpit.motion(cockpit.ship, reference)?,
            target,
        })
    }
}

/// The part of a body in the attraction of all bodies at the ship.
/// C++: `PlanetarySystem::GetGravityContribution`.
fn share(cockpit: Cockpit, reference: Entity) -> Share {
    let pull = |body: Entity| {
        let mass = cockpit.mass(body)?;
        let away = cockpit.motion(body, cockpit.ship)?.position;
        Some(mass / away.length_squared())
    };
    let sky = cockpit.world.get_resource::<Sky>();
    let bodies = sky.map_or(&[][..], Sky::entities).iter().copied();
    Share::new(pull(reference).unwrap_or(0.0), bodies.filter_map(pull))
}
// ANCHOR_END: mode

// ANCHOR: instrument
impl Instrument for OrbitMode {
    fn about(&self) -> About {
        About {
            name: "Orbit",
            kind: "Orbit",
            key: 'O',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 9] = [
            Button::new("REF", 'R', ["Orbit reference", ""]),
            Button::new("AR", 'A', ["Auto reference", ""]),
            Button::new("TGT", 'T', ["Select target", ""]),
            Button::new("NT", 'N', ["Unselect target", ""]),
            Button::new("MOD", 'M', ["Display mode", ""]),
            Button::new("FRM", 'F', ["Reference frame", "ECL/EQU"]),
            Button::new("PRJ", 'P', ["Projection plane", ""]),
            Button::new("DST", 'D', ["Distance display", "Radius/Altitude"]),
            Button::new("HUD", 'H', ["Copy data to HUD", ""]),
        ];
        &BUTTONS
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        match self.facts(cockpit) {
            Some(facts) => draw(&self.settings, &facts),
            None => nothing("Orbit"),
        }
    }

    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
        let cockpit = Cockpit { world, ship };
        let settings = &mut self.settings;
        match key {
            'R' => return Answer::Ask("REFERENCE", cockpit.bodies()),
            'A' => self.reference = None,
            'T' => {
                let reference = self.reference(cockpit);
                let targets = reference.map(|center| cockpit.around(center));
                return Answer::Ask("TARGET", targets.unwrap_or_default());
            }
            'N' => {
                self.target = None;
                if settings.view == View::Target {
                    settings.view = View::Frame;
                }
            }
            'M' => {
                settings.show = match settings.show {
                    Show::Both => Show::List,
                    Show::List => Show::Drawing,
                    Show::Drawing => Show::Both,
                }
            }
            'F' => {
                settings.frame = match settings.frame {
                    Frame::Ecliptic => Frame::Equator,
                    Frame::Equator => Frame::Ecliptic,
                }
            }
            'P' => {
                settings.view = match settings.view {
                    View::Frame => View::Ship,
                    View::Ship if self.target.is_some() => View::Target,
                    View::Ship | View::Target => View::Frame,
                }
            }
            'D' => {
                settings.from = match settings.from {
                    From::Center => From::Surface,
                    From::Surface => From::Center,
                }
            }
            'H' => {
                let reference = self.reference;
                world.resource_mut::<HeadUp>().show_orbit(reference);
            }
            _ => return Answer::Ignored,
        }
        Answer::Done
    }

    fn choose(&mut self, key: char, choice: Entity) {
        match key {
            'R' => {
                self.reference = Some(choice);
                self.target = self.target.filter(|target| *target != choice);
            }
            _ => self.target = Some(choice),
        }
    }

    // ANCHOR: read
    /// C++: `Instrument_Orbit::ReadParams`.
    fn read(&mut self, notes: &Notes, find: &dyn Fn(&str) -> Option<Entity>) {
        let word = |key| notes.get(key).unwrap_or_default().to_ascii_lowercase();
        self.reference = notes.get("REF").and_then(find);
        let target = notes.get("TARGET").and_then(find);
        self.target = target.filter(|target| Some(*target) != self.reference);
        self.settings = Settings {
            frame: match &*word("FRAME") {
                "equator" => Frame::Equator,
                _ => Frame::Ecliptic,
            },
            view: match &*word("PROJ") {
                "ship" => View::Ship,
                "target" if self.target.is_some() => View::Target,
                _ => View::Frame,
            },
            from: match notes.get("ALT") {
                Some(_) => From::Surface,
                None => From::Center,
            },
            ..self.settings
        };
    }

    fn write(&self, notes: &mut Notes, name: &dyn Fn(Entity) -> String) {
        let Settings {
            frame, view, from, ..
        } = self.settings;
        let view = match view {
            View::Frame => "Frame",
            View::Ship => "Ship",
            View::Target => "Target",
        };
        let frame = match frame {
            Frame::Ecliptic => "Ecliptic",
            Frame::Equator => "Equator",
        };
        notes.set("PROJ", view);
        notes.set("FRAME", frame);
        notes.put("ALT", (from == From::Surface).then_some(""));
        notes.put("REF", self.reference.map(name));
        notes.put("TARGET", self.target.map(name));
    }
    // ANCHOR_END: read
}
// ANCHOR_END: instrument
