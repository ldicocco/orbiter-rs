//! The figures of Volume 3.

mod air;
mod flight;
mod ground;
mod light;

// The volume's own functions, so that the figures show what its programs compute.
#[allow(dead_code)]
#[path = "../../../volume-3/code/entry.rs"]
mod entry;
#[allow(dead_code)]
#[path = "../../../volume-3/code/high_air.rs"]
mod high_air;
#[allow(dead_code)]
#[path = "../../../volume-3/code/landing.rs"]
mod landing;
#[allow(dead_code)]
#[path = "../../../volume-3/code/path.rs"]
mod path;
#[allow(dead_code)]
#[path = "../../../volume-3/code/rocket.rs"]
mod rocket;
#[allow(dead_code)]
#[path = "../../../volume-3/code/wing.rs"]
mod wing;

use crate::Figure;

pub const FIGURES: &[Figure] = &[
    ("ch01-column", air::column),
    ("ch01-planets", air::planets),
    ("ch01-fall", air::fall_from_the_stratosphere),
    ("ch02-temperature", air::temperature),
    ("ch02-density", air::density),
    ("ch02-decay", air::decay),
    ("ch03-forces", flight::forces),
    ("ch03-coefficients", flight::coefficients),
    ("ch03-polar", flight::polar),
    ("ch03-wave", flight::wave),
    ("ch04-surfaces", flight::surfaces),
    ("ch04-trim", flight::trim),
    ("ch04-phugoid", flight::phugoid),
    ("ch05-ascent", flight::ascent),
    ("ch05-losses", flight::losses),
    ("ch05-max-q", flight::max_q),
    ("ch05-azimuth", flight::azimuth),
    ("ch06-corridor", flight::corridor),
    ("ch06-deceleration", flight::deceleration),
    ("ch06-heating", flight::heating),
    ("ch06-bank", flight::bank),
    ("ch07-levels", ground::levels),
    ("ch07-refinement", ground::refinement),
    ("ch07-sphere", ground::sphere),
    ("ch08-grid", ground::grid),
    ("ch08-interpolation", ground::interpolation),
    ("ch08-level", ground::level_for_altitude),
    ("ch08-mismatch", ground::mismatch),
    ("ch09-horizon", ground::horizon),
    ("ch09-errors", ground::errors),
    ("ch09-skirts", ground::skirts),
    ("ch10-gear", ground::gear),
    ("ch10-bounce", ground::bounce),
    ("ch10-friction", ground::friction),
    ("ch11-minkowski", ground::minkowski),
    ("ch11-tunnel", ground::tunnel),
    ("ch11-approach", ground::closest_approach),
    ("ch12-canaveral", ground::canaveral),
    ("ch12-curvature", ground::curvature),
    ("ch12-shapes", ground::building_shapes),
    ("ch12-train", ground::train_ride),
    ("ch13-ils", ground::instrument_landing),
    ("ch13-papi", ground::papi),
    ("ch13-approach", ground::two_approaches),
    ("ch13-great-circle", ground::great_circle),
    ("ch13-way", ground::way_home),
    ("ch13-energy", ground::energy_home),
    ("ch14-rayleigh", light::rayleigh),
    ("ch14-phase", light::phase),
    ("ch14-path", light::path),
    ("ch14-sunset", light::sunset),
    ("ch14-march", light::march),
    ("ch15-umbra", light::umbra),
    ("ch15-overlap", light::overlap),
    ("ch15-red", light::red),
    ("ch15-layer", light::layer),
    ("ch15-rings", light::rings),
    ("ch16-exhaust", light::exhaust),
    ("ch16-opacity", light::opacity),
    ("ch16-plasma", light::plasma),
    ("ch17-journey", light::journey),
    ("ch17-descent", light::descent),
    ("appa-regimes", flight::regimes),
    ("appc-children", ground::children),
];
