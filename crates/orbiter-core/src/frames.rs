//! Frames of reference: where they are, how they are turned, and the way from one to
//! another.
//!
//! Port of: Src/Orbiter/Body.h, Src/Orbiter/Body.cpp, Src/Orbiter/Vesselbase.cpp, Src/Orbiter/Vecmat.h, Src/Orbiter/Vecmat.cpp, Src/Orbiter/Astro.cpp
//! Not ported: vectors, matrices and quaternions, which come from `glam`
//!   (`tests/vecmat.rs` compares them with the original's); `Equ2Ecl` and `Ecl2Equ`, which
//!   are a [`turn`]; everything in these files that is not geometry
//!
//! All frames are the original's: left-handed, with y up (Volume 1, Appendix C).

use std::f64::consts::TAU;
use std::ops::Mul;

use glam::{DMat3, DQuat, DVec3, EulerRot};

// ANCHOR: turn
/// A turn about the direction of `rotation`, by its length in radians.
///
/// The sign is the original's: `DVec3::Y * angle` turns longitude 0 toward 90° east, as
/// the Earth does, and `DVec3::X * angle` lifts the nose of a ship. `glam` thinks of
/// right-handed axes, and on left-handed ones its turns go the other way.
pub fn turn(rotation: DVec3) -> DQuat {
    DQuat::from_scaled_axis(-rotation)
}

/// The attitude that a scenario describes with three angles, in radians: a turn about z,
/// then one about y, then one about x. C++: `Matrix::Set (const Vector &rot)`, `AROT`.
pub fn attitude(angles: DVec3) -> DQuat {
    let DVec3 { x, y, z } = -angles;
    DQuat::from_euler(EulerRot::XYZ, x, y, z)
}
// ANCHOR_END: turn

// ANCHOR: frame
/// A frame as its parent sees it.
///
/// The parent of a planet's frame is the global one, that of a ship may be the planet or
/// the horizon below it, and that of a cockpit is the ship. The product `planet * ship`
/// is the ship's frame as seen by the parent of the planet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// The place of the frame's origin.
    pub origin: DVec3,
    /// The turn that takes the parent's axes to those of the frame.
    pub rotation: DQuat,
}

impl Frame {
    /// The place of a point that has the coordinates `local` in this frame.
    /// C++: `LocalToGlobal`.
    pub fn point_to_parent(&self, local: DVec3) -> DVec3 {
        self.origin + self.direction_to_parent(local)
    }

    /// The coordinates in this frame of the parent's `point`. C++: `GlobalToLocal`.
    pub fn point_from_parent(&self, point: DVec3) -> DVec3 {
        self.direction_from_parent(point - self.origin)
    }

    /// A direction of this frame, or any other difference of two points, for the parent.
    /// C++: `mul (R, v)`.
    pub fn direction_to_parent(&self, local: DVec3) -> DVec3 {
        self.rotation * local
    }

    /// The parent's `direction` in this frame. C++: `tmul (R, v)`.
    pub fn direction_from_parent(&self, direction: DVec3) -> DVec3 {
        self.rotation.inverse() * direction
    }
}

impl Mul for Frame {
    type Output = Self;

    fn mul(self, child: Self) -> Self {
        Self {
            origin: self.point_to_parent(child.origin),
            rotation: self.rotation * child.rotation,
        }
    }
}
// ANCHOR_END: frame

/// The frame of the parent itself.
impl Default for Frame {
    fn default() -> Self {
        Self {
            origin: DVec3::ZERO,
            rotation: DQuat::IDENTITY,
        }
    }
}

impl Frame {
    /// The parent as this frame sees it: `frame * frame.inverse()` changes nothing.
    pub fn inverse(&self) -> Self {
        Self {
            origin: self.point_from_parent(DVec3::ZERO),
            rotation: self.rotation.inverse(),
        }
    }
}

// ANCHOR: place
/// A place given by two angles and a distance: on the globe of a planet, or in the sky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// The longitude in radians, positive to the east.
    pub longitude: f64,
    /// The latitude in radians, positive to the north.
    pub latitude: f64,
    /// The distance from the center, in meters.
    pub radius: f64,
}

/// C++: `Body::EquatorialToLocal`.
impl From<Place> for DVec3 {
    fn from(place: Place) -> Self {
        let (sin_longitude, cos_longitude) = place.longitude.sin_cos();
        let (sin_latitude, cos_latitude) = place.latitude.sin_cos();
        let from_axis = place.radius * cos_latitude;
        Self::new(
            from_axis * cos_longitude,
            place.radius * sin_latitude,
            from_axis * sin_longitude,
        )
    }
}

