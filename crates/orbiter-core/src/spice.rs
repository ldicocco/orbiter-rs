//! Planets and moons from the kernels of NASA.
//!
//! Port of: Src/Celbody/SPICE/spice.cpp
//! Not ported: the keys `GM` and `GMSystem`, because our files have the masses, and
//!   `Beginning` and `Ending`, because the kernels say themselves for which time they hold;
//!   the reading of a whole year in advance

use std::fs::File;
use std::io::BufReader;
use std::iter::successors;
use std::sync::Arc;

use glam::DVec3;

use crate::constants::{DAY, GRAVITATIONAL_CONSTANT, MJD_J2000};
use crate::elements::Orbit;
use crate::ephemeris::Ephemeris;
use crate::files::{FileError, FileProblem, Installation};
use crate::gravity::StateVector;
use crate::spk::{Segment, Spk};
use crate::system::System;

/// The name of this theory in the files of the bodies.
pub const THEORY: &str = "spice";

// ANCHOR: names
/// The planets and their moons, as JPL counts them. The barycenter of the fifth planet with
/// all its moons is 5, the planet itself 599, and its first moon 501.
const PLANETS: [(&str, &[&str]); 9] = [
    ("MERCURY", &[]),
    ("VENUS", &[]),
    ("EARTH", &["MOON"]),
    ("MARS", &["PHOBOS", "DEIMOS"]),
    (
        "JUPITER",
        &[
            "IO", "EUROPA", "GANYMEDE", "CALLISTO", "AMALTHEA", "HIMALIA",
        ],
    ),
    (
        "SATURN",
        &[
            "MIMAS",
            "ENCELADUS",
            "TETHYS",
            "DIONE",
            "RHEA",
            "TITAN",
            "HYPERION",
            "IAPETUS",
            "PHOEBE",
        ],
    ),
    (
        "URANUS",
        &["ARIEL", "UMBRIEL", "TITANIA", "OBERON", "MIRANDA"],
    ),
    (
        "NEPTUNE",
        &[
            "TRITON", "NEREID", "NAIAD", "THALASSA", "DESPINA", "GALATEA", "LARISSA",
            "PROTEUS",
        ],
    ),
    ("PLUTO", &["CHARON", "NIX", "HYDRA"]),
];

/// The number that JPL gave a body. For all others, a file can name the number itself.
/// C++: `get_id`.
pub fn number_of(name: &str) -> Option<i32> {
    let name = name.to_uppercase();
    let words: Vec<_> = name.split_whitespace().collect();
    let planets = || PLANETS.iter().zip(1..);
    let planet = |name| planets().find(|((planet, _), _)| *planet == name);
    match words[..] {
        ["SSB"] | ["SOLAR", "SYSTEM", "BARYCENTER"] => Some(0),
        ["SUN"] => Some(10),
        ["CERES"] => Some(2_000_001),
        ["VESTA"] => Some(2_000_004),
        [name, "BARYCENTER"] => planet(name).map(|(_, number)| number),
        [name] => {
            let moon = || {
                planets().find_map(|((_, moons), planet)| {
                    let (_, moon) =
                        moons.iter().zip(1..).find(|(moon, _)| **moon == name)?;
                    Some(planet * 100 + moon)
                })
            };
            let itself = planet(name).map(|(_, number)| number * 100 + 99);
            itself.or_else(moon).or_else(|| name.parse().ok())
        }
        _ => None,
    }
}
// ANCHOR_END: names

// ANCHOR: kernels
/// All kernels of an installation. If two of them know the same, the later one counts.
pub struct Kernels(Vec<Spk>);

impl Kernels {
    /// Opens the kernels that the files of the bodies name. `None` if there are no names.
    /// The original gives them once, in the file of the Sun.
    pub fn read(
        installation: &Installation,
        system: &System,
    ) -> Result<Option<Self>, FileError> {
        let names = system.bodies.iter().flat_map(|body| &body.orbit.kernels);
        // The others have texts: leap seconds, and how bodies turn. We know both.
        let is_path = |name: &&String| name.to_lowercase().ends_with(".bsp");
        let kernels: Vec<_> = names
            .filter(is_path)
            .map(|name| {
                let path = installation.find(name)?;
                let wrong = |problem| FileError {
                    path: path.clone(),
                    problem,
                };
                let file = File::open(&path)
                    .map_err(|error| wrong(FileProblem::Unreadable(error)))?;
                Spk::new(BufReader::new(file))
                    .map_err(|error| wrong(FileProblem::NotAKernel(error)))
            })
            .collect::<Result<_, _>>()?;
        Ok((!kernels.is_empty()).then_some(Self(kernels)))
    }
    // ANCHOR_END: kernels

