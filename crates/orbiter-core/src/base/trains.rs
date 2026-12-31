//! Trains between two buildings of a base: their rails, their cabins, and where the
//! cabins are.
//!
//! Port of: Src/Orbiter/Baseobj.cpp

use glam::{DAffine3, DMat3, DVec2, DVec3, dvec2, dvec3};

use super::shapes::{Land, Part, corner};
use super::{Fields, Skin};
use crate::config::Mistake;

// ANCHOR: train
/// A railway with one or two cabins that go to and fro.
#[derive(Clone, Debug, PartialEq)]
pub struct Train {
    /// Its two ends, in meters. The ground has the height 0.
    pub ends: [DVec3; 2],
    /// How it is built.
    pub rail: Rail,
    /// Its highest speed, in meters per second.
    pub top_speed: f64,
    /// How far from the ends the cabins are slower, in meters.
    pub slow_zone: f64,
    /// The picture of the rail and of the cabins.
    pub skin: Option<Skin>,
    /// Whether a ship can hit the rail.
    pub is_solid: bool,
}

/// The rail of a train.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rail {
    /// `TRAIN1`: a beam on the ground, with a cabin on top of it.
    Ground,
    /// `TRAIN2`: a rail on posts of this height in meters, with two cabins below it.
    Hanging(f64),
}
// ANCHOR_END: train

/// A line from one end of a railway to the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    /// From its axes to those of the base: z along the rail, x to its right side.
    pub axes: DAffine3,
    /// Its length, in meters.
    pub length: f64,
}

/// The cabins stop this far from the ends, in meters. C++: `minpos`.
const STOP: f64 = 10.0;

impl Train {
    pub(super) fn monorail(fields: &Fields) -> Result<Self, Mistake> {
        Self::read(fields, Rail::Ground)
    }

    pub(super) fn suspended(fields: &Fields) -> Result<Self, Mistake> {
        let height = fields.number("HEIGHT")?.unwrap_or(11.0);
        Self::read(fields, Rail::Hanging(height))
    }

    fn read(fields: &Fields, rail: Rail) -> Result<Self, Mistake> {
        Ok(Self {
            ends: fields.ends()?,
            rail,
            top_speed: fields.number("MAXSPEED")?.unwrap_or(30.0),
            slow_zone: fields.number("SLOWZONE")?.unwrap_or(100.0),
            skin: fields.skin("TEX"),
            // DIVERGES: the original does not read this word here, although the monorail of
            // Brighton Beach has it.
            is_solid: fields.last("COLLISION").is_some(),
        })
    }

    // ANCHOR: way
    /// How far a cabin is from the first end after some seconds, in meters. It starts
    /// there.
    ///
    /// In the slow zone the speed grows evenly with the distance, from 1 m/s. Then the
    /// distance grows like money with interest, and the time is a logarithm.
    // DIVERGES: the original adds up the way step by step. Here it is a formula, which
    // is the same for every length of the step.
    pub fn distance(&self, length: f64, time: f64) -> f64 {
        let way = (length - 2.0 * STOP).max(0.0);
        let growth = (self.top_speed - 1.0) / (self.slow_zone - STOP);
        let slow = (self.slow_zone - STOP).min(way / 2.0);
        if slow <= 0.0 || growth <= 0.0 {
            return STOP;
        }
        let top_speed = 1.0 + growth * slow;
        let slow_time = top_speed.ln() / growth;
        let one_way = 2.0 * slow_time + (way - 2.0 * slow) / top_speed;

        // The way back is the way there, seen in a mirror. So are its two halves.
        let time = time.rem_euclid(2.0 * one_way);
        let time = time.min(2.0 * one_way - time);
        let from_stop = |time: f64| {
            if time < slow_time {
                (growth * time).exp_m1() / growth
            } else {
                slow + (time - slow_time) * top_speed
            }
        };
        STOP + if time < one_way / 2.0 {
            from_stop(time)
        } else {
            way - from_stop(one_way - time)
        }
    }
    // ANCHOR_END: way

    /// Where its rail is on this ground.
    pub fn track(&self, land: &Land) -> Track {
        let [start, end] = self.ends.map(|end| end + DVec3::Y * land.lift(end));
        let along = end - start;
        let right = dvec3(along.z, 0.0, -along.x).normalize_or(DVec3::X);
        let forward = along.normalize_or(DVec3::Z);
        let axes = DMat3::from_cols(right, forward.cross(right), forward);
        Track {
            axes: DAffine3::from_mat3_translation(axes, start),
            length: along.length(),
        }
    }

    // ANCHOR: cabins
    /// Where the cabins are after some seconds. A cabin has z along the rail.
    pub fn cabins(&self, track: &Track, time: f64) -> Vec<DAffine3> {
        let &Track { axes, length } = track;
        let at =
            |x, y, distance| axes * DAffine3::from_translation(dvec3(x, y, distance));
        let there = self.distance(length, time);
        match self.rail {
            Rail::Ground => vec![at(0.0, 0.0, there)],
            Rail::Hanging(height) => {
                // The second cabin begins at the other end.
                let y = height - 1.0;
                vec![at(2.5, y, there), at(-2.5, y, length - there)]
            }
        }
    }
    // ANCHOR_END: cabins

    fn empty_part(&self) -> Part {
        Part {
            picture: self.skin.as_ref().map(|skin| skin.picture.clone()),
            ..Part::default()
        }
    }

