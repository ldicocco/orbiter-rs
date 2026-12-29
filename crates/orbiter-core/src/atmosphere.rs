//! The air of planets: atmospheres that simply thin out exponentially, atmospheres made
//! of layers in which the temperature changes evenly, and the choice between all
//! models.
//!
//! Port of: Src/Celbody/Atmosphere/EarthAtm2006/EarthAtm2006.cpp,
//!   Src/Celbody/Atmosphere/MarsAtm2006/MarsAtm2006.cpp,
//!   Src/Celbody/Atmosphere/VenusAtm2006/VenusAtm2006.cpp, Src/Orbiter/Planet.cpp,
//!   Src/Orbiter/Celbody.cpp
//! Not ported: the model NRLMSISE-00; wind, which the original has switched off
//!
//! The US Standard Atmosphere 1976 is new here, and so is the one formula for all of
//! them. The original stores the pressure at the foot of every layer; here it follows
//! from the layers below.

use crate::config::{Config, Mistake};
use crate::jacchia::JacchiaGill;

// ANCHOR: air
/// The state of the air at one place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    /// The geopotential altitude at which the layer begins, in meters.
    pub base: f64,
    /// The temperature there, in kelvins.
    pub temperature: f64,
    /// How the temperature changes with the altitude, in kelvins per meter.
    pub gradient: f64,
}

/// An atmosphere of layers.
#[derive(Clone, Copy, Debug, PartialEq)]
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
#[derive(Clone, Copy, Debug, PartialEq)]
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

// ANCHOR: model
/// A date, and the longitude and latitude over which the Sun stands then, in radians. The
/// upper air depends on them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Daylight {
    /// The Modified Julian Date.
    pub date: f64,
    /// Where the Sun is in the zenith.
    pub sun: [f64; 2],
}

/// A way to compute the air. In the original, each is a DLL of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Model {
    /// From two numbers in the file of the planet.
    Exponential(Exponential),
    /// From a list of layers.
    Layered(Layered),
    /// From the Sun, the hour and the season.
    JacchiaGill(JacchiaGill),
}

/// The air of a planet. C++: `ATMCONST`, `ATMOSPHERE`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Atmosphere {
    /// The specific gas constant, in J/(kg K).
    pub gas_constant: f64,
    /// The ratio of specific heats, without unit.
    pub gamma: f64,
    /// The altitude above which there is no air, in meters.
    pub limit: f64,
    /// The rest.
    pub model: Model,
}

impl Atmosphere {
    /// The air over a longitude and a latitude, at an altitude above the mean radius, or
    /// `None` above the limit. C++: `Planet::GetAtmParam`.
    pub fn at(
        &self,
        altitude: f64,
        place: [f64; 2],
        daylight: &Daylight,
    ) -> Option<Air> {
        (altitude <= self.limit).then(|| match &self.model {
            Model::Exponential(model) => model.at(altitude),
            Model::Layered(model) => model.at(altitude),
            Model::JacchiaGill(model) => model.at(altitude, place, daylight),
        })
    }

    /// The air at the mean radius, where no model asks for the hour.
    pub fn on_the_ground(&self) -> Air {
        self.at(0.0, [0.0; 2], &Daylight::default())
            .unwrap_or_default()
    }

    /// The speed of sound in this air, in meters per second. C++:
    /// `Planet::AtmSoundSpeed`.
    pub fn speed_of_sound(&self, air: &Air) -> f64 {
        (self.gamma * self.gas_constant * air.temperature).sqrt()
    }
}
// ANCHOR_END: model

// ANCHOR: source
/// What the files of a planet say about its air.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AirSource {
    /// The model by its name, which in the original is a DLL.
    pub module: Option<String>,
    /// The pressure at the mean radius, in pascals.
    pub pressure: Option<f64>,
    /// The density there, in kilograms per cubic meter.
    pub density: Option<f64>,
    /// The specific gas constant, in J/(kg K).
    pub gas_constant: Option<f64>,
    /// The ratio of specific heats, without unit.
    pub gamma: Option<f64>,
    /// The altitude above which there is no air, in meters.
    pub limit: Option<f64>,
}

impl AirSource {
    /// Reads the entries `Module_Atm`, `AtmPressure0` and so on.
    pub fn from_config(config: &Config) -> Result<Self, Mistake> {
        Ok(Self {
            module: config.get("Module_Atm").map(|item| item.value.to_owned()),
            pressure: config.number("AtmPressure0")?,
            density: config.number("AtmDensity0")?,
            gas_constant: config.number("AtmGasConstant")?,
            gamma: config.number("AtmGamma")?,
            limit: config.number("AtmAltLimit")?,
        })
    }

