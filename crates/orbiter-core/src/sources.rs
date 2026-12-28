//! The gravity of many bodies at once, and who of them matters.
//!
//! Port of: Src/Orbiter/Psys.cpp, Src/Orbiter/Rigidbody.cpp
//! Not ported: the list that a ship keeps and renews every minute; here it is made anew
//!   for every step

use glam::DVec3;

use crate::gravity::pull;

// ANCHOR: source
/// A round body that pulls.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Source {
    /// Where it is, as seen from the body to which everything refers.
    pub position: DVec3,
    /// Its gravitational parameter, in m³/s².
    pub mu: f64,
}

impl Source {
    /// The acceleration of a ship at `position`.
    pub fn pull(&self, position: DVec3) -> DVec3 {
        pull(self.position - position, self.mu)
    }
}
// ANCHOR_END: source

impl Source {
    // ANCHOR: tide
    /// How much more the body pulls at `position` than in the origin.
    ///
    /// It is `pull(position) - pull(origin)`, without subtracting two numbers that are
    /// nearly equal.
    pub fn tide(&self, position: DVec3) -> DVec3 {
        let way = self.position - position;
        let far = self.position.length();
        // The square of `way` is that of `far`, times 1 + q.
        let q = position.dot(position - 2.0 * self.position) / (far * far);
        let ratio = way.length() / far;
        // (1 + q)^(3/2) - 1
        let f = q * (3.0 + q * (3.0 + q)) / (1.0 + ratio * ratio * ratio);
        let distance = way.length();
        (position + self.position * f) * (-self.mu / (distance * distance * distance))
    }
    // ANCHOR_END: tide
}

// ANCHOR: acceleration
/// The acceleration of a ship as seen from a body in the origin, which falls in the pull of
/// the `others` too.
// DIVERGES: the original adds all pulls in the frame of the solar system and moves the
// planets on their own. There, a body that is not in the ship's list still pulls at the
// planet, but not at the ship.
pub fn acceleration(
    position: DVec3,
    mu: f64,
    others: impl IntoIterator<Item = Source>,
) -> DVec3 {
    others
        .into_iter()
        .map(|other| other.tide(position))
        .fold(pull(-position, mu), |sum, tide| sum + tide)
}
// ANCHOR_END: acceleration

// ANCHOR: dominant
/// The index of the body that pulls the most at `position`, and its share of the sum of all
/// pulls. C++: `GetDominantGravitySource`.
pub fn dominant(position: DVec3, sources: &[Source]) -> Option<(usize, f64)> {
    let pulls = || sources.iter().map(|source| source.pull(position).length());
    let (index, most) = pulls()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.total_cmp(b))?;
    Some((index, most / pulls().sum::<f64>()))
}
// ANCHOR_END: dominant

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, assert_near};

    use super::*;

    const EARTH: f64 = 3.986e14;
    const MOON: Source = Source {
        position: DVec3::new(3.0e8, 2.0e7, -2.2e8),
        mu: 4.9028e12,
    };
    const SUN: Source = Source {
        position: DVec3::new(-1.0e11, 1.0e6, 1.1e11),
        mu: 1.327_124e20,
    };

    // ANCHOR: test_tide
    #[test]
    fn a_tide_is_the_difference_of_two_pulls() {
        let ship = DVec3::new(2.5e8, -3.0e7, 1.0e8);
        for source in [MOON, SUN] {
            let difference = source.pull(ship) - source.pull(DVec3::ZERO);
            assert_near(source.tide(ship), difference.into(), 1e-12);
        }
    }

    #[test]
    fn a_tide_keeps_its_digits_over_one_meter() {
        let distance = SUN.position.length();
        let along = SUN.position / distance;
        let tide = SUN.tide(along).dot(along);
        // The first terms of the series in 1 / distance.
        let expected = SUN.mu * (2.0 + 3.0 / distance) / distance.powi(3);
        assert_close(tide, expected, 1e-15);
    }
    // ANCHOR_END: test_tide

    // ANCHOR: test_centers
    #[test]
    fn it_does_not_matter_from_where_we_look() {
        let ship = DVec3::new(2.9e8, 1.0e7, -2.0e8);
        let from_earth = acceleration(ship, EARTH, [MOON, SUN]);
        let of_moon = acceleration(MOON.position, EARTH + MOON.mu, [SUN]);
        let seen_from_moon = |position: DVec3, mu: f64| Source {
            position: position - MOON.position,
            mu,
        };
        let others = [
            seen_from_moon(DVec3::ZERO, EARTH),
            seen_from_moon(SUN.position, SUN.mu),
        ];
        let from_moon = acceleration(ship - MOON.position, MOON.mu, others);
        assert_near(from_earth - of_moon, from_moon.into(), 1e-14);
    }
    // ANCHOR_END: test_centers

    #[test]
    fn the_sun_pulls_the_moon_more_than_the_earth_does() {
        let sources = [
            SUN,
            Source {
                mu: EARTH,
                ..Source::default()
            },
        ];
        let strongest = |place| dominant(place, &sources).map(|(index, _)| index);
        assert_eq!(strongest(MOON.position), Some(0));
        assert_eq!(strongest(MOON.position / 2.0), Some(1));
        assert_eq!(dominant(DVec3::X, &[]), None);
    }
}
