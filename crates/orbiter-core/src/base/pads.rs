//! The three landing pads, and how their numbers are painted.
//!
//! Port of: Src/Orbiter/Baseobj.cpp

use glam::{DVec2, DVec3, dvec2, dvec3};

use super::shapes::{Part, corner};
use super::{Pad, PadForm};
use crate::mesh::Corner;

/// A corner of a flat pad: its place as x and z in meters, and its place on the picture.
type Flat = [f64; 4];

impl Pad {
    // ANCHOR: pad
    /// Its triangles, on a flat ground.
    pub(super) fn part(&self) -> Part {
        let mut part = Part {
            picture: self.picture.clone(),
            lies_flat: true,
            ..Part::default()
        };
        match self.form {
            PadForm::Octagon => {
                part.add(flat(&OCTAGON), OCTAGON_TRIANGLES);
                part.border();
                part.octagon_number(self.number);
            }
            PadForm::Square => {
                part.add(flat(&SQUARE), SQUARE_TRIANGLES);
                part.square_number(self.number);
            }
            PadForm::Target => {
                part.add(flat(&TARGET), TARGET_TRIANGLES);
                part.target_number(self.number);
            }
        }
        for corner in &mut part.corners {
            let place = self.stand.turned(corner.place * self.stand.size.x);
            corner.place = self.stand.place + place;
            // DIVERGES: the original does not turn the light on the border with the pad.
            corner.normal = self.stand.turned(corner.normal);
        }
        part
    }
    // ANCHOR_END: pad
}

fn flat(table: &[Flat]) -> impl Iterator<Item = Corner> {
    table
        .iter()
        .map(|&[x, z, u, v]| corner(dvec3(x, 0.0, z), DVec3::Y, dvec2(u, v)))
}

impl Part {
    /// The border around the octagon. On one side it is open.
    fn border(&mut self) {
        // The corners as x and z, each made of a small and a large number.
        const AROUND: [[DVec2; 2]; 8] = [
            [DVec2::X, DVec2::NEG_Y],
            [DVec2::Y, DVec2::NEG_X],
            [DVec2::Y, DVec2::X],
            [DVec2::X, DVec2::Y],
            [DVec2::NEG_X, DVec2::Y],
            [DVec2::NEG_Y, DVec2::X],
            [DVec2::NEG_Y, DVec2::NEG_X],
            [DVec2::NEG_X, DVec2::NEG_Y],
        ];
        // From the inside over the top to the outside: the two numbers, the height, the
        // direction of the light, and the place on the picture.
        const LINES: [(DVec2, f64, f64, f64); 3] = [
            (dvec2(16.57, 40.0), 0.0, -1.0, 0.9375),
            (dvec2(16.951, 40.924), 1.0, 0.0, 1.0),
            (dvec2(17.334, 41.848), 0.0, 1.0, 0.9375),
        ];
        let at = |line: usize, index: usize| {
            let (numbers, height, outwards, across) = LINES[line];
            let [x, z] = AROUND[index].map(|which| which.dot(numbers));
            let place = dvec3(x, 0.0, z);
            corner(
                place + DVec3::Y * height,
                (place.normalize() * outwards + DVec3::Y).normalize(),
                dvec2(across, if index % 2 == 0 { 1.0 } else { 0.5 }),
            )
        };
        for line in [0, 1] {
            let pairs = (0..AROUND.len())
                .map(|index| [line + 1, line].map(|line| at(line, index)));
            self.strip(pairs);
        }
        self.fan([0, 1, 2].map(|line| at(line, 0)));
        self.fan([0, 2, 1].map(|line| at(line, 7)));
    }

    /// Puts parts of the picture on some corners.
    fn paint(&mut self, places: impl IntoIterator<Item = (usize, DVec2)>) {
        for (corner, place) in places {
            self.corners[corner].picture = place;
        }
    }

    // ANCHOR: number
    /// The digits are in two rows of the picture: 0 to 4, and 5 to 9.
    fn octagon_number(&mut self, number: usize) {
        let digit = dvec2(
            (number % 5) as f64 * 0.1875,
            (number / 5) as f64 * 0.25 + 0.5,
        );
        let corners = [[1.0, 1.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0]];
        self.paint(
            (16..).zip(corners.map(|[x, y]| digit + dvec2(x * 0.1875, y * 0.25))),
        );
    }

