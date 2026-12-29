//! The Sync Orbit MFD: when the ship and its target will be at the same place.
//!
//! Port of: Src/Orbiter/MfdSync.cpp
//! Not ported: a length of the list that is typed as a number

use std::array;
use std::f64::consts::{PI, TAU};

use glam::DVec2;

use super::chart::{Chart, RADIUS, onto};
use super::{CELL, GREEN, RED, SIDE, YELLOW, page, write};
use crate::elements::Orbit;
use crate::gravity::StateVector;
use crate::rendezvous::crossings;
use crate::sketch::{Align, Ink, Sketch};
use crate::units::{Distance, signed};

// ANCHOR: settings
/// The line from the center of the planet on which both ships shall meet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Axis {
    /// One of the two places where the orbits cross.
    #[default]
    FirstCrossing,
    /// The other one.
    SecondCrossing,
    /// The lowest point of the own orbit.
    OwnPeriapsis,
    /// Its highest point.
    OwnApoapsis,
    /// The lowest point of the target's orbit.
    TargetPeriapsis,
    /// Its highest point.
    TargetApoapsis,
    /// Where the pilot has put it.
    Manual,
}

impl Axis {
    /// All of them with their names on the screen and in scenarios, in the order of the
    /// button.
    pub const ALL: [(Self, &'static str); 7] = [
        (Self::FirstCrossing, "Intersect 1"),
        (Self::SecondCrossing, "Intersect 2"),
        (Self::OwnPeriapsis, "Sh periapsis"),
        (Self::OwnApoapsis, "Sh apoapsis"),
        (Self::TargetPeriapsis, "Tg periapsis"),
        (Self::TargetApoapsis, "Tg apoapsis"),
        (Self::Manual, "Manual axis"),
    ];
}

/// What the pilot has chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Where to meet.
    pub axis: Axis,
    /// The angle of the manual axis from the own periapsis.
    pub angle: f64,
    /// How many times are in the list.
    pub length: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            axis: Axis::default(),
            angle: 0.0,
            length: 5,
        }
    }
}
// ANCHOR_END: settings

// ANCHOR: race
/// When both ships will be at the axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Race {
    /// The angle of the axis from the own periapsis.
    pub angle: f64,
    /// The seconds until the ship and the target get there.
    pub first: [f64; 2],
    /// The time that each of them needs for a revolution.
    pub periods: [f64; 2],
    /// The passage of the ship and that of the target which are closest together.
    pub best: [u32; 2],
}

impl Race {
    /// Computes the times, or says why this is not possible.
    pub fn new(
        settings: &Settings,
        mu: f64,
        [ship, target]: [StateVector; 2],
    ) -> Result<Self, &'static str> {
        let [own, other] = [ship, target].map(|state| Orbit::from_state(state, mu));
        let periods = [own, other].map(|orbit| orbit.period());
        let [Some(period), Some(other_period)] = periods else {
            return Err("An orbit is open");
        };
        let periapsis = other.state_at_true_anomaly(0.0).position;
        let turn = own.anomaly_toward(periapsis);
        let angle = match settings.axis {
            Axis::FirstCrossing | Axis::SecondCrossing => {
                let mut places =
                    crossings(&own, &other, turn).ok_or("No intersection")?;
                places.sort_by(|a, b| b.sin().total_cmp(&a.sin()));
                places[usize::from(settings.axis == Axis::SecondCrossing)]
            }
            Axis::OwnPeriapsis => 0.0,
            Axis::OwnApoapsis => PI,
            Axis::TargetPeriapsis => turn,
            Axis::TargetApoapsis => turn + PI,
            Axis::Manual => settings.angle,
        };
        // DIVERGES: the original compares the longitudes of both periapses, which is not
        // exact as long as the planes are different. Here both look in the same direction.
        let place = own.state_at_true_anomaly(angle).position;
        let first = [(own, angle), (other, other.anomaly_toward(place))]
            .map(|(orbit, angle)| orbit.time_to(angle, 0.0).unwrap_or(0.0));

