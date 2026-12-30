//! The Docking MFD: what is still wrong before a docking port, on a scale from a
//! kilometer to ten centimeters.
//!
//! Port of: Src/Orbiter/MfdDocking.cpp

use std::f64::consts::PI;

use glam::DVec2;

use super::{CELL, GREEN, RED, SIDE, WHITE, YELLOW, page, write};
use crate::docking::Approach;
use crate::radio::Channel;
use crate::sketch::{Align, Ink, Sketch, Words};
use crate::units::{Distance, signed};

// ANCHOR: facts
/// How the ship has found its target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The radio beam of a port.
    Beam,
    /// The transponder of a ship. It does not say anything about ports.
    Transponder,
    /// The eyes of the pilot, close to a port.
    Sight,
    /// The pilot has chosen it.
    Choice,
}

/// What the ship knows about the target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum View {
    /// Everything about its port.
    Port(Approach),
    /// Only the distance of its center, and how fast this becomes shorter.
    Center {
        /// The distance, in meters.
        distance: f64,
        /// The speed, in m/s.
        closing: f64,
    },
}

/// What the instrument has to know about the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts<'a> {
    /// The number of the own port, beginning with 1, and how many there are.
    pub port: Option<(usize, usize)>,
    /// The number of the receiver and its channel, if the instrument listens to one.
    pub receiver: Option<(usize, Channel)>,
    /// The name of the target, how it was found, and what is known about it.
    pub target: Option<(&'a str, Source, View)>,
    /// Whether a ship is at the own port.
    pub is_docked: bool,
    /// `SCL`: everything ten times finer.
    pub is_fine: bool,
}
// ANCHOR_END: facts

// ANCHOR: scale
/// The radius of the outer circle. C++: `circr`.
const RADIUS: f64 = SIDE / 3.0 - SIDE / 40.0;
/// Its center.
const CENTER: DVec2 = DVec2::new(SIDE / 3.0, SIDE - SIDE / 3.0 - 2.0 * CELL.y);

/// The scales of the instrument. Each covers four powers of ten.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scales {
    /// What is added to every power: 1 for the fine scale.
    shift: f64,
}

impl Scales {
    fn new(is_fine: bool) -> Self {
        Self {
            shift: if is_fine { 1.0 } else { 0.0 },
        }
    }

    /// The part of the scale up to a distance: 0 for ten centimeters, 1 for a kilometer.
    fn distance(self, meters: f64) -> f64 {
        ((meters.log10() + 1.0 + self.shift) / 4.0).clamp(0.0, 1.0)
    }

    /// The part of the scale up to a speed: 0 for a centimeter per second, 1 for 100 m/s.
    fn speed(self, speed: f64) -> f64 {
        ((speed.log10() + 2.0 + self.shift) / 4.0).clamp(0.0, 1.0)
    }

    /// The angle at the outer circle, in radians.
    fn angle(self) -> f64 {
        if self.shift > 0.0 { 4.0 } else { 20.0_f64 }.to_radians()
    }
}

/// How far a ship may be beside the path, at a distance from the port: within a cone of
/// five degrees.
pub fn corridor(distance: f64) -> f64 {
    0.0875 * distance + 0.3
}
// ANCHOR_END: scale

