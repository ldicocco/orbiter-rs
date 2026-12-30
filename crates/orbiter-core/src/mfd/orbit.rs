//! The Orbit MFD: the orbits of the ship and of a target, as a drawing and as numbers.
//!
//! Port of: Src/Orbiter/MfdOrbit.cpp, Src/Orbiter/Psys.cpp
//!
//! `Psys.cpp` has the share of the attraction (`GetGravityContribution`).

use std::f64::consts::TAU;

use glam::DQuat;

use super::chart::{Chart, onto};
use super::{CELL, GREEN, RED, SIDE, WHITE, YELLOW, page, write};
use crate::constants::ASTRONOMICAL_UNIT;
use crate::elements::Orbit;
use crate::gravity::StateVector;
use crate::sketch::{Align, Sketch};
use crate::units::{Distance, Reading, signed};

// ANCHOR: settings
/// What the pilot has chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// `MOD`: what is on the screen.
    pub show: Show,
    /// `FRM`: from which plane inclinations count.
    pub frame: Frame,
    /// `PRJ`: from where the orbits are seen.
    pub view: View,
    /// `DST`: from where distances count.
    pub from: From,
}

/// What is on the screen. C++: `DisplayMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Show {
    /// The numbers over the drawing.
    #[default]
    Both,
    /// Only the numbers.
    List,
    /// Only the drawing.
    Drawing,
}

/// The reference plane. C++: `FRM_ECL`, `FRM_EQU`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Frame {
    /// The plane of the Earth's orbit.
    #[default]
    Ecliptic,
    /// The equator of the reference body.
    Equator,
}

/// The plane above which the pilot looks down. C++: `ProjectionMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    /// The reference plane.
    #[default]
    Frame,
    /// The orbit of the ship.
    Ship,
    /// The orbit of the target.
    Target,
}

/// Where distances begin. C++: `DIST_RAD`, `DIST_ALT`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum From {
    /// At the center of the reference body.
    #[default]
    Center,
    /// At its surface.
    Surface,
}
// ANCHOR_END: settings

// ANCHOR: facts
/// What the instrument has to know about the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts<'a> {
    /// The name of the reference body.
    pub reference: &'a str,
    /// Its mean radius, in meters.
    pub radius: f64,
    /// Its gravitational parameter.
    pub mu: f64,
    /// The attitude of its equator in the global axes. C++: `RotObliq`.
    pub equator: DQuat,
    /// How much of the attraction comes from it.
    pub share: Share,
    /// The ship, relative to it, in the global axes.
    pub ship: StateVector,
    /// The name of the target, and its state in the same way.
    pub target: Option<(&'a str, StateVector)>,
}

/// The part of a body in the attraction of all bodies. C++: `GetGravityContribution`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    /// From 0 to 1.
    pub part: f64,
    /// Whether no other body has more.
    pub is_largest: bool,
}

impl Share {
    /// The share of a body that attracts with the strength `own`, if these are the
    /// strengths of all bodies. Their directions do not count.
    pub fn new(own: f64, all: impl IntoIterator<Item = f64>) -> Self {
        let [sum, largest] = all.into_iter().fold([0.0; 2], |[sum, most], pull| {
            [sum + pull, f64::max(most, pull)]
        });
        Self {
            part: if sum > 0.0 { own / sum } else { 0.0 },
            is_largest: own >= largest,
        }
    }
}
// ANCHOR_END: facts

