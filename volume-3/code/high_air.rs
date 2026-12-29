//! The air above 100 kilometers in four situations.

use std::f64::consts::TAU;

use orbiter_core::atmosphere::Daylight;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::jacchia::JacchiaGill;

/// Densities at one altitude, in kilograms per cubic meter. The Sun stands above the
/// equator, and the magnetic index is 3.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HighAir {
    /// The least of a day, with the solar flux of 140 that Orbiter always uses.
    pub night: f64,
    /// The most of a day, with the same flux.
    pub day: f64,
    /// At night when the Sun is quiet (flux 70).
    pub quiet: f64,
    /// By day when the Sun is very active (flux 250).
    pub active: f64,
}

impl HighAir {
    /// The air at an altitude in meters. It ends at 2500 kilometers.
    pub fn at(altitude: f64) -> Self {
        let day = |solar_flux| {
            let model = JacchiaGill {
                solar_flux,
                ..JacchiaGill::ORIGINAL
            };
            let densities = (0..96u32).map(|quarter| {
                let daylight = Daylight {
                    date: MJD_J2000,
                    sun: [f64::from(quarter) / 96.0 * TAU, 0.0],
                };
                model.at(altitude, [0.0; 2], &daylight).density
            });
            densities.fold([f64::INFINITY, 0.0], |[low, high], density| {
                [density.min(low), density.max(high)]
            })
        };
        let ([night, bright], [quiet, _], [_, active]) =
            (day(140.0), day(70.0), day(250.0));
        Self {
            night,
            day: bright,
            quiet,
            active,
        }
    }
}