    /// The triangles of a cabin, in its own axes.
    pub fn cabin(&self) -> Part {
        let shape = match self.rail {
            Rail::Ground => &STANDING,
            Rail::Hanging(_) => &HANGING,
        };
        let mut part = self.empty_part();
        // Over the roof, down the front, below the floor, and up the back again.
        let front = shape.lines.iter().map(|line| (line, 1.0));
        let back = shape.lines.iter().rev().skip(1).map(|line| (line, -1.0));
        part.strip(front.chain(back).map(|(line, end)| {
            [(1.0, 0.75), (-1.0, 0.5)].map(|(side, across)| {
                let [half, y, z, up, forward, along] = *line;
                corner(
                    dvec3(side * half, y, end * z),
                    dvec3(0.0, up, end * forward),
                    dvec2(along, across),
                )
            })
        }));
        for side in [1.0, -1.0] {
            part.strip(shape.sides.iter().map(|&(line, normal, [along, down])| {
                [-1.0, 1.0].map(|end| {
                    let [half, y, z, ..] = shape.lines[line];
                    corner(
                        dvec3(side * half, y, side * end * z),
                        dvec3(side * normal.x, normal.y, 0.0),
                        dvec2(0.5 + end * (0.5 - along), down),
                    )
                })
            }));
        }
        part
    }

    // ANCHOR: rail
    /// The triangles of everything that does not move.
    pub(super) fn rail(&self, land: &Land) -> Part {
        let Track { axes, length } = self.track(land);
        let mut part = self.empty_part();
        let Rail::Hanging(height) = self.rail else {
            let repeats = self.skin.as_ref().map_or(1.0, |skin| skin.repeats.x);
            let lines = [
                (dvec2(-2.5, 0.0), dvec2(-0.707, 0.707), 0.0),
                (dvec2(-1.5, 1.0), DVec2::Y, 0.15),
                (dvec2(1.5, 1.0), DVec2::Y, 0.35),
                (dvec2(2.5, 0.0), dvec2(0.707, 0.707), 0.5),
            ];
            part.strip(lines.map(|(place, normal, across)| {
                [0.0, 1.0].map(|end| {
                    let picture = dvec2(end * repeats, across);
                    corner(place.extend(end * length), normal.extend(0.0), picture)
                })
            }));
            return part.moved(axes);
        };

        // Posts like gates, about every two hundred meters.
        let spans = (length / 200.0).floor() + 1.0;
        let span = length / spans;
        let right = axes.matrix3.x_axis;
        let ahead = right.cross(DVec3::Y);
        for post in 0..=spans as u32 {
            let middle = axes.transform_point3(DVec3::Z * f64::from(post) * span);
            for side in [1.0, -1.0] {
                let outline = [
                    [(-10.0, None, [0.5, 0.25]), (-7.0, Some(4.0), [0.0, 0.25])],
                    [(-5.0, Some(0.0), [0.0, 0.5]), (7.0, Some(4.0), [0.5, 0.25])],
                    [(5.0, Some(0.0), [0.5, 0.5]), (10.0, None, [0.0, 0.5])],
                ];
                part.strip(outline.map(|pair| {
                    pair.map(|(x, above_rail, picture)| {
                        let place = middle + right * side * x;
                        // DIVERGES: the feet reach the ground also where it is not even.
                        // In the original, all posts have the same length.
                        let y = above_rail.map_or_else(
                            || land.lift(place),
                            |above| place.y + height + above,
                        );
                        let picture = DVec2::from_array(picture);
                        corner(place.with_y(y), -ahead * side, picture)
                    })
                }));
            }
        }
        let mut rail = Part::default();
        for start in (0..spans as u32).map(|index| f64::from(index) * span) {
            for side in [1.0, -1.0] {
                rail.strip([(start, 0.0), (start + span, 6.0)].map(|(z, along)| {
                    [(5.0, 0.25), (-5.0, 0.0)].map(|(x, across)| {
                        let place = dvec3(side * x, height, z);
                        corner(place, DVec3::Y * side, dvec2(along, across))
                    })
                }));
            }
        }
        let rail = rail.moved(axes);
        part.add(rail.corners, rail.triangles);
        part
    }
    // ANCHOR_END: rail
}

/// The front half of a cabin.
struct Cabin {
    /// From the middle of the roof to the middle of the floor: half of the width, y, z,
    /// the direction of the light as y and z, and the place along the picture.
    lines: [[f64; 6]; 5],
    /// The lines that touch a side wall, the direction of the light there as x and y, and
    /// the place on the picture.
    sides: [(usize, DVec2, [f64; 2]); 3],
}

const STANDING: Cabin = Cabin {
    lines: [
        [2.0, 4.5, 0.0, 1.0, 0.0, 0.0],
        [2.0, 4.5, 8.0, 1.0, 0.0, 0.34375],
        [3.0, 2.0, 10.0, 0.0, 1.0, 0.516],
        [2.2, 0.5, 9.5, -1.0, 0.0, 0.625],
        [2.2, 0.5, 0.0, -1.0, 0.0, 1.0],
    ],
    sides: [
        (1, dvec2(0.866, 0.5), [0.1, 0.75]),
        (2, DVec2::X, [0.0, 0.9]),
        (3, dvec2(0.866, -0.5), [0.05, 1.0]),
    ],
};

const HANGING: Cabin = Cabin {
    lines: [
        [2.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        [2.0, 0.0, 5.0, 0.707, 0.707, 0.34375],
        [2.0, -2.0, 6.0, 0.0, 1.0, 0.516],
        [2.0, -3.0, 5.5, -0.707, 0.707, 0.625],
        [2.0, -3.0, 0.0, -1.0, 0.0, 1.0],
    ],
    sides: [
        (1, DVec2::X, [0.1, 0.75]),
        (2, DVec2::X, [0.0, 0.9]),
        (3, DVec2::X, [0.05, 1.0]),
    ],
};
