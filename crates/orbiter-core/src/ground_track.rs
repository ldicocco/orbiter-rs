//! Lines on the globe: the places below an orbit, the horizon of a ship, and the border
//! between day and night.
//!
//! Port of: Src/Orbiter/VectorMap.cpp

use std::f64::consts::{FRAC_PI_2, TAU};
use std::iter::successors;

use glam::{DQuat, DVec3};

use crate::elements::Orbit;
use crate::frames::Place;

// ANCHOR: track
/// The way of a ship over the ground. C++: `Groundtrack`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    /// The places below the ship, beginning with the present one.
    pub places: Vec<Place>,
    /// Whether it ends because the orbit goes into the ground.
    pub ends_in_ground: bool,
}

/// The body below an orbit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Globe {
    /// Its mean radius, in meters.
    pub radius: f64,
    /// How it points now.
    pub attitude: DQuat,
    /// How fast it turns, in radians per second. See
    /// [`Spin::rate`](crate::system::Spin::rate).
    pub rate: f64,
}

impl Track {
    /// Where the ship will be if nobody touches the engines. The epoch of the orbit is
    /// now.
    /// C++: `Groundtrack::Update`, `CalcPoint`.
    pub fn ahead(orbit: &Orbit, globe: &Globe) -> Self {
        /// So many points, five degrees from each other: nearly two revolutions.
        const POINTS: usize = 128;
        const STEP: f64 = 5.0;
        /// High above, where the ship is slow, a point comes at least so often, in
        /// seconds.
        const LONGEST: f64 = 300.0;
        let to_globe = globe.attitude.inverse();
        let places = successors(Some(0.0), |time| {
            let state = orbit.state_at(*time);
            let radius = state.position.length();
            let rate = state.angular_momentum().length() / (radius * radius);
            Some(time + (STEP.to_radians() / rate).min(LONGEST))
        })
        .map(|time| {
            let place = Place::from(to_globe * orbit.state_at(time).position);
            Place {
                // Meanwhile the ground has moved on to the east.
                longitude: place.longitude - globe.rate * time,
                ..place
            }
        })
        .take(POINTS);
        let mut track = Self::default();
        for place in places {
            let last = track.places.last().copied();
            let is_below = place.radius < globe.radius;
            // The place where it goes through the surface, on the line between two
            // points.
            let place = match last.filter(|_| is_below) {
                Some(last) => {
                    let part =
                        (last.radius - globe.radius) / (last.radius - place.radius);
                    between(last, place, part)
                }
                None => place,
            };
            track.places.push(place);
            if is_below {
                track.ends_in_ground = true;
                break;
            }
        }
        track
    }
}

/// A place on the line from one place to another.
fn between(from: Place, to: Place, part: f64) -> Place {
    let east = (to.longitude - from.longitude + FRAC_PI_2).rem_euclid(TAU) - FRAC_PI_2;
    Place {
        longitude: from.longitude + part * east,
        latitude: from.latitude + part * (to.latitude - from.latitude),
        radius: from.radius + part * (to.radius - from.radius),
    }
}
// ANCHOR_END: track

// ANCHOR: circle
/// The places at an angle from another one, as seen from the center of the body. With a
/// right angle it is a great circle. C++: `SmallCircle`, `GreatCircle`.
pub fn circle_around(center: Place, angle: f64) -> impl Iterator<Item = Place> {
    const POINTS: i32 = 128;
    let horizon = center.horizon().rotation;
    let (sin, cos) = angle.sin_cos();
    (0..=POINTS).map(move |point| {
        let (east, north) = (f64::from(point) / f64::from(POINTS) * TAU).sin_cos();
        let direction = DVec3::new(sin * east, cos, sin * north);
        Place {
            radius: center.radius,
            ..Place::from(horizon * direction)
        }
    })
}

