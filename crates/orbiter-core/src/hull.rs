//! What another ship can hit: the shape of a ship, cut into convex pieces.
//!
//! Port of: Src/Orbiter/Vessel.cpp
//! Not ported: the pieces around a docking port, which the original cuts once more

use std::collections::{BTreeMap, BTreeSet};

use glam::{DQuat, DVec3};

use crate::animation::Animations;
use crate::collision::{Convex, Hit, Overlap};
use crate::files::Installation;
use crate::mesh::{MeshGroup, Model};
use crate::vessel::Design;

/// Points that are nearer than this are the same, in meters.
const SAME: f64 = 0.02;

/// A place in steps of [`SAME`].
fn key(place: DVec3) -> [i64; 3] {
    let step = |x: f64| (x / SAME + 0.5).floor() as i64;
    place.to_array().map(step)
}

// ANCHOR: hull
/// A connected part of a mesh. Whoever hits it finds it convex.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// The number of the mesh, and of the group in it that moves the piece.
    pub group: [usize; 2],
    /// Its corners, in the axes of the ship.
    pub points: Vec<DVec3>,
}

/// The whole shape. C++: `m_hullCacheStatic`, `m_hullGroupSlices`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hull {
    /// All pieces.
    pub pieces: Vec<Piece>,
}

impl Hull {
    /// Reads the meshes of a ship. A mesh that is not there cannot be hit.
    /// C++: `Vessel::RebuildHullCache`.
    pub fn read(orbiter: &Installation, design: &Design) -> Self {
        let meshes = design.meshes.iter().enumerate();
        let pieces = meshes.flat_map(|(number, (name, offset))| {
            let model = Model::load(orbiter, name).unwrap_or_default();
            pieces_of(number, &model, *offset)
        });
        Self {
            pieces: pieces.collect(),
        }
    }

    /// How far it reaches from the center, in meters.
    pub fn reach(&self) -> f64 {
        let points = self.pieces.iter().flat_map(|piece| &piece.points);
        points.map(|point| point.length()).fold(0.0, f64::max)
    }
}

/// The pieces of a mesh whose origin is at `offset`.
pub fn pieces_of(mesh: usize, model: &Model, offset: DVec3) -> Vec<Piece> {
    let groups = model.groups.iter().enumerate();
    let pieces = groups.flat_map(|(number, group)| {
        connected(group).into_iter().map(move |mut points| {
            points.iter_mut().for_each(|point| *point += offset);
            Piece {
                group: [mesh, number],
                points,
            }
        })
    });
    pieces.collect()
}
// ANCHOR_END: hull

// ANCHOR: connected
/// The corners of all parts of a group that hang together.
fn connected(group: &MeshGroup) -> Vec<Vec<DVec3>> {
    // Two corners at the same place are one, even if they have different pictures.
    let mut places = BTreeMap::new();
    let corners: Vec<usize> = group
        .corners
        .iter()
        .map(|corner| {
            let next = places.len();
            *places.entry(key(corner.place)).or_insert(next)
        })
        .collect();

    // Every place names another one of its part, or itself if it speaks for the part.
    let mut leaders: Vec<usize> = (0..places.len()).collect();
    fn leader(leaders: &mut [usize], mut place: usize) -> usize {
        while leaders[place] != place {
            leaders[place] = leaders[leaders[place]];
            place = leaders[place];
        }
        place
    }
    let triangles = group.triangles.iter().filter_map(|triangle| {
        let [a, b, c] =
            triangle.map(|corner| corners.get(usize::from(corner)).copied());
        Some([a?, b?, c?])
    });
    let triangles: Vec<_> = triangles.collect();
    for &[a, b, c] in &triangles {
        for other in [b, c] {
            let [one, other] = [a, other].map(|place| leader(&mut leaders, place));
            leaders[one.max(other)] = one.min(other);
        }
    }

    let used: BTreeSet<usize> = triangles.iter().flatten().copied().collect();
    let mut parts: BTreeMap<usize, BTreeMap<[i64; 3], DVec3>> = BTreeMap::new();
    for (corner, &place) in group.corners.iter().zip(&corners) {
        if used.contains(&place) {
            let part = parts.entry(leader(&mut leaders, place)).or_default();
            part.entry(key(corner.place)).or_insert(corner.place);
        }
    }
    let parts = parts.into_values().map(|part| {
        let mut points: Vec<_> = part.into_values().collect();
        if let [a, b, c] = points[..] {
            // A single triangle gets a little body.
            let normal = (b - a).cross(c - a).try_normalize().unwrap_or(DVec3::Y);
            points.push((a + b + c) / 3.0 + normal * SAME);
        }
        points
    });
    parts.collect()
}
// ANCHOR_END: connected

