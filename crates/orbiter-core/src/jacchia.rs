//! The air of the Earth up to 2500 kilometers, which the Sun heats and lets swell.
//!
//! Port of: Src/Celbody/Atmosphere/EarthAtmJ71G/EarthAtmJ71G.cpp
//!
//! The upper part is the model of Luigi Jacchia from 1971, in the form of polynomials
//! by Eberhard Gill. Below 90 kilometers it is the US Standard Atmosphere of 1976. The
//! variant without the original's mistakes is new.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::atmosphere::{Air, Daylight};

mod fits;

/// Particles in a kilomole.
const AVOGADRO: f64 = 6.02257e26;
/// In joules per kelvin.
const BOLTZMANN: f64 = 1.38066e-23;
/// The mass of a kilomole of helium, in kilograms.
const HELIUM: f64 = 4.002;
/// The mass of a kilomole of well mixed air, in kilograms.
const MIXED: f64 = 28.96;
/// The Modified Julian Date from which the model counts its years.
const FIRST_YEAR: f64 = 36_204.0;

// ANCHOR: model
/// The model of Jacchia and Gill, and what it wants to know about the Sun.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JacchiaGill {
    /// The radio noise of the Sun at a wavelength of 10.7 cm, a mean of some months: from
    /// 70 when the Sun is quiet to 250 when it is very active.
    pub solar_flux: f64,
    /// How disturbed the magnetic field of the Earth is, from 0 to 9.
    pub magnetic_index: f64,
    /// Whether the mistakes of the original are repaired.
    pub repaired: bool,
}

impl JacchiaGill {
    /// The Earth of the original, on every day of every year.
    pub const ORIGINAL: Self = Self {
        solar_flux: 140.0,
        magnetic_index: 3.0,
        repaired: false,
    };
}
// ANCHOR_END: model

impl Default for JacchiaGill {
    fn default() -> Self {
        Self::ORIGINAL
    }
}

impl JacchiaGill {
    // ANCHOR: at
    /// The air at an altitude in meters, over a longitude and a latitude.
    /// C++: `EarthAtmosphere_J71G::clbkParams`.
    pub fn at(&self, altitude: f64, place: [f64; 2], daylight: &Daylight) -> Air {
        let km = altitude / 1e3;
        // The original asks for the place and then sets it to zero.
        let place = if self.repaired { place } else { [0.0; 2] };
        let (temperature, density, weight) = if km < 90.0 {
            (
                low_temperature(km, self.repaired),
                low_density(km, self.repaired),
                low_weight(km),
            )
        } else {
            let limit = self.limit_temperature(km, place, daylight);
            (
                high_temperature(km, limit),
                self.high_density(km, limit, place, daylight),
                10f64.powf(series(&fits::WEIGHT, limit / 1e3, km / 1e3)),
            )
        };
        Air {
            temperature,
            pressure: density * (AVOGADRO * BOLTZMANN) / weight * temperature,
            density,
        }
    }
    // ANCHOR_END: at

    // ANCHOR: limit
    /// The temperature that the air approaches far above the ground, in kelvins.
    fn limit_temperature(
        &self,
        km: f64,
        [longitude, latitude]: [f64; 2],
        daylight: &Daylight,
    ) -> f64 {
        let [sun_longitude, sun_latitude] = daylight.sun;
        let coldest = 379.0 + 3.24 * self.solar_flux;
        // The warmest place is not below the Sun, but where it is two in the afternoon.
        let hour = longitude - sun_longitude;
        let hour = hour - 0.64577 + 0.10472 * (hour + 0.7505).sin();
        let hour = (hour + 3.0 * PI) % TAU - PI;
        let night = (0.5 * (1.0 - (sun_latitude + latitude).cos())).powf(1.1);
        let day = (0.5 * (1.0 + (sun_latitude - latitude).cos())).powf(1.1);
        let bulge = night + (day - night) * (0.5 * hour).cos().powi(3);

        let index = self.magnetic_index;
        let low = 14.0 * index + 0.02 * index.exp();
        let high = 28.0 * index + 0.03 * index.exp();
        let part = high_part(km);
        coldest * (1.0 + 0.3 * bulge) + low * (1.0 - part) + high * part
    }
    // ANCHOR_END: limit

