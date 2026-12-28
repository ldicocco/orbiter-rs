//! Atmospheres made of layers, in which the temperature is constant or changes evenly with
//! the altitude, and atmospheres that simply thin out exponentially.
//!
//! Port of: Src/Celbody/Atmosphere/EarthAtm2006/EarthAtm2006.cpp,
//!   Src/Celbody/Atmosphere/MarsAtm2006/MarsAtm2006.cpp,
//!   Src/Celbody/Atmosphere/VenusAtm2006/VenusAtm2006.cpp
//! New: the US Standard Atmosphere 1976, and one formula for all of them. The original
//!   stores the pressure at the foot of every layer; here it follows from the layers below.

// ANCHOR: air
/// The state of the air at one place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    /// In kelvins.
    pub temperature: f64,
    /// In pascals.
    pub pressure: f64,
    /// In kilograms per cubic meter.
    pub density: f64,
}
// ANCHOR_END: air

/// The foot of a layer, and what happens above it.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    /// The geopotential altitude at which the layer begins, in meters.
    pub base: f64,
    /// The temperature there, in kelvins.
    pub temperature: f64,
    /// How the temperature changes with the altitude, in kelvins per meter.
    pub gradient: f64,
}

/// An atmosphere of layers.
#[derive(Clone, Copy, Debug)]
pub struct Layered {
    /// The radius for the conversion to geopotential altitude, in meters.
    pub radius: f64,
    /// Gravity on the ground over the gas constant, g/R, in kelvins per meter.
    pub gravity_over_gas_constant: f64,
    /// The specific gas constant, in J/(kg K).
    pub gas_constant: f64,
    /// The ratio of specific heats, without unit.
    pub gamma: f64,
    /// The pressure on the ground, in pascals.
    pub pressure: f64,
    /// The density on the ground, in kilograms per cubic meter.
    pub density: f64,
    /// From the ground upward.
    pub layers: &'static [Layer],
}

const fn layer(base_km: f64, temperature: f64, kelvins_per_km: f64) -> Layer {
    Layer {
        base: base_km * 1e3,
        temperature,
        gradient: kelvins_per_km * 1e-3,
    }
}

// ANCHOR: standard
/// The US Standard Atmosphere of 1976, up to 86 kilometers.
pub const US_STANDARD_1976: Layered = Layered {
    radius: 6.356_766e6,
    gravity_over_gas_constant: 9.806_65 / 287.052_87,
    gas_constant: 287.052_87,
    gamma: 1.4,
    pressure: 101_325.0,
    density: 1.225,
    layers: &[
        layer(0.0, 288.15, -6.5),
        layer(11.0, 216.65, 0.0),
        layer(20.0, 216.65, 1.0),
        layer(32.0, 228.65, 2.8),
        layer(47.0, 270.65, 0.0),
        layer(51.0, 270.65, -2.8),
        layer(71.0, 214.65, -2.0),
    ],
};
// ANCHOR_END: standard

/// Orbiter's Earth of 2006, up to 200 kilometers.
pub const EARTH_2006: Layered = Layered {
    radius: 6.371_01e6,
    gravity_over_gas_constant: 0.034_164_3,
    gas_constant: 286.91,
    gamma: 1.4,
    pressure: 101_325.0,
    density: 1.225,
    layers: &[
        layer(0.0, 288.16, -6.5),
        layer(11.0, 216.66, 0.0),
        layer(25.0, 216.66, 3.0),
        layer(47.0, 282.66, 0.0),
        layer(53.0, 282.66, -4.5),
        layer(79.0, 165.66, 0.0),
        layer(90.0, 165.66, 4.0),
        layer(105.0, 225.66, 0.0),
    ],
};

/// Orbiter's Mars of 2006, which is still the default, up to 280 kilometers.
pub const MARS_2006: Layered = Layered {
    radius: 3.389_92e6,
    gravity_over_gas_constant: 0.019_727_5,
    gas_constant: 188.92,
    gamma: 1.2941,
    pressure: 610.0,
    density: 0.02,
    layers: &[
        layer(0.0, 195.0, 2.5),
        layer(2.0, 200.0, 0.0),
        layer(4.0, 200.0, -2.0),
        layer(14.0, 180.0, 0.0),
        layer(20.0, 180.0, -1.5),
        layer(30.0, 165.0, 0.0),
    ],
};

