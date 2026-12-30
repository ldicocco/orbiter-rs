//! The Transfer mode of a display.
//!
//! Port of: Src/Orbiter/MfdTransfer.cpp
//! Not ported: a number of steps that is typed, and buttons for steps that are half as long
//!
//! What it shows is decided in [`orbiter_core::mfd::transfer`].

use std::f64::consts::TAU;

use bevy::prelude::*;
use orbiter_core::constants::DAY;
use orbiter_core::elements::Orbit;
use orbiter_core::mfd::Button;
use orbiter_core::mfd::transfer::{Burn, Facts, Path, Source, draw};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::Sketch;

use super::{About, Answer, Cockpit, Instrument, nothing};
use crate::predictions::Prediction;

// ANCHOR: mode
/// The Transfer MFD. C++: `Instrument_Transfer`.
#[derive(Clone, Debug, Default)]
pub struct TransferMode {
    /// The body in the middle, or none for the one around which the source flies.
    reference: Option<Entity>,
    /// From where the flight begins, or none for the ship itself.
    source: Option<Entity>,
    target: Option<Entity>,
    /// Whether the planned burn is on the screen.
    is_planned: bool,
    burn: Burn,
    /// The semi-major axis after the burn. While the engine burns, this stays, and the
    /// change of speed that is still missing gets smaller. C++: `hto_a`.
    axis: Option<f64>,
    numeric: Option<Numeric>,
    /// How often the steps have been made twice as long.
    doubled: i32,
}

/// The path that is computed step by step.
#[derive(Clone, Debug, Default)]
struct Numeric {
    /// The end of the path so far, and the date of its beginning.
    end: Option<(Prediction, f64)>,
    path: Path,
}
// ANCHOR_END: mode

impl TransferMode {
    fn source(&self, cockpit: Cockpit) -> Entity {
        self.source.unwrap_or(cockpit.ship)
    }

    fn reference(&self, cockpit: Cockpit) -> Option<Entity> {
        self.reference
            .or_else(|| cockpit.center(self.source(cockpit)))
    }

    /// Only something that flies around the reference can be a target.
    fn target(&self, cockpit: Cockpit) -> Option<Entity> {
        let reference = self.reference(cockpit);
        self.target
            .filter(|target| cockpit.center(*target) == reference)
    }

    /// The orbit of something around the reference, with the present as its epoch.
    fn orbit(&self, cockpit: Cockpit, thing: Entity) -> Option<Orbit> {
        let reference = self.reference(cockpit)?;
        // The Moon is heavy enough to pull the Earth around, too.
        let mu = cockpit.mu(reference)? + cockpit.mu(thing).unwrap_or(0.0);
        Some(Orbit::from_state(cockpit.motion(thing, reference)?, mu))
    }

    /// Looks up everything that the drawing needs.
    fn facts<'a>(&'a self, cockpit: Cockpit<'a>) -> Option<Facts<'a>> {
        let other = self.source.filter(|source| *source != cockpit.ship);
        let source = other.and_then(|source| {
            Some(Source {
                name: cockpit.name(source),
                ship: cockpit.motion(cockpit.ship, source)?.position,
            })
        });
        let target = self.target(cockpit).and_then(|target| {
            Some((cockpit.name(target), self.orbit(cockpit, target)?))
        });
        Some(Facts {
            reference: cockpit.name(self.reference(cockpit)?),
            source,
            own: self.orbit(cockpit, self.source(cockpit))?,
            target,
            burn: self.is_planned.then_some(self.burn),
            path: self.numeric.as_ref().map(|numeric| &numeric.path),
        })
    }

    /// Forgets the path. The next picture begins a new one.
    fn begin_again(&mut self) {
        self.numeric = self.numeric.as_ref().map(|_| Numeric::default());
    }