    /// The density above 90 kilometers, in kilograms per cubic meter.
    fn high_density(
        &self,
        km: f64,
        limit: f64,
        [_, latitude]: [f64; 2],
        daylight: &Daylight,
    ) -> f64 {
        let sun_latitude = daylight.sun[1];
        let index = self.magnetic_index;
        let magnetic = (0.012 * index + 1.2e-5 * index.exp()) * (1.0 - high_part(km));

        // The year has two waves, with the largest density in April and in October.
        let year = ((daylight.date - FIRST_YEAR) / 365.2422) % 1.0;
        let wave = if self.repaired {
            let push = 0.5 + 0.5 * (TAU * year + 6.035).sin();
            year + 0.09544 * (push.powf(1.65) - 0.5)
        } else {
            // The original takes the temperature here, and so this wave stands still.
            379.0 + 3.24 * self.solar_flux
        };
        let half_yearly = (5.876e-7 * km.powf(2.33) + 0.06328)
            * (-2.868e-3 * km).exp()
            * (0.02835
                + 0.3817
                    * (1.0 + 0.4671 * (TAU * wave + 4.137).sin())
                    * (2.0 * TAU * wave + 4.259).sin());

        let above = km - 90.0;
        let seasonal = 0.014
            * above
            * (-0.0013 * above.powi(2)).exp()
            * side(latitude)
            * (TAU * year + 1.72).sin()
            * latitude.sin().powi(2);

        let atoms = polynomial(&fits::HELIUM, helium_range(km), km, limit);
        let tilt = (FRAC_PI_4 - 0.5 * latitude * side(sun_latitude)).sin();
        let winter =
            0.65 * sun_latitude.abs() / 0.409_160_9 * (tilt.powi(3) - 0.353_553_4);
        // The change of a number whose logarithm changes. The original has its "minus
        // one" in the exponent, and always adds at least a tenth of all helium.
        let more = if self.repaired {
            10f64.powf(atoms) * (10f64.powf(winter) - 1.0)
        } else {
            10f64.powf(atoms + (winter - 1.0))
        };

        let (thousands, kilokelvins) = (km / 1e3, limit / 1e3);
        let range = density_range(thousands, kilokelvins);
        let mean = polynomial(&fits::DENSITY, range, thousands, kilokelvins);
        10f64.powf(mean + magnetic + half_yearly + seasonal) + more * HELIUM / AVOGADRO
    }
}

/// How much the altitude counts as high for the effects of the magnetic field, from 0
/// to 1.
fn high_part(km: f64) -> f64 {
    0.5 * ((0.04 * (km - 350.0)).tanh() + 1.0)
}

/// 1 on the northern half and on the equator, −1 on the southern half.
fn side(latitude: f64) -> f64 {
    if latitude >= 0.0 { 1.0 } else { -1.0 }
}

/// The section of the polynomials for the density. C++: `dens_fit`.
fn density_range(thousands: f64, kilokelvins: f64) -> Option<usize> {
    let above = [0.18, 0.5, 1.0, 2.5]
        .iter()
        .position(|&top| thousands <= top)?;
    Some(2 * above + usize::from(kilokelvins > 0.85))
}

/// The section of the polynomials for helium. C++: `helium_fit`.
fn helium_range(km: f64) -> Option<usize> {
    [500.0, 1000.0, 2500.0].iter().position(|&top| km <= top)
}

/// One of several polynomials in the altitude and the temperature; 0 outside all ranges.
fn polynomial<const N: usize>(
    ranges: &[[[f64; 6]; N]],
    range: Option<usize>,
    altitude: f64,
    temperature: f64,
) -> f64 {
    range.map_or(0.0, |range| series(&ranges[range], temperature, altitude))
}

/// The sum of all `table[m][n]` tᵐ zⁿ, for a temperature t and an altitude z.
fn series<const M: usize, const N: usize>(
    table: &[[f64; N]; M],
    t: f64,
    z: f64,
) -> f64 {
    let mut sum = 0.0;
    let mut of_t = 1.0;
    for row in table {
        let mut of_z = 1.0;
        for factor in row {
            sum += factor * of_t * of_z;
            of_z *= z;
        }
        of_t *= t;
    }
    sum
}