// ANCHOR: placed
/// A hull where it is at a moment, with its parts as the pilot has moved them.
#[derive(Clone, Debug)]
pub struct Placed {
    /// The points of the pieces, and the box around them.
    pieces: Vec<(Vec<DVec3>, [DVec3; 2])>,
}

impl Placed {
    /// Moves a hull. `states` are those of its animations.
    /// C++: `Vessel::ApplyAnimationToHullCache`, `UpdateHullCacheP`.
    pub fn new(
        hull: &Hull,
        moving: Option<(&Animations, &[f64])>,
        attitude: DQuat,
        position: DVec3,
    ) -> Self {
        let changes =
            moving.map(|(animations, states)| (animations, animations.changes(states)));
        let pieces = hull.pieces.iter().map(|piece| {
            let change = changes
                .as_ref()
                .map(|(animations, changes)| animations.of_group(changes, piece.group));
            let place = |&point: &DVec3| {
                let point =
                    change.map_or(point, |change| change.transform_point3(point));
                position + attitude * point
            };
            boxed(piece.points.iter().map(place).collect())
        });
        Self {
            pieces: pieces.collect(),
        }
    }
}

/// Points with the box around them.
fn boxed(points: Vec<DVec3>) -> (Vec<DVec3>, [DVec3; 2]) {
    let least = points.iter().copied().fold(DVec3::INFINITY, DVec3::min);
    let most = points.iter().copied().fold(DVec3::NEG_INFINITY, DVec3::max);
    (points, [least, most])
}
// ANCHOR_END: placed

// ANCHOR: meeting
/// Two ships that touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meeting {
    /// Where and how deep.
    pub hit: Hit,
    /// How much of the step was left when they met, from 0 to 1.
    pub rest: f64,
}

impl Placed {
    /// All pairs of pieces whose boxes touch, with a margin around them in meters, while
    /// this hull comes along its way.
    fn near<'a>(
        &'a self,
        other: &'a Self,
        way: DVec3,
        margin: f64,
    ) -> impl Iterator<Item = [&'a [DVec3]; 2]> {
        let reach = move |[least, most]: [DVec3; 2]| {
            [
                least.min(least - way) - margin,
                most.max(most - way) + margin,
            ]
        };
        let touch = |[a, b]: [DVec3; 2], [c, d]: [DVec3; 2]| {
            a.cmple(d).all() && c.cmple(b).all()
        };
        self.pieces.iter().flat_map(move |(own, bounds)| {
            let bounds = reach(*bounds);
            let near = other
                .pieces
                .iter()
                .filter(move |(_, box_)| touch(bounds, *box_));
            near.map(move |(points, _)| [&own[..], &points[..]])
        })
    }

    /// Whether a hull is nearer than a margin. C++: `Vessel::CheckVesselOverlap`.
    pub fn touches(&self, other: &Self, margin: f64) -> bool {
        self.near(other, DVec3::ZERO, margin).any(|[own, points]| {
            let own = Convex {
                margin,
                ..own.into()
            };
            Overlap::find([own, points.into()]).is_some()
        })
    }

    /// Where two hulls touch at the end of a step, in which this one has come along `way`
    /// past the other. `counts` can forgive a contact.
    pub fn meet(
        &self,
        other: &Self,
        way: DVec3,
        counts: impl Fn(&Hit) -> bool,
    ) -> Option<Meeting> {
        /// On a longer way, a ship could miss a wall. In meters.
        const LONG: f64 = 0.5;
        if way.length() > LONG
            && let Some(meeting) = self.meet_on_the_way(other, way, &counts)
        {
            return Some(meeting);
        }
        let pairs = self.near(other, DVec3::ZERO, 0.0);
        let hits = pairs.filter_map(|pair| {
            let bodies = pair.map(Convex::from);
            Overlap::find(bodies)?.hit(bodies).filter(&counts)
        });
        // The deepest one counts.
        hits.max_by(|one, other| one.depth.total_cmp(&other.depth))
            .map(|hit| Meeting { hit, rest: 0.0 })
    }
}
// ANCHOR_END: meeting

