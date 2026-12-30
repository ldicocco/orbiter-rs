//! Tapes that slide behind a window, with a number for each of their marks, and with wheels
//! for the thousands.
//!
//! Port of: Src/Vessel/DeltaGlider/InstrVs.cpp, Src/Vessel/ShuttleA/InstrVs.cpp

use glam::{DVec2, DVec3};

use super::Dials;
use crate::mesh::Corner;

/// The marks on a tape that come into the window.
const MARKS: usize = 8;

// ANCHOR: scale
/// The place on a tape for a value, in marks from its zero. Near zero the tape has a
/// middle; far from it, the same piece comes again and again.
pub(super) fn on_tape(marks: f64) -> f64 {
    if marks.abs() <= 4.0 {
        marks
    } else {
        marks - marks.floor() + 5f64.copysign(marks)
    }
}

/// How a tape writes the numbers beside its marks. All sizes are pixels of its picture. The
/// original paints the numbers on this picture. Here each digit has four corners.
pub(super) struct Numbers {
    /// The size of the whole picture.
    pub picture: DVec2,
    /// How much of the width of the tape the window shows.
    pub width: f64,
    /// Where the first digit is on the tape.
    pub left: f64,
    /// How far the first digit is from the left edge of the picture.
    pub digits: f64,
    /// The upper edges of the digit 0 on the picture, for numbers above and below zero.
    pub zeros: [f64; 2],
    /// The number at a mark.
    pub text: fn(f64) -> String,
}
// ANCHOR_END: scale

/// Half of what a window shows, in pixels, and the distance of two marks.
const HALF: f64 = 50.0;
const MARK: f64 = 15.0;

impl Numbers {
    /// The corners for a tape whose numbers have so many digits.
    pub const fn corners(digits: usize) -> usize {
        4 * MARKS * digits
    }

    /// Writes the numbers in front of a tape with four corners, which stands at `marks`.
    pub fn write<const CORNERS: usize>(
        &self,
        marks: f64,
        tape: &[Corner],
        added: &mut [Corner],
    ) {
        /// How far the digits are in front of the tape. In a room this is a third of a
        /// millimeter, and on a flat panel it does not matter.
        const FRONT: f64 = 3e-4;
        /// The size of a digit.
        const DIGIT: DVec2 = DVec2::new(6.0, 8.0);
        let lowest = marks.floor() - 3.0;
        let is_centered = marks.abs() <= 4.0;
        // A place in the window, in pixels of the tape from its left edge and from its
        // middle.
        let place = |x: f64, y: f64| {
            let [left, right] = [0, 1].map(|side| {
                let [above, below] = [tape[side].place, tape[side + 2].place];
                above.lerp(below, (y + HALF) / (2.0 * HALF))
            });
            left.lerp(right, x / self.width) + FRONT * tape[0].normal
        };
        added.fill(Corner::default());
        let (rows, _) = added.as_chunks_mut::<CORNERS>();
        for (row, corners) in rows.iter_mut().enumerate() {
            let mark = lowest + row as f64;
            if is_centered && mark == 0.0 {
                continue;
            }
            let top = -MARK * (mark - marks) - 5.0;
            let edges = [top, top + DIGIT.y].map(|y| y.clamp(-HALF, HALF));
            let text = (self.text)(mark.abs());
            // The digits for numbers below zero have another color.
            let first = self.zeros[usize::from(mark < 0.0)];
            let digits = text.chars().filter_map(|sign| sign.to_digit(10));
            let squares = corners.as_chunks_mut::<4>().0;
            for (column, (digit, corners)) in digits.zip(squares).enumerate() {
                let x = self.left + DIGIT.x * column as f64;
                let above = first + DIGIT.y * f64::from(digit) - top;
                let sides = [[x, self.digits], [x + DIGIT.x, self.digits + DIGIT.x]];
                let ends = edges.into_iter().flat_map(|y| sides.map(|side| (y, side)));
                for (corner, (y, [x, across])) in corners.iter_mut().zip(ends) {
                    corner.place = place(x, y);
                    corner.normal = tape[0].normal;
                    corner.picture = DVec2::new(across, above + y) / self.picture;
                }
            }
        }
    }
}

// ANCHOR: strip
/// What a tape with wheels shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strip {
    /// The speed over the ground: a mark for ten meters per second.
    Speed,
    /// The altitude: a mark for a kilometer. Two marks beside the tape show the highest and
    /// the lowest place of the orbit.
    Altitude,
    /// The rate of climb: a mark for ten meters per second. Two marks beside the tape show
    /// the fastest climb and the fastest descent in the orbit.
    Climb,
}