/// C++: `Body::LocalToEquatorial`.
impl From<DVec3> for Place {
    fn from(point: DVec3) -> Self {
        let radius = point.length();
        Self {
            longitude: point.z.atan2(point.x),
            latitude: (point.y / radius).asin(),
            radius,
        }
    }
}
// ANCHOR_END: place

impl Place {
    // ANCHOR: horizon
    /// The frame of somebody who stands here: x to the east, y up, z to the north. Its
    /// parent is the frame of the planet. C++: `SurfParam::L2H` is the way to it.
    pub fn horizon(self) -> Frame {
        let (sin_longitude, cos_longitude) = self.longitude.sin_cos();
        let (sin_latitude, cos_latitude) = self.latitude.sin_cos();
        let up = DVec3::new(
            cos_latitude * cos_longitude,
            sin_latitude,
            cos_latitude * sin_longitude,
        );
        let east = DVec3::new(-sin_longitude, 0.0, cos_longitude);
        let north = east.cross(up);
        Frame {
            origin: self.into(),
            rotation: DQuat::from_mat3(&DMat3::from_cols(east, up, north)),
        }
    }
    // ANCHOR_END: horizon

    // ANCHOR: course
    /// The shortest way over the globe to another place. C++: `Orthodome`.
    // DIVERGES: for two places on the same parallel the original takes the difference of
    // the longitudes for the distance, which is right only on the equator, and near the
    // target it loses digits in the arc cosine.
    pub fn course_to(self, target: Self) -> Course {
        let target = DVec3::from(target).normalize();
        let DVec3 {
            x: east,
            y: up,
            z: north,
        } = self.horizon().direction_from_parent(target);
        Course {
            angle: east.hypot(north).atan2(up),
            bearing: east.atan2(north).rem_euclid(TAU),
        }
    }
    // ANCHOR_END: course
}

/// The beginning of the shortest way to a place, and its length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Course {
    /// The way as an angle at the center of the planet, in radians.
    pub angle: f64,
    /// The direction in which it begins: 0 for north, π/2 for east, less than 2π.
    pub bearing: f64,
}