    /// The paths in all kernels, the one that counts first.
    pub fn segments(&self) -> impl Iterator<Item = &Segment> {
        self.0
            .iter()
            .rev()
            .flat_map(|spk| spk.segments().iter().rev())
    }

    // ANCHOR: state
    /// Where a body is, as seen from another one. `None` if the kernels do not know.
    /// C++: `spkgeo_c` of CSPICE.
    pub fn state_at(
        &self,
        body: i32,
        origin: i32,
        seconds: f64,
    ) -> Option<StateVector> {
        /// More steps are not necessary, and a damaged file could lead in a circle.
        const MOST: usize = 8;
        // From a body to its barycenter, and on to that of the solar system, with the
        // state of the body as seen from there.
        let climb = |body| {
            let up = move |&(station, state): &(i32, StateVector)| {
                let mut kernels = self.0.iter().rev();
                let (center, step) =
                    kernels.find_map(|spk| spk.state_at(station, seconds))?;
                Some((center, state + step))
            };
            successors(Some((body, StateVector::default())), up).take(MOST)
        };
        let way: Vec<_> = climb(body).collect();
        climb(origin).find_map(|(station, origin)| {
            let (_, body) = way.iter().find(|(other, _)| *other == station)?;
            Some(*body - origin)
        })
    }
    // ANCHOR_END: state

    // ANCHOR: reach
    /// The seconds for which the way between two bodies is known.
    fn reach(&self, body: i32, origin: i32) -> Option<[f64; 2]> {
        let span = |body| {
            let spans = self.segments().filter(move |path| path.body == body);
            let spans = spans.map(|path| path.span);
            spans.reduce(|[a, b], [c, d]| [a.min(c), b.max(d)])
        };
        // The barycenter of the solar system rests, and has no path.
        let spans = [body, origin].into_iter().filter(|body| *body != 0);
        spans.map(span).reduce(|one, other| {
            let ([a, b], [c, d]) = (one?, other?);
            Some([a.max(c), b.min(d)])
        })?
    }
    // ANCHOR_END: reach
}

// ANCHOR: ecliptic
/// From the axes and units of the kernels to those of Orbiter: from the equator of J2000
/// to the ecliptic, from right-handed axes to left-handed ones, and to meters.
fn to_orbiter(state: StateVector) -> StateVector {
    /// The angle between equator and ecliptic that SPICE has for its `ECLIPJ2000`, in
    /// arcseconds.
    const TILT: f64 = 84381.448;
    let (sin, cos) = (TILT / 3600.0).to_radians().sin_cos();
    let turn = |v: DVec3| {
        let (y, z) = (cos * v.y + sin * v.z, cos * v.z - sin * v.y);
        DVec3::new(v.x, z, y) * 1000.0
    };
    StateVector {
        position: turn(state.position),
        velocity: turn(state.velocity),
    }
}
// ANCHOR_END: ecliptic

// ANCHOR: path
/// A body in the kernels, and the one from which it is seen.
#[derive(Clone)]
pub struct Path {
    kernels: Arc<Kernels>,
    body: i32,
    origin: i32,
    /// The first and the last date for which it is known.
    pub reach: [f64; 2],
}

impl Path {
    /// The path of a body. `None` if the kernels have never heard of it.
    pub fn new(kernels: &Arc<Kernels>, body: i32, origin: i32) -> Option<Self> {
        let [begin, end] = kernels.reach(body, origin)?;
        // A date is not exact to the last microsecond, so the ends are a millisecond inside.
        let date = |seconds| MJD_J2000 + seconds / DAY;
        Some(Self {
            kernels: Arc::clone(kernels),
            body,
            origin,
            reach: [begin + 1e-3, end - 1e-3].map(date),
        })
    }

    /// The state relative to the origin, at a date in Terrestrial Time. `None` before the
    /// kernel begins and after it has ended. C++: `SpiceBody::clbkEphemeris`.
    // The clocks of the kernels run with the barycenter of the solar system. They differ
    // from Terrestrial Time by up to two milliseconds, and nobody here corrects that.
    pub fn state_at(&self, date: f64) -> Option<StateVector> {
        let seconds = (date - MJD_J2000) * DAY;
        let state = self.kernels.state_at(self.body, self.origin, seconds)?;
        Some(to_orbiter(state))
    }
}
// ANCHOR_END: path

