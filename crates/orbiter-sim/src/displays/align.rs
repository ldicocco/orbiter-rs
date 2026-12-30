//! The Align Planes mode of a display.
//!
//! Port of: Src/Orbiter/MfdAlign.cpp
//!
//! What it shows is decided in [`orbiter_core::mfd::align`].

use std::fmt;

use bevy::prelude::*;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::mfd::Button;
use orbiter_core::mfd::align::{Facts, Phase, Plan, draw};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::Sketch;
use orbiter_core::vessel::Group;

use super::{About, Answer, Cockpit, Instrument, nothing};
use crate::celestials::Rotation;
use crate::ground::Landed;

// ANCHOR: mode
/// The Align Planes MFD. C++: `Instrument_OPlaneAlign`.
#[derive(Clone, Copy, Debug, Default)]
pub struct AlignMode {
    /// The body that the pilot has chosen, or none for the one around which the ship
    /// flies.
    reference: Option<Entity>,
    target: Option<Target>,
    /// What the pilot has said that the ship is doing, or none if the instrument shall
    /// look.
    phase: Option<Phase>,
    plan: Option<Plan>,
}

// ANCHOR: plane
/// The plane into which the ship shall come.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Target {
    /// That of a ship or of a moon.
    Thing(Entity),
    /// One that the pilot has typed. C++: `customel`.
    Plane(Plane),
}

/// A plane relative to that of the ecliptic, with both angles in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Plane {
    inclination: f64,
    /// The longitude of the ascending node.
    node: f64,
}

impl Plane {
    /// Two numbers with a space between them.
    fn read(text: &str) -> Option<Self> {
        let mut numbers = text.split_whitespace().map(str::parse);
        let mut next = || numbers.next()?.ok().filter(|it: &f64| it.is_finite());
        Some(Self {
            inclination: next()?,
            node: next()?,
        })
    }

    /// Something that flies in this plane, near the ground.
    /// C++: `Instrument_OPlaneAlign::SetCustomEls`.
    fn state(self, radius: f64, mu: f64) -> StateVector {
        let elements = Elements {
            semi_major_axis: radius,
            inclination: self.inclination.to_radians(),
            node: self.node.to_radians(),
            ..default()
        };
        Orbit::new(elements, mu).state_at(0.0)
    }
}
// ANCHOR_END: plane

impl fmt::Display for Plane {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.4} {:.4}", self.inclination, self.node)
    }
}

impl AlignMode {
    fn reference(&self, cockpit: Cockpit) -> Option<Entity> {
        self.reference.or_else(|| cockpit.center(cockpit.ship))
    }

    fn facts<'w>(&self, cockpit: Cockpit<'w>) -> Option<Facts<'w>> {
        let reference = self.reference(cockpit)?;
        let (radius, mu) = (cockpit.radius(reference)?, cockpit.mu(reference)?);
        let target = self.target.and_then(|target| match target {
            Target::Thing(thing) => {
                Some((cockpit.name(thing), cockpit.motion(thing, reference)?))
            }
            Target::Plane(plane) => Some(("[Custom]", plane.state(radius, mu))),
        });
        let ship = cockpit.motion(cockpit.ship, reference)?;
        let phase = || Self::seen(cockpit, ship, radius, mu);
        let Rotation(spin) = cockpit.world.get(reference)?;
        Some(Facts {
            reference: cockpit.name(reference),
            radius,
            mu,
            time: cockpit.clock().now(),
            ship,
            mass: cockpit.mass(cockpit.ship)?,
            thrust: cockpit.thrust(Group::Main),
            target,
            phase: self.phase.unwrap_or_else(phase),
            is_auto: self.phase.is_none(),
            pole: spin.attitude_at(cockpit.clock().date()) * DVec3::Y,
        })
    }

    /// What the ship is doing. C++: `automode`.
    fn seen(cockpit: Cockpit, ship: StateVector, radius: f64, mu: f64) -> Phase {
        if cockpit.world.get::<Landed>(cockpit.ship).is_some() {
            Phase::Ground
        } else if Orbit::from_state(ship, mu).periapsis_distance() < radius {
            Phase::Ascent
        } else {
            Phase::Orbit
        }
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
        const BUTTONS: [Button; 5] = [
            Button::new("REF", 'R', ["Orbit reference", ""]),
            Button::new("AR", 'A', ["Auto reference", ""]),
            Button::new("TGT", 'T', ["Select target", ""]),
            Button::new("ELS", 'E', ["Select elements", ""]),
            Button::new("MOD", 'M', ["Cycle modes", "Auto/Orbit/Surf"]),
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
            'E' => {
                Answer::Type("Ecliptic inclination and longitude of asc. node [deg.]:")
            }
            // C++: `Instrument_OPlaneAlign::CycleModes`.
            'M' => {
                self.phase = match self.phase {
                    None => Some(Phase::Orbit),
                    Some(Phase::Orbit) => Some(Phase::Ascent),
                    Some(Phase::Ascent) => Some(Phase::Ground),
                    Some(Phase::Ground) => None,
                };
                self.plan = None;
                Answer::Done
            }
            _ => Answer::Ignored,
        }
    }

    fn choose(&mut self, key: char, choice: Entity) {
        match key {
            'R' => {
                self.reference = Some(choice);
                self.target = self.target.filter(|it| *it != Target::Thing(choice));
            }
            _ => self.target = Some(Target::Thing(choice)),
        }
        // The old plan was for something else.
        self.plan = None;
    }

    /// C++: `Instrument_OPlaneAlign::CallbackElements`.
    fn enter(&mut self, _key: char, text: &str) -> bool {
        let plane = Plane::read(text);
        if plane.is_some() {
            self.target = plane.map(Target::Plane);
            self.plan = None;
        }
        plane.is_some()
    }

    /// C++: `Instrument_OPlaneAlign::ReadParams`.
    fn read(&mut self, notes: &Notes, find: &dyn Fn(&str) -> Option<Entity>) {
        self.reference = notes.get("REF").and_then(find);
        let plane = notes.get("TGTELS").and_then(Plane::read);
        let target = notes.get("TARGET").and_then(find);
        let target = target.filter(|target| Some(*target) != self.reference);
        self.target = plane.map(Target::Plane).or(target.map(Target::Thing));
    }

    fn write(&self, notes: &mut Notes, name: &dyn Fn(Entity) -> String) {
        notes.put("REF", self.reference.map(name));
        let (thing, plane) = match self.target {
            Some(Target::Thing(thing)) => (Some(name(thing)), None),
            Some(Target::Plane(plane)) => (None, Some(plane)),
            None => (None, None),
        };
        notes.put("TARGET", thing);
        notes.put("TGTELS", plane);
    }
}