        // ANCHOR: best
        let periods = [period, other_period];
        let race = Self {
            angle,
            first,
            periods,
            best: [0, 0],
        };
        let counts = 0..settings.length;
        let pairs = counts
            .clone()
            .flat_map(|ship| counts.clone().map(move |target| [ship, target]));
        let gap = |pair: &[u32; 2]| race.gap(*pair).abs();
        let best = pairs.min_by(|one, other| gap(one).total_cmp(&gap(other)));
        Ok(Self {
            best: best.unwrap_or_default(),
            ..race
        })
        // ANCHOR_END: best
    }

    /// The seconds from now to a passage of the ship and to one of the target.
    pub fn times(&self, counts: [u32; 2]) -> [f64; 2] {
        array::from_fn(|i| self.first[i] + f64::from(counts[i]) * self.periods[i])
    }

    /// How much later the ship is at the axis than the target, for two of the passages.
    pub fn gap(&self, counts: [u32; 2]) -> f64 {
        let [ship, target] = self.times(counts);
        ship - target
    }
}
// ANCHOR_END: race

// ANCHOR: draw
/// Draws the screen. C++: `Instrument_OSync::UpdateDraw`.
pub fn draw(settings: &Settings, mu: f64, ship: StateVector, target: Target) -> Sketch {
    let name = target.map_or("no target", |(name, _)| name);
    let mut sketch = page(&format!("Sync Orbit: {name}"));
    let Some((_, target)) = target else {
        text(&mut sketch, [0.0, 1.5], GREEN[0], "Select target (Shift-T)");
        return sketch;
    };
    let names = Axis::ALL.iter();
    let axis = names.clone().find(|(axis, _)| *axis == settings.axis);
    let axis = axis.map_or("", |(_, name)| name);
    text(&mut sketch, [0.0, 1.5], GREEN[0], &format!("Ref: {axis}"));

    let orbits = [ship, target].map(|state| Orbit::from_state(state, mu));
    let [own, other] = &orbits;
    let chart = Chart::new(onto(ship), [(own, ship), (other, target)]);
    let center = DVec2::splat(SIDE / 2.0);
    for ((orbit, state), ink) in orbits.iter().zip([ship, target]).zip([GREEN, YELLOW])
    {
        sketch.ink = ink[1];
        chart.path(&mut sketch, orbit);
        sketch.line([center, chart.place(state.position)]);
    }

    let tilt = ship
        .angular_momentum()
        .angle_between(target.angular_momentum());
    // More than a degree is too much for a meeting.
    let ink = if tilt > 1_f64.to_radians() {
        RED
    } else {
        GREEN
    };
    text(
        &mut sketch,
        [0.0, 19.8],
        ink[0],
        &format!("RInc{}", angle(tilt)),
    );
    match Race::new(settings, mu, [ship, target]) {
        Ok(race) => {
            let place = own.state_at_true_anomaly(race.angle).position;
            let end = (chart.place(place) - center).normalize();
            sketch.ink = GREEN[0];
            sketch.line([center, center + RADIUS * end]);
            numbers(&mut sketch, &race, own, [ship, target]);
            list(&mut sketch, &race, settings.length);
        }
        Err(reason) => text(&mut sketch, [0.0, 2.5], GREEN[0], reason),
    }
    sketch
}

/// The name of the target and its motion, if there is one.
pub type Target<'a> = Option<(&'a str, StateVector)>;

/// The numbers on the left side.
fn numbers(sketch: &mut Sketch, race: &Race, own: &Orbit, states: [StateVector; 2]) {
    let [ship, target] = states;
    let ahead = own.anomaly_toward(target.position) - own.anomaly_toward(ship.position);
    // The nearer way around: a target behind the ship has a negative angle.
    let ahead = (ahead + PI).rem_euclid(TAU) - PI;
    let apart = target - ship;
    let far = |length: f64| signed(Distance(length));
    let lines = [
        (2.5, format!("RAnm{}", angle(race.angle.rem_euclid(TAU)))),
        (4.0, format!("DLng{}", angle(ahead))),
        (5.0, format!("Dist{}", far(apart.position.length()))),
        (6.0, format!("RVel{}", far(apart.velocity.length()))),
        (7.0, format!("DTmin{}", far(race.gap(race.best).abs()))),
    ];
    for (row, line) in lines {
        text(sketch, [0.0, row], GREEN[0], &line);
    }
}