#[cfg(test)]
mod tests {
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, PI};

    use orbiter_golden::{assert_close, cases, number, numbers, section};

    use super::*;

    #[track_caller]
    fn assert_near(actual: DVec3, golden: DVec3, tolerance: f64) {
        let difference = (actual - golden).length();
        assert!(
            difference <= tolerance * golden.length(),
            "got {actual}, golden {golden}: {difference:e} apart",
        );
    }

    #[test]
    fn places_and_horizons_are_those_of_the_original() {
        for case in cases(&section("math", "frames")) {
            let place = Place {
                longitude: number(&case["lng"]),
                latitude: number(&case["lat"]),
                radius: number(&case["rad"]),
            };
            let point = DVec3::from(numbers::<3>(&case["loc"]));
            assert_near(place.into(), point, 1e-15);
            let back = Place::from(point);
            // The last digit of an arc tangent depends on the system: Windows has
            // another one.
            assert_close(back.longitude, number(&case["lng2"]), 1e-15);
            assert_close(back.latitude, number(&case["lat2"]), 1e-15);
            assert_close(back.radius, number(&case["rad2"]), 0.0);

            let vector = DVec3::from(numbers::<3>(&case["v"]));
            let horizon = place.horizon();
            let seen = horizon.direction_from_parent(vector);
            assert_near(seen, numbers::<3>(&case["to_horizon"]).into(), 1e-15);
            let seen = horizon.direction_to_parent(vector);
            assert_near(seen, numbers::<3>(&case["from_horizon"]).into(), 1e-15);
        }
    }

    // ANCHOR: courses_test
    #[test]
    fn courses_are_those_of_the_original() {
        let astro = section("math", "astro");
        for case in cases(&astro["orthodome"]) {
            let place = |longitude: &str, latitude: &str| Place {
                longitude: number(&case[longitude]),
                latitude: number(&case[latitude]),
                radius: 1.0,
            };
            let [from, to] = [place("lng1", "lat1"), place("lng2", "lat2")];
            let course = from.course_to(to);
            assert_close(course.angle, number(&case["dist"]), 1e-14);
            // The case on one parallel is the one that the original gets wrong.
            if from.latitude == to.latitude {
                let longitudes = (to.longitude - from.longitude).abs();
                assert_close(number(&case["dist2"]), longitudes, 0.0);
            } else {
                assert_close(course.angle, number(&case["dist2"]), 1e-14);
                assert_close(course.bearing, number(&case["dir"]), 1e-14);
            }
        }
    }
    // ANCHOR_END: courses_test

    /// The original has two functions for this, with six products of sines each.
    #[test]
    fn the_equator_is_a_turned_ecliptic() {
        let astro = section("math", "astro");
        for case in cases(&astro["equ_ecl"]) {
            let obliquity = number(&case["sinob"]).atan2(number(&case["cosob"]));
            let star = Place {
                longitude: number(&case["ra"]),
                latitude: number(&case["dc"]),
                radius: 1.0,
            };
            let seen = Place::from(turn(DVec3::X * -obliquity) * DVec3::from(star));
            assert_close(seen.longitude, number(&case["l"]), 1e-14);
            assert_close(seen.latitude, number(&case["b"]), 1e-14);
        }
    }

    #[test]
    fn positive_turns_go_the_way_of_the_original() {
        let quarter = FRAC_PI_2;
        // The Earth turns to the east.
        assert_near(turn(DVec3::Y * quarter) * DVec3::X, DVec3::Z, 1e-15);
        // A ship lifts its nose, turns it to the left, and lowers its right wing.
        assert_near(turn(DVec3::X * quarter) * DVec3::Z, DVec3::Y, 1e-15);
        assert_near(turn(DVec3::Y * quarter) * DVec3::Z, DVec3::NEG_X, 1e-15);
        assert_near(turn(DVec3::Z * quarter) * DVec3::X, DVec3::NEG_Y, 1e-15);
    }

    #[test]
    fn a_product_of_frames_is_one_way_after_the_other() {
        let planet = Frame {
            origin: DVec3::new(3.0, -2.0, 5.0),
            rotation: turn(DVec3::new(0.3, 1.2, -0.4)),
        };
        let ship = Frame {
            origin: DVec3::new(-1.0, 0.5, 0.25),
            rotation: turn(DVec3::new(-2.0, 0.1, 0.9)),
        };
        let point = DVec3::new(0.1, 0.2, 0.3);
        let outside = (planet * ship).point_to_parent(point);
        let step_by_step = planet.point_to_parent(ship.point_to_parent(point));
        assert_near(outside, step_by_step, 1e-15);
        assert_near((planet * ship).point_from_parent(outside), point, 1e-14);
    }

    #[test]
    fn the_way_along_a_parallel_is_not_the_shortest() {
        let place = |longitude| Place {
            longitude,
            latitude: FRAC_PI_3,
            radius: 1.0,
        };
        // Halfway around the Earth at 60° north, the shortest way leads over the pole.
        let course = place(0.0).course_to(place(PI));
        assert_close(course.angle, FRAC_PI_3, 1e-15);
        assert!(course.bearing.min(TAU - course.bearing) < 1e-15);
    }

    /// Two things that the golden cases cannot show: all their radii are 1, and no place
    /// is its own target.
    #[test]
    fn courses_do_not_depend_on_the_radius() {
        let [from, to] =
            [(0.3, 0.9), (-2.0, -0.4)].map(|(longitude, latitude)| Place {
                longitude,
                latitude,
                radius: 1.0,
            });
        let high = Place {
            radius: 6.8e6,
            ..to
        };
        let [low, high] = [to, high].map(|target| from.course_to(target));
        assert_close(low.angle, high.angle, 1e-15);
        assert_close(low.bearing, high.bearing, 1e-15);
        assert!(from.course_to(from).angle < 1e-15);
    }

    /// To the original's arc cosine, a step of six centimeters on the Earth is none.
    #[test]
    fn short_courses_keep_their_digits() {
        let pad = Place {
            longitude: -1.4,
            latitude: 0.5,
            radius: 6.371e6,
        };
        let astro = section("math", "astro");
        for case in cases(&astro["orthodome_near"]) {
            let angle = number(&case["angle"]);
            let north = Place {
                latitude: pad.latitude + angle,
                ..pad
            };
            let step = north.latitude - pad.latitude;
            let error = (pad.course_to(north).angle - step).abs();
            assert!(error < 1e-15);
            let original = (number(&case["dist"]) - step).abs();
            assert!(error <= original, "{angle}: {error} and {original}");
        }
    }
}