/// A layer of the standard atmosphere, as this model stores it.
struct Layer {
    /// The foot, as a geopotential altitude in kilometers.
    foot: f64,
    /// The pressure there, in parts of that on the ground.
    pressure: f64,
    /// The temperature there, in kelvins, and its change per kilometer.
    temperature: f64,
    gradient: f64,
}

const LAYERS: [Layer; 7] = {
    const fn layer(foot: f64, pressure: f64, temperature: f64, gradient: f64) -> Layer {
        Layer {
            foot,
            pressure,
            temperature,
            gradient,
        }
    }
    [
        layer(0.0, 1.0, 288.15, -6.5),
        layer(11.0, 2.233_611e-1, 216.65, 0.0),
        layer(20.0, 5.403_295e-2, 216.65, 1.0),
        layer(32.0, 8.566_678_4e-3, 228.65, 2.8),
        layer(47.0, 1.094_560_1e-3, 270.65, 0.0),
        layer(51.0, 6.606_353_1e-4, 270.65, -2.8),
        layer(71.0, 3.904_683_4e-5, 214.65, -2.0),
    ]
};

fn geopotential(km: f64) -> f64 {
    km * 6369.0 / (km + 6369.0)
}

/// The last layer whose foot is not above this altitude.
fn layer_at(altitude: f64) -> &'static Layer {
    let [ground, others @ ..] = &LAYERS;
    let below = others.iter().rev().find(|layer| layer.foot <= altitude);
    below.unwrap_or(ground)
}

impl Layer {
    fn temperature_at(&self, height: f64) -> f64 {
        self.temperature + self.gradient * (height - self.foot)
    }
}

/// The temperature below 90 kilometers. C++: `J77_Temp`.
///
/// The original changes to the next layer up to a kilometer too late.
fn low_temperature(km: f64, repaired: bool) -> f64 {
    if km >= 86.0 {
        return 188.0;
    }
    let height = geopotential(km);
    let sorting = if repaired { height } else { km - 1.0 };
    layer_at(sorting).temperature_at(height)
}

/// The density below 90 kilometers. C++: `J77_Dens_low`.
fn low_density(km: f64, repaired: bool) -> f64 {
    let particles = if km <= 85.0 {
        let height = geopotential(km);
        let layer = layer_at(if repaired { height } else { km });
        let temperature = layer.temperature_at(height);
        let left = if layer.gradient == 0.0 {
            (-34.163195 * (height - layer.foot) / layer.temperature).exp()
        } else {
            (layer.temperature / temperature).powf(34.163195 / layer.gradient)
        };
        2.547e19 * (288.15 / temperature) * layer.pressure * left
    } else {
        particles_near_the_top(km)
    };
    low_weight(km) * particles * (1e3 / 6.02257e23)
}

/// Particles per cubic centimeter between 85 and 90 kilometers, where the air begins to
/// separate: a sum over steps of a kilometer.
fn particles_near_the_top(km: f64) -> f64 {
    struct Step {
        km: f64,
        temperature: f64,
        particles: f64,
        weight: f64,
    }
    let gravity = |km: f64| (1.0 + km / 6356.766).powi(-2);
    let mut below = Step {
        km: 85.0,
        temperature: 188.8889,
        particles: 1.7083677e14,
        weight: 28.954813,
    };
    loop {
        let next = below.km + 1.0;
        let (temperature, weight) = (188.0, low_weight(next));
        let ratio = (below.temperature / temperature) * (weight / below.weight);
        let fall = (below.weight / below.temperature) * gravity(below.km)
            + (weight / temperature) * gravity(next);
        let particles = below.particles * ratio * (-0.5897446 * fall).exp();
        if next >= km {
            return (km - below.km) * (particles - below.particles) + below.particles;
        }
        below = Step {
            km: next,
            temperature,
            particles,
            weight,
        };
    }
}

/// The mass of a kilomole of air below 90 kilometers. C++: `J77_MW_low`.
fn low_weight(km: f64) -> f64 {
    let above = km - 85.0;
    MIXED * (1.0 - 10f64.powf(-3.7469 + above * (0.226434 - above * 5.945e-3)))
}