/// The angle between the place below a ship and its horizon: how far away one sees it.
pub fn horizon_angle(place: Place, radius: f64) -> Option<f64> {
    let part = radius / place.radius;
    (part < 1.0).then(|| part.acos())
}
// ANCHOR_END: circle

// ANCHOR: night
/// The latitude of the border between day and night at a longitude, for a Sun in the
/// zenith of a place, and whether the day is north of it.
pub fn terminator(sun: Place, longitude: f64) -> (f64, bool) {
    let (sin, cos) = sun.latitude.sin_cos();
    let toward = (longitude - sun.longitude).cos() * cos;
    let is_north = sin >= 0.0;
    let border = (-toward).atan2(sin.abs());
    (if is_north { border } else { -border }, is_north)
}
// ANCHOR_END: night

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gravity::StateVector;

    const MU: f64 = 3.986e14;
    const RADIUS: f64 = 6.371e6;

    fn globe(rate: f64) -> Globe {
        Globe {
            radius: RADIUS,
            attitude: DQuat::IDENTITY,
            rate,
        }
    }

    /// A ship above the crossing of the equator and the prime meridian that flies to
    /// the east.
    fn orbit(altitude: f64, part: f64) -> Orbit {
        let radius = RADIUS + altitude;
        let state = StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::Z * part * (MU / radius).sqrt(),
        };
        Orbit::from_state(state, MU)
    }

    // ANCHOR: test_track
    #[test]
    fn the_track_moves_west_because_the_ground_moves_east() {
        let orbit = orbit(400e3, 1.0);
        let period = orbit.period().unwrap();
        let day = 86_164.1;
        for (rate, shift) in [(0.0, 0.0), (TAU / day, 360.0 * period / day)] {
            let track = Track::ahead(&orbit, &globe(rate));
            assert!(!track.ends_in_ground);
            // 72 steps of five degrees are a revolution.
            let there = track.places[72].longitude.to_degrees();
            assert!(
                (there + shift).rem_euclid(360.0) < 1e-3
                    || (there + shift).abs() < 1e-3
            );
        }
    }

    #[test]
    fn a_track_can_end_in_the_ground() {
        // Half of the speed that would be needed.
        let track = Track::ahead(&orbit(400e3, 0.5), &globe(0.0));
        assert!(track.ends_in_ground);
        let end = track.places.last().unwrap();
        assert!((end.radius - RADIUS).abs() < 1e-6);
        assert!((0.1..0.5).contains(&end.longitude), "{}", end.longitude);
    }
    // ANCHOR_END: test_track

    #[test]
    fn every_point_of_a_circle_has_the_same_distance() {
        let center = Place {
            longitude: 3.0,
            latitude: 1.2,
            radius: RADIUS,
        };
        let ship = Place {
            radius: 2.0 * RADIUS,
            ..center
        };
        let angle = horizon_angle(ship, RADIUS).unwrap();
        assert!((angle.to_degrees() - 60.0).abs() < 1e-9);
        for place in circle_around(center, angle) {
            assert!((center.course_to(place).angle - angle).abs() < 1e-9);
        }
        assert_eq!(horizon_angle(center, RADIUS), None);
    }

    #[test]
    fn the_sun_is_on_the_horizon_at_the_border() {
        for latitude in [-0.4_f64, -0.01, 0.2, 0.4] {
            let sun = Place {
                longitude: 1.0,
                latitude,
                radius: 1.0,
            };
            for longitude in [-3.0, 0.0, 1.0, 2.0] {
                let (border, day_is_north) = terminator(sun, longitude);
                let at = |latitude| Place {
                    longitude,
                    latitude,
                    radius: 1.0,
                };
                let angle = sun.course_to(at(border)).angle;
                assert!((angle - FRAC_PI_2).abs() < 1e-9);
                let north = sun.course_to(at(border + 0.01)).angle;
                assert_eq!(north < FRAC_PI_2, day_is_north);
            }
        }
    }
}
