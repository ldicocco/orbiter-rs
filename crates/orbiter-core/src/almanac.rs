//! Where all bodies of a planetary system are at a date.
//!
//! Port of: Src/Orbiter/Celbody.cpp, Src/Orbiter/Psys.cpp
//! Not ported: bodies that move by integration, which the original has planned and not
//!   finished; the theories of small moons that exist only as programs for 32-bit Windows

use glam::DQuat;

use crate::constants::{DAY, GRAVITATIONAL_CONSTANT};
use crate::e15::E15;
use crate::elements::Orbit;
use crate::elp82::Elp82;
use crate::ephemeris::{Ephemeris, Point};
use crate::files::{FileError, FileProblem, Installation};
use crate::gravity::StateVector;
use crate::system::{CelestialBody, EpochElements, Spin, System};
use crate::tass17::Tass17;
use crate::vsop87::Vsop87;

// ANCHOR: mean
/// The simplest theory: an ellipse that never changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeanOrbit {
    orbit: Orbit,
    epoch: f64,
    /// The turn from the plane that the elements refer to, to the ecliptic.
    plane: DQuat,
}

impl MeanOrbit {
    /// The orbit with the elements from a file, for two bodies with this mass together.
    /// The elements refer to the ecliptic.
    pub fn new(source: &EpochElements, mass: f64) -> Self {
        Self {
            orbit: Orbit::new(source.elements, GRAVITATIONAL_CONSTANT * mass),
            epoch: source.epoch,
            plane: DQuat::IDENTITY,
        }
    }

    /// The same orbit with elements that refer to the equator of the parent.
    // DIVERGES: the original takes the equator of the day on which the simulation begins.
    // This is the equator of the date of the elements.
    pub fn on_equator(self, parent: &Spin) -> Self {
        Self {
            plane: parent.equator_at(self.epoch).rotation(),
            ..self
        }
    }
}

impl Ephemeris for MeanOrbit {
    fn state_at(&self, date: f64) -> StateVector {
        self.plane * self.orbit.state_at((date - self.epoch) * DAY)
    }

    fn point(&self) -> Point {
        Point::Barycenter
    }
}
// ANCHOR_END: mean

/// A star that has no theory: the barycenter of its system stays where it is.
struct Rest;

impl Ephemeris for Rest {
    fn state_at(&self, _date: f64) -> StateVector {
        StateVector::default()
    }

    fn point(&self) -> Point {
        Point::Barycenter
    }
}

// ANCHOR: almanac
/// A theory for each body of a system.
pub struct Almanac(Vec<Entry>);

struct Entry {
    parent: Option<usize>,
    mass: f64,
    theory: Box<dyn Ephemeris + Send + Sync>,
}
// ANCHOR_END: almanac

impl Almanac {
    // ANCHOR: read
    /// Finds the theories for all bodies. A body whose theory is unknown moves on its mean
    /// orbit.
    pub fn read(
        installation: &Installation,
        system: &System,
    ) -> Result<Self, FileError> {
        let entry = |body: &CelestialBody| {
            let parent = body.parent.map(|parent| &system.bodies[parent]);
            let theory = match (theory(installation, body)?, &body.orbit.elements) {
                (Some(theory), _) => theory,
                (None, Some(elements)) => {
                    let mass = body.mass + parent.map_or(0.0, |parent| parent.mass);
                    let orbit = MeanOrbit::new(elements, mass);
                    Box::new(match parent {
                        Some(parent) if elements.parent_equator => {
                            orbit.on_equator(&parent.spin)
                        }
                        _ => orbit,
                    })
                }
                (None, None) if parent.is_none() => Box::new(Rest),
                (None, None) => {
                    return Err(FileError {
                        path: format!("Config/{}.cfg", body.name).into(),
                        problem: FileProblem::Without("HasElements"),
                    });
                }
            };
            Ok(Entry {
                parent: body.parent,
                mass: body.mass,
                theory,
            })
        };
        system
            .bodies
            .iter()
            .map(entry)
            .collect::<Result<_, _>>()
            .map(Self)
    }
    // ANCHOR_END: read

    // ANCHOR: states
    /// The states of the centers of all bodies, in the order of [`System::bodies`], relative
    /// to the barycenter of the whole system. `date` is in Terrestrial Time.
    ///
    /// C++: `CelestialBody::RelTrueAndBaryState`, `AbsTrueState`.
    pub fn states_at(&self, date: f64) -> Vec<StateVector> {
        let mut states: Vec<_> = self
            .0
            .iter()
            .map(|entry| entry.theory.state_at(date))
            .collect();
        // DIVERGES: for Jupiter and Saturn the original has formulas of their own for the way
        // to the barycenter. They differ from this sum by some 300 meters and 3 kilometers.
        //
        // From the moons up: for every body, the mass of its family, and that mass times
        // the way from the body to the family's barycenter.
        let mut masses: Vec<_> = self.0.iter().map(|entry| entry.mass).collect();
        let mut moments = vec![StateVector::default(); self.0.len()];
        for (index, entry) in self.0.iter().enumerate().rev() {
            let to_barycenter = moments[index] * masses[index].recip();
            if entry.theory.point() == Point::Barycenter {
                states[index] = states[index] - to_barycenter;
            }
            if let Some(parent) = entry.parent {
                let barycenter = states[index] + to_barycenter;
                moments[parent] = moments[parent] + barycenter * masses[index];
                masses[parent] += masses[index];
            }
        }
        // From the Sun down: what was relative to the parent becomes absolute.
        for (index, entry) in self.0.iter().enumerate() {
            if let Some(parent) = entry.parent {
                states[index] = states[index] + states[parent];
            }
        }
        states
    }
    // ANCHOR_END: states
}

// ANCHOR: theory
/// The theory that a body's file asks for, if we have it.
fn theory(
    installation: &Installation,
    body: &CelestialBody,
) -> Result<Option<Box<dyn Ephemeris + Send + Sync>>, FileError> {
    let Some(name) = body.orbit.theory.as_deref() else {
        return Ok(None);
    };
    let limit = body.orbit.error_limit;
    if name == "Moon" {
        return Ok(Some(Box::new(Elp82::read(installation, limit)?)));
    }
    if let Some(planet) = Vsop87::read(installation, name, limit)? {
        return Ok(Some(Box::new(planet)));
    }
    if let Some(moon) = E15::read(installation, name)? {
        return Ok(Some(Box::new(moon)));
    }
    Ok(Tass17::read(installation, name)?.map(|moon| Box::new(moon) as _))
}
// ANCHOR_END: theory

#[cfg(test)]
mod tests {
    use glam::DVec3;

    use super::*;
    use crate::constants::MJD_J2000;
    use crate::elements::Elements;

    #[test]
    fn an_orbit_can_refer_to_the_equator() {
        let source = EpochElements {
            elements: Elements {
                semi_major_axis: 1e9,
                ..Elements::default()
            },
            epoch: MJD_J2000,
            parent_equator: true,
        };
        let spin = Spin {
            node: 1.0,
            obliquity: 0.5,
            ..Spin::default()
        };
        let orbit = MeanOrbit::new(&source, 1e26).on_equator(&spin);
        let pole = spin.attitude_at(MJD_J2000) * DVec3::Y;
        for day in 0..10 {
            let state = orbit.state_at(MJD_J2000 + f64::from(day));
            assert!(state.position.dot(pole).abs() < 1e-6);
            assert!(state.angular_momentum().dot(pole) > 0.0);
        }
    }
}