// ANCHOR: sweep
impl Placed {
    /// The first contact on the way.
    // DIVERGES: the original looks only at the end of the step, where a fast ship can
    // be on the other side already.
    fn meet_on_the_way(
        &self,
        other: &Self,
        way: DVec3,
        counts: impl Fn(&Hit) -> bool,
    ) -> Option<Meeting> {
        /// After so many halves, a kilometer is less than a millimeter.
        const HALVES: usize = 20;
        /// In meters. The depth has the same error.
        const INTO: f64 = 0.02;
        let meetings = self.near(other, way, 0.0).filter_map(|[own, points]| {
            let start: Vec<_> = own.iter().map(|point| point - way).collect();
            // The body with the trail of a part of the way.
            let bodies = |part: f64| {
                let own = Convex {
                    trail: way * part,
                    ..start.as_slice().into()
                };
                [own, points.into()]
            };
            let touches = |part: f64| Overlap::find(bodies(part)).is_some();
            if !touches(1.0) {
                return None;
            }
            let touches_at_once = touches(0.0);
            let first = if touches_at_once {
                0.0
            } else {
                let [_, first] = (0..HALVES).fold([0.0, 1.0], |[free, touching], _| {
                    let middle = (free + touching) / 2.0;
                    if touches(middle) {
                        [free, middle]
                    } else {
                        [middle, touching]
                    }
                });
                (first + INTO / way.length()).min(1.0)
            };
            let there: Vec<_> = start.iter().map(|point| point + way * first).collect();
            let bodies = [Convex::from(&there[..]), points.into()];
            let hit = Overlap::find(bodies)?.hit(bodies)?;
            if touches_at_once && hit.normal.dot(way) <= 0.0 {
                // They are on their way out.
                return None;
            }
            // Seen from the end of the step, everything is a little farther.
            let place = hit.place + way * (1.0 - first);
            let hit = Hit { place, ..hit };
            counts(&hit).then_some(Meeting {
                hit,
                rest: 1.0 - first,
            })
        });
        meetings.max_by(|one, other| one.rest.total_cmp(&other.rest))
    }
}
// ANCHOR_END: sweep

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Corner;

    /// A box as a mesh, with its center at a place and half its size.
    fn cuboid(place: DVec3, half: DVec3) -> MeshGroup {
        let corner = |i: u16| {
            let sign = |bit: u16| if i & bit == 0 { -1.0 } else { 1.0 };
            let place = place + half * DVec3::new(sign(1), sign(2), sign(4));
            Corner {
                place,
                ..Corner::default()
            }
        };
        MeshGroup {
            corners: (0..8).map(corner).collect(),
            triangles: vec![
                [0, 2, 1],
                [1, 2, 3],
                [4, 5, 6],
                [5, 7, 6],
                [0, 1, 4],
                [1, 5, 4],
                [2, 6, 3],
                [3, 6, 7],
                [0, 4, 2],
                [2, 4, 6],
                [1, 3, 5],
                [3, 7, 5],
            ],
            ..MeshGroup::default()
        }
    }

    fn hull(groups: Vec<MeshGroup>) -> Hull {
        let model = Model {
            groups,
            ..Model::default()
        };
        Hull {
            pieces: pieces_of(0, &model, DVec3::ZERO),
        }
    }

    fn at(hull: &Hull, position: DVec3) -> Placed {
        Placed::new(hull, None, DQuat::IDENTITY, position)
    }

    #[test]
    fn two_boxes_in_a_group_are_two_pieces() {
        let mut both = cuboid(DVec3::ZERO, DVec3::ONE);
        let second = cuboid(DVec3::X * 5.0, DVec3::ONE);
        both.corners.extend(second.corners);
        let shifted = second
            .triangles
            .iter()
            .map(|triangle| triangle.map(|i| i + 8));
        both.triangles.extend(shifted);
        let hull = hull(vec![both]);
        assert_eq!(hull.pieces.len(), 2);
        assert!(hull.pieces.iter().all(|piece| piece.points.len() == 8));
        // There is room between them.
        let ball = at(
            &self::hull(vec![cuboid(DVec3::ZERO, DVec3::splat(0.5))]),
            DVec3::X * 2.5,
        );
        assert!(!ball.touches(&at(&hull, DVec3::ZERO), 0.0));
        assert!(ball.touches(&at(&hull, DVec3::ZERO), 1.1));
    }

    // ANCHOR: test_fast
    #[test]
    fn a_fast_ship_hits_a_thin_wall() {
        let ship = hull(vec![cuboid(DVec3::ZERO, DVec3::ONE)]);
        let wall = hull(vec![cuboid(DVec3::ZERO, DVec3::new(20.0, 20.0, 0.1))]);
        let wall = at(&wall, DVec3::ZERO);
        // At the end of the step it is 30 meters behind the wall.
        let end = at(&ship, DVec3::Z * 30.0);
        assert!(end.meet(&wall, DVec3::ZERO, |_| true).is_none());
        let way = DVec3::Z * 100.0;
        let meeting = end.meet(&wall, way, |_| true).expect("a contact");
        // Its nose was at the wall when its center was 1.1 meters before it.
        assert!((meeting.rest - 0.311).abs() < 1e-3, "{}", meeting.rest);
        assert!((meeting.hit.normal - DVec3::Z).length() < 1e-9);
        assert!(meeting.hit.depth < 0.05);
        // It would have flown past another one.
        let aside = at(
            &hull(vec![cuboid(DVec3::ZERO, DVec3::ONE)]),
            DVec3::X * 23.0,
        );
        assert!(aside.meet(&wall, way, |_| true).is_none());
    }
    // ANCHOR_END: test_fast
}