// ANCHOR: edges
/// What a body does before its kernel begins and after it has ended, if there is no other
/// theory: it stays on the ellipse on which it was last seen.
/// C++: `SpiceBody::elts_begin`, `elts_end`.
#[derive(Clone, Copy, Debug)]
pub struct Edges {
    dates: [f64; 2],
    orbits: [Orbit; 2],
}

impl Edges {
    /// The ellipses at both ends of a path, for two bodies with this mass together.
    pub fn new(path: &Path, mass: f64) -> Option<Self> {
        let dates = path.reach;
        let orbit = |date| {
            let state = path.state_at(date)?;
            Some(Orbit::from_state(state, GRAVITATIONAL_CONSTANT * mass))
        };
        let [first, last] = dates.map(orbit);
        Some(Self {
            dates,
            orbits: [first?, last?],
        })
    }
}

impl Ephemeris for Edges {
    fn state_at(&self, date: f64) -> StateVector {
        let [begin, end] = self.dates;
        let near = usize::from(date > (begin + end) / 2.0);
        self.orbits[near].state_at((date - self.dates[near]) * DAY)
    }
}
// ANCHOR_END: edges

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_near, cases, file, number, numbers, section};

    use super::*;

    /// Two months of the large bodies, which `tools/kernels.py` has cut out of JPL's
    /// kernels.
    fn winter() -> Kernels {
        let file = File::open(file("winter.bsp")).expect("a file");
        Kernels(vec![Spk::new(BufReader::new(file)).expect("a kernel")])
    }

    // ANCHOR: test_cspice
    /// Our states and those of NASA's library, from the same file.
    #[test]
    fn states_agree_with_cspice() {
        let kernels = winter();
        for case in cases(&section("spice", "states")) {
            let [body, center] = ["body", "center"]
                .map(|key| case[key].as_i64().expect("a number") as i32);
            let state = kernels.state_at(body, center, number(&case["seconds"]));
            let state = state.expect("a state");
            let golden = StateVector::from(numbers::<6>(&case["state"]));
            // Both compute the same, except for the last digits.
            if case["frame"] == "J2000" {
                assert_near(state.position, golden.position.into(), 4e-15);
                assert_near(state.velocity, golden.velocity.into(), 1e-13);
            } else {
                let turned = |v: DVec3| DVec3::new(v.x, v.z, v.y) * 1000.0;
                let state = to_orbiter(state);
                assert_near(state.position, turned(golden.position).into(), 4e-15);
                assert_near(state.velocity, turned(golden.velocity).into(), 1e-13);
            }
        }
    }
    // ANCHOR_END: test_cspice

    #[test]
    fn every_name_in_the_originals_files_has_its_number() {
        let names = section("spice", "names");
        let names = names.as_object().expect("names");
        assert!(names.len() > 40);
        for (name, number) in names {
            let number = number
                .as_i64()
                .and_then(|number| i32::try_from(number).ok());
            assert_eq!(number_of(name), number, "{name}");
        }
        assert_eq!(number_of(" earth   barycenter "), Some(3));
        assert_eq!(number_of("-31"), Some(-31));
        assert_eq!(number_of("Planet Nine"), None);
    }

    #[test]
    fn a_path_ends_where_its_shortest_part_ends() {
        let kernels = Arc::new(winter());
        let reach = |body, origin| {
            let [begin, end] = Path::new(&kernels, body, origin)?.reach;
            Some([begin.round(), end.round()])
        };
        // 1 December 2026 to 1 February 2027.
        assert_eq!(reach(301, 399), Some([61375.0, 61437.0]));
        assert_eq!(reach(10, 0), Some([61375.0, 61437.0]));
        assert_eq!(reach(501, 399), Some([61406.0, 61410.0]));
        assert_eq!(reach(401, 499), None);
    }

    #[test]
    fn outside_of_the_kernel_the_last_ellipse_goes_on() {
        let kernels = Arc::new(winter());
        let path = Path::new(&kernels, 399, 10).expect("a path");
        let edges = Edges::new(&path, 1.98892e30).expect("two ellipses");
        for (edge, outside) in path.reach.into_iter().zip([-1.0, 1.0]) {
            assert!(path.state_at(edge + outside).is_none());
            let last = path.state_at(edge).expect("a state");
            assert_near(edges.state_at(edge).position, last.position.into(), 1e-13);
            // After a day, the Earth is where its velocity leads, except for the pull of
            // the Sun: half a square day times 6 mm/s².
            let next = edges.state_at(edge + outside);
            let straight = last.position + last.velocity * (outside * DAY);
            let fallen = (next.position - straight).length();
            assert!((2.1e7..2.4e7).contains(&fallen), "{fallen}");
        }
    }
}