// ANCHOR: draw
/// Draws the screen. C++: `Instrument_Docking::UpdateDraw`.
pub fn draw(facts: &Facts) -> Sketch {
    let scales = Scales::new(facts.is_fine);
    let title = match facts.port {
        Some((number, 2..)) => format!("APPR/DOCK {number}"),
        _ => "APPR/DOCK".to_owned(),
    };
    let mut sketch = page(&title);
    let bars = [
        Bar::new("DST", 0.75 * SIDE - 1.5 * Bar::WIDTH, -1),
        Bar::new("CVEL", 11.0 / 12.0 * SIDE - Bar::WIDTH, -2),
    ];
    dial(&mut sketch, scales);
    for bar in bars {
        bar.draw(&mut sketch, scales);
    }

    sketch.ink = GREEN[0];
    if let Some((number, channel)) = facts.receiver {
        let text = format!("NAV{number} {channel}MHz");
        write(&mut sketch, [21.5, 0.0], Align::Begin, &text);
    }
    if facts.is_docked {
        badge(&mut sketch, [27.5, 1.0], " DOCKED ");
    }
    if facts.port.is_none() {
        badge(&mut sketch, [0.5, 2.0], "Device not available");
        return sketch;
    }
    let Some((name, source, view)) = facts.target else {
        badge(&mut sketch, [0.5, 2.0], "NO SIGNAL");
        return sketch;
    };
    write(&mut sketch, [0.5, 1.0], Align::Begin, name);
    let source = match source {
        Source::Beam => " IDS ",
        Source::Transponder => " XPDR ",
        Source::Sight => " VIS ",
        Source::Choice => " TGT ",
    };
    badge(&mut sketch, [13.0, 0.0], source);

    let (distance, closing) = match view {
        View::Center { distance, closing } => (distance, closing),
        View::Port(approach) => {
            aim(&mut sketch, scales, &approach);
            numbers(&mut sketch, &approach);
            (approach.distance(), approach.closing())
        }
    };
    let [far, fast] = bars;
    far.fill(
        &mut sketch,
        GREEN[0],
        scales.distance(distance),
        &Distance(distance).to_string(),
    );
    // Whoever flies away sees the bar in green.
    let ink = if closing < 0.0 { GREEN[0] } else { YELLOW[0] };
    let value = signed(Distance(closing));
    fast.fill(&mut sketch, ink, scales.speed(closing.abs()), &value);
    sketch
}

/// Yellow letters in a frame.
// DIVERGES: they are black on yellow in the original. But the port's screens only
// shine, and black does not shine.
fn badge(sketch: &mut Sketch, [column, row]: [f64; 2], text: &str) {
    let width: f64 = text.chars().map(|_| CELL.x).sum();
    let corner = DVec2::new(column, row) * CELL;
    sketch.ink = YELLOW[0];
    sketch.outline(rectangle(corner, corner + DVec2::new(width, CELL.y)));
    write(sketch, [column, row], Align::Begin, text);
    sketch.ink = GREEN[0];
}
// ANCHOR_END: draw

/// The corners of a rectangle.
fn rectangle(low: DVec2, high: DVec2) -> [DVec2; 4] {
    [
        low,
        DVec2::new(high.x, low.y),
        high,
        DVec2::new(low.x, high.y),
    ]
}

/// Small words with their middle here.
fn small(sketch: &mut Sketch, ink: Ink, at: DVec2, align: Align, text: &str) {
    const SIZE: f64 = 0.75 * CELL.x / Words::ADVANCE;
    sketch.ink = ink;
    sketch.write(text, at, align, SIZE);
}

/// A place on the dial, with up as up.
fn on_dial(x: f64, y: f64) -> DVec2 {
    CENTER + DVec2::new(x, -y) * RADIUS
}

