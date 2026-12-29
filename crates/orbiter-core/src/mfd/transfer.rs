//! The Transfer MFD: a burn that is only planned, the orbit after it, and where this orbit
//! meets the target.
//!
//! Port of: Src/Orbiter/MfdTransfer.cpp
//! Not ported: a number of steps that is typed

use std::f64::consts::TAU;

use glam::{DVec2, DVec3};

use super::chart::{Chart, onto};
use super::{CELL, GREEN, RED, SIDE, WHITE, YELLOW, page, write};
use crate::elements::Orbit;
use crate::gravity::StateVector;
use crate::rendezvous::crossings;
use crate::sketch::{Align, Ink, Sketch};
use crate::units::{Distance, signed};

// ANCHOR: burn
/// A burn at some place of the orbit, forward or backward.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Burn {
    /// The longitude of the place, counted as in the elements: Ω + ω + ν. C++: `l_eject`.
    pub longitude: f64,
    /// The change of speed, in m/s. C++: `deltav`.
    pub change: f64,
}

/// What follows from a burn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ejection {
    /// The seconds until the ship is at the place, if it ever gets there.
    pub wait: Option<f64>,
    /// The orbit afterwards. Its epoch is the moment of the burn.
    pub orbit: Orbit,
}

impl Burn {
    /// The orbit after the burn, for a ship on the orbit `own`.
    /// C++: `Instrument_Transfer::CalcElements`.
    pub fn on(self, own: &Orbit) -> Ejection {
        let anomaly = self.longitude - own.elements.periapsis;
        let mut state = own.state_at_true_anomaly(anomaly);
        state.velocity += self.change * state.velocity.normalize();
        Ejection {
            wait: own.time_to(anomaly, 0.0).filter(|wait| *wait >= 0.0),
            orbit: Orbit::from_state(state, own.mu),
        }
    }

    /// The burn at the same place that leads to an orbit with this semi-major axis.
    pub fn toward(self, axis: f64, own: &Orbit) -> Self {
        let distance = own.radius(self.longitude - own.elements.periapsis);
        let speed = own.mu * (2.0 / distance - 1.0 / axis);
        Self {
            change: speed.max(0.0).sqrt() - own.speed(distance),
            ..self
        }
    }
}
// ANCHOR_END: burn

// ANCHOR: meeting
/// The place where an orbit gets as far out as the target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meeting {
    /// The angle of the place from the periapsis of the own orbit.
    pub anomaly: f64,
    /// The seconds until the ship is there, counted from the epoch of its orbit.
    pub time: f64,
}

impl Meeting {
    /// For two orbits around the same body. `None` if one of them is inside of the other.
    pub fn new(own: &Orbit, target: &Orbit) -> Option<Self> {
        let periapsis = target.state_at_true_anomaly(0.0).position;
        let places = crossings(own, target, own.anomaly_toward(periapsis))?;
        // A ship that leaves at the periapsis gets to this one first.
        let outward = |a: &f64, b: &f64| a.sin().total_cmp(&b.sin());
        let anomaly = places.into_iter().max_by(outward)?;
        let time = own.time_to(anomaly, 0.0)?;
        Some(Self { anomaly, time })
    }
}
// ANCHOR_END: meeting

// ANCHOR: facts
/// What the pilot has chosen, and what the instrument knows about it.
#[derive(Clone, Copy, Debug)]
pub struct Facts<'a> {
    /// The name of the body in the middle.
    pub reference: &'a str,
    /// The body from which the flight begins, or none for the ship itself.
    pub source: Option<Source<'a>>,
    /// The orbit of the ship or of the body from which it begins, with the present as its
    /// epoch.
    pub own: Orbit,
    /// The name of the target and its orbit.
    pub target: Option<(&'a str, Orbit)>,
    /// The planned burn, if the pilot wants to see one.
    pub burn: Option<Burn>,
    /// The path that has been computed step by step.
    pub path: Option<&'a Path>,
}

/// A body from which a flight begins.
#[derive(Clone, Copy, Debug)]
pub struct Source<'a> {
    /// Its name.
    pub name: &'a str,
    /// Where the ship is, as seen from there.
    pub ship: DVec3,
}

/// The way of a ship, computed step by step with the pull of all bodies.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    /// Where the ship is after each step, as seen from the body in the middle.
    pub points: Vec<DVec3>,
    /// The time from the first point to the last one, in seconds.
    pub time: f64,
    /// The smallest distance from the target, in meters.
    pub nearest: Option<f64>,
}
// ANCHOR_END: facts

