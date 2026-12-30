//! The HSI: two compass cards with needles that show the way to a radio station.
//!
//! Port of: Src/Orbiter/MfdHsi.cpp

use std::f64::consts::{FRAC_PI_4, TAU};

use glam::DVec2;

use super::{GREEN, SIDE, WHITE, YELLOW, page, toward};
use crate::radio::Channel;
use crate::sketch::{Align, Ink, Sketch, Words};
use crate::stations::{Fix, Leg};
use crate::units::{Distance, signed};

// ANCHOR: facts
/// What one of the two dials has to know.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dial<'a> {
    /// The number of the receiver, beginning with 1, and its channel.
    pub receiver: Option<(usize, Channel)>,
    /// The course on which the pilot wants to fly, in radians. C++: `obs`.
    pub course: f64,
    /// The station that the receiver hears.
    pub station: Option<Station<'a>>,
}

/// A beacon or a runway.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station<'a> {
    /// Its name.
    pub name: &'a str,
    /// Where it is, seen from the ship.
    pub fix: Fix,
    /// Whether it also sends the beam in which one glides down to a runway.
    pub has_glide_slope: bool,
}

/// What the whole instrument has to know.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts<'a> {
    /// The heading of the ship, in radians.
    pub heading: f64,
    /// Its height above the ground, in meters.
    pub height: f64,
    /// Both dials.
    pub dials: [Dial<'a>; 2],
    /// The number of the dial on which the buttons work.
    pub focus: usize,
}
// ANCHOR_END: facts

/// Lengths of the drawing. C++: `U1` to `U4`, `R0` and `R1`.
const U1: f64 = SIDE / 42.0;
const U2: f64 = SIDE / 48.0;
const U3: f64 = SIDE / 24.0;
const U4: f64 = SIDE / 128.0;
/// The radius of the card.
const CARD: f64 = SIDE / 5.0;
/// Half the length of the arrow.
const ARROW: f64 = SIDE / 6.0;
/// The height of a letter under and over a dial.
const LETTER: f64 = 6.2;

const GREY: Ink = Ink([160; 3]);
const ORANGE: Ink = Ink([255, 128, 0]);

// ANCHOR: needles
/// The angle at which one shall glide down, in degrees.
pub const GLIDE: f64 = 4.0;

/// How far the needle is from the middle, to the right. It stops at ten degrees.
fn needle(deviation: f64) -> f64 {
    deviation.to_degrees().clamp(-10.0, 10.0) * 0.06 * CARD
}

/// How far the bar is below the middle: the way to the beam in which one glides down. It
/// stops at two degrees.
fn bar(slope: f64) -> f64 {
    (slope.to_degrees() - GLIDE).clamp(-2.0, 2.0) * 0.3 * CARD
}
// ANCHOR_END: needles

// ANCHOR: draw
/// Draws the screen. C++: `Instrument_HSI::UpdateDraw`.
pub fn draw(facts: &Facts) -> Sketch {
    let mut sketch = page("HSI");
    let centers = [0.25, 0.75].map(|x| DVec2::new(x, 0.5) * SIDE);
    for ((dial, center), number) in facts.dials.iter().zip(centers).zip(0..) {
        let mut picture = Sketch::new(WHITE[0]);
        card(&mut picture, facts.heading);
        if let Some(station) = dial.station.filter(|station| station.has_glide_slope) {
            let y = bar(station.fix.slope(dial.course, facts.height));
            let end = DVec2::new(0.5 * CARD, 0.0);
            stripe(
                &mut picture,
                DVec2::Y * y - end,
                DVec2::Y * y + end,
                YELLOW[0],
            );
        }
        let fix = dial.station.map(|station| station.fix);
        let deviation = fix.map_or(0.0, |fix| fix.deviation(dial.course));
        // On the card, north is up when the ship flies to the north.
        course(&mut picture, dial.course - facts.heading, needle(deviation));
        frame(&mut picture, number == facts.focus);
        ship(&mut picture);
        words(&mut picture, dial, deviation);
        sketch.put(picture, center);
    }
    sketch
}
// ANCHOR_END: draw

