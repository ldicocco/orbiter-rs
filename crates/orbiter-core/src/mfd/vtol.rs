//! The VOR/VTOL MFD: the way to a landing pad for a ship that hovers.
//!
//! Port of: Src/Orbiter/MfdLanding.cpp
//!
//! All scales are logarithmic: a circle or a mark farther means ten times as much.

use glam::{DVec2, DVec3};

use super::{CELL, GREEN, RED, SIDE, WHITE, YELLOW, page, toward, write};
use crate::radio::Channel;
use crate::sketch::{Align, Ink, Sketch};
use crate::stations::Fix;
use crate::units::{Distance, Reading, signed};

// ANCHOR: facts
/// What the instrument has to know.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts<'a> {
    /// The number of the receiver, beginning with 1, and its channel.
    pub receiver: Option<(usize, Channel)>,
    /// The station that it hears.
    pub goal: Option<Goal<'a>>,
    /// The height above the ground, in meters.
    pub height: f64,
    /// The heading, in radians.
    pub heading: f64,
    /// The velocity over the ground: to the east, up, and to the north, in m/s.
    pub velocity: DVec3,
}

/// A pad or a beacon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goal<'a> {
    /// Its name.
    pub name: &'a str,
    /// Where it is, seen from the ship.
    pub fix: Fix,
    /// Whether one can land there.
    pub is_pad: bool,
}
// ANCHOR_END: facts

/// The middle of the circles. C++: `circx`, `circy`.
const CENTER: DVec2 = DVec2::new(SIDE / 3.0, SIDE * 2.0 / 3.0 - CELL.y);
/// The radius of the largest one. C++: `circr`.
const RADIUS: f64 = SIDE / 3.0 - SIDE / 40.0;
/// The lower end of the bars, their height and their width. C++: `bar0`, `barh`, `barw`.
const BOTTOM: f64 = CENTER.y + RADIUS;
const HEIGHT: f64 = SIDE - 6.0 * CELL.y;
const WIDTH: f64 = RADIUS / 8.0;

// ANCHOR: scales
/// The radius of the cone above a pad in which a ship should come down, at a height.
/// C++: `tgtrad`.
fn cone(height: f64) -> f64 {
    20.0 + 0.2 * height
}

/// How many steps of ten a value is above 1 on a scale that begins with `first`: 0 at its
/// beginning, 4 at its end.
fn steps(value: f64, first: f64) -> f64 {
    // The logarithm of 0 is −∞, and the clamp makes 0 of it.
    (value.log10() - first).clamp(0.0, 4.0)
}

/// Whether a ship that sinks so fast does it in more than ten seconds. C++:
/// `lvel+1.0 <= lalt`.
fn is_gentle(sinking: f64, height: f64) -> bool {
    steps(sinking, -1.0) <= steps(height, 0.0)
}
// ANCHOR_END: scales

// ANCHOR: draw
/// Draws the screen. C++: `Instrument_Landing::UpdateDraw`.
pub fn draw(facts: &Facts) -> Sketch {
    let mut sketch = page("VOR/VTOL");
    let Some((number, channel)) = facts.receiver else {
        return sketch;
    };
    let mut text = |column: f64, row: f64, ink: Ink, text: &str| {
        sketch.ink = ink;
        write(&mut sketch, [column, row], Align::Begin, text);
    };
    let receiver = format!("NAV{number} {channel}MHz");
    text(21.5, 0.0, GREEN[0], &receiver);
    let name = facts.goal.map_or("[no signal]", |goal| goal.name);
    text(0.5, 1.0, GREEN[0], name);
    let Some(Goal { fix, is_pad, .. }) = facts.goal else {
        return sketch;
    };
    let distance = signed(Distance(fix.distance));
    let direction = (fix.bearing - facts.heading).to_degrees().rem_euclid(360.0);
    text(
        0.5,
        2.0,
        GREEN[0],
        &format!("DIST{distance}  DIR {direction:03.0}°"),
    );
    let speed = facts.velocity.x.hypot(facts.velocity.z);
    let track = facts.velocity.x.atan2(facts.velocity.z);
    text(
        0.5,
        3.0,
        YELLOW[0],
        &format!("HSPD{}", signed(Reading(speed))),
    );

    circles(&mut sketch);
    if is_pad {
        let cone = cone(facts.height);
        let is_inside = fix.distance <= cone;
        sketch.ink = if is_inside { GREEN[0] } else { RED[0] };
        sketch.circle(CENTER, RADIUS * steps(cone, 0.0) / 4.0);
    }
    let place = |angle: f64, steps: f64| {
        CENTER + toward(angle - facts.heading) * RADIUS * steps / 4.0
    };
    // DIVERGES: what is too far away is at the edge of the largest circle. The original
    // draws it outside, on top of the bars.
    arrow(&mut sketch, place(track, steps(speed, -1.0)));
    cross(&mut sketch, place(fix.bearing, steps(fix.distance, 0.0)));
    bars(&mut sketch, facts.height, facts.velocity.y);
    sketch
}
// ANCHOR_END: draw

