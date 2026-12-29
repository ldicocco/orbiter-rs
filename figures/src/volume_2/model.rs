//! The ShuttlePB as a solid, seen from any side.

use std::f64::consts::FRAC_PI_2;

use orbiter_core::animation::Animations;
use orbiter_core::frames::turn;
use orbiter_core::glam::{DQuat, DVec2, DVec3};

use crate::canvas::{Canvas, Color};
use crate::orbit::Projection;

const SHUTTLE_PB: &str = include_str!("shuttlepb.txt");

/// Triangles in the ship's frame: x to the right, y up, z forward, in meters.
#[derive(Clone, Debug)]
pub struct Model {
    triangles: Vec<Triangle>,
}

#[derive(Clone, Copy, Debug)]
struct Triangle {
    group: usize,
    corners: [DVec3; 3],
    /// Drawn in another color than the rest.
    marked: bool,
}

/// Where a model is on the canvas, and how it is turned.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub at: DVec2,
    /// Units of the figure per meter.
    pub scale: f64,
    /// From the ship's frame to that of the scene, which also has y up.
    pub attitude: DQuat,
    pub camera: Projection,
}

impl Pose {
    /// The place on the canvas of a point in the ship's frame.
    pub fn place(&self, point: DVec3) -> DVec2 {
        self.at + self.camera.place(textbook(self.attitude * point)) * self.scale
    }
}

/// Looking along an axis of the scene.
pub const FROM_THE_RIGHT: Projection = Projection {
    azimuth: 0.0,
    elevation: 0.0,
};
pub const FROM_BEHIND: Projection = Projection {
    azimuth: -FRAC_PI_2,
    elevation: 0.0,
};
pub const FROM_ABOVE: Projection = Projection {
    azimuth: -FRAC_PI_2,
    elevation: FRAC_PI_2,
};

/// From the simulator's axes to those of `Projection`, whose z axis is up.
pub fn textbook(point: DVec3) -> DVec3 {
    DVec3::new(point.x, point.z, point.y)
}

/// A turn in the original's sense: positive about x is nose up, about y nose left, about
/// z right wing down.
pub fn turned(axis: DVec3, angle: f64) -> DQuat {
    turn(axis * angle)
}

impl Model {
    /// How many triangles it has.
    pub fn len(&self) -> usize {
        self.triangles.len()
    }

    /// Its first and its last point along an axis of the ship.
    pub fn extent(&self, axis: DVec3) -> [f64; 2] {
        let corners = self.triangles.iter().flat_map(|triangle| triangle.corners);
        corners.fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], corner| {
            let place = corner.dot(axis);
            [low.min(place), high.max(place)]
        })
    }

    pub fn shuttle_pb() -> Self {
        let mut points = Vec::new();
        let mut triangles = Vec::new();
        for line in SHUTTLE_PB.lines() {
            let mut words = line.split_whitespace();
            match words.next() {
                Some("v") => {
                    let mut number = || words.next()?.parse().ok();
                    points.extend(
                        number()
                            .zip(number())
                            .zip(number())
                            .map(|((x, y), z)| DVec3::new(x, y, z)),
                    );
                }
                Some("t") => {
                    let numbers: Vec<usize> =
                        words.filter_map(|word| word.parse().ok()).collect();
                    if let [group, a, b, c] = numbers[..] {
                        let corners = [a, b, c].map(|corner| points[corner]);
                        triangles.push(Triangle {
                            group,
                            corners,
                            marked: false,
                        });
                    }
                }
                _ => {}
            }
        }
        Self { triangles }
    }

    /// The model with its animations in these states. What has moved is marked.
    pub fn animated(mut self, animations: &Animations, states: &[f64]) -> Self {
        let changes = animations.changes(states);
        for triangle in &mut self.triangles {
            let group = [0, triangle.group];
            if animations.groups().any(|moving| moving == group) {
                let change = animations.of_group(&changes, group);
                triangle.corners = triangle.corners.map(|p| change.transform_point3(p));
                triangle.marked = true;
            }
        }
        self
    }

    /// Draws the triangles that face the viewer, from the farthest to the nearest. The
    /// darker a triangle, the more it turns away from the light above the viewer.
    pub fn draw(&self, c: &mut Canvas, pose: &Pose, color: Color) {
        let light = DVec2::new(0.35, 0.8);
        let mut faces: Vec<_> = self
            .triangles
            .iter()
            .filter_map(|triangle| {
                let seen = triangle.corners.map(|p| textbook(pose.attitude * p));
                let depth = seen.iter().map(|&p| pose.camera.depth(p)).sum::<f64>();
                let [a, b, d] = triangle.corners.map(|p| pose.place(p));
                // The corners are clockwise when the front of the triangle is seen.
                let area = (b - a).perp_dot(d - a);
                let normal = textbook(
                    pose.attitude
                        * (triangle.corners[1] - triangle.corners[0])
                            .cross(triangle.corners[2] - triangle.corners[0])
                            .normalize_or_zero(),
                );
                let toward = pose.camera.depth(normal);
                let bright = pose.camera.place(normal).dot(light) * 0.6 + toward * 0.5;
                let color = if triangle.marked {
                    Color::Motion
                } else {
                    color
                };
                (area < 0.0).then_some((depth, [a, b, d], bright, color))
            })
            .collect();
        faces.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, corners, bright, color) in faces {
            c.fill(corners, Color::Paper, 1.0);
            c.fill(corners, color, (0.62 - 0.5 * bright).clamp(0.08, 0.85));
        }
    }
}