// ANCHOR: draw
/// Draws the screen. C++: `Instrument_Orbit::UpdateDraw`.
pub fn draw(settings: &Settings, facts: &Facts) -> Sketch {
    let turn = match settings.frame {
        Frame::Ecliptic => DQuat::IDENTITY,
        Frame::Equator => facts.equator.inverse(),
    };
    let seen = |StateVector { position, velocity }| {
        let state = StateVector {
            position: turn * position,
            velocity: turn * velocity,
        };
        (Orbit::from_state(state, facts.mu), state)
    };
    let (own, ship) = seen(facts.ship);
    let target = facts.target.map(|(name, state)| (name, seen(state)));

    let mut sketch = page(&format!("Orbit: {}", facts.reference));
    // The columns from the right side.
    let right = SIDE / CELL.x;
    let mut head = |column: f64, text: &str, ink| {
        sketch.ink = ink;
        write(&mut sketch, [right - column, 0.0], Align::Begin, text);
    };
    let frame = match settings.frame {
        Frame::Ecliptic => "ECL",
        Frame::Equator => "EQU",
    };
    head(15.0, "Frm", WHITE[1]);
    head(11.5, frame, WHITE[0]);
    if settings.show != Show::List {
        let (view, name) = match (settings.view, &target) {
            (View::Frame, _) => (DQuat::IDENTITY, frame),
            (View::Target, Some((_, (_, state)))) => (onto(*state), "TGT"),
            (View::Ship | View::Target, _) => (onto(ship), "SHP"),
        };
        head(7.0, "Prj", WHITE[1]);
        head(3.5, name, WHITE[0]);
        let other = target.iter().map(|(_, (orbit, state))| (orbit, *state));
        let chart = Chart::new(view, [(&own, ship)].into_iter().chain(other));
        chart.body(&mut sketch, facts.radius, WHITE[1]);
        chart.orbit(&mut sketch, &own, ship, GREEN[0]);
        if let Some((_, (orbit, state))) = &target {
            chart.orbit(&mut sketch, orbit, *state, YELLOW[0]);
        }
    }
    let Share { part, is_largest } = facts.share;
    sketch.ink = if is_largest { GREEN[0] } else { RED[0] };
    let row = SIDE / CELL.y - 1.5;
    let share = format!("G {part:.2}");
    write(&mut sketch, [right / 2.0, row], Align::Middle, &share);

    if settings.show != Show::Drawing {
        let below = match settings.from {
            From::Center => 0.0,
            From::Surface => facts.radius,
        };
        let mut list = |title: &str, orbit: &Orbit, state, column, ink| {
            sketch.ink = ink;
            let rows = (0..).map(|row| 1.5 + f64::from(row));
            let lines = lines(orbit, state, below, settings.from);
            for (line, row) in [title.to_owned()].into_iter().chain(lines).zip(rows) {
                write(&mut sketch, [column, row], Align::Begin, &line);
            }
        };
        list("--OSC.EL.--", &own, ship, 0.5, GREEN[0]);
        if let Some((name, (orbit, state))) = &target {
            let title = format!("{name:-^11.11}");
            list(&title, orbit, *state, right - 11.5, YELLOW[0]);
        }
    }
    sketch
}
// ANCHOR_END: draw

// ANCHOR: lines
/// The eighteen numbers. C++: `Instrument_Orbit::DisplayElements`.
fn lines(orbit: &Orbit, now: StateVector, below: f64, from: From) -> [String; 18] {
    let Orbit { elements, .. } = orbit;
    let [low, high, here] = match from {
        From::Center => ["PeR", "ApR", "Rad"],
        From::Surface => ["PeA", "ApA", "Alt"],
    };
    let e = elements.eccentricity;
    let half_width = elements.semi_major_axis.abs() * (1.0 - e * e).abs().sqrt();
    let anomaly = orbit.true_anomaly_at(0.0);
    let mean = orbit.mean_anomaly_at(0.0);
    // An open orbit goes through its mean anomaly only once.
    let mean_degrees = if orbit.is_closed() {
        angle(mean)
    } else {
        signed(Reading(mean.to_degrees())) + "°"
    };
    let far = orbit.apoapsis_distance().map(|distance| distance - below);
    let longitude = orbit.is_closed().then(|| angle(elements.periapsis + mean));
    let number = |value: Option<f64>| value.map(|value| signed(Reading(value)));
    let or_not = |text: Option<String>| text.unwrap_or_else(|| " N/A".to_owned());
    [
        ("SMa", or_not(length(elements.semi_major_axis))),
        ("SMi", or_not(length(half_width))),
        (low, or_not(length(orbit.periapsis_distance() - below))),
        (high, or_not(far.and_then(length))),
        (here, or_not(length(now.position.length() - below))),
        ("Ecc", eccentricity(e)),
        ("T  ", or_not(number(orbit.period()))),
        ("PeT", or_not(number(Some(orbit.time_to_periapsis(0.0))))),
        ("ApT", or_not(number(orbit.time_to_apoapsis(0.0)))),
        ("Vel", or_not(number(Some(now.velocity.length())))),
        ("Inc", angle(elements.inclination)),
        ("LAN", angle(elements.node)),
        ("LPe", angle(elements.periapsis)),
        ("AgP", angle(elements.periapsis - elements.node)),
        ("TrA", angle(anomaly)),
        ("TrL", angle(elements.periapsis + anomaly)),
        ("MnA", mean_degrees),
        ("MnL", or_not(longitude)),
    ]
    .map(|(name, value)| name.to_owned() + &value)
}

