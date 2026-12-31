//! The Surface MFD: how a ship flies near the ground, as a horizon and as six tapes.
//!
//! Port of: Src/Orbiter/MfdSurface.cpp

use glam::DVec2;

use super::{CELL, GREEN, WHITE, page};
use crate::atmosphere::Atmosphere;
use crate::attitude::Leveled;
use crate::sketch::{Align, Ink, Sketch, Words};
use crate::surroundings::Surroundings;
use crate::units::Distance;

// ANCHOR: speed
/// Which speed the pilot wants to see. C++: `Instrument_Surface::spdmode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Speed {
    /// `GS`: over the ground.
    #[default]
    Ground,
    /// `TAS`: through the air.
    True,
    /// `IAS`: what the pressure in front of the nose tells.
    Indicated,
    /// `OS`: as seen from the center of the planet, which does not turn.
    Orbital,
}

impl Speed {
    fn name(self) -> &'static str {
        match self {
            Self::Ground => "GS",
            Self::True => "TAS",
            Self::Indicated => "IAS",
            Self::Orbital => "OS",
        }
    }
}

/// The least pressure with which a speed in the air can be measured, in pascals.
/// C++: `as_plimit`.
pub const THINNEST: f64 = 1e-3;

/// The speed with which the air near the ground would press on the nose as much as the
/// air up here does. C++: `Instrument_Surface::IAS`.
pub fn indicated(around: &Surroundings, atmosphere: &Atmosphere) -> Option<f64> {
    let air = around.air.filter(|air| air.pressure > THINNEST)?;
    let ground = atmosphere.on_the_ground();
    let gamma = atmosphere.gamma;
    let power = (gamma - 1.0) / gamma;
    // How much the pressure grows where the air stops in front of the nose.
    let mach = around.stream.mach;
    let stopped = (mach * mach * (gamma - 1.0) / 2.0 + 1.0).powf(power.recip());
    let excess = air.pressure * (stopped - 1.0);
    let heating = (excess / ground.pressure + 1.0).powf(power) - 1.0;
    Some(atmosphere.speed_of_sound(&ground) * (heating * 2.0 / (gamma - 1.0)).sqrt())
}
// ANCHOR_END: speed

// ANCHOR: facts
/// What the instrument has to know.
#[derive(Clone, Copy, Debug)]
pub struct Facts<'a> {
    /// The name of the body.
    pub center: &'a str,
    /// Where the ship is, and how it flies.
    pub around: Surroundings,
    /// The air of the body.
    pub atmosphere: Option<&'a Atmosphere>,
    /// The speed as seen from the center of the body, in m/s.
    pub orbital_speed: f64,
    /// The altitudes of the periapsis and of the apoapsis, in meters.
    pub turning_points: [f64; 2],
    /// How the speed that is shown changes, and how the vertical speed does, in m/s².
    pub accelerations: [f64; 2],
}

impl Facts<'_> {
    /// The speed that the pilot has chosen, unless there is too little air for it.
    pub fn speed(&self, speed: Speed) -> Option<f64> {
        let has_air = self.around.pressure() > THINNEST;
        match speed {
            Speed::Ground => Some(self.around.speed()),
            Speed::True => has_air.then(|| self.around.speed()),
            Speed::Indicated => indicated(&self.around, self.atmosphere?),
            Speed::Orbital => Some(self.orbital_speed),
        }
    }
}
// ANCHOR_END: facts

