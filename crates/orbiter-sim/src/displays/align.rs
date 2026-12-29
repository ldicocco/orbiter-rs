//! The Align Planes mode of a display.
//!
//! Port of: Src/Orbiter/MfdAlign.cpp
//! Not ported: a plane from two typed numbers; the modes for a ship on the ground and on its
//!   way up (Volume 3)
//!
//! What it shows is decided in [`orbiter_core::mfd::align`].

use bevy::prelude::*;
use orbiter_core::mfd::Button;
use orbiter_core::mfd::align::{Facts, Plan, draw};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::Sketch;
use orbiter_core::vessel::Group;

use super::{About, Answer, Cockpit, Instrument, nothing};

// ANCHOR: mode
/// The Align Planes MFD. C++: `Instrument_OPlaneAlign`.
#[derive(Clone, Copy, Debug, Default)]
pub struct AlignMode {
    /// The body that the pilot has chosen, or none for the one around which the ship flies.
    reference: Option<Entity>,
    target: Option<Entity>,
    plan: Option<Plan>,
}

impl AlignMode {
    fn reference(&self, cockpit: Cockpit) -> Option<Entity> {
        self.reference.or_else(|| cockpit.center(cockpit.ship))
    }

    fn facts<'w>(&self, cockpit: Cockpit<'w>) -> Option<Facts<'w>> {
        let reference = self.reference(cockpit)?;
        let target = self.target.and_then(|target| {
            let state = cockpit.motion(target, reference)?;
            Some((cockpit.name(target), state))
        });
        Some(Facts {
            reference: cockpit.name(reference),
            radius: cockpit.radius(reference)?,
            mu: cockpit.mu(reference)?,
            time: cockpit.clock().now(),
            ship: cockpit.motion(cockpit.ship, reference)?,
            mass: cockpit.mass(cockpit.ship)?,
            thrust: cockpit.thrust(Group::Main),
            target,
        })
    }
}
// ANCHOR_END: mode

impl Instrument for AlignMode {
    fn about(&self) -> About {
        About {
            name: "Align Planes",
            kind: "OAlign",
            key: 'A',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 3] = [
            Button::new("REF", 'R', ["Orbit reference", ""]),
            Button::new("AR", 'A', ["Auto reference", ""]),
            Button::new("TGT", 'T', ["Select target", ""]),
        ];
        &BUTTONS
    }

    // ANCHOR: observe
    fn observe(&mut self, cockpit: Cockpit) {
        let facts = self.facts(cockpit);
        self.plan = facts.and_then(|facts| Plan::new(&facts, self.plan.as_ref()));
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        match self.facts(cockpit) {
            Some(facts) => draw(&facts, self.plan.as_ref()),
            None => nothing("Align plane"),
        }
    }
    // ANCHOR_END: observe

    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
        let cockpit = Cockpit { world, ship };
        match key {
            'R' => Answer::Ask("REFERENCE", cockpit.bodies()),
            'A' => {
                self.reference = None;
                Answer::Done
            }
            'T' => {
                let reference = self.reference(cockpit);
                let targets = reference.map(|center| cockpit.around(center));
                Answer::Ask("TARGET", targets.unwrap_or_default())
            }
            _ => Answer::Ignored,
        }
    }

    fn choose(&mut self, key: char, choice: Entity) {
        match key {
            'R' => {
                self.reference = Some(choice);
                self.target = self.target.filter(|target| *target != choice);
            }
            _ => self.target = Some(choice),
        }
        // The old plan was for something else.
        self.plan = None;
    }

    /// C++: `Instrument_OPlaneAlign::ReadParams`.
    fn read(&mut self, notes: &Notes, find: &dyn Fn(&str) -> Option<Entity>) {
        self.reference = notes.get("REF").and_then(find);
        let target = notes.get("TARGET").and_then(find);
        self.target = target.filter(|target| Some(*target) != self.reference);
    }
}
