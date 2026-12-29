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
//! | Where is a ship after some time? | [`kepler`], [`elements`] for one planet; [`gravity`], [`sources`], [`harmonics`], [`integrators`] for everything else; [`flight`], [`encke`] among moving planets; [`forecast`] ahead of the clock |
//! | Where are the planets and moons? | [`almanac`] for all of them; [`vsop87`], [`elp82`], [`e15`], [`tass17`] for one theory; [`ephemeris`] to ask it often |
//! | Which way is up, and what is below? | [`frames`], [`attitude`], [`rotation`], [`ground`] |
//! | How high is the ground, and what covers it? | [`tiles`], [`archive`], [`elevation`]; [`cover`], [`patch`] |
//! | How does a ship turn, and what is it made of? | [`attitude`], [`rigid`]; [`vessel`], [`ships`], [`engine`] |
//! | What does the air do? | [`atmosphere`], [`jacchia`]; [`aerodynamics`], [`surroundings`] |
//! | What happens if a ship touches something? | [`contact`] for the ground; [`hull`], [`collision`] for another ship |
//! | How does a ship get somewhere else? | [`maneuvers`], [`lambert`] |
//! | How do ships meet, and how do they stay together? | [`rendezvous`], [`docking`], [`composite`], [`attachment`] |
//! | What does the pilot see, and who helps? | [`mfd`], [`hud`], [`sketch`], [`canvas`]; [`radio`], [`autopilot`] |
//! | What day is it, and how far is that? | [`time`], [`dates`]; [`units`] |
//! | What is in the original's files? | [`files`], [`config`], [`table`], [`system`], [`scenario`], [`stars`], [`constellations`] |
//! | What does a body look like, and from where? | [`looks`], [`pictures`], [`sunlight`]; [`skylight`], [`clouds`]; [`mesh`], [`animation`], [`exhaust`]; [`camera`] |
//! | Where does a small body keep up with two large ones? | [`lagrange`] |

pub mod aerodynamics;
pub mod almanac;
pub mod animation;
pub mod archive;
pub mod atlas;
pub mod atmosphere;
pub mod attachment;
pub mod attitude;
pub mod autopilot;
pub mod base;
pub mod bodies;
pub mod camera;
pub mod canvas;
pub mod clouds;
pub mod collision;
pub mod composite;
pub mod config;
pub mod constants;
pub mod constellations;
pub mod contact;
pub mod cover;
pub mod dates;
pub mod docking;
pub mod e15;
pub mod elements;
pub mod elevation;
pub mod elp82;
pub mod encke;
pub mod engine;
pub mod ephemeris;
pub mod exhaust;
pub mod files;
pub mod flight;
pub mod forecast;
pub mod frames;
pub mod gravity;
pub mod ground;
pub mod ground_track;
pub mod harmonics;
pub mod hud;
pub mod hull;
pub mod integrators;
pub mod jacchia;
pub mod kepler;
pub mod lagrange;
pub mod lambert;
pub mod looks;
pub mod maneuvers;
pub mod mesh;
pub mod mfd;
pub mod patch;
pub mod pictures;
pub mod radio;
pub mod rendezvous;
pub mod rigid;
pub mod rotation;
pub mod scenario;
pub mod ships;
pub mod sketch;
pub mod skylight;
pub mod sources;
pub mod stars;
pub mod stations;
pub mod sunlight;
pub mod surroundings;
pub mod system;
pub mod table;
pub mod tass17;
pub mod tiles;
pub mod time;
pub mod units;
pub mod vessel;
pub mod vsop87;

pub use glam;