/// The times on the right side. The best two are yellow.
fn list(sketch: &mut Sketch, race: &Race, length: u32) {
    let left = SIDE / CELL.x - 17.0;
    text(sketch, [left, 1.5], GREEN[0], "Ob Sh-ToR Tg-ToR");
    for count in 0..length {
        let row = 2.5 + f64::from(count);
        text(sketch, [left, row], GREEN[0], &format!("{count:2}"));
        let times = race.times([count; 2]).into_iter().zip(race.best);
        for ((time, best), column) in times.zip([2.0, 9.0]) {
            let ink = if count == best { YELLOW } else { GREEN };
            text(
                sketch,
                [left + column, row],
                ink[0],
                &signed(Distance(time)),
            );
        }
    }
}
// ANCHOR_END: draw

fn text(sketch: &mut Sketch, [column, row]: [f64; 2], ink: Ink, words: &str) {
    sketch.ink = ink;
    write(sketch, [column + 0.5, row], Align::Begin, words);
}

fn angle(angle: f64) -> String {
    format!("{:7.2}°", angle.to_degrees())
}

#[cfg(test)]
mod tests {
    use glam::DVec3;

    use super::*;
    use crate::elements::Elements;

    const MU: f64 = 3.986e14;

    /// An orbit with its periapsis at some angle, in a plane that is a bit tilted, and the
    /// place on it at an angle from the periapsis.
    fn state(low: f64, high: f64, periapsis: f64, anomaly: f64) -> StateVector {
        let elements = Elements {
            semi_major_axis: f64::midpoint(low, high),
            eccentricity: (high - low) / (high + low),
            inclination: 0.6,
            node: 0.9,
            periapsis,
            mean_longitude: 0.0,
        };
        Orbit::new(elements, MU).state_at_true_anomaly(anomaly)
    }

    #[test]
    fn both_are_at_the_axis_at_their_times() {
        let states = [state(6.7e6, 7.2e6, 1.0, 0.3), state(6.8e6, 6.9e6, 3.0, 0.5)];
        let orbits = states.map(|state| Orbit::from_state(state, MU));
        for (axis, name) in Axis::ALL {
            let settings = Settings {
                axis,
                angle: 2.0,
                length: 5,
            };
            let race = Race::new(&settings, MU, states).unwrap();
            let line = orbits[0].state_at_true_anomaly(race.angle).position;
            let times = race.times([3, 2]);
            for (orbit, time) in orbits.iter().zip(times) {
                let place = orbit.state_at(time).position;
                assert!(place.angle_between(line) < 1e-6, "{name}: {place} {line}");
            }
            for (first, period) in race.first.iter().zip(race.periods) {
                assert!((0.0..=period).contains(first), "{name}");
            }
            // At a crossing they really meet.
            if matches!(axis, Axis::FirstCrossing | Axis::SecondCrossing) {
                let [one, other] =
                    [0, 1].map(|i| orbits[i].state_at(times[i]).position);
                assert!(one.distance(other) < 1.0, "{name}: {}", one.distance(other));
            }
            for pair in [[0, 0], [1, 1], [4, 3], [3, 4]] {
                assert!(race.gap(race.best).abs() <= race.gap(pair).abs());
            }
        }
    }

    #[test]
    fn some_orbits_have_no_meeting() {
        let ship = state(6.7e6, 6.7e6, 0.0, 0.0);
        let mut settings = Settings::default();
        let race =
            |settings: &Settings, target| Race::new(settings, MU, [ship, target]);
        let above = state(7.0e6, 7.5e6, 1.0, 0.0);
        assert_eq!(race(&settings, above), Err("No intersection"));
        settings.axis = Axis::OwnPeriapsis;
        assert!(race(&settings, above).is_ok());
        let fast = StateVector {
            position: DVec3::X * 7e6,
            velocity: DVec3::Z * 2e4,
        };
        assert_eq!(race(&settings, fast), Err("An orbit is open"));
    }
}