/// The size of a small letter, compared with the larger font. C++: `GetDefaultFont (1)`.
const SMALL: f64 = 0.8;
/// Half the width of the horizon, and half its height. C++: `hrzr`.
const HORIZON: f64 = 54.0;
/// Its center. C++: `hrzx`, `hrzy`.
const CENTER: DVec2 = DVec2::new(108.0, 96.0);
/// Half the height of the tapes in the lower row, and their middle. C++: `accr`, `accy`.
const LOWER: [f64; 2] = [33.0, 216.0];
/// The color of tapes and compass.
pub const TAPE: Ink = Ink([0, 0, 160]);
/// The color of numbers below zero.
pub const BELOW_ZERO: Ink = Ink([255, 160, 96]);
/// The background of a pointer.
pub const BLACK: Ink = Ink([0; 3]);
/// Above the horizon.
pub const SKY: Ink = Ink([99, 93, 231]);
/// Below the horizon.
pub const EARTH: Ink = Ink([173, 125, 37]);
/// The size of the numbers on the larger tapes, compared with the larger font.
const NUMBERS: f64 = 0.88;

// ANCHOR: tape
/// A strip with a scale that moves behind a pointer.
struct Tape {
    /// The left and the right edge, and the middle of its height with half of it.
    sides: [f64; 2],
    middle: f64,
    half: f64,
    /// Whether the scale is at the right edge, and the pointer points to the right.
    to_the_right: bool,
    /// How many of the numbers beside the scale fit into one mark, and how they look.
    unit: f64,
    label: fn(i32) -> String,
    /// The size of the numbers, compared with the larger font.
    size: f64,
    /// The names above it: of the value, and of its unit.
    names: [&'static str; 2],
}

/// The tapes beside the horizon, and those in the lower row.
const TALL: Tape = Tape {
    sides: [0.0; 2],
    middle: CENTER.y,
    half: HORIZON,
    to_the_right: false,
    unit: 1.0,
    label: ones,
    size: SMALL,
    names: [""; 2],
};
const SHORT: Tape = Tape {
    middle: LOWER[1],
    half: LOWER[0],
    ..TALL
};

fn hundreds(mark: i32) -> String {
    match mark {
        0.. => format!("{:03}00", mark % 1000),
        _ => String::new(),
    }
}

fn kilometers(mark: i32) -> String {
    match mark {
        0.. => format!("{:05}", mark % 100_000),
        _ => String::new(),
    }
}

fn tens(mark: i32) -> String {
    format!("{:+04}0", mark % 1000)
}

fn ones(mark: i32) -> String {
    format!("{:+03}", mark % 100)
}

fn degrees(mark: i32) -> String {
    format!("{mark:+}")
}

impl Tape {
    /// The height of a value, and whether it is on the tape.
    fn place(&self, value: f64, now: f64) -> Option<f64> {
        /// A tape shows five marks.
        const MARKS: f64 = 5.0;
        let up = (value - now) / self.unit * 2.0 * self.half / MARKS;
        (up.abs() < self.half).then_some(self.middle - up)
    }

    /// Draws the tape with a value in the middle, or without one.
    fn draw(&self, sketch: &mut Sketch, now: Option<f64>, digits: [f64; 2]) {
        let [left, right] = self.sides;
        let [top, bottom] = [self.middle - self.half, self.middle + self.half];
        sketch.ink = TAPE;
        let corner = |x, y| DVec2::new(x, y);
        sketch.area([
            corner(left, top),
            corner(right, top),
            corner(right, bottom),
            corner(left, bottom),
        ]);
        let value = now.unwrap_or(0.0);
        let (edge, inside) = if self.to_the_right {
            (right, -CELL.x)
        } else {
            (left, CELL.x)
        };
        let first = (value / self.unit).floor() as i32;
        for mark in first - 3..=first + 3 {
            for (quarter, length) in [(0, 1.0), (1, 0.36), (2, 0.57), (3, 0.36)] {
                let at = f64::from(mark) + f64::from(quarter) / 4.0;
                if let Some(y) = self.place(at * self.unit, value) {
                    sketch.ink = WHITE[0];
                    sketch.line([edge, edge + inside * length].map(|x| corner(x, y)));
                }
            }
            let height = CELL.y * self.size / 2.0;
            let label = (self.label)(mark);
            // The pointer hides the numbers behind it.
            if let Some(y) = self.place(f64::from(mark) * self.unit, value)
                && (2.0 * height..self.half - height / 2.0)
                    .contains(&(y - self.middle).abs())
                && !label.is_empty()
            {
                sketch.ink = if mark < 0 { BELOW_ZERO } else { WHITE[0] };
                let align = if self.to_the_right {
                    Align::End
                } else {
                    Align::Begin
                };
                text(
                    sketch,
                    corner(edge + 1.2 * inside, y),
                    align,
                    self.size,
                    &label,
                );
            }
        }
        self.point(sketch, now, digits);
    }

