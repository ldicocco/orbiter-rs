//! The figures of Volume 4.

mod application;
mod everywhere;
mod open;
mod ships;
mod times;

use crate::Figure;

pub const FIGURES: &[Figure] = &[
    ("ch01-scramjet", ships::scramjet),
    ("ch01-corridor", ships::corridor),
    ("ch02-areas", ships::panel_areas),
    ("ch02-atlas", ships::atlas),
    ("ch03-pick", ships::pick),
    ("ch03-lever", ships::lever),
    ("ch03-glass", ships::glass),
    ("ch04-pods", ships::pods),
    ("ch04-lift", ships::lift_with_cargo),
    ("ch04-balance", ships::cargo_balance),
    ("ch05-masses", ships::shuttle_masses),
    ("ch05-balance", ships::shuttle_balance),
    ("ch05-ascent", ships::shuttle_ascent),
    ("ch05-acceleration", ships::shuttle_acceleration),
    ("ch05-arm", ships::shuttle_arm),
    ("ch06-dead-zone", application::dead_zone),
    ("ch07-date", application::change_the_date),
    ("ch08-interpolation", application::interpolation),
    ("ch08-samples", application::samples),
    ("ch08-corner", application::corner),
    ("ch09-fading", application::fading),
    ("ch09-cone", application::mach_cone),
    ("ch09-arrivals", application::arrivals),
    ("ch10-wheel", open::wheel),
    ("ch10-tilt", open::tilt),
    ("ch11-threads", open::threads),
    ("ch11-hover", open::hover),
    ("ch11-looks", open::looks),
    ("ch12-chebyshev", open::chebyshev),
    ("ch12-fit", open::taylor),
    ("ch12-terms", open::terms),
    ("ch12-intervals", open::intervals),
    ("ch13-lanes", times::lanes),
    ("ch13-ships", times::ships),
    ("ch13-sweep", times::sweep),
    ("ch13-steps", times::air_steps),
    ("ch15-months", everywhere::months),
    ("ch15-speed", everywhere::radial_speed),
    ("ch16-lines", everywhere::lines_of_code),
    ("ch16-recordings", everywhere::recordings),
];