    /// Builds the air of a planet with this gravity at its mean radius. A planet
    /// without a known module needs a pressure and a density; without them it has no
    /// air.
    /// C++: the constructor of `Planet`.
    pub fn build(&self, gravity: f64) -> Option<Atmosphere> {
        let known = self.module.as_deref().and_then(Atmosphere::by_name);
        let atmosphere = known.or_else(|| {
            let model = Exponential {
                pressure: self.pressure?,
                density: self.density?,
                gravity,
            };
            Some(Atmosphere {
                gas_constant: 286.91,
                gamma: 1.4,
                limit: 200e3,
                model: Model::Exponential(model),
            })
        })?;
        // The file of the planet is right, not the module.
        Some(Atmosphere {
            gas_constant: self.gas_constant.unwrap_or(atmosphere.gas_constant),
            gamma: self.gamma.unwrap_or(atmosphere.gamma),
            limit: self.limit.unwrap_or(atmosphere.limit),
            ..atmosphere
        })
    }
}

impl Atmosphere {
    /// The names of all models of this crate, as `Module_Atm` has them. The last is new.
    pub const NAMES: [&str; 5] = [
        "EarthAtmJ71G",
        "EarthAtm2006",
        "MarsAtm2006",
        "VenusAtm2006",
        "EarthAtmJ71G-repaired",
    ];

    /// The model with the name of its module.
    pub fn by_name(name: &str) -> Option<Self> {
        let number = Self::NAMES
            .iter()
            .position(|known| known.eq_ignore_ascii_case(name))?;
        let layered = |model: Layered, limit| Self {
            gas_constant: model.gas_constant,
            gamma: model.gamma,
            limit,
            model: Model::Layered(model),
        };
        let earth = |model| Self {
            gas_constant: 286.91,
            gamma: 1.4,
            limit: 2500e3,
            model: Model::JacchiaGill(model),
        };
        Some(match number {
            0 => earth(JacchiaGill::ORIGINAL),
            1 => layered(EARTH_2006, 200e3),
            2 => layered(MARS_2006, 100e3),
            3 => layered(VENUS_2006, 200e3),
            _ => earth(JacchiaGill {
                repaired: true,
                ..JacchiaGill::ORIGINAL
            }),
        })
    }
}
// ANCHOR_END: source

#[cfg(test)]
mod tests {
    use orbiter_golden::{cases, number, section};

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

    /// The modules of the original, whose tables are rounded to a few digits.
    #[test]
    fn original_modules() {
        let golden = section("dynamics", "atmosphere");
        for (key, name) in [
            ("earth2006", "EarthAtm2006"),
            ("mars2006", "MarsAtm2006"),
            ("venus2006", "VenusAtm2006"),
        ] {
            let mut atmosphere = Atmosphere::by_name(name).expect("a known model");
            atmosphere.limit = f64::INFINITY;
            for sample in cases(&golden[key]) {
                let altitude = number(&sample["alt"]);
                let air = atmosphere.at(altitude, [0.0; 2], &Daylight::default());
                let air = air.expect("air at every altitude");
                close(air.temperature, number(&sample["T"]), 1e-12);
                close(air.pressure, number(&sample["p"]), 3e-3);
                close(air.density, number(&sample["rho"]), 3e-3);
            }
        }
    }

    #[test]
    fn the_file_of_a_planet_has_the_last_word() {
        let source = |text| AirSource::from_config(&Config::parse(text)).expect("good");
        let mars = source("Module_Atm = MarsAtm2006\nAtmAltLimit = 280e3\n").build(3.7);
        let mars = mars.expect("air");
        assert_eq!((mars.model, mars.limit), (Model::Layered(MARS_2006), 280e3));
        let titan = source("AtmPressure0 = 146e3\nAtmDensity0 = 6.131\n").build(1.35);
        let titan = titan.expect("air");
        assert!(matches!(titan.model, Model::Exponential(_)));
        assert_eq!((titan.gamma, titan.limit), (1.4, 200e3));
        let daylight = Daylight::default();
        assert_eq!(titan.at(200.1e3, [0.0; 2], &daylight), None);
        assert_eq!(source("Mass = 7e22\n").build(1.6), None);
    }
}