    /// The pointer with the exact value, and the names above the tape.
    fn point(&self, sketch: &mut Sketch, now: Option<f64>, [two, one]: [f64; 2]) {
        let [left, right] = self.sides;
        let [half, tip] = [CELL.y / 2.0 + 1.5, CELL.x / 2.0];
        let (back, front, tip) = if self.to_the_right {
            (left - tip, right - 0.75 * CELL.x, tip)
        } else {
            (right + tip, left + 0.75 * CELL.x, -tip)
        };
        let corners = [
            [back, -half],
            [front, -half],
            [front, -tip.abs()],
            [front + tip, 0.0],
            [front, tip.abs()],
            [front, half],
            [back, half],
        ];
        let corners = corners.map(|[x, y]| DVec2::new(x, self.middle + y));
        sketch.ink = BLACK;
        sketch.area(corners);
        sketch.ink = WHITE[0];
        sketch.outline(corners);
        let value = now.map_or_else(
            || "----".to_owned(),
            |now| {
                let behind =
                    usize::from(now.abs() < two) + usize::from(now.abs() < one);
                format!("{now:.behind$}")
            },
        );
        sketch.ink = GREEN[0];
        let middle = DVec2::new((back + front) / 2.0, self.middle);
        text(sketch, middle, Align::Middle, self.size, &value);
        let top = self.middle - self.half;
        for (word, row) in self.names.into_iter().zip([1.35, 0.5]) {
            let place = DVec2::new((left + right) / 2.0, top - row * CELL.y);
            text(sketch, place, Align::Middle, SMALL, word);
        }
    }