#[cfg(test)]
mod tests {
    use orbiter_core::mfd::Knob;

    use super::*;
    use crate::displays::{Displays, Side, press};
    use crate::docking::tests::glider;
    use crate::pilot::Focus;

    // ANCHOR: test_plane
    #[test]
    fn a_typed_plane_is_a_target() {
        let (mut app, _, ship) = glider();
        let world = app.world_mut();
        world.insert_resource(Focus(Some(ship)));
        let open = |world: &mut World| {
            let mut notes = Notes::default();
            notes.set("TYPE", "OAlign");
            let mut displays = world.resource_mut::<Displays>();
            displays.at_mut(Side::Left).open(&notes, &|_| None);
        };
        open(world);
        let question = |world: &World| {
            let displays = world.resource::<Displays>();
            displays.at(Side::Left).question()
        };
        let enter = |world: &mut World, text| {
            let mut displays = world.resource_mut::<Displays>();
            displays.at_mut(Side::Left).enter(text)
        };
        assert_eq!(question(world), None);
        // The fourth button. One number is not a plane, and so the question stays.
        press(world, Side::Left, Knob::Function(3), false);
        assert!(question(world).is_some());
        assert!(!enter(world, Some("51.6")));
        assert!(!enter(world, Some("51.6 west")));
        assert!(question(world).is_some());
        assert!(enter(world, Some(" 51.6  -120 ")));
        assert_eq!(question(world), None);

        // Nobody has to answer, and any other button takes the question away.
        press(world, Side::Left, Knob::Function(3), false);
        assert!(enter(world, None));
        press(world, Side::Left, Knob::Function(3), false);
        press(world, Side::Left, Knob::Function(4), false);
        assert_eq!(question(world), None);

        let displays = world.resource::<Displays>();
        let notes = displays.at(Side::Left).write(None, &|_| String::new());
        let notes = notes.expect("it is on");
        assert_eq!(notes.get("TGTELS"), Some("51.6000 -120.0000"));
    }

    #[test]
    fn the_ship_sees_the_angle_to_a_typed_plane() {
        let (mut app, planet, ship) = glider();
        let cockpit = Cockpit {
            world: app.world_mut(),
            ship,
        };
        let state = cockpit.motion(ship, planet).expect("an orbit");
        let mu = cockpit.mu(planet).expect("a planet");
        let own = Orbit::from_state(state, mu).elements;
        for tilt in [0.0_f64, 7.0, 90.0] {
            let mut mode = AlignMode::default();
            let [inclination, node] =
                [own.inclination, own.node].map(|angle: f64| angle.to_degrees());
            assert!(mode.enter('E', &format!("{} {node}", inclination + tilt)));
            mode.observe(cockpit);
            let plan = mode.plan.expect("a target");
            assert!((plan.tilt.to_degrees() - tilt).abs() < 1e-5, "{tilt}");
        }
    }
    // ANCHOR_END: test_plane
}