/// The temperature above 90 kilometers, which approaches a limit. C++: `J77_Temp`.
fn high_temperature(km: f64, limit: f64) -> f64 {
    const COLDEST: f64 = 188.0;
    if km < 91.0 || limit < 188.1 {
        return COLDEST;
    }
    let bend = COLDEST + 110.5 * (0.0045 * (limit - COLDEST)).asinh();
    let slope = FRAC_PI_2 * 1.9 * (bend - COLDEST) / (125.0 - 90.0);
    let above = km - 125.0;
    let (rest, steeper) = if km < 126.0 {
        (bend - COLDEST, 1.7 * (above / (km - 90.0)).powi(2))
    } else {
        (limit - bend, 5.5e-5 * above.powi(2))
    };
    bend + (rest / FRAC_PI_2) * ((slope / rest) * above * (1.0 + steeper)).atan()
}

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, cases, number, section};

    use super::*;

    // ANCHOR: test
    /// The original's own numbers, for two days and two moods of the Sun.
    #[test]
    fn as_the_original() {
        let golden = section("dynamics", "atmosphere");
        let quiet = JacchiaGill::ORIGINAL;
        let active = JacchiaGill {
            solar_flux: 190.0,
            magnetic_index: 5.0,
            ..quiet
        };
        for (name, model) in [("j71g_case1", quiet), ("j71g_case3", active)] {
            let case = &golden[name];
            let daylight = Daylight {
                date: number(&case["mjd"]),
                sun: ["slng", "slat"].map(|key| number(&case[key])),
            };
            for sample in cases(&case["samples"]) {
                let altitude = number(&sample["alt"]);
                // The place must not matter.
                let air = model.at(altitude, [0.7, -0.3], &daylight);
                assert_close(air.temperature, number(&sample["T"]), 1e-12);
                // High up, the terms of the polynomials reach a million and nearly
                // cancel. Both programs lose six digits there, each in its own way.
                let limit = if altitude < 90e3 { 1e-12 } else { 4e-10 };
                assert_close(air.density, number(&sample["rho"]), limit);
                assert_close(air.pressure, number(&sample["p"]), limit);
            }
        }
    }
    // ANCHOR_END: test

    const REPAIRED: JacchiaGill = JacchiaGill {
        repaired: true,
        ..JacchiaGill::ORIGINAL
    };

    /// The day of the original begins and ends everywhere at once.
    #[test]
    fn only_the_repaired_model_knows_the_hour_of_a_place() {
        let noon_at_zero = Daylight {
            date: 51_544.5,
            sun: [0.0; 2],
        };
        let density = |model: JacchiaGill, longitude| {
            model.at(500e3, [longitude, 0.0], &noon_at_zero).density
        };
        let original =
            [0.5, 0.5 + PI].map(|place| density(JacchiaGill::ORIGINAL, place));
        assert_eq!(original[0], original[1]);
        let [day, night] = [0.5, 0.5 + PI].map(|place| density(REPAIRED, place));
        assert!(day > 3.0 * night, "{day} by day and {night} by night");
    }

    /// The layers of the original do not fit together at 12 kilometers.
    #[test]
    fn only_the_repaired_model_has_no_jumps() {
        let jumps = |model: JacchiaGill| {
            let temperature = |meters: u32| {
                model
                    .at(f64::from(meters), [0.0; 2], &Daylight::default())
                    .temperature
            };
            (0..85_000)
                .step_by(10)
                .map(|low| (temperature(low + 10) - temperature(low)).abs())
                .fold(0.0, f64::max)
        };
        assert!(jumps(JacchiaGill::ORIGINAL) > 5.0);
        assert!(jumps(REPAIRED) < 0.07);
    }

    /// More air in April and October than in January and July.
    #[test]
    fn only_the_repaired_model_knows_the_season() {
        let density = |model: JacchiaGill, day: f64| {
            let daylight = Daylight {
                date: 60_310.0 + day,
                sun: [0.0; 2],
            };
            model.at(400e3, [0.0; 2], &daylight).density
        };
        for (model, seasons) in [(JacchiaGill::ORIGINAL, false), (REPAIRED, true)] {
            let [january, april, july, october] =
                [15.0, 100.0, 205.0, 298.0].map(|day| density(model, day));
            assert_eq!(april > 1.2 * july && october > 1.2 * january, seasons);
        }
    }
}
