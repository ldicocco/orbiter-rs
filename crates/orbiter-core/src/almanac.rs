//! Where all bodies of a planetary system are at a date.
//!
//! Port of: Src/Orbiter/Celbody.cpp, Src/Orbiter/Psys.cpp
//! Not ported: bodies that move by integration, which the original has planned and not
//!   finished; the theories of small moons that exist only as programs for 32-bit Windows

use std::sync::Arc;

use glam::DQuat;

use crate::constants::{DAY, GRAVITATIONAL_CONSTANT};
use crate::curves::Curve;
use crate::e15::E15;
use crate::elements::Orbit;
use crate::elp82::Elp82;
use crate::ephemeris::{Ephemeris, Point};
use crate::files::{FileError, FileProblem, Installation};
use crate::gravity::StateVector;
use crate::spice::{self, Edges, Kernels, Path};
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
    /// Its path from a file. It counts more than the theory, but it has an end.
    path: Option<Path>,
    theory: Box<dyn Ephemeris + Send + Sync>,
    /// How to follow the theory without asking it at every step, if it is a long sum.
    curve: Option<Curve>,
}
// ANCHOR_END: almanac

// ANCHOR: at
impl Entry {
    /// The state relative to the parent, and which point of the body it belongs to. If
    /// there is no file for this date, it comes from the `theory`.
    fn at(
        &self,
        date: f64,
        theory: impl FnOnce() -> StateVector,
    ) -> (StateVector, Point) {
        let from_file = self.path.as_ref().and_then(|path| path.state_at(date));
        from_file.map_or_else(
            || (theory(), self.theory.point()),
            |state| (state, Point::Center),
        )
    }
}
// ANCHOR_END: at

// ANCHOR: curves
/// The curves on which the bodies move during a flight, if their theories are long.
#[derive(Clone, Debug, Default)]
pub struct Curves(Vec<Option<Curve>>);

impl Almanac {
    /// New curves, for a flight or for a prediction.
    pub fn curves(&self) -> Curves {
        Curves(self.0.iter().map(|entry| entry.curve.clone()).collect())
    }

    /// Like [`Self::states_at`], but the long theories are asked only now and then.
    pub fn states_on(
        &self,
        Curves(curves): &mut Curves,
        date: f64,
    ) -> Vec<StateVector> {
        let entries = self.0.iter().zip(curves).map(|(entry, curve)| {
            let theory = entry.theory.as_ref();
            entry.at(date, || match curve {
                Some(curve) => curve.state_at(theory, date),
                None => theory.state_at(date),
            })
        });
        self.assemble(entries)
    }
}
// ANCHOR_END: curves

impl Almanac {
    // ANCHOR: read
    /// Finds the theories for all bodies. A body whose theory is unknown moves on its mean
    /// orbit.
    pub fn read(
        installation: &Installation,
        system: &System,
    ) -> Result<Self, FileError> {
        let kernels = Kernels::read(installation, system)?.map(Arc::new);
        let entry = |body: &CelestialBody| {
            let parent = body.parent.map(|parent| &system.bodies[parent]);
            let mass = body.mass + parent.map_or(0.0, |parent| parent.mass);
            let path = kernels.as_ref().and_then(|kernels| path(kernels, body));
            let theory = match theory(installation, body) {
                // An installation with kernels does not need the old theories.
                Err(missing) if is_spice(body) && missing.is_missing() => None,
                theory => theory?,
            };
            let curve = theory.as_deref().map(|theory| Curve::new(theory));
            let theory = theory.or_else(|| {
                let edges = Edges::new(path.as_ref()?, mass)?;
                Some(Box::new(edges) as _)
            });
            let theory = match (theory, &body.orbit.elements) {
                (Some(theory), _) => theory,
                (None, Some(elements)) => {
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
                    let problem = if is_spice(body) {
                        FileProblem::WithoutPath
                    } else {
                        FileProblem::Without("HasElements")
                    };
                    return Err(FileError {
                        path: format!("Config/{}.cfg", body.name).into(),
                        problem,
                    });
                }
            };
            Ok(Entry {
                parent: body.parent,
                mass: body.mass,
                path,
                theory,
                curve,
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
    /// The states of the centers of all bodies, in the order of [`System::bodies`],
    /// relative to the barycenter of the whole system. `date` is in Terrestrial Time.
    ///
    /// C++: `CelestialBody::RelTrueAndBaryState`, `AbsTrueState`.
    pub fn states_at(&self, date: f64) -> Vec<StateVector> {
        let entries = self.0.iter();
        self.assemble(entries.map(|it| it.at(date, || it.theory.state_at(date))))
    }

    /// Makes absolute states of centers from those of any points relative to the parents.
    fn assemble(
        &self,
        parts: impl Iterator<Item = (StateVector, Point)>,
    ) -> Vec<StateVector> {
        let (mut states, points): (Vec<_>, Vec<_>) = parts.unzip();
        // DIVERGES: for Jupiter and Saturn the original has formulas of their own for
        // the way to the barycenter. They differ from this sum by some 300 meters and 3
        // kilometers.
        //
        // From the moons up: for every body, the mass of its family, and that mass times
        // the way from the body to the family's barycenter.
        let mut masses: Vec<_> = self.0.iter().map(|entry| entry.mass).collect();
        let mut moments = vec![StateVector::default(); self.0.len()];
        for (index, entry) in self.0.iter().enumerate().rev() {
            let to_barycenter = moments[index] * masses[index].recip();
            if points[index] == Point::Barycenter {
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

    // ANCHOR: reach
    /// The first and the last date for which all paths from files are known. `None` if no
    /// body has one. At all other dates, theories and ellipses take their place.
    pub fn reach(&self) -> Option<[f64; 2]> {
        let paths = self.0.iter().filter_map(|entry| entry.path.as_ref());
        let spans = paths.map(|path| path.reach);
        spans.reduce(|[a, b], [c, d]| [a.max(c), b.min(d)])
    }
    // ANCHOR_END: reach
}

// ANCHOR: from_file
/// Whether the file of a body asks for a kernel.
fn is_spice(body: &CelestialBody) -> bool {
    let theory = body.orbit.theory.as_deref();
    theory.is_some_and(|name| name.eq_ignore_ascii_case(spice::THEORY))
}

/// The path of a body, if its file asks for one and the kernels have it.
fn path(kernels: &Arc<Kernels>, body: &CelestialBody) -> Option<Path> {
    let names = body.orbit.target.as_ref().filter(|_| is_spice(body))?;
    let [body, origin] = names.each_ref().map(|name| spice::number_of(name));
    Path::new(kernels, body?, origin?)
}
// ANCHOR_END: from_file

// ANCHOR: theory
/// The theory that a body's file asks for, if we have it.
fn theory(
    installation: &Installation,
    body: &CelestialBody,
) -> Result<Option<Box<dyn Ephemeris + Send + Sync>>, FileError> {
    let name = match body.orbit.theory.as_deref() {
        // A kernel ends somewhere. What comes then is the theory with the same name.
        Some(_) if is_spice(body) => &body.name,
        Some(name) => name,
        None => return Ok(None),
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