impl Strip {
    /// The size of the picture that these tapes share, in pixels.
    pub const PICTURE: DVec2 = DVec2::splat(512.0);

    /// How many wheels there are for the digits that do not fit on the tape.
    pub fn wheels(self) -> usize {
        match self {
            Self::Speed | Self::Altitude => 3,
            Self::Climb => 2,
        }
    }

    /// Its corners in the mesh: four for the tape and for each wheel, three for each
    /// mark at its side.
    pub fn corners(self) -> usize {
        4 + 4 * self.wheels() + 6
    }

    /// The corners for its numbers.
    pub fn added(self) -> usize {
        Numbers::corners(3)
    }

    /// The value in marks, and what the two marks at the side show.
    /// C++: `InstrSpd::Redraw2D`, `InstrAlt::Redraw2D`, `InstrVS::Redraw2D`.
    pub(super) fn show(
        self,
        dials: &Dials,
        corners: &mut [Corner],
        added: &mut [Corner],
    ) {
        let [marks, high, low] = match self {
            // DIVERGES: the original has marks beside the tape for the speed, too, but
            // nothing moves them.
            Self::Speed => {
                [dials.ground_speed / 10.0, f64::INFINITY, f64::NEG_INFINITY]
            }
            Self::Altitude => {
                let [low, high] = dials.apsides.unwrap_or([f64::INFINITY; 2]);
                [dials.altitude, high, low].map(|height| height / 1e3)
            }
            Self::Climb => {
                let most = dials.most_climb.unwrap_or(f64::INFINITY);
                [dials.climb, most, -most].map(|speed| speed / 10.0)
            }
        };
        let middle = 242.0 - MARK * on_tape(marks);
        let (tape, rest) = corners.split_at_mut(4);
        for (corner, side) in tape.iter_mut().zip([-HALF, -HALF, HALF, HALF]) {
            corner.picture.y = (middle + side) / Self::PICTURE.y;
        }
        let (wheels, sides) = rest.split_at_mut(4 * self.wheels());
        // How many marks the first wheel needs for a digit.
        let mut unit = match self {
            Self::Speed => 1e4,
            Self::Altitude => 1e5,
            Self::Climb => 1e3,
        };
        for wheel in wheels.as_chunks_mut::<4>().0 {
            turn(wheel, marks.abs() / unit, unit);
            unit /= 10.0;
        }
        for (mark, value) in sides.as_chunks_mut::<3>().0.iter_mut().zip([high, low]) {
            let away = value - marks;
            // A mark that is far away hides behind the panel.
            let up = if away.abs() < 4.0 {
                away * MARK * 0.96
            } else {
                -60.0
            };
            for corner in mark {
                corner.place -= up * DVec3::Y;
            }
        }
        let numbers = Numbers {
            picture: Self::PICTURE,
            width: 32.0,
            left: 2.0,
            digits: 103.0,
            zeros: [247.0, 335.0],
            text: match self {
                Self::Altitude => |mark| format!("{:03.0}", mark % 1000.0),
                _ => |mark| format!("{:03.0}", mark % 100.0 * 10.0),
            },
        };
        numbers.write::<{ 4 * 3 }>(marks, tape, added);
    }
}
// ANCHOR_END: strip

// ANCHOR: wheel
/// Turns a wheel to a digit. It turns to the next one while the tape passes the last
/// half of a mark before it and the first half after it. A digit needs `unit` marks.
fn turn(wheel: &mut [Corner; 4], turns: f64, unit: f64) {
    /// The height of a digit on the picture, and that of the window.
    const DIGIT: f64 = 15.0;
    const WINDOW: f64 = 17.0;
    let digit = turns.floor() % 10.0;
    let part = turns.fract() * unit;
    let shift = match part {
        // At zero, the wheel stands still: there is no digit before.
        _ if turns < 0.5 => 0.0,
        part if part < 0.5 => 0.5 - part,
        part if part > unit - 0.5 => unit - 0.5 - part,
        _ => 0.0,
    };
    let top = 401.0 + DIGIT * (shift - digit);
    for (corner, y) in wheel.iter_mut().zip([0.0, 0.0, WINDOW, WINDOW]) {
        corner.picture.y = (top + y) / Strip::PICTURE.y;
    }
}
// ANCHOR_END: wheel
