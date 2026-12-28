//! The wing of the Delta-glider.
//!
//! Port of: Src/Vessel/DeltaGlider/DeltaGlider.cpp (`VLiftCoeff`),
//!   Src/Orbiter/OrbiterAPI.cpp (`oapiGetInducedDrag`, `oapiGetWaveDrag`)

use std::f64::consts::PI;

/// The area of the wing, in square meters.
pub const AREA: f64 = 90.0;
/// The length of the wing in the direction of flight, in meters.
pub const CHORD: f64 = 5.0;
/// The aspect ratio: how slender the wing is.
pub const ASPECT_RATIO: f64 = 1.5;
/// The mass of the glider without fuel, in kilograms.
pub const EMPTY_MASS: f64 = 11_000.0;

// ANCHOR: coefficients
/// The three numbers that describe a wing in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coefficients {
    /// Lift, across the flow.
    pub lift: f64,
    /// Drag, along the flow.
    pub drag: f64,
    /// Pitching moment; positive raises the nose.
    pub moment: f64,
}

/// The coefficients at an angle of attack in radians and a Mach number.
pub fn delta_glider(angle: f64, mach: f64) -> Coefficients {
    /// Angle of attack in degrees, lift, moment.
    const TABLE: [[f64; 3]; 9] = [
        [-180.0, 0.0, 0.0],
        [-60.0, 0.0, 0.0],
        [-30.0, -0.4, 0.014],
        [-2.0, 0.0, 0.0039],
        [15.0, 0.7, -0.006],
        [20.0, 1.0, -0.008],
        [25.0, 0.8, -0.010],
        [60.0, 0.0, 0.0],
        [180.0, 0.0, 0.0],
    ];
    let degrees = angle.to_degrees();
    let row = TABLE.windows(2).find_map(|pair| match pair {
        [[from, lift, moment], [to, next_lift, next_moment]] if degrees <= *to => {
            let part = (degrees - from) / (to - from);
            let between = |a: f64, b: f64| a + (b - a) * part;
            Some((between(*lift, *next_lift), between(*moment, *next_moment)))
        }
        _ => None,
    });
    let (lift, moment) = row.unwrap_or_default();
    let profile = 0.015 + 0.4 * angle.sin().powi(2);
    let drag = profile + induced_drag(lift, ASPECT_RATIO, 0.7) + wave_drag(mach);
    Coefficients { lift, drag, moment }
}

/// The drag that comes with lift, for an aspect ratio and an efficiency.
pub fn induced_drag(lift: f64, aspect_ratio: f64, efficiency: f64) -> f64 {
    lift * lift / (PI * aspect_ratio * efficiency)
}

/// The drag of shock waves, as the Delta-glider uses it.
pub fn wave_drag(mach: f64) -> f64 {
    const BEGIN: f64 = 0.75;
    const FULL: f64 = 1.0;
    const FALLING: f64 = 1.1;
    const HIGHEST: f64 = 0.04;
    match mach {
        m if m < BEGIN => 0.0,
        m if m < FULL => HIGHEST * (m - BEGIN) / (FULL - BEGIN),
        m if m < FALLING => HIGHEST,
        m => HIGHEST * ((FALLING * FALLING - 1.0) / (m * m - 1.0)).sqrt(),
    }
}
// ANCHOR_END: coefficients

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_of_the_table() {
        let at = |degrees: f64| delta_glider(degrees.to_radians(), 0.0);
        assert!((at(20.0).lift - 1.0).abs() < 1e-12);
        assert!(at(-2.0).lift.abs() < 1e-12);
        assert!((at(15.0).moment + 0.006).abs() < 1e-12);
        assert!((wave_drag(1.1) - 0.04).abs() < 1e-12);
    }
}
