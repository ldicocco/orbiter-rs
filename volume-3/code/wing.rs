//! The wing of the Delta-glider, without the glider.

use std::sync::LazyLock;

use orbiter_core::aerodynamics::{Airfoil, Coefficients};
use orbiter_core::ships;

/// The wing, as the ship has it.
pub static WING: LazyLock<Airfoil> =
    LazyLock::new(|| ships::delta_glider(false).airframe.airfoils.swap_remove(0));

/// Its coefficients at an angle of attack in radians and a Mach number.
pub fn delta_glider(angle: f64, mach: f64) -> Coefficients {
    WING.profile.at(angle, mach)
}

/// The slowest speed at which it carries a weight in newtons in air of this density, in
/// m/s: with the angle of 20 degrees, at which it lifts most.
pub fn slowest(weight: f64, density: f64) -> f64 {
    let lift = delta_glider(20f64.to_radians(), 0.0).lift;
    (2.0 * weight / (density * WING.area * lift)).sqrt()
}
