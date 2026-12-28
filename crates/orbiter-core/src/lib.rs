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
//! frames (Volume 1, Appendix C).

pub mod bodies;
pub mod constants;
pub mod dates;
pub mod frames;
pub mod time;

pub use glam;