    // ANCHOR: start
    /// Where the computed path begins: at the burn if there is one, and here and now
    /// otherwise.
    // DIVERGES: the original lets the ship start at the place of the burn, but at the
    // present date. The Moon is then too far back by the time that the ship has to
    // wait.
    fn start(&self, cockpit: Cockpit) -> Option<(Prediction, f64)> {
        let source = self.source(cockpit);
        let own = self.orbit(cockpit, source)?;
        let now = cockpit.clock().date();
        let (motion, date) = if self.is_planned {
            let ejection = self.burn.on(&own);
            (ejection.orbit.state_at(0.0), now + ejection.wait? / DAY)
        } else {
            (own.state_at(0.0), now)
        };
        let start = (self.reference(cockpit)?, motion);
        let prediction = Prediction::new(cockpit.world, start, date, self.source)?;
        Some((prediction, date))
    }
    // ANCHOR_END: start

    // ANCHOR: compute
    /// Computes the next part of the path. C++: `Instrument_Transfer::CalcStep`.
    fn compute(&mut self, cockpit: Cockpit) {
        /// The change of velocity in a step, in m/s. C++: `step_scale`.
        const CHANGE: f64 = 10.0;
        // DIVERGES: the original computes one step for each frame.
        const AT_ONCE: usize = 100;
        let change = CHANGE * 2_f64.powi(self.doubled);
        let bodies = (self.reference(cockpit), self.target(cockpit));
        let start = || self.start(cockpit);
        let begun = match &self.numeric {
            Some(Numeric { end: None, path }) if path.points.is_empty() => start(),
            _ => None,
        };
        let Some(numeric) = &mut self.numeric else {
            return;
        };
        if begun.is_some() {
            numeric.end = begun;
            numeric.note(bodies);
        }
        for _ in 0..AT_ONCE.min(numeric.missing()) {
            if let Some((prediction, _)) = &mut numeric.end {
                prediction.go_on(cockpit.world, change);
            }
            numeric.note(bodies);
        }
    }
}

impl Numeric {
    /// The number of points that are not computed yet. C++: `nstep`.
    fn missing(&self) -> usize {
        const POINTS: usize = 2_000;
        match self.end {
            Some(_) => POINTS.saturating_sub(self.path.points.len()),
            None => 0,
        }
    }

    /// Adds the end of the path to the drawing.
    fn note(&mut self, (reference, target): (Option<Entity>, Option<Entity>)) {
        let Some((prediction, begin)) = &self.end else {
            return;
        };
        let seen = |body| Some(prediction.seen_from(body)?.position);
        let path = &mut self.path;
        path.points.extend(reference.and_then(seen));
        path.time = (prediction.date() - begin) * DAY;
        let distance = target.and_then(seen).map(|place| place.length());
        let distances = [path.nearest, distance].into_iter().flatten();
        path.nearest = distances.reduce(f64::min);
    }
}
// ANCHOR_END: compute

// ANCHOR: instrument
impl Instrument for TransferMode {
    fn about(&self) -> About {
        About {
            name: "Transfer",
            kind: "Transfer",
            key: 'X',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 12] = [
            Button::new("REF", 'R', ["Orbit reference", ""]),
            Button::new("SRC", 'S', ["Select source", ""]),
            Button::new("TGT", 'T', ["Select target", ""]),
            Button::new("NT", 'N', ["Unselect target", ""]),
            Button::new("HTO", 'X', ["Toggle transfer", "orbit"]),
            Button::new("NUM", 'M', ["Toggle numerical", "trajectory"]),
            Button::new("UPD", 'U', ["Update numerical", "trajectory"]),
            Button::new("STP", 'Z', ["Longer time steps", ""]),
            Button::new("EJ-", ',', ["Rotate", "eject point"]).repeating(),
            Button::new("EJ+", '.', ["Rotate", "eject point"]).repeating(),
            Button::new("DV-", '-', ["Decrease dV", ""]).speeding_up(),
            Button::new("DV+", '=', ["Increase dV", ""]).speeding_up(),
        ];
        &BUTTONS
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        match self.facts(cockpit) {
            Some(facts) => draw(&facts),
            None => nothing("Transfer"),
        }
    }

    // ANCHOR: observe
    fn observe(&mut self, cockpit: Cockpit) {
        if let Some(own) = self.orbit(cockpit, self.source(cockpit)) {
            match self.axis {
                Some(axis) => self.burn = self.burn.toward(axis, &own),
                // The pilot has just changed the burn, and this is the new goal.
                None => {
                    let orbit = self.burn.on(&own).orbit;
                    self.axis = Some(orbit.elements.semi_major_axis);
                }
            }
        }
        self.compute(cockpit);
    }
    // ANCHOR_END: observe