    /// Two digits, painted twice, for ships from both sides.
    fn square_number(&mut self, number: usize) {
        for (first, digit) in [(12, number % 10), (16, number / 10)] {
            let digit = dvec2(
                (digit % 5) as f64 * 0.1875,
                (digit / 5) as f64 * 0.21875 + 0.5035,
            );
            let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            let corners = corners.map(|[x, y]| digit + dvec2(x * 0.1875, y * 0.21175));
            for first in [first, first + 8] {
                self.paint((first..).zip(corners));
            }
        }
    }

    /// Two digits again. On this picture, 1 to 5 lie in a row, 6 to 9 in a column, and
    /// 0 has a place of its own.
    fn target_number(&mut self, number: usize) {
        for (first, digit) in [(21, number / 10 % 10), (25, number % 10)] {
            let along = |digit: usize| (digit as f64 - 1.0) * 0.1875;
            let row = |left: f64, bottom: f64| {
                let top = bottom - 0.2343;
                [[0.0, bottom], [1.0, bottom], [0.0, top], [1.0, top]]
                    .map(|[x, y]| dvec2(left + x * 0.1875, y))
            };
            let corners = match digit {
                0 => row(0.0, 0.2925),
                1..=5 => row(along(digit), 0.9957),
                _ => {
                    let top = along(digit - 5);
                    [[0.9957, 1.0], [0.9957, 0.0], [0.7613, 1.0], [0.7613, 0.0]]
                        .map(|[x, y]| dvec2(x, top + y * 0.1875))
                }
            };
            for first in [first, first + 8] {
                self.paint((first..).zip(corners));
            }
        }
    }
    // ANCHOR_END: number
}

/// `LPAD1` without its border. The corners of the octagon are nearly at 1/√2.
#[expect(clippy::approx_constant, reason = "the numbers of the original")]
const OCTAGON: [Flat; 20] = [
    [7.5, 0.0, 0.59375, 0.5],
    [7.5, 10.0, 0.59375, 0.375],
    [-7.5, 10.0, 0.40625, 0.375],
    [-7.5, 0.0, 0.40625, 0.5],
    [-7.5, -10.0, 0.40625, 0.375],
    [7.5, -10.0, 0.59375, 0.375],
    [40.0, 0.0, 1.0, 0.5],
    [40.0, 16.57, 1.0, 0.29289],
    [16.57, 40.0, 0.70711, 0.0],
    [-16.57, 40.0, 0.29289, 0.0],
    [-40.0, 16.57, 0.0, 0.29289],
    [-40.0, 0.0, 0.0, 0.5],
    [-40.0, -16.57, 0.0, 0.29289],
    [-16.57, -40.0, 0.29289, 0.0],
    [16.57, -40.0, 0.70711, 0.0],
    [40.0, -16.57, 1.0, 0.29289],
    [7.5, -10.0, 0.0, 0.0],
    [7.5, 10.0, 0.0, 0.0],
    [-7.5, 10.0, 0.0, 0.0],
    [-7.5, -10.0, 0.0, 0.0],
];

const OCTAGON_TRIANGLES: [[u16; 3]; 18] = [
    [0, 1, 6],
    [1, 7, 6],
    [1, 8, 7],
    [1, 9, 8],
    [1, 2, 9],
    [2, 10, 9],
    [2, 11, 10],
    [2, 3, 11],
    [3, 4, 11],
    [4, 12, 11],
    [4, 13, 12],
    [4, 14, 13],
    [4, 5, 14],
    [5, 15, 14],
    [5, 6, 15],
    [5, 0, 6],
    [16, 19, 17],
    [18, 17, 19],
];

/// `LPAD2`.
const SQUARE: [Flat; 28] = [
    [-15.0, 0.0, 0.3125, 0.4965],
    [-40.0, 0.0, 0.0, 0.4965],
    [-15.0, 17.5, 0.3125, 0.28125],
    [-40.0, 40.0, 0.0, 0.0],
    [15.0, 17.5, 0.6875, 0.28125],
    [40.0, 40.0, 1.0, 0.0],
    [15.0, 0.0, 0.6875, 0.4965],
    [40.0, 0.0, 1.0, 0.4965],
    [15.0, -17.5, 0.6875, 0.28125],
    [40.0, -40.0, 1.0, 0.0],
    [-15.0, -17.5, 0.3125, 0.28125],
    [-40.0, -40.0, 0.0, 0.0],
    [0.0, 0.0, 0.1875, 0.71875],
    [-15.0, 0.0, 0.0, 0.71875],
    [-15.0, 17.5, 0.0, 0.5],
    [0.0, 17.5, 0.1875, 0.5],
    [15.0, 0.0, 0.1875, 0.71875],
    [0.0, 0.0, 0.0, 0.71875],
    [0.0, 17.5, 0.0, 0.5],
    [15.0, 17.5, 0.1875, 0.5],
    [0.0, 0.0, 0.1875, 0.71875],
    [15.0, 0.0, 0.0, 0.71875],
    [15.0, -17.5, 0.0, 0.5],
    [0.0, -17.5, 0.1875, 0.5],
    [-15.0, 0.0, 0.1875, 0.71875],
    [0.0, 0.0, 0.0, 0.71875],
    [0.0, -17.5, 0.0, 0.5],
    [-15.0, -17.5, 0.1875, 0.5],
];