/// The compass, with the heading of the ship at the top.
fn card(sketch: &mut Sketch, heading: f64) {
    const NAMES: [&str; 12] = [
        "N", "3", "6", "E", "12", "15", "S", "21", "24", "W", "30", "33",
    ];
    sketch.ink = WHITE[0];
    for tick in 0..36 {
        let direction = toward(f64::from(tick) * TAU / 36.0 - heading);
        let inside = if tick % 3 == 0 { 0.85 } else { 0.9 };
        sketch.line([CARD * direction, CARD * inside * direction]);
    }
    for (name, number) in NAMES.into_iter().zip(0..) {
        let direction = toward(f64::from(number) * TAU / 12.0 - heading);
        sketch.write(name, 0.75 * CARD * direction, Align::Middle, LETTER);
    }
    // The marks outside do not turn. The one at the top is a triangle.
    for mark in 1..8 {
        let direction = toward(f64::from(mark) * FRAC_PI_4);
        sketch.line([CARD * direction, (CARD + U1) * direction]);
    }
    sketch.outline([
        DVec2::new(0.0, -CARD),
        DVec2::new(-U1, -CARD - U1),
        DVec2::new(U1, -CARD - U1),
    ]);
}

/// A thin filled bar between two points.
fn stripe(sketch: &mut Sketch, from: DVec2, to: DVec2, ink: Ink) {
    let side = (to - from).normalize_or_zero().perp() * U4;
    sketch.ink = ink;
    sketch.area([from - side, from + side, to + side, to - side]);
}

/// The arrow for the course, the needle beside it, and the scale.
fn course(sketch: &mut Sketch, angle: f64, needle: f64) {
    let ahead = toward(angle);
    let right = ahead.perp();
    let at = |along: f64, across: f64| along * ahead + across * right;
    let (neck, end) = (ARROW - U3, ARROW - 2.0 * U3);
    stripe(sketch, at(-ARROW, 0.0), at(-end, 0.0), YELLOW[0]);
    stripe(sketch, at(-end, needle), at(end, needle), YELLOW[0]);
    stripe(sketch, at(end, 0.0), at(neck, 0.0), YELLOW[0]);
    sketch.area([at(ARROW, 0.0), at(neck, U2), at(neck, -U2)]);
    // Ten marks and the middle, two degrees from each other.
    sketch.ink = WHITE[0];
    for mark in -5..=5 {
        let across = f64::from(mark) * 0.12 * CARD;
        sketch.line([at(-U1, across), at(U1, across)]);
    }
}

/// The frame. That of the dial on which the buttons work is bright.
fn frame(sketch: &mut Sketch, has_focus: bool) {
    let half = CARD + 2.0 * U1;
    sketch.ink = GREEN[usize::from(!has_focus)];
    sketch.outline([
        DVec2::new(-half, -half),
        DVec2::new(half, -half),
        DVec2::splat(half),
        DVec2::new(-half, half),
    ]);
}

/// The ship itself, in the middle.
fn ship(sketch: &mut Sketch) {
    sketch.ink = ORANGE;
    sketch.line([
        DVec2::new(0.0, -U3),
        DVec2::ZERO,
        DVec2::new(U1, U3),
        DVec2::new(-U1, U3),
        DVec2::ZERO,
    ]);
}