    /// Marks another value in red, unless the pointer is there.
    fn note(&self, sketch: &mut Sketch, now: f64, value: f64, name: &str) {
        let place = self.place(value, now);
        if let Some(y) = place.filter(|y| (y - self.middle).abs() > CELL.y) {
            let left = DVec2::new(self.sides[0], y);
            sketch.ink = Ink([255, 0, 0]);
            sketch.line([left, left + DVec2::X * CELL.x]);
            let place = left + DVec2::X * 1.2 * CELL.x;
            text(sketch, place, Align::Begin, self.size, name);
        }
    }
}
// ANCHOR_END: tape

/// Words of any size at a place in pixels.
fn text(sketch: &mut Sketch, at: DVec2, align: Align, size: f64, text: &str) {
    sketch.write(text, at, align, size * CELL.x / Words::ADVANCE);
}

// ANCHOR: horizon
/// The picture of the horizon with the scale for the pitch and the mark for the bank.
fn horizon(sketch: &mut Sketch, angles: Leveled) {
    /// The pitch between the middle and the edge, in degrees.
    const RANGE: f64 = 30.0;
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let corners = corners.map(|corner| DVec2::from(corner) * HORIZON);
    sketch.ink = EARTH;
    sketch.area(corners.map(|corner| CENTER + corner));
    // Along the horizon, and up on the screen as the pilot sees it.
    let along = DVec2::from_angle(angles.bank);
    let up = DVec2::new(along.y, -along.x);
    let scale = HORIZON / RANGE;
    let pitch = angles.pitch.to_degrees();
    // How far a place in the window is above the horizon.
    let above = |place: &DVec2| place.dot(up) + pitch * scale;
    let sky = clip(&corners, above);
    sketch.ink = SKY;
    sketch.area(sky.iter().map(|corner| CENTER + *corner));
    sketch.ink = WHITE[0];
    let edge: Vec<_> = sky.iter().filter(|c| above(c).abs() < 1e-6).collect();
    sketch.line(edge.into_iter().map(|corner| CENTER + *corner));

    let radius = HORIZON - 5.0;
    sketch.ink = WHITE[1];
    sketch.circle(CENTER, radius);
    sketch.ink = WHITE[0];
    let mark = [(0.8, -0.1), (1.0, 0.0), (0.8, 0.1)].map(|(part, aside)| {
        let (sin, cos) = (angles.bank + aside).sin_cos();
        CENTER + part * radius * DVec2::new(sin, -cos)
    });
    sketch.outline(mark);
    for hour in 0..12 {
        let place = DVec2::from_angle(f64::from(hour) * 30f64.to_radians());
        square(sketch, CENTER + place * (HORIZON - 3.0), 1.5);
    }

    // A step every five degrees, and a longer one with a number every ten.
    let nearest = (pitch / 5.0).round() as i32;
    for step in nearest - 5..=nearest + 5 {
        let middle = up * (f64::from(step) * 5.0 - pitch) * scale;
        let is_long = step % 2 == 0;
        let half = HORIZON / 4.0 * if is_long { 1.0 } else { 0.56 };
        if step == 0 || middle.length() > HORIZON - CELL.y {
            continue;
        }
        sketch.ink = WHITE[0];
        sketch.line([-1.0, 1.0].map(|side| CENTER + middle + side * half * along));
        if is_long {
            let ten = (step / 2).abs();
            let label = format!("{}", 10 * if ten > 9 { 18 - ten } else { ten });
            for side in [-1.6, 1.6] {
                let place = CENTER + middle + side * HORIZON / 4.0 * along;
                text(sketch, place, Align::Middle, SMALL, &label);
            }
        }
    }
    // The ship itself.
    for [from, to] in [[-0.75, -0.5], [0.5, 0.75]] {
        let [low, high] =
            [[from * HORIZON, -3.0], [to * HORIZON, 3.0]].map(DVec2::from);
        plate(sketch, CENTER + low, CENTER + high);
    }
    square(sketch, CENTER, 3.0);
}

/// The part of a polygon where a function is not negative.
fn clip(corners: &[DVec2], above: impl Fn(&DVec2) -> f64) -> Vec<DVec2> {
    let next = corners.iter().cycle().skip(1);
    let sides = corners.iter().zip(next);
    let kept = sides.flat_map(|(from, to)| {
        let [begin, end] = [above(from), above(to)];
        let crosses = (begin < 0.0) != (end < 0.0);
        let crossing = crosses.then(|| from.lerp(*to, begin / (begin - end)));
        (begin >= 0.0).then_some(*from).into_iter().chain(crossing)
    });
    kept.collect()
}
// ANCHOR_END: horizon

/// A black area with a white edge.
fn plate(sketch: &mut Sketch, low: DVec2, high: DVec2) {
    let corners = [
        low,
        DVec2::new(high.x, low.y),
        high,
        DVec2::new(low.x, high.y),
    ];
    sketch.ink = BLACK;
    sketch.area(corners);
    sketch.ink = WHITE[0];
    sketch.outline(corners);
}

fn square(sketch: &mut Sketch, middle: DVec2, half: f64) {
    plate(sketch, middle - half, middle + half);
}

/// The compass above the horizon.
fn compass(sketch: &mut Sketch, heading: f64) {
    /// The width of ten degrees. C++: `hdgtick`.
    const TEN: f64 = 14.0;
    const TOP: f64 = CENTER.y - HORIZON - 1.5 * CELL.y - 2.0;
    const BOTTOM: f64 = TOP + 1.5 * CELL.y;
    let [left, right] = [CENTER.x - HORIZON, CENTER.x + HORIZON];
    sketch.ink = TAPE;
    sketch.area([
        DVec2::new(left, TOP),
        DVec2::new(right, TOP),
        DVec2::new(right, BOTTOM),
        DVec2::new(left, BOTTOM),
    ]);
    let degrees = heading.to_degrees();
    let first = (degrees / 2.0).floor() as i32;
    sketch.ink = WHITE[0];
    // A mark every two degrees, a longer one every ten, and a name every thirty.
    for mark in first - 20..=first + 20 {
        let x = CENTER.x + (f64::from(mark) * 2.0 - degrees) * TEN / 10.0;
        if (x - CENTER.x).abs() < HORIZON {
            let height = if mark % 5 == 0 { 0.5 } else { 0.25 } * CELL.y;
            sketch.line([BOTTOM - height, BOTTOM].map(|y| DVec2::new(x, y)));
        }
        // Not over the edge, and not behind the window with the exact heading.
        let away = (x - CENTER.x).abs();
        if mark % 15 == 0 && (3.5 * CELL.x..HORIZON - 1.5 * CELL.x).contains(&away) {
            let angle = (mark * 2).rem_euclid(360);
            let name = match angle {
                0 => "N".to_owned(),
                90 => "E".to_owned(),
                180 => "S".to_owned(),
                270 => "W".to_owned(),
                other => format!("{other:03}"),
            };
            let place = DVec2::new(x, TOP + 0.5 * CELL.y);
            text(sketch, place, Align::Middle, 1.0, &name);
        }
    }
    let low = DVec2::new(CENTER.x - 2.0 * CELL.x, TOP - CELL.y + 4.0);
    let high = DVec2::new(CENTER.x + 2.0 * CELL.x, TOP + 4.0);
    plate(sketch, low, high);
    sketch.line([high.y, TOP + 1.5 * CELL.y].map(|y| DVec2::new(CENTER.x, y)));
    sketch.ink = GREEN[0];
    let whole = (degrees + 0.5).rem_euclid(360.0).floor();
    let middle = (low + high) / 2.0;
    text(sketch, middle, Align::Middle, 1.0, &format!("{whole:03}"));
}

// ANCHOR: draw
/// Draws the screen. C++: `Instrument_Surface::UpdateDraw`, `UpdateBlt`.
pub fn draw(speed: Speed, facts: &Facts) -> Sketch {
    let mut sketch = page(&format!("Surface: {}", facts.center));
    let around = &facts.around;
    horizon(&mut sketch, around.angles);
    compass(&mut sketch, around.angles.heading);

    // Near the ground, a radar measures the height above it.
    let near = around.height() < 1e4;
    let altitude = if near {
        around.height()
    } else {
        around.altitude
    } / 1e3;
    let altimeter = Tape {
        sides: [167.0, 209.0],
        unit: 1.0,
        label: kilometers,
        size: NUMBERS,
        names: [if near { "ALT-R" } else { "ALT" }, "km"],
        ..TALL
    };
    altimeter.draw(&mut sketch, Some(altitude % 1e5), [1e3, 100.0]);
    for (point, name) in facts.turning_points.iter().zip(["PE", "AP"]) {
        altimeter.note(&mut sketch, altitude, point / 1e3, name);
    }

    let now = facts.speed(speed);
    let [acceleration, vertical] = facts.accelerations;
    let speed_tape = Tape {
        sides: [7.0, 49.0],
        to_the_right: true,
        unit: 100.0,
        label: hundreds,
        size: NUMBERS,
        names: [speed.name(), "m/s"],
        ..TALL
    };
    let vertical_speed = Tape {
        sides: [214.0, 249.0],
        unit: 10.0,
        label: tens,
        names: ["VS", "m/s"],
        ..TALL
    };
    let accelerometer = Tape {
        sides: [7.0, 42.0],
        to_the_right: true,
        names: ["ACC", "m/s²"],
        ..SHORT
    };
    let climb = Tape {
        sides: [214.0, 249.0],
        names: ["VACC", "m/s²"],
        ..SHORT
    };
    let attack = Tape {
        sides: [181.0, 209.0],
        label: degrees,
        names: ["AOA", "deg"],
        ..SHORT
    };
    let angle = around.stream.shown_angle_of_attack().to_degrees();
    speed_tape.draw(&mut sketch, now.filter(|speed| *speed < 1e6), [100.0, 10.0]);
    vertical_speed.draw(&mut sketch, Some(around.velocity.y), [100.0, 10.0]);
    accelerometer.draw(&mut sketch, now.map(|_| acceleration), [100.0, 10.0]);
    climb.draw(&mut sketch, Some(vertical), [100.0, 10.0]);
    attack.draw(&mut sketch, Some(angle), [10.0, -1.0]);
    numbers(&mut sketch, around);
    sketch
}
// ANCHOR_END: draw

/// The angles below the horizon, the state of the air, and the place.
fn numbers(sketch: &mut Sketch, around: &Surroundings) {
    const TOP: f64 = CENTER.y + HORIZON;
    let mut write = |ink: Ink, x: f64, row: f64, words: &str| {
        sketch.ink = ink;
        let place = DVec2::new(x, TOP + (row + 0.5) * CELL.y);
        text(sketch, place, Align::Begin, SMALL, words);
    };
    let Leveled { pitch, bank, .. } = around.angles;
    let side = if bank >= 0.0 { 'L' } else { 'R' };
    write(
        GREEN[0],
        54.0,
        0.0,
        &format!("PTCH {:+03.0}°", pitch.to_degrees()),
    );
    let bank = bank.to_degrees().abs();
    write(GREEN[0], 113.0, 0.0, &format!("BNK {bank:03.0}°{side}"));

    let [left, right] = [51.0, 107.0];
    let headings = [
        (left, 1.2, "ATM DATA"),
        (left, 2.2, "OAT"),
        (left, 3.2, "M"),
        (right, 1.2, "DNS"),
        (right, 2.2, "STP"),
        (right, 3.2, "DNP"),
        (left, 5.0, "EQU POS"),
        (right, 5.0, "RATE"),
    ];
    for (x, row, words) in headings {
        write(WHITE[1], x, row, words);
    }
    let is_there = |value: String| match around.air {
        Some(air) if air.density >= 1e-7 => value,
        _ => "N/A".to_owned(),
    };
    let air = around.air.unwrap_or_default();
    let stream = around.stream;
    write(
        GREEN[0],
        left + 22.0,
        2.2,
        &is_there(format!("{:03.0}K", air.temperature)),
    );
    write(
        GREEN[0],
        left + 22.0,
        3.2,
        &is_there(format!("{:.2}", stream.mach)),
    );
    write(GREEN[0], right + 22.0, 1.2, &format!("{:.3}", air.density));
    let pressures = [(2.2, air.pressure), (3.2, stream.dynamic_pressure())];
    for (row, pressure) in pressures {
        write(
            GREEN[0],
            right + 22.0,
            row,
            &format!("{}Pa", Distance(pressure)),
        );
    }
    let place = around.place;
    let around_axis = place.radius * place.latitude.cos();
    let rates = [
        around.velocity.x / around_axis,
        around.velocity.z / place.radius,
    ];
    let angles = [place.longitude, place.latitude];
    let rows = angles.into_iter().zip(rates).zip([["E", "W"], ["N", "S"]]);
    for (((angle, rate), [plus, minus]), row) in rows.zip([6.0, 7.0]) {
        let letter = |value: f64| if value >= 0.0 { plus } else { minus };
        let [angle, rate] = [angle, rate].map(f64::to_degrees);
        let place = format!("{:07.3}°{}", angle.abs(), letter(angle));
        write(GREEN[0], left, row, &place);
        let rate = format!("{:.4}°/s {}", rate.abs(), letter(rate));
        write(GREEN[0], right, row, &rate);
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec3;

    use super::*;
    use crate::aerodynamics::Stream;
    use crate::atmosphere::{Air, Model, US_STANDARD_1976};
    use crate::frames::Place;
    use crate::mfd::SIDE;
    use crate::sketch::Mark;
    use crate::surroundings::Ground;

    const AIR: Atmosphere = Atmosphere {
        gas_constant: 287.05,
        gamma: 1.4,
        limit: 86e3,
        model: Model::Layered(US_STANDARD_1976),
    };

    fn flight(altitude: f64, speed: f64) -> Surroundings {
        let air = US_STANDARD_1976.at(altitude);
        let sound = AIR.speed_of_sound(&air);
        Surroundings {
            place: Place {
                longitude: -1.4,
                latitude: 0.5,
                radius: 6.371e6 + altitude,
            },
            altitude,
            ground: Ground::default(),
            angles: Leveled {
                heading: 1.0,
                pitch: 0.1,
                bank: -0.3,
            },
            velocity: DVec3::new(0.8, 0.0, 0.6) * speed,
            air: Some(air),
            stream: Stream {
                velocity: DVec3::Z * speed,
                density: air.density,
                mach: speed / sound,
            },
        }
    }

    // ANCHOR: test_indicated
    #[test]
    fn an_indicated_speed_is_the_same_only_on_the_ground() {
        // At sea level the instrument is right.
        let low = indicated(&flight(0.0, 100.0), &AIR).expect("air");
        assert!((low - 100.0).abs() < 1e-3, "{low}");
        // An airliner at 11 km with 250 m/s has Mach 0.85. Its dynamic pressure is that
        // of 136 m/s near the ground, and fast air is squeezed, by 1 + M²/4 + M⁴/40.
        let squeezed = |mach: f64| 1.0 + mach.powi(2) / 4.0 + mach.powi(4) / 40.0;
        let high = indicated(&flight(11e3, 250.0), &AIR).expect("air");
        let pressure = 0.3648 * 250f64.powi(2) * squeezed(250.0 / 295.1);
        let on_the_ground = 1.225 * high.powi(2) * squeezed(high / 340.3);
        assert!((on_the_ground / pressure - 1.0).abs() < 2e-3, "{high}");
        assert!(indicated(&flight(85e3, 250.0), &AIR).is_some());
        let mut vacuum = flight(0.0, 1.0);
        vacuum.air = Some(Air::default());
        assert_eq!(indicated(&vacuum, &AIR), None);
    }
    // ANCHOR_END: test_indicated

    #[test]
    fn the_sky_is_above_and_the_screen_is_large_enough() {
        for (bank, pitch) in [(0.0, 0.0), (0.7, 0.4), (3.0, -0.2), (-1.6, 1.2)] {
            let mut around = flight(5e3, 200.0);
            around.angles = Leveled {
                bank,
                pitch,
                heading: 6.2,
            };
            let facts = Facts {
                center: "Earth",
                around,
                atmosphere: Some(&AIR),
                orbital_speed: 600.0,
                turning_points: [-6e6, 6e3],
                accelerations: [-0.3, 12.0],
            };
            let sketch = draw(Speed::Indicated, &facts);
            for (_, stroke) in sketch.strokes() {
                for point in stroke {
                    let is_inside = point.cmpge(DVec2::ZERO).all()
                        && point.cmple(DVec2::splat(SIDE)).all();
                    assert!(is_inside, "{point}");
                }
            }
            let sky = sketch.marks().find_map(|(ink, mark)| match mark {
                Mark::Area(corners) if ink == SKY => Some(corners.clone()),
                _ => None,
            });
            let sky = sky.expect("a sky");
            let up = DVec2::new(f64::sin(bank), -f64::cos(bank));
            let is_high = |corner: &DVec2| {
                let height = (*corner - CENTER).dot(up) / (HORIZON / 30.0);
                height + pitch.to_degrees() > -1e-9
            };
            assert!(sky.iter().all(is_high));
        }
    }
}
