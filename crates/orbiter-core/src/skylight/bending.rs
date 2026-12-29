//! Light that the air of a planet bends into its shadow: why an eclipsed Moon is red.
//!
//! New: the original has no such light.

use std::f64::consts::{PI, TAU};

use super::tables::Sky;
use super::{Colors, Mixture, Sight, Spread};

// ANCHOR: bending
impl Mixture {
    /// The angle by which a ray is bent toward the planet on its whole way through the
    /// air, if its lowest point has this altitude.
    pub fn bending(&self, lowest: f64) -> f64 {
        let Spread::Thinning(height) = self.parts[0].spread else {
            return 0.0;
        };
        // The air is densest at the lowest point. This is what the integral along a line
        // gives for a density that thins out with the height.
        let along = (TAU * self.radius / height).sqrt();
        self.refractivity * (-lowest / height).exp() * along
    }
}
// ANCHOR_END: bending

// ANCHOR: ember
/// Somebody who looks back at a planet that is in front of the Sun. Both angles are in
/// radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eclipse {
    /// The distance from the center of the planet, in meters.
    pub distance: f64,
    /// The radius of the Sun's disk.
    pub sun: f64,
    /// How far the middle of the Sun is from the middle of the planet.
    pub apart: f64,
}

impl Sky {
    /// The part of the sunlight that comes through the air around the edge of the planet.
    pub fn ember(&self, eclipse: Eclipse) -> Colors {
        const STEPS: u32 = 200;
        let Mixture { radius, top, .. } = self.mixture;
        let Eclipse {
            distance,
            sun,
            apart,
        } = eclipse;
        let rings = (0..STEPS).map(|step| {
            // A thin ring around the planet, and the next one a little higher.
            let part = (f64::from(step) + 0.5) / f64::from(STEPS);
            let lowest = top * part * part;
            let thickness = 2.0 * top * part / f64::from(STEPS);
            let seen_at = (radius + lowest) / distance;
            // Where the light of the ring really comes from: from the same side of the
            // planet, or beyond its middle from the other one.
            let from = seen_at - self.mixture.bending(lowest);
            // The part of the ring in which one sees a piece of the Sun.
            let reach = from * from + apart * apart - sun * sun;
            let share = if (from * apart).abs() < 1e-12 {
                f64::from(u8::from(reach < 0.0))
            } else {
                (reach / (2.0 * from.abs() * apart)).clamp(-1.0, 1.0).acos() / PI
            };
            let lowest_point = (radius + lowest) / (radius + top);
            let grazing = Sight {
                altitude: top,
                up: -(1.0 - lowest_point * lowest_point).sqrt(),
            };
            // The surface of a thing looks as bright through a lens as without it. So
            // only the size of the ring counts, against the size of the Sun.
            let size = 2.0 * seen_at * (thickness / distance) / (sun * sun);
            self.thinned(grazing) * share * size
        });
        rings.sum()
    }
}
// ANCHOR_END: ember

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skylight::tests::earth;

    const MOON: Eclipse = Eclipse {
        distance: 384.4e6,
        sun: 4.65e-3,
        apart: 0.0,
    };

    #[test]
    fn the_sun_stands_too_high_at_sunset() {
        // Tables for sailors have 34 minutes of arc, for a ray that ends on the ground.
        // The formula knows no temperatures, and this costs a minute.
        let minutes = (earth().bending(0.0) / 2.0).to_degrees() * 60.0;
        assert!((minutes - 34.0).abs() < 1.5, "{minutes}");
    }

    #[test]
    fn an_eclipsed_moon_is_red() {
        let sky = Sky::new(earth());
        let middle = sky.ember(MOON);
        assert!(
            middle.x > 10.0 * middle.y && middle.y > 10.0 * middle.z,
            "{middle}"
        );
        assert!((1e-6..1e-3).contains(&middle.x), "{middle}");
        // Near the edge of the shadow it is brighter and less red.
        let edge = sky.ember(Eclipse {
            apart: 11e-3,
            ..MOON
        });
        assert!(edge.x > middle.x && edge.z / edge.x > middle.z / middle.x);
    }

    #[test]
    fn nothing_is_bent_far_away_from_the_shadow() {
        let sky = Sky::new(earth());
        let beside = Eclipse { apart: 0.1, ..MOON };
        assert_eq!(sky.ember(beside), Colors::ZERO);
    }
}