// ANCHOR: draw
/// Draws the screen. C++: `Instrument_Transfer::UpdateDraw`.
pub fn draw(facts: &Facts) -> Sketch {
    let Facts { own, target, .. } = facts;
    let mut sketch = page("Transfer");
    let title = format!("[Ref: {}]", facts.reference);
    text(&mut sketch, [9.0, 0.0], WHITE[1], &title);

    let now = own.state_at(0.0);
    let other = target.map(|(_, orbit)| (orbit, orbit.state_at(0.0)));
    let shown = [Some((*own, now)), other].into_iter().flatten();
    let shown: Vec<_> = shown.collect();
    let orbits = shown.iter().map(|(orbit, state)| (orbit, *state));
    let chart = Chart::new(onto(now), orbits);
    for ((orbit, state), ink) in shown.iter().zip([GREEN, YELLOW]) {
        sketch.ink = ink[1];
        chart.path(&mut sketch, orbit);
        sketch.line(chart.ray(state.position));
    }
    if let Some(Source { ship, .. }) = facts.source {
        // From the source a short line shows where the ship is.
        let place = chart.place(now.position);
        let way = chart.place(now.position + ship) - place;
        sketch.ink = GREEN[1];
        sketch.line([place, place + 0.1 * SIDE * way.normalize_or_zero()]);
    }

    let ejection = facts.burn.map(|burn| (burn, burn.on(own)));
    if let Some((_, Ejection { orbit, .. })) = &ejection {
        sketch.ink = GREEN[1];
        chart.dashed_path(&mut sketch, orbit);
        let [center, end] = chart.ray(orbit.state_at(0.0).position);
        sketch.dashes(center, end, 3.0);
    }
    let last = ejection
        .as_ref()
        .map_or(own, |(_, ejection)| &ejection.orbit);
    let crossing =
        target.and_then(|(_, orbit)| Some((Meeting::new(last, &orbit)?, orbit)));
    let meeting = crossing.and_then(|(meeting, orbit)| {
        // The time counts from now, and the ship has to wait for the burn first.
        let wait = ejection.map_or(Some(0.0), |(_, ejection)| ejection.wait)?;
        let time = wait + meeting.time;
        Some((meeting, time, orbit.state_at(time)))
    });

    if let Some((meeting, _, there)) = &meeting {
        sketch.ink = WHITE[1];
        let place = last.state_at_true_anomaly(meeting.anomaly).position;
        sketch.line(chart.ray(place));
        sketch.ink = YELLOW[1];
        let [center, end] = chart.ray(there.position);
        sketch.dashes(center, end, 3.0);
    }

    if let Some(path) = facts.path {
        /// More points than this do not make the line smoother.
        const POINTS: usize = 200;
        let every = path.points.len().div_ceil(POINTS).max(1);
        let points = path.points.iter().step_by(every).chain(path.points.last());
        sketch.ink = YELLOW[0];
        sketch.line(points.map(|point| chart.place(*point)));
    }

    // ANCHOR_END: draw
    let source = facts.source.map_or("[self]", |source| source.name);
    let mut left = Column::new(0.0, GREEN[0]);
    left.write(&format!("Src {source}"));
    left.write(&format!("TrL{}", angle(longitude(own, now))));
    if let Some((burn, Ejection { wait, orbit })) = &ejection {
        left.skip();
        left.write("HTO");
        left.write(&format!("SMa{}", far(orbit.elements.semi_major_axis)));
        left.write(&format!("TLe{}", angle(burn.longitude)));
        let wait = wait.map_or(" N/A".to_owned(), far);
        left.write(&format!("DTe{wait}"));
        left.write(&format!("Dv {}", far(burn.change)));
    }
    if let Some((meeting, time, _)) = &meeting {
        let there = last.elements.periapsis + meeting.anomaly;
        left.write(&format!("TLi{}", angle(there.rem_euclid(TAU))));
        left.write(&format!("DTi{}", far(*time)));
    }

    let mut right = Column::new(SIDE / CELL.x - 12.5, YELLOW[0]);
    if let Some((name, orbit)) = target {
        right.write(&format!("Tgt {name}"));
        right.write(&format!(
            "TrL{}",
            angle(longitude(orbit, orbit.state_at(0.0)))
        ));
        right.write(&meeting.as_ref().map_or("TLi  N/A".to_owned(), |meeting| {
            format!("TLi{}", angle(longitude(orbit, meeting.2)))
        }));
    } else {
        right.write("Tgt N/A");
    }
    if let Some(path) = facts.path {
        right.skip();
        right.write("Num orbit");
        right.write(&format!("Stp {}", path.points.len()));
        right.write(&format!("T  {}", far(path.time)));
        // New: the original draws the path and leaves the rest to the eye.
        if let Some(nearest) = path.nearest {
            right.write(&format!("Min{}", far(nearest)));
        }
    }
    for column in [left, right] {
        sketch.put(column.sketch, DVec2::ZERO);
    }

    if let Some((_, target)) = other {
        let [one, two] = [now, target].map(|state| state.angular_momentum());
        let tilt = one.angle_between(two);
        let ink = if tilt < 1_f64.to_radians() {
            GREEN
        } else {
            RED
        };
        text(
            &mut sketch,
            [0.0, 19.8],
            ink[1],
            &format!("RInc{}", angle(tilt)),
        );
        if crossing.is_none() {
            let middle = [SIDE / CELL.x / 2.0, SIDE / CELL.y / 2.0];
            sketch.ink = GREEN[0];
            write(&mut sketch, middle, Align::Middle, "No intersection");
        }
    }
    sketch
}