/// Orbiter's Venus of 2006, an option, up to 200 kilometers.
pub const VENUS_2006: Layered = Layered {
    radius: 6.051_84e6,
    gravity_over_gas_constant: 0.046_950_6,
    gas_constant: 188.92,
    gamma: 1.2857,
    pressure: 9.2e6,
    density: 65.0,
    layers: &[
        layer(0.0, 750.0, -9.0),
        layer(30.0, 480.0, -8.33),
        layer(60.0, 230.0, 0.0),
        layer(70.0, 230.0, -2.5),
        layer(90.0, 180.0, 0.0),
    ],
};

// ANCHOR: layered
impl Layered {
    /// The altitude in a world in which gravity does not get weaker, in meters.
    pub fn geopotential(&self, altitude: f64) -> f64 {
        self.radius * altitude / (self.radius + altitude)
    }

    /// The air at an altitude in meters.
    pub fn at(&self, altitude: f64) -> Air {
        let height = self.geopotential(altitude);
        let ground = self.layers[0];
        let mut pressure = self.pressure;
        let mut temperature = ground.temperature;
        let feet = self.layers.iter().skip(1).map(|layer| layer.base);
        let heads = feet.chain([f64::INFINITY]);
        let below = |layer: &Layer| layer.base <= height.max(ground.base);
        for (layer, head) in self.layers.iter().zip(heads).take_while(|(l, _)| below(l))
        {
            let climb = height.min(head) - layer.base;
            temperature = layer.temperature + layer.gradient * climb;
            pressure *= if layer.gradient == 0.0 {
                (-self.gravity_over_gas_constant * climb / layer.temperature).exp()
            } else {
                (temperature / layer.temperature)
                    .powf(-self.gravity_over_gas_constant / layer.gradient)
            };
        }
        let density = self.density
            * (pressure / self.pressure)
            * (ground.temperature / temperature);
        Air {
            temperature,
            pressure,
            density,
        }
    }

    /// The speed of sound at an altitude, in meters per second.
    pub fn speed_of_sound(&self, altitude: f64) -> f64 {
        (self.gamma * self.gas_constant * self.at(altitude).temperature).sqrt()
    }
}
// ANCHOR_END: layered

// ANCHOR: exponential
/// The atmosphere of a planet file without a module: `AtmPressure0`, `AtmDensity0`.
#[derive(Clone, Copy, Debug)]
pub struct Exponential {
    /// The pressure at the mean radius, in pascals.
    pub pressure: f64,
    /// The density there, in kilograms per cubic meter.
    pub density: f64,
    /// Gravity there, in meters per second squared.
    pub gravity: f64,
}

impl Exponential {
    /// The original gives this temperature to all planets of this kind.
    pub const TEMPERATURE: f64 = 288.16;

    /// The climb in which pressure and density fall to 37 percent, in meters.
    pub fn scale_height(&self) -> f64 {
        self.pressure / (self.density * self.gravity)
    }

    /// The air at an altitude in meters.
    pub fn at(&self, altitude: f64) -> Air {
        let left = (-altitude / self.scale_height()).exp();
        Air {
            temperature: Self::TEMPERATURE,
            pressure: self.pressure * left,
            density: self.density * left,
        }
    }
}
// ANCHOR_END: exponential