/// The circles with their numbers: distances above, speeds below, and angles at the side.
fn dial(sketch: &mut Sketch, scales: Scales) {
    sketch.ink = WHITE[1];
    let rings = [0.25, 0.5, 0.75, 1.0];
    for ring in rings {
        sketch.circle(CENTER, ring * RADIUS);
    }
    sketch.line([on_dial(-1.0, 0.0), on_dial(1.0, 0.0)]);
    sketch.line([on_dial(0.0, -1.0), on_dial(0.0, 1.0)]);
    for tick in -3..=3 {
        let direction = DVec2::from_angle(f64::from(tick) * PI / 18.0).perp();
        let [low, high] = [1.0, 1.05].map(|length| length * direction);
        sketch.line([on_dial(low.x, low.y), on_dial(high.x, high.y)]);
    }
    small(
        sketch,
        GREEN[0],
        on_dial(0.0, 0.62),
        Align::Middle,
        "10^x m",
    );
    small(
        sketch,
        YELLOW[0],
        on_dial(0.0, -0.62),
        Align::Middle,
        "10^x m/s",
    );
    for (ring, power) in rings.into_iter().zip(0_i32..) {
        let left = |y| on_dial(-0.02, y) - DVec2::X;
        let shift = scales.shift as i32;
        let text = (power - shift).to_string();
        small(sketch, GREEN[0], left(ring), Align::End, &text);
        let text = (power - 1 - shift).to_string();
        small(sketch, YELLOW[0], left(-ring), Align::End, &text);
    }
    let ([half, whole], turned) = match scales.shift > 0.0 {
        true => (["2°", "4°"], "3°"),
        false => (["10°", "20°"], "30°"),
    };
    let angles = [
        (on_dial(0.0, 1.16), "0°"),
        (on_dial(0.5, -0.07), half),
        (on_dial(1.0, -0.07), whole),
        (on_dial(-0.6, 1.02), turned),
        (on_dial(0.6, 1.02), turned),
    ];
    for (at, text) in angles {
        small(sketch, WHITE[0], at, Align::Middle, text);
    }
    if scales.shift > 0.0 {
        sketch.ink = WHITE[0];
        write(sketch, [0.5, 17.5], Align::Begin, "FINE");
    }
}

// ANCHOR: aim
/// The three marks that have to come to the middle, and the arrow for the drift.
fn aim(sketch: &mut Sketch, scales: Scales, approach: &Approach) {
    // Where the path is. Its cross is green within the corridor.
    let limit = corridor(approach.distance());
    let is_inside = approach.offset.length() < limit;
    sketch.ink = if is_inside { GREEN[0] } else { RED[0] };
    if limit < 1000.0 {
        sketch.circle(CENTER, scales.distance(limit) * RADIUS);
    }
    let away = approach.offset.length();
    let path = approach.offset.normalize_or_zero() * scales.distance(away);
    let reach =
        |middle: f64| [-0.5, 0.5].map(|arm| (middle + arm).clamp(-1.125, 1.125));
    sketch.line(reach(path.x).map(|x| on_dial(x, path.y)));
    sketch.line(reach(path.y).map(|y| on_dial(path.x, y)));

    // To where the ship moves sideways.
    let drift = approach.velocity.truncate();
    let length = scales.speed(drift.length());
    if length > 0.0 {
        let way = drift.normalize() * length;
        let tip = on_dial(way.x, way.y);
        let back = (CENTER - tip).normalize() * CELL.y;
        let side = back.perp() * 0.3;
        sketch.ink = YELLOW[0];
        sketch.line([CENTER, tip, tip + back + side, tip + back - side, tip]);
    }

    // To where the port has to look.
    let aim = approach.aim / scales.angle();
    if aim.abs().max_element() <= 1.0 {
        /// The arms of the X are as long as those of the cross.
        const ARM: f64 = 0.5 * std::f64::consts::FRAC_1_SQRT_2;
        let is_good = approach.tilt() < 2.5_f64.to_radians();
        sketch.ink = if is_good { WHITE[0] } else { RED[0] };
        for slope in [-1.0, 1.0] {
            let end = |arm: f64| on_dial(aim.x + arm, aim.y + arm * slope);
            sketch.line([end(-ARM), end(ARM)]);
        }
    }

    // Where the other ship has its "up". The number means nothing before the X is right.
    if approach.tilt() < 5.0_f64.to_radians() {
        let is_good = approach.roll.abs() < 2.5_f64.to_radians();
        sketch.ink = if is_good { WHITE[0] } else { RED[0] };
        let finer = if scales.shift > 0.0 { 10.0 } else { 1.0 };
        let angle = (approach.roll * finer).clamp(-PI, PI);
        let base = 1.0 - CELL.y / RADIUS;
        let corners = [(0.0, 1.0), (-0.07, base), (0.07, base)];
        sketch.area(corners.map(|(beside, length)| {
            let (sin, cos) = (angle + beside).sin_cos();
            on_dial(length * sin, length * cos)
        }));
    }
}
// ANCHOR_END: aim

// ANCHOR: numbers
/// An arrow as large as a letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arrow {
    Left,
    Right,
    Up,
    Down,
}

