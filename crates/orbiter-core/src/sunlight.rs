//! The light of the Sun: how strong it is, how much of it a shadow leaves, and how much
//! of a ball it shines on.
//!
//! New: in the original this is the work of the graphics client. The simulator itself
//!   has only an estimate of the shadow, for the pressure of the light on ships
//!   (`Vessel::IlluminationFactor`). Here `radiation.rs` in `orbiter-sim` uses this
//!   file.

use std::f64::consts::PI;

use glam::DVec3;

use crate::constants::ASTRONOMICAL_UNIT;

// ANCHOR: strength
/// The sunlight at a distance of one astronomical unit, in lux.
pub const SUNLIGHT: f64 = 130_000.0;

/// The light that falls on a surface facing the Sun, in lux.
pub fn illuminance(distance: f64) -> f64 {
    SUNLIGHT * (ASTRONOMICAL_UNIT / distance).powi(2)
}
// ANCHOR_END: strength

// ANCHOR: phase
/// The angle between the Sun and the observer, as seen from a body: 0 when the body is
/// full, and π when it is new.
pub fn phase_angle(body: DVec3, sun: DVec3, observer: DVec3) -> f64 {
    (sun - body).angle_between(observer - body)
}

/// The part of the disk that is lit.
pub fn lit_part(phase_angle: f64) -> f64 {
    (1.0 + phase_angle.cos()) / 2.0
}
// ANCHOR_END: phase

// ANCHOR: covered
/// The part of a disk that another one in front of it covers. All three numbers are
/// angles, as an observer sees them: between the two centers, and the radii of the disk
/// behind and of the one in front.
pub fn covered(apart: f64, behind: f64, front: f64) -> f64 {
    if apart >= behind + front {
        return 0.0;
    }
    if apart <= (front - behind).abs() {
        // One is entirely inside the other.
        return (front / behind).powi(2).min(1.0);
    }
    // The two circles cross in two points. The line between them cuts off a segment of each
    // disk, and the two segments together are what is covered.
    let segment = |radius: f64, other: f64| {
        let middle = (apart.powi(2) + radius.powi(2) - other.powi(2)) / (2.0 * apart);
        let half_angle = (middle / radius).clamp(-1.0, 1.0).acos();
        radius.powi(2) * (half_angle - half_angle.sin() * half_angle.cos())
    };
    (segment(behind, front) + segment(front, behind)) / (PI * behind.powi(2))
}

/// A ball in space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ball {
    /// The place of its center.
    pub position: DVec3,
    /// Its radius.
    pub radius: f64,
}

impl Ball {
    /// The angle from the center of the ball to its edge, as seen from a place outside.
    pub fn angular_radius(&self, from: DVec3) -> f64 {
        (self.radius / self.position.distance(from)).min(1.0).asin()
    }

    /// The part of this ball that another one hides from an observer.
    pub fn covered_by(&self, front: Ball, observer: DVec3) -> f64 {
        let [to_self, to_front] = [self, &front].map(|ball| ball.position - observer);
        if to_front.length_squared() > to_self.length_squared() {
            return 0.0;
        }
        // The angle between two almost equal directions, without an arc cosine near 1.
        let apart = to_self
            .cross(to_front)
            .length()
            .atan2(to_self.dot(to_front));
        covered(
            apart,
            self.angular_radius(observer),
            front.angular_radius(observer),
        )
    }
}
// ANCHOR_END: covered

// ANCHOR: shades
impl Ball {
    /// Whether this ball takes light away from a part of another one, on which it casts its
    /// shadow or its half shadow.
    pub fn shades(&self, wall: Ball, sun: Ball) -> bool {
        let to_sun = sun.position - self.position;
        let to_wall = wall.position - self.position;
        let distance = to_sun.length();
        // How far the wall is behind this ball, and how far from the middle of the shadow.
        let behind = -to_wall.dot(to_sun) / distance;
        let beside = (to_wall + to_sun * (behind / distance)).length();
        // The half shadow gets wider, because the Sun is not a point.
        let half_shadow = self.radius + behind * (sun.radius + self.radius) / distance;
        behind > 0.0 && beside < half_shadow + wall.radius
    }
}
// ANCHOR_END: shades

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_close;

    use super::*;

    #[test]
    fn light_gets_thinner_with_the_square() {
        assert_close(illuminance(ASTRONOMICAL_UNIT), SUNLIGHT, 1e-15);
        let ratio = SUNLIGHT / illuminance(30.0 * ASTRONOMICAL_UNIT);
        assert_close(ratio, 900.0, 1e-12);
    }

    #[test]
    fn a_half_moon_is_half_lit() {
        let [moon, earth] = [DVec3::ZERO, DVec3::X];
        let angles = [DVec3::X, DVec3::Z, -DVec3::X]
            .map(|sun| phase_angle(moon, 400.0 * sun, earth));
        for (angle, part) in angles.into_iter().zip([1.0, 0.5, 0.0]) {
            assert!((lit_part(angle) - part).abs() < 1e-15);
        }
    }

    #[test]
    fn disks_cover_each_other() {
        assert_eq!(covered(3.0, 1.0, 1.9), 0.0);
        assert_eq!(covered(0.5, 1.0, 2.0), 1.0);
        // The Moon is too small: a ring of the Sun is left.
        assert_close(covered(0.02, 1.0, 0.95), 0.9025, 1e-12);
        // Two equal disks, the center of each on the edge of the other.
        let lens = 2.0 / 3.0 - 3.0_f64.sqrt() / (2.0 * PI);
        assert_close(covered(1.0, 1.0, 1.0), lens, 1e-12);
        // No jump where one touches the other.
        for (apart, part) in [(3.0, 0.0), (1.0, 1.0)] {
            for step in [-1e-9, 1e-9] {
                assert!((covered(apart + step, 1.0, 2.0) - part).abs() < 1e-8);
            }
        }
    }

    #[test]
    fn what_is_behind_covers_nothing() {
        let sun = Ball {
            position: DVec3::X * 1.5e11,
            radius: 6.96e8,
        };
        let moon = |distance: f64| Ball {
            position: DVec3::X * distance,
            radius: 1.738e6,
        };
        assert_eq!(sun.covered_by(moon(3.6e8), DVec3::ZERO), 1.0);
        assert!((0.8..0.95).contains(&sun.covered_by(moon(4.0e8), DVec3::ZERO)));
        assert_eq!(sun.covered_by(moon(-3.6e8), DVec3::ZERO), 0.0);
        assert_eq!(sun.covered_by(moon(3e11), DVec3::ZERO), 0.0);
    }

    #[test]
    fn the_moon_shades_the_earth_when_it_is_new_and_in_the_plane() {
        let sun = Ball {
            position: DVec3::X * 1.496e11,
            radius: 6.96e8,
        };
        let earth = Ball {
            position: DVec3::ZERO,
            radius: 6.371e6,
        };
        let moon = |x: f64, y: f64| Ball {
            position: DVec3::new(x, y, 0.0),
            radius: 1.738e6,
        };
        assert!(moon(3.8e8, 0.0).shades(earth, sun));
        // The half shadow reaches 3,500 km beyond the axis.
        assert!(moon(3.8e8, 9.8e6).shades(earth, sun));
        assert!(!moon(3.8e8, 1.0e7).shades(earth, sun));
        // Most new moons pass the Earth.
        assert!(!moon(3.8e8, 3.0e7).shades(earth, sun));
        // A full moon is in the shadow of the Earth and not the other way around.
        assert!(!moon(-3.8e8, 0.0).shades(earth, sun));
        assert!(earth.shades(moon(-3.8e8, 0.0), sun));
    }
}
