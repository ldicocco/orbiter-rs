//! The push of sunlight.
//!
//! Port of: Src/Orbiter/Psys.cpp, Src/Orbiter/Vessel.cpp, Src/Vessel/Solarsail/Solarsail.cpp

use std::f64::consts::PI;

use glam::DVec3;

use crate::constants::SPEED_OF_LIGHT;

// ANCHOR: flux
/// The power of the Sun, in watts.
pub const SOLAR_POWER: f64 = 3.846e26;

/// The momentum that light carries through a square meter in a second, for a place as seen
/// from the center of the Sun. This is a pressure, in pascals, with the direction of the
/// light. C++: `PlanetarySystem::GetMomentumFlux`.
pub fn momentum_flux(from_sun: DVec3) -> DVec3 {
    let distance = from_sun.length();
    let pressure = SOLAR_POWER / (4.0 * PI * distance.powi(2) * SPEED_OF_LIGHT);
    from_sun * (pressure / distance)
}
// ANCHOR_END: flux

// ANCHOR: hull
/// The push on a ship of which only the size is known, in newtons. A black square of
/// this size would feel one time the flux, a mirror two times.
/// C++: `VESSEL3::clbkGetRadiationForce`.
pub fn on_hull(flux: DVec3, size: f64) -> DVec3 {
    const BETWEEN: f64 = 1.5;
    flux * (BETWEEN * size.powi(2))
}
// ANCHOR_END: hull

// ANCHOR: mirror
/// The push on a flat mirror with an area in m². It goes straight away from the lit side,
/// whichever of the two this is. The normal has the length 1.
// DIVERGES: the original counts the angle between light and mirror only once. A mirror that
// is turned away also catches less light.
pub fn on_mirror(flux: DVec3, normal: DVec3, area: f64) -> DVec3 {
    let pressure = flux.length();
    if pressure == 0.0 {
        return DVec3::ZERO;
    }
    let slant = flux.dot(normal) / pressure;
    normal * (2.0 * pressure * area * slant * slant.abs())
}
// ANCHOR_END: mirror

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_close;

    use super::*;
    use crate::constants::ASTRONOMICAL_UNIT;

    #[test]
    fn light_is_weak_near_the_earth() {
        let flux = momentum_flux(DVec3::X * ASTRONOMICAL_UNIT);
        // The measured 1361 W/m², divided by the speed of light, are 4.54 µPa.
        assert_close(flux.x, 1361.0 / SPEED_OF_LIGHT, 0.006);
        let far = momentum_flux(DVec3::NEG_Y * 2.0 * ASTRONOMICAL_UNIT);
        assert_close(far.y, -flux.x / 4.0, 1e-14);
    }

    // ANCHOR: test_mirror
    #[test]
    fn a_mirror_pushes_away_from_its_lit_side() {
        let flux = DVec3::Z * 3.0;
        assert_eq!(on_mirror(flux, DVec3::Z, 2.0), DVec3::Z * 12.0);
        // It does not matter which side of the sheet somebody calls the front.
        assert_eq!(on_mirror(flux, -DVec3::Z, 2.0), DVec3::Z * 12.0);
        // Half the light, and half of its push is along the normal.
        let slanted = on_mirror(flux, DVec3::new(0.0, 1.0, 1.0).normalize(), 2.0);
        assert_close(slanted.length(), 6.0, 1e-14);
        assert_eq!(on_mirror(flux, DVec3::X, 2.0), DVec3::ZERO);
    }
    // ANCHOR_END: test_mirror
}