impl Arrow {
    /// Where to go for a number that is positive to the right or above.
    fn new([minus, plus]: [Self; 2], value: f64, smallest: f64) -> Option<Self> {
        (value.abs() > smallest).then_some(if value < 0.0 { minus } else { plus })
    }

    fn draw(self, sketch: &mut Sketch, [column, row]: [f64; 2]) {
        let half = CELL.x / 2.0;
        let toward = match self {
            Self::Left => DVec2::NEG_X,
            Self::Right => DVec2::X,
            Self::Up => DVec2::NEG_Y,
            Self::Down => DVec2::Y,
        };
        let middle = DVec2::new(column + 0.5, row + 0.5) * CELL;
        let tip = middle + toward * half;
        let side = toward.perp() * half;
        sketch.line([middle - toward * half, tip]);
        sketch.line([middle + side, tip, middle - side]);
    }
}

/// The same errors as numbers, each with an arrow.
fn numbers(sketch: &mut Sketch, approach: &Approach) {
    const ACROSS: [Arrow; 2] = [Arrow::Left, Arrow::Right];
    const ALONG: [Arrow; 2] = [Arrow::Down, Arrow::Up];
    let distance = |value: f64| Distance(value.abs()).to_string();
    let speed = |value: f64| format!("{:.5}", Distance(value.abs()));
    let degrees = |value: f64| format!("{:.1}", value.to_degrees().abs());
    let Approach {
        offset,
        velocity,
        aim,
        roll,
        ..
    } = *approach;
    // A letter, the arrow behind it, and what is too small for an arrow.
    let values = [
        ([0.5, 2.1], "hD", ACROSS, offset.x, 2e-3, distance(offset.x)),
        ([11.5, 2.1], "vD", ALONG, offset.y, 2e-3, distance(offset.y)),
        (
            [0.5, 3.1],
            "hV",
            ACROSS,
            velocity.x,
            2e-4,
            speed(velocity.x),
        ),
        (
            [11.5, 3.1],
            "vV",
            ALONG,
            velocity.y,
            2e-4,
            speed(velocity.y),
        ),
        ([0.5, 19.8], "Y", ACROSS, aim.x, 3.5e-4, degrees(aim.x)),
        ([11.5, 19.8], "P", ALONG, aim.y, 3.5e-4, degrees(aim.y)),
        ([22.5, 19.8], "B", ACROSS, roll, 3.5e-4, degrees(roll)),
    ];
    sketch.ink = GREEN[0];
    for ([column, row], name, arrows, value, smallest, text) in values {
        write(sketch, [column, row], Align::Begin, name);
        write(sketch, [column + 4.0, row], Align::Begin, &text);
        if let Some(arrow) = Arrow::new(arrows, value, smallest) {
            arrow.draw(sketch, [column + 2.5, row]);
        }
    }
}
// ANCHOR_END: numbers

/// One of the two bars at the right side.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bar {
    name: &'static str,
    /// The left edge.
    x: f64,
    /// The power of ten at the foot of the bar.
    lowest: i32,
}

impl Bar {
    const WIDTH: f64 = RADIUS / 8.0;
    const FOOT: f64 = CENTER.y + RADIUS;
    const HEIGHT: f64 = SIDE - 7.5 * CELL.y;

    fn new(name: &'static str, x: f64, lowest: i32) -> Self {
        Self { name, x, lowest }
    }

    /// The scale.
    fn draw(self, sketch: &mut Sketch, scales: Scales) {
        let foot = DVec2::new(self.x, Self::FOOT);
        for (power, part) in (self.lowest..).zip([0.0, 0.25, 0.5, 0.75, 1.0]) {
            let mark = foot - DVec2::Y * part * Self::HEIGHT;
            let left = mark - DVec2::X * 0.25 * CELL.x;
            sketch.ink = WHITE[1];
            sketch.line([left, mark + DVec2::X * Self::WIDTH]);
            let power = power - scales.shift as i32;
            let at = left - DVec2::X * 0.1 * CELL.x;
            small(sketch, WHITE[0], at, Align::End, &power.to_string());
        }
        sketch.ink = WHITE[1];
        let high = foot + DVec2::new(Self::WIDTH, -Self::HEIGHT);
        sketch.outline(rectangle(foot, high));
        sketch.ink = GREEN[0];
        self.write(sketch, 2.1, self.name);
    }