    fn interval(&self) -> f64 {
        // As long as the path grows, every picture shows more of it, also in a pause.
        match &self.numeric {
            Some(numeric) if numeric.missing() > 0 => 0.0,
            _ => 0.5,
        }
    }

    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
        let cockpit = Cockpit { world, ship };
        let reference = self.reference(cockpit);
        let around = || reference.map_or_else(Vec::new, |body| cockpit.around(body));
        let step = if matches!(key, ',' | '-') { -1.0 } else { 1.0 };
        match key {
            'R' => return Answer::Ask("REFERENCE", cockpit.bodies()),
            'S' => {
                let sources = std::iter::once(ship).chain(around());
                return Answer::Ask("SOURCE", sources.collect());
            }
            'T' => {
                // Behind the border of the target's own realm the map stays as it is.
                self.reference = reference;
                let mut targets = around();
                targets.retain(|target| Some(*target) != self.source);
                return Answer::Ask("TARGET", targets);
            }
            'N' => self.target = None,
            'X' => self.is_planned = !self.is_planned,
            'M' => {
                self.numeric = match self.numeric {
                    Some(_) => None,
                    None => Some(Numeric::default()),
                }
            }
            'U' => {}
            // DIVERGES: the original has a button for half the length, and it asks for the
            // number of steps.
            'Z' => self.doubled = (self.doubled + 1) % 5,
            ',' | '.' => {
                let longitude = self.burn.longitude + step * 1_f64.to_radians();
                self.burn.longitude = longitude.rem_euclid(TAU);
                self.axis = None;
            }
            '-' | '=' => {
                self.burn.change += step;
                self.axis = None;
            }
            _ => return Answer::Ignored,
        }
        // DIVERGES: in the original the path stays as it was until the pilot presses `UPD`.
        self.begin_again();
        Answer::Done
    }

    fn choose(&mut self, key: char, choice: Entity) {
        match key {
            'T' => self.target = Some(choice),
            'R' => self.reference = Some(choice),
            _ => self.source = Some(choice),
        }
        if key != 'T' {
            // For another orbit the burn would mean something else.
            (self.burn, self.axis) = (Burn::default(), None);
        }
        self.begin_again();
    }

    // ANCHOR: read
    /// C++: `Instrument_Transfer::ReadParams`.
    fn read(&mut self, notes: &Notes, find: &dyn Fn(&str) -> Option<Entity>) {
        let [reference, source, target] =
            ["REF", "SOURCE", "TARGET"].map(|key| notes.get(key).and_then(find));
        let mut words = notes.get("SIMORBIT").unwrap_or("").split_whitespace();
        let mut number = || words.next()?.parse::<f64>().ok();
        let [longitude, size] = [number(), number()].map(Option::unwrap_or_default);
        // DIVERGES: the scenarios of the original come from a time when the second
        // number was the semi-major axis. Its program takes these 200,000 kilometers
        // for a change of speed. No ship can do a thousand kilometers per second, and
        // no orbit around a planet is so small.
        let is_axis = size.abs() > 1e6;
        *self = Self {
            reference,
            source,
            target,
            is_planned: words.next().is_some_and(|w| w.eq_ignore_ascii_case("SHOW")),
            burn: Burn {
                longitude,
                change: if is_axis { 0.0 } else { size },
            },
            axis: is_axis.then_some(size),
            // New: the original forgets the path and its steps.
            numeric: notes.get("NUMERIC").map(|_| Numeric::default()),
            doubled: notes
                .get("NUMERIC")
                .and_then(|word| word.parse::<i32>().ok())
                .map_or(0, |count| count.clamp(0, 4)),
        };
    }

    fn write(&self, notes: &mut Notes, name: &dyn Fn(Entity) -> String) {
        notes.put("REF", self.reference.map(name));
        notes.put("SOURCE", self.source.map(name));
        notes.put("TARGET", self.target.map(name));
        let Burn { longitude, change } = self.burn;
        let show = if self.is_planned { " SHOW" } else { "" };
        notes.set("SIMORBIT", format_args!("{longitude} {change}{show}"));
        notes.put("NUMERIC", self.numeric.as_ref().map(|_| self.doubled));
    }
    // ANCHOR_END: read
}
// ANCHOR_END: instrument