/// The density of the air of the Earth above 100 kilometers, for four situations.
///
/// These numbers were computed with the original's `EarthAtmJ71G.cpp`, compiled without
/// changes, for magnetic index 3 and 1 January 2000 with the Sun above the equator: the
/// largest and the smallest value of a day.
pub const HIGH_ATMOSPHERE: [HighAir; 19] = [
    high(100.0, [5.547e-7, 5.594e-7], [6.358e-7, 5.689e-7]),
    high(150.0, [1.941e-9, 2.205e-9], [1.862e-9, 2.612e-9]),
    high(200.0, [2.309e-10, 3.102e-10], [1.740e-10, 4.301e-10]),
    high(250.0, [5.263e-11, 8.473e-11], [3.150e-11, 1.433e-10]),
    high(300.0, [1.570e-11, 3.028e-11], [7.535e-12, 6.289e-11]),
    high(350.0, [5.479e-12, 1.226e-11], [2.260e-12, 3.029e-11]),
    high(400.0, [2.097e-12, 5.368e-12], [7.605e-13, 1.556e-11]),
    high(450.0, [8.145e-13, 2.464e-12], [2.459e-13, 8.552e-12]),
    high(500.0, [3.321e-13, 1.184e-12], [8.681e-14, 4.924e-12]),
    high(550.0, [1.396e-13, 5.804e-13], [3.555e-14, 2.879e-12]),
    high(600.0, [6.190e-14, 2.917e-13], [1.749e-14, 1.719e-12]),
    high(650.0, [2.973e-14, 1.505e-13], [1.010e-14, 1.046e-12]),
    high(700.0, [1.567e-14, 8.007e-14], [6.636e-15, 6.477e-13]),
    high(750.0, [9.091e-15, 4.430e-14], [4.792e-15, 4.074e-13]),
    high(800.0, [5.778e-15, 2.568e-14], [3.678e-15, 2.597e-13]),
    high(850.0, [3.978e-15, 1.572e-14], [2.913e-15, 1.677e-13]),
    high(900.0, [2.926e-15, 1.021e-14], [2.332e-15, 1.096e-13]),
    high(950.0, [2.266e-15, 7.037e-15], [1.868e-15, 7.273e-14]),
    high(1000.0, [1.821e-15, 5.134e-15], [1.507e-15, 4.914e-14]),
];

/// One altitude of [`HIGH_ATMOSPHERE`]; densities in kilograms per cubic meter.
#[derive(Clone, Copy, Debug)]
pub struct HighAir {
    /// In kilometers.
    pub altitude_km: f64,
    /// The least of a day, with the solar flux of 140 that Orbiter always uses.
    pub night: f64,
    /// The most of a day, with the same flux.
    pub day: f64,
    /// At night when the Sun is quiet (flux 70).
    pub quiet: f64,
    /// By day when the Sun is very active (flux 250).
    pub active: f64,
}

const fn high(
    altitude_km: f64,
    [night, day]: [f64; 2],
    [quiet, active]: [f64; 2],
) -> HighAir {
    HighAir {
        altitude_km,
        night,
        day,
        quiet,
        active,
    }
}

/// Interpolates a column of [`HIGH_ATMOSPHERE`], evenly in the logarithm.
pub fn high_density(altitude: f64, column: impl Fn(&HighAir) -> f64) -> Option<f64> {
    let km = altitude / 1e3;
    HIGH_ATMOSPHERE.windows(2).find_map(|pair| {
        let [low, high] = pair else { return None };
        let part = (km - low.altitude_km) / (high.altitude_km - low.altitude_km);
        (0.0..=1.0).contains(&part).then(|| {
            let [a, b] = [column(low).ln(), column(high).ln()];
            (a + (b - a) * part).exp()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(value: f64, expected: f64, tolerance: f64) {
        let error = (value / expected - 1.0).abs();
        assert!(error < tolerance, "{value} instead of {expected}");
    }

    /// The pressures at the feet of the layers, as the standard prints them.
    #[test]
    fn standard_atmosphere() {
        let air = US_STANDARD_1976;
        let published = [
            (11.0, 22_632.06),
            (20.0, 5_474.889),
            (32.0, 868.018_7),
            (47.0, 110.906_3),
            (51.0, 66.938_87),
            (71.0, 3.956_420),
        ];
        for (height, pressure) in published {
            let height = height * 1e3;
            let altitude = air.radius * height / (air.radius - height);
            close(air.at(altitude).pressure, pressure, 1e-5);
        }
        close(air.at(0.0).density, 1.225, 1e-9);
        close(air.speed_of_sound(0.0), 340.29, 1e-4);
    }

    /// The pressures that the original stores for the feet of the layers.
    #[test]
    fn original_layers() {
        let cases = [
            (EARTH_2006, 11.0, 2.263_23e4),
            (EARTH_2006, 105.0, 0.007_454_273),
            (MARS_2006, 14.0, 145.061),
            (MARS_2006, 30.0, 23.932_2),
            (VENUS_2006, 30.0, 8.967_687e5),
            (VENUS_2006, 90.0, 18.495_56),
        ];
        for (air, height, pressure) in cases {
            let height = height * 1e3;
            let altitude = air.radius * height / (air.radius - height);
            close(air.at(altitude).pressure, pressure, 2e-3);
        }
        close(MARS_2006.at(0.0).density, 0.02, 1e-12);
    }
}