// ANCHOR: words
/// The numbers around a dial.
fn words(sketch: &mut Sketch, dial: &Dial, deviation: f64) {
    let left = -CARD - U1;
    let top = -CARD - 3.0 * U1 - 0.6 * U3;
    let bottom = CARD + 3.0 * U1 + 0.6 * U3;
    let mut text = |x: f64, y: f64, align, ink, text: &str| {
        sketch.ink = ink;
        // A long name has smaller letters.
        let room = SIDE / 2.0 - U1;
        let size = room / (Words::ADVANCE * text.chars().map(|_| 1.0).sum::<f64>());
        sketch.write(text, DVec2::new(x, y), align, size.min(LETTER));
    };
    let degrees = |angle: f64| angle.to_degrees();
    if let Some((number, channel)) = dial.receiver {
        let receiver = format!("NAV{number} {channel}MHz");
        text(left, top - U3, Align::Begin, GREEN[0], &receiver);
    }
    let name = dial.station.map_or("[no signal]", |station| station.name);
    text(left, top, Align::Begin, GREEN[0], name);
    let course = format!("CRS {:03.0}°", degrees(dial.course));
    text(left, bottom, Align::Begin, GREEN[0], &course);
    let deviation = format!("DEV {:02.0}°", degrees(deviation.abs()));
    text(left, bottom + U3, Align::Begin, GREEN[0], &deviation);
    let Some(Station { fix, .. }) = dial.station else {
        return;
    };
    let leg = match fix.leg(dial.course) {
        Some(Leg::To) => "TO",
        Some(Leg::From) => "FROM",
        None => "",
    };
    text(left, CARD, Align::Begin, GREY, leg);
    let bearing = format!("BRG {:03.0}°", degrees(fix.bearing));
    text(-left, bottom, Align::End, GREEN[0], &bearing);
    let distance = format!("DST{}", signed(Distance(fix.distance)));
    text(-left, bottom + U3, Align::End, GREEN[0], &distance);
}
// ANCHOR_END: words

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sketch::Mark;

    fn facts(bearing: f64, course: f64, height: f64) -> Facts<'static> {
        let station = Station {
            name: "ILS Rwy 33 Cape Canaveral",
            fix: Fix {
                distance: 10e3,
                bearing: bearing.to_radians(),
            },
            has_glide_slope: true,
        };
        let dial = Dial {
            receiver: Some((1, Channel::nearest(134.2))),
            course: course.to_radians(),
            station: Some(station),
        };
        let deaf = Dial {
            station: None,
            ..dial
        };
        Facts {
            heading: 0.0,
            height,
            dials: [dial, deaf],
            focus: 0,
        }
    }

    fn texts(sketch: &Sketch) -> Vec<String> {
        let words = sketch.marks().filter_map(|(_, mark)| match mark {
            Mark::Words(words) => Some(words.text.clone()),
            _ => None,
        });
        words.collect()
    }

    #[test]
    fn both_dials_say_what_they_hear() {
        let sketch = draw(&facts(331.0, 330.0, 982.0));
        let texts = texts(&sketch);
        for text in [
            "NAV1 134.20MHz",
            "ILS Rwy 33 Cape Canaveral",
            "[no signal]",
            "TO",
            "CRS 330°",
            "DEV 01°",
            "BRG 331°",
            "DST 10.00k",
        ] {
            assert!(texts.iter().any(|other| other == text), "{text}: {texts:?}");
        }
        assert!(!texts.iter().any(|text| text == "FROM"));
        assert!(
            sketch.strokes().all(|(_, line)| line.iter().all(|point| {
                point.cmpge(DVec2::ZERO).all() && point.cmple(DVec2::splat(SIDE)).all()
            })),
            "everything is on the screen"
        );
    }

    // ANCHOR: test_bar
    #[test]
    fn both_needles_point_to_the_beam() {
        // Every mark of the scale is two degrees.
        assert!((needle(2_f64.to_radians()) - 0.12 * CARD).abs() < 1e-12);
        assert_eq!(needle(1.0), needle(0.5));
        // Too high, the beam is below; and on the screen, y goes down.
        assert!(bar(5_f64.to_radians()) > 0.0);
        assert!(bar(3_f64.to_radians()) < 0.0);
        assert_eq!(bar(0.0), -0.6 * CARD);
        // The bar stands in the middle at 699 meters, 10 kilometers from the runway.
        let fix = facts(330.0, 330.0, 0.0).dials[0].station.unwrap().fix;
        assert!(bar(fix.slope(330_f64.to_radians(), 699.3)).abs() < 0.01);
    }
    // ANCHOR_END: test_bar
}