#[cfg(test)]
mod tests {
    use orbiter_core::gravity::StateVector;

    use super::*;
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, world};

    const RADIUS: f64 = 7e6;

    /// A ship on a circle around the planet, and the mode of its display.
    fn cockpit() -> (App, Entity, [Entity; 3], TransferMode) {
        let (mut app, bodies) = world();
        let motion = circle(MU, RADIUS);
        let ship = launch(app.world_mut(), "Ship", bodies[1], motion).unwrap();
        (app, ship, bodies, TransferMode::default())
    }

    // ANCHOR: test_keys
    #[test]
    fn a_pilot_plans_a_flight_to_the_moon() {
        let (mut app, ship, [_, planet, moon], mut mode) = cockpit();
        let world = app.world_mut();
        let Answer::Ask(_, targets) = mode.press('T', world, ship) else {
            panic!("a list");
        };
        assert_eq!(targets, [moon]);
        mode.choose('T', moon);
        assert_eq!(mode.reference, Some(planet));
        for (key, times) in [('X', 1), ('=', 3_100), ('.', 90), ('M', 1)] {
            for _ in 0..times {
                assert_eq!(mode.press(key, world, ship), Answer::Done);
            }
        }
        let cockpit = Cockpit { world, ship };
        while mode.interval() == 0.0 || mode.numeric.as_ref().unwrap().end.is_none() {
            mode.observe(cockpit);
        }
        let facts = mode.facts(cockpit).unwrap();
        let path = facts.path.unwrap();
        assert_eq!(path.points.len(), 2_000);
        // The path begins a quarter of a turn ahead of the ship.
        let start = path.points[0].normalize();
        assert!((start - circle(MU, 1.0).velocity.normalize()).length() < 1e-9);
        assert!(path.time > 4.0 * DAY);
        let farthest = path.points.iter().map(|point| point.length());
        assert!(farthest.fold(0.0, f64::max) > 3.5e8);
        assert!(path.nearest.unwrap() < 3.9e8);
    }
    // ANCHOR_END: test_keys

    #[test]
    fn during_the_burn_the_change_that_is_missing_gets_smaller() {
        let (mut app, ship, [_, planet, _], mut mode) = cockpit();
        mode.burn.change = 3_000.0;
        mode.observe(Cockpit {
            world: app.world(),
            ship,
        });
        let state = app.world().get::<crate::State>(planet).copied().unwrap();
        let mut motion = circle(MU, RADIUS);
        motion.velocity *= 1.0 + 1_000.0 / motion.velocity.length();
        let faster = StateVector::from(state) + motion;
        app.world_mut()
            .entity_mut(ship)
            .insert(crate::State::from(faster));
        mode.observe(Cockpit {
            world: app.world(),
            ship,
        });
        assert!((mode.burn.change - 2_000.0).abs() < 0.1, "{:?}", mode.burn);
    }

    #[test]
    fn old_scenarios_have_the_size_of_the_orbit() {
        let (app, ship, _, mut mode) = cockpit();
        let find = |_: &str| None;
        let cockpit = Cockpit {
            world: app.world(),
            ship,
        };
        // The vis-viva equation for the ellipse, and for the circle before the burn.
        let speed = |axis: f64| (MU * (2.0 / RADIUS - 1.0 / axis)).sqrt();
        let burn = speed(2.0e8) - speed(RADIUS);
        for (text, change) in [("0 3000", 3_000.0), ("0 2.0e8 SHOW", burn)] {
            let mut notes = Notes::default();
            notes.set("SIMORBIT", text);
            mode.read(&notes, &find);
            mode.observe(cockpit);
            assert_eq!(mode.is_planned, text.ends_with("SHOW"));
            assert!((mode.burn.change - change).abs() < 1e-3, "{:?}", mode.burn);
        }
    }
}