/// A distance, if it still means something.
fn length(distance: f64) -> Option<String> {
    let is_near = distance.abs() < 1e5 * ASTRONOMICAL_UNIT;
    is_near.then(|| signed(Distance(distance)))
}

/// Between 0 and 360 degrees.
fn angle(radians: f64) -> String {
    format!("{:7.2}°", radians.rem_euclid(TAU).to_degrees())
}

fn eccentricity(e: f64) -> String {
    match e {
        ..1e2 => format!(" {e:.4}"),
        ..1e3 => format!(" {e:.3}"),
        ..1e4 => format!(" {e:.2}"),
        ..1e5 => format!(" {e:.1}"),
        _ => format!(" {e:.3e}"),
    }
}
// ANCHOR_END: lines

#[cfg(test)]
mod tests {
    use glam::DVec3;

    use super::*;
    use crate::sketch::Mark;

    fn facts(ship: StateVector) -> Facts<'static> {
        Facts {
            reference: "Earth",
            radius: 6.371e6,
            mu: 3.986e14,
            equator: DQuat::IDENTITY,
            share: Share::new(8.0, [8.0, 0.1]),
            ship,
            target: None,
        }
    }

    fn words(sketch: &Sketch) -> Vec<&str> {
        let words = sketch.marks().filter_map(|(_, mark)| match mark {
            Mark::Words(words) => Some(&*words.text),
            _ => None,
        });
        words.collect()
    }

    #[test]
    fn a_circle_and_the_escape_from_it() {
        // 400 km high, eastward along the equator: +y is the normal, so from +x to +z.
        let radius: f64 = 6.771e6;
        let speed = (3.986e14 / radius).sqrt();
        let ship = |factor: f64| StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::Z * (speed * factor),
        };
        let settings = Settings {
            from: From::Surface,
            ..Settings::default()
        };
        let sketch = draw(&settings, &facts(ship(1.0)));
        let list = words(&sketch);
        for line in [
            "Orbit: Earth",
            "SMa 6.771M",
            "PeA 400.0k",
            "ApA 400.0k",
            "Alt 400.0k",
            "Ecc 0.0000",
            "T   5.545k",
            "Vel 7.673k",
            "Inc   0.00°",
            "G 0.99",
        ] {
            assert!(list.contains(&line), "{line} is not in {list:?}");
        }
        let sketch = draw(&settings, &facts(ship(1.5)));
        let list = words(&sketch);
        for line in ["ApA N/A", "T   N/A", "MnL N/A", "Ecc 1.2500", "PeA 400.0k"] {
            assert!(list.contains(&line), "{line} is not in {list:?}");
        }
    }

    #[test]
    fn another_body_can_pull_more() {
        let share = Share::new(1.0, [1.0, 3.0]);
        assert_eq!(
            share,
            Share {
                part: 0.25,
                is_largest: false
            }
        );
    }
}