/// Four circles with their numbers: above for the distance, below for the speed.
fn circles(sketch: &mut Sketch) {
    sketch.ink = WHITE[1];
    for ring in (1..=4).map(f64::from) {
        sketch.circle(CENTER, RADIUS * ring / 4.0);
    }
    for axis in [DVec2::X, DVec2::Y] {
        sketch.line([CENTER - RADIUS * axis, CENTER + RADIUS * axis]);
    }
    for (side, ink, unit) in [(-1.0, GREEN[0], "10^x m"), (1.0, YELLOW[0], "10^x m/s")]
    {
        sketch.ink = ink;
        for ring in 1..=4 {
            let height = side * (RADIUS * f64::from(ring) / 4.0 - 5.0);
            let number = if side < 0.0 { ring } else { ring - 1 };
            let at = CENTER + DVec2::new(3.0, height);
            sketch.write(number.to_string(), at, Align::Begin, SMALL);
        }
        let at = CENTER + DVec2::new(-0.12 * RADIUS, side * 0.62 * RADIUS);
        sketch.write(unit, at, Align::End, SMALL);
    }
}

/// The velocity over the ground.
fn arrow(sketch: &mut Sketch, tip: DVec2) {
    let ahead = (tip - CENTER).normalize_or_zero();
    let back = tip - CELL.y * ahead;
    let side = 0.3 * CELL.y * ahead.perp();
    sketch.ink = YELLOW[0];
    sketch.line([CENTER, tip, back + side, back - side, tip]);
}

/// The station.
fn cross(sketch: &mut Sketch, place: DVec2) {
    sketch.ink = GREEN[0];
    sketch.line([CENTER, place]);
    for arm in [DVec2::X, DVec2::Y].map(|axis| CELL.y * axis) {
        sketch.line([place - arm, place + arm]);
    }
}

// ANCHOR: bars
/// The bars for the height and for the vertical speed.
fn bars(sketch: &mut Sketch, height: f64, climb: f64) {
    let ink = if climb > 0.0 {
        GREEN[0]
    } else if is_gentle(climb.abs(), height) {
        YELLOW[0]
    } else {
        RED[0]
    };
    let bars = [
        (
            9.0 / 12.0 * SIDE - 1.5 * WIDTH,
            "ALT",
            height,
            0.0,
            GREEN[0],
        ),
        (11.0 / 12.0 * SIDE - WIDTH, "VSPD", climb.abs(), -1.0, ink),
    ];
    for (left, name, value, first, ink) in bars {
        let corners = |high: f64| {
            let [low, right] = [BOTTOM - high, left + WIDTH];
            [
                DVec2::new(left, BOTTOM),
                DVec2::new(left, low),
                DVec2::new(right, low),
                DVec2::new(right, BOTTOM),
            ]
        };
        sketch.ink = ink;
        sketch.area(corners(HEIGHT * steps(value, first) / 4.0));
        sketch.ink = WHITE[1];
        sketch.outline(corners(HEIGHT));
        for step in (0..=4).map(f64::from) {
            let y = BOTTOM - HEIGHT * step / 4.0;
            sketch.line([left, left + WIDTH + 2.0].map(|x| DVec2::new(x, y)));
            let at = DVec2::new(left + WIDTH + 4.0, y);
            sketch.write((step + first).to_string(), at, Align::Begin, SMALL);
        }
        let middle = left + WIDTH / 2.0;
        let mut text = |row: f64, text: &str| {
            let at = DVec2::new(middle, BOTTOM - HEIGHT - row * CELL.y);
            sketch.ink = GREEN[0];
            sketch.write(text, at, Align::Middle, 7.0);
        };
        text(2.0, name);
        text(1.0, &Distance(value).to_string());
    }
}
// ANCHOR_END: bars

/// The height of a small letter.
const SMALL: f64 = 5.5;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_farther_is_ten_times_as_much() {
        assert_eq!(steps(1.0, 0.0), 0.0);
        assert_eq!(steps(100.0, 0.0), 2.0);
        assert_eq!(steps(100.0, -1.0), 3.0);
        assert_eq!(steps(0.0, 0.0), 0.0);
        assert_eq!(steps(1e9, 0.0), 4.0);
    }

    #[test]
    fn a_ship_may_sink_a_tenth_of_its_height_in_a_second() {
        assert!(is_gentle(29.0, 300.0));
        assert!(!is_gentle(31.0, 300.0));
        // Close to the ground, ten centimeters a second are always gentle.
        assert!(is_gentle(0.1, 0.5));
        assert!(!is_gentle(1.0, 0.5));
    }

    #[test]
    fn the_cone_becomes_red_outside() {
        let goal = |distance| Goal {
            name: "VTOL Pad-01 Brighton Beach",
            fix: Fix {
                distance,
                bearing: 1.0,
            },
            is_pad: true,
        };
        let facts = |distance| Facts {
            receiver: Some((1, Channel::default())),
            goal: Some(goal(distance)),
            height: 300.0,
            heading: 0.5,
            velocity: DVec3::new(1.0, -5.0, 2.0),
        };
        let has_red = |distance| {
            let sketch = draw(&facts(distance));
            sketch.marks().any(|(ink, _)| ink == RED[0])
        };
        // At 300 meters, its radius is 80 meters.
        assert!(!has_red(79.0));
        assert!(has_red(81.0));
    }
}