    /// Fills a part of it, and writes the number above it.
    fn fill(self, sketch: &mut Sketch, ink: Ink, part: f64, value: &str) {
        let foot = DVec2::new(self.x, Self::FOOT);
        let high = foot + DVec2::new(Self::WIDTH, -part * Self::HEIGHT);
        sketch.ink = ink;
        sketch.area(rectangle(foot, high));
        self.write(sketch, 3.1, value);
    }

    fn write(self, sketch: &mut Sketch, row: f64, text: &str) {
        let column = (self.x + Self::WIDTH / 2.0) / CELL.x;
        write(sketch, [column, row], Align::Middle, text);
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec3;

    use super::*;
    use crate::sketch::Mark;

    fn facts(view: View) -> Facts<'static> {
        Facts {
            port: Some((1, 1)),
            receiver: None,
            target: Some(("IDS D-01 ISS", Source::Beam, view)),
            is_docked: false,
            is_fine: false,
        }
    }

    fn approach() -> Approach {
        Approach {
            way: DVec3::new(2.4, -1.1, 61.6),
            offset: DVec2::new(2.4, -1.1),
            velocity: DVec3::new(-0.05, 0.03, 0.42),
            aim: DVec2::new(3.0, -1.0).map(f64::to_radians),
            roll: 1.0_f64.to_radians(),
            spin: DVec3::ZERO,
        }
    }

    #[test]
    fn every_ring_is_ten_times_the_last_one() {
        let [coarse, fine] = [false, true].map(Scales::new);
        for (meters, part) in [(0.05, 0.0), (1.0, 0.25), (10.0, 0.5), (1e3, 1.0)] {
            assert!((coarse.distance(meters) - part).abs() < 1e-12, "{meters}");
        }
        assert!((fine.distance(1.0) - 0.5).abs() < 1e-12);
        assert!((coarse.speed(1.0) - 0.5).abs() < 1e-12);
        assert_eq!(fine.speed(100.0), 1.0);
        // Nothing moves, and nothing is wrong.
        assert_eq!(coarse.distance(0.0), 0.0);
    }

    // ANCHOR: test_marks
    #[test]
    fn the_cross_is_where_the_path_is() {
        let sketch = draw(&facts(View::Port(approach())));
        let green = sketch.marks().filter_map(|(ink, mark)| match mark {
            Mark::Line(points) if ink == GREEN[0] => Some(points.clone()),
            _ => None,
        });
        // To the right and down, half of the way between one and ten meters.
        let part = (2.4_f64.hypot(1.1).log10() + 1.0) / 4.0;
        let expected = CENTER + DVec2::new(2.4, 1.1).normalize() * part * RADIUS;
        let is_across = |points: &Vec<DVec2>| {
            let [one, other] = points[..] else {
                return false;
            };
            one.y == other.y && (one.midpoint(other) - expected).length() < 1e-9
        };
        assert!(green.into_iter().any(|points| is_across(&points)));
    }
    // ANCHOR_END: test_marks

    #[test]
    fn a_transponder_knows_no_port() {
        let far = View::Center {
            distance: 52e3,
            closing: -3.0,
        };
        let words = |view| {
            let sketch = draw(&facts(view));
            let words = sketch.marks().filter_map(|(_, mark)| match mark {
                Mark::Words(words) => Some(words.text.clone()),
                _ => None,
            });
            words.collect::<Vec<_>>()
        };
        let far = words(far);
        assert!(
            far.contains(&"52.00k".to_owned()) && far.contains(&"-3.00".to_owned())
        );
        assert!(!far.contains(&"hD".to_owned()));
        let near = words(View::Port(approach()));
        assert!(near.contains(&"hD".to_owned()) && near.contains(&"3.0".to_owned()));
    }
}
