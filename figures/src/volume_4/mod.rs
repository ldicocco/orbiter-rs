//! The figures of Volume 4.

mod application;
mod everywhere;
mod open;
mod ships;

use crate::Figure;

pub const FIGURES: &[Figure] = &[
    ("ch01-scramjet", ships::scramjet),
    ("ch01-corridor", ships::corridor),
    ("ch02-areas", ships::panel_areas),
    ("ch02-atlas", ships::atlas),
    ("ch03-pick", ships::pick),
    ("ch03-glass", ships::glass),
    ("ch04-pods", ships::pods),
    ("ch04-lift", ships::lift_with_cargo),
    ("ch05-masses", ships::shuttle_masses),
    ("ch05-balance", ships::shuttle_balance),
    ("ch05-ascent", ships::shuttle_ascent),
    ("ch05-acceleration", ships::shuttle_acceleration),
    ("ch06-launchpad", application::launchpad),
    ("ch07-date", application::change_the_date),
    ("ch08-interpolation", application::interpolation),
    ("ch08-samples", application::samples),
    ("ch09-fading", application::fading),
    ("ch09-cone", application::mach_cone),
    ("ch10-wheel", open::wheel),
    ("ch11-threads", open::threads),
    ("ch12-chebyshev", open::chebyshev),
    ("ch12-fit", open::fit),
    ("ch12-intervals", open::intervals),
    ("ch13-budget", everywhere::budget),
    ("ch13-forces", everywhere::force_evaluations),
    ("ch16-lines", everywhere::lines_of_code),
];
