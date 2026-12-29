//! The mathematics and physics of the simulator: functions of their arguments, in `f64`,
//! without an engine, a window or a clock of their own.
//!
//! New: the original has no such layer; its classes mix physics, state and drawing.
//!
//! Every formula here can be tested by itself, against the original's results
//! (`orbiter-golden`) or against a calculation by hand. The world made of entities is in
//! `orbiter-sim`, the pictures are in `orbiter-view`.
//!
//! Lengths are in meters, times in seconds, masses in kilograms, angles in radians, and
//! dates are Modified Julian Dates in days. Vectors are in the original's left-handed
//! frames, with y toward the north (Volume 1, Appendix C).
//!
//! # An orbit
//!
//! ```
//! use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
//! use orbiter_core::elements::Orbit;
//! use orbiter_core::glam::DVec3;
//! use orbiter_core::gravity::StateVector;
//!
//! // A ship 400 km above the Earth, a little too fast for a circle.
//! let ship = StateVector {
//!     position: DVec3::X * 6.771e6,
//!     velocity: DVec3::Z * 7.8e3,
//! };
//! let orbit = Orbit::from_state(ship, GRAVITATIONAL_CONSTANT * 5.973698968e24);
//!
//! let highest = orbit.apoapsis_distance().expect("a closed orbit");
//! assert_eq!((highest / 1e3).round(), 7240.0);
//! ```
//!
//! # The solar system
//!
//! The catalogue of bodies and the coefficients of their theories come from an
//! installation of Orbiter. This crate contains none of its files.
//!
//! ```no_run
//! use orbiter_core::almanac::Almanac;
//! use orbiter_core::dates::Date;
//! use orbiter_core::files::Installation;
//! use orbiter_core::system::System;
//!
//! let orbiter = Installation::new("/path/to/Orbiter");
//! let system = System::read(&orbiter, "Sol")?;
//! let almanac = Almanac::read(&orbiter, &system)?;
//!
//! let states = almanac.states_at(Date::new(2026, 12, 28).mjd());
//! for (body, state) in system.bodies.iter().zip(&states) {
//!     println!("{} is at {}", body.name, state.position);
//! }
//! # Ok::<(), orbiter_core::files::FileError>(())
//! ```
//!
//! The example `positions` makes a table of it, with the ships of a scenario.
//!
//! # Where to find what
//!
//! | Question | Modules |
//! |---|---|
//! | Where is a ship after some time? | [`kepler`], [`elements`] for one planet; [`gravity`], [`sources`], [`harmonics`], [`integrators`] for everything else; [`flight`], [`encke`] among moving planets |
//! | Where are the planets and moons? | [`almanac`] for all of them; [`vsop87`], [`elp82`], [`e15`], [`tass17`] for one theory; [`ephemeris`] to ask it often |
//! | Which way is up, and what is below? | [`frames`], [`rotation`], [`ground`] |
//! | What day is it, and how far is that? | [`time`], [`dates`]; [`units`] |
//! | What is in the original's files? | [`files`], [`config`], [`table`], [`system`], [`scenario`], [`stars`], [`constellations`] |
//! | What does a body look like, and from where? | [`looks`], [`pictures`], [`sunlight`]; [`camera`] |
//! | Where does a small body keep up with two large ones? | [`lagrange`] |

pub mod almanac;
pub mod bodies;
pub mod camera;
pub mod config;
pub mod constants;
pub mod constellations;
pub mod dates;
pub mod e15;
pub mod elements;
pub mod elp82;
pub mod encke;
pub mod ephemeris;
pub mod files;
pub mod flight;
pub mod frames;
pub mod gravity;
pub mod ground;
pub mod harmonics;
pub mod integrators;
pub mod kepler;
pub mod lagrange;
pub mod looks;
pub mod pictures;
pub mod rotation;
pub mod scenario;
pub mod sources;
pub mod stars;
pub mod sunlight;
pub mod system;
pub mod table;
pub mod tass17;
pub mod time;
pub mod units;
pub mod vsop87;

pub use glam;