/// The longitude of a ship on its orbit. C++: `Elements::TrueLng`.
fn longitude(orbit: &Orbit, state: StateVector) -> f64 {
    let anomaly = orbit.anomaly_toward(state.position);
    (orbit.elements.periapsis + anomaly).rem_euclid(TAU)
}

/// Lines of text below each other.
struct Column {
    sketch: Sketch,
    left: f64,
    row: f64,
    ink: Ink,
}

impl Column {
    fn new(left: f64, ink: Ink) -> Self {
        Self {
            sketch: Sketch::new(ink),
            left,
            row: 1.5,
            ink,
        }
    }

    fn write(&mut self, words: &str) {
        text(&mut self.sketch, [self.left, self.row], self.ink, words);
        self.row += 1.0;
    }

    fn skip(&mut self) {
        self.row += 1.0;
    }
}

fn text(sketch: &mut Sketch, [column, row]: [f64; 2], ink: Ink, words: &str) {
    sketch.ink = ink;
    write(sketch, [column + 0.5, row], Align::Begin, words);
}

fn angle(angle: f64) -> String {
    format!("{:7.2}°", angle.to_degrees())
}

fn far(length: f64) -> String {
    signed(Distance(length))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::Elements;
    use crate::sketch::Mark;

    const EARTH: f64 = 3.986e14;

    fn low() -> Orbit {
        let elements = Elements {
            semi_major_axis: 6.7e6,
            eccentricity: 0.002,
            inclination: 0.5,
            node: 1.0,
            periapsis: 2.0,
            mean_longitude: 5.0,
        };
        Orbit::new(elements, EARTH)
    }

    fn moon() -> Orbit {
        let elements = Elements {
            semi_major_axis: 3.84e8,
            eccentricity: 0.055,
            inclination: 0.51,
            node: 1.0,
            periapsis: 4.0,
            mean_longitude: 2.0,
        };
        Orbit::new(elements, EARTH + 4.9e12)
    }

    // ANCHOR: test_burn
    #[test]
    fn a_burn_changes_the_speed_at_its_place() {
        let own = low();
        let burn = Burn {
            longitude: 3.0,
            change: 3_100.0,
        };
        let Ejection { wait, orbit } = burn.on(&own);
        let before = own.state_at(wait.unwrap());
        let after = orbit.state_at(0.0);
        assert!(before.position.distance(after.position) < 1e-2);
        let change = after.velocity - before.velocity;
        assert!((change.length() - 3_100.0).abs() < 1e-3);
        assert!((longitude(&own, before) - 3.0).abs() < 1e-9);
        // The way back, from the size of the orbit to the burn.
        let again = burn.toward(orbit.elements.semi_major_axis, &own);
        assert!((again.change - burn.change).abs() < 1e-6);
    }

    #[test]
    fn while_the_engine_burns_the_planned_burn_gets_smaller() {
        let burn = Burn {
            longitude: 3.0,
            change: 3_100.0,
        };
        let goal = burn.on(&low()).orbit.elements.semi_major_axis;
        // A part of it is done, at the same place.
        let half = Burn {
            change: 1_200.0,
            ..burn
        };
        let own = half.on(&low()).orbit;
        let rest = burn.toward(goal, &own);
        assert!((rest.change - 1_900.0).abs() < 1e-3, "{}", rest.change);
    }
    // ANCHOR_END: test_burn

    #[test]
    fn at_the_meeting_both_orbits_have_the_same_radius() {
        let target = moon();
        let orbit = Burn {
            longitude: 3.0,
            change: 3_120.0,
        }
        .on(&low())
        .orbit;
        let meeting = Meeting::new(&orbit, &target).unwrap();
        let place = orbit.state_at(meeting.time).position;
        let there = target.state_at_true_anomaly(target.anomaly_toward(place));
        // The planes are not quite the same.
        let ratio = there.position.length() / place.length();
        assert!((ratio - 1.0).abs() < 1e-4, "{ratio}");
        // The way out takes less than half a revolution.
        assert!(meeting.time < orbit.period().unwrap() / 2.0);
        assert_eq!(Meeting::new(&low(), &target), None);
    }

    #[test]
    fn the_screen_shows_what_is_chosen() {
        let words = |facts: &Facts| -> Vec<String> {
            let sketch = draw(facts);
            let texts = sketch.marks().filter_map(|(_, mark)| match mark {
                Mark::Words(words) => Some(words.text.clone()),
                _ => None,
            });
            texts.collect()
        };
        let mut facts = Facts {
            reference: "Earth",
            source: None,
            own: low(),
            target: None,
            burn: None,
            path: None,
        };
        assert!(words(&facts).contains(&"Tgt N/A".to_owned()));
        facts.target = Some(("Moon", moon()));
        assert!(words(&facts).contains(&"No intersection".to_owned()));
        facts.burn = Some(Burn {
            longitude: 3.0,
            change: 3_120.0,
        });
        let all = words(&facts);
        for expected in ["Src [self]", "TLe 171.89°", "Dv  3.120k", "Tgt Moon"] {
            assert!(all.iter().any(|text| text == expected), "{all:?}");
        }
        assert!(!all.contains(&"No intersection".to_owned()));
    }
}