const SQUARE_TRIANGLES: [[u16; 3]; 20] = [
    [0, 1, 2],
    [2, 1, 3],
    [2, 3, 5],
    [5, 4, 2],
    [4, 5, 7],
    [7, 6, 4],
    [6, 7, 8],
    [8, 7, 9],
    [9, 11, 8],
    [8, 11, 10],
    [10, 11, 1],
    [1, 0, 10],
    [12, 13, 15],
    [14, 15, 13],
    [16, 17, 19],
    [18, 19, 17],
    [20, 21, 23],
    [22, 23, 21],
    [24, 25, 27],
    [26, 27, 25],
];

/// `LPAD2A`.
const TARGET: [Flat; 37] = [
    [-40.0, -40.0, 0.75, 0.75],
    [0.0, -40.0, 0.0035, 0.75],
    [40.0, -40.0, 0.75, 0.75],
    [-40.0, 0.0, 0.75, 0.0035],
    [0.0, 0.0, 0.0035, 0.0035],
    [40.0, 0.0, 0.75, 0.0035],
    [-40.0, 40.0, 0.75, 0.75],
    [0.0, 40.0, 0.0035, 0.75],
    [40.0, 40.0, 0.75, 0.75],
    [-10.0, -15.417, 0.1875, 0.289],
    [0.0, -15.417, 0.0035, 0.289],
    [10.0, -15.417, 0.1875, 0.289],
    [-10.0, -2.917, 0.1875, 0.0547],
    [0.0, -2.917, 0.0035, 0.0547],
    [10.0, -2.917, 0.1875, 0.0547],
    [-10.0, 2.917, 0.1875, 0.0547],
    [0.0, 2.917, 0.0035, 0.0547],
    [10.0, 2.917, 0.1875, 0.0547],
    [-10.0, 15.417, 0.1875, 0.289],
    [0.0, 15.417, 0.0035, 0.289],
    [10.0, 15.417, 0.1875, 0.289],
    [-10.0, -15.417, 0.1875, 0.289],
    [0.0, -15.417, 0.375, 0.289],
    [-10.0, -2.917, 0.1875, 0.0547],
    [0.0, -2.917, 0.375, 0.0547],
    [0.0, -15.417, 0.1875, 0.289],
    [10.0, -15.417, 0.375, 0.289],
    [0.0, -2.917, 0.1875, 0.0547],
    [10.0, -2.917, 0.375, 0.0547],
    [10.0, 15.417, 0.1875, 0.289],
    [0.0, 15.417, 0.375, 0.289],
    [10.0, 2.917, 0.1875, 0.0547],
    [0.0, 2.917, 0.375, 0.0547],
    [0.0, 15.417, 0.1875, 0.289],
    [-10.0, 15.417, 0.375, 0.289],
    [0.0, 2.917, 0.1875, 0.0547],
    [-10.0, 2.917, 0.375, 0.0547],
];

const TARGET_TRIANGLES: [[u16; 3]; 32] = [
    [4, 13, 12],
    [3, 4, 12],
    [3, 12, 9],
    [0, 3, 9],
    [0, 9, 1],
    [1, 9, 10],
    [4, 14, 13],
    [5, 14, 4],
    [5, 11, 14],
    [2, 11, 5],
    [1, 11, 2],
    [1, 10, 11],
    [4, 15, 16],
    [3, 15, 4],
    [3, 18, 15],
    [6, 18, 3],
    [6, 7, 18],
    [18, 7, 19],
    [4, 16, 17],
    [4, 17, 5],
    [5, 17, 20],
    [5, 20, 8],
    [8, 20, 7],
    [7, 20, 19],
    [21, 23, 22],
    [24, 22, 23],
    [25, 27, 26],
    [28, 26, 27],
    [29, 31, 30],
    [32, 30, 31],
    [33, 35, 34],
    [36, 34, 35],
];
