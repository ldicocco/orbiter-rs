//! The simple atmospheres of the original's planet files.

use orbiter_core::atmosphere::Exponential;
use orbiter_core::bodies::find;

/// What the file of a planet says about its air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimpleAir {
    /// The name of the planet or moon.
    pub name: &'static str,
    /// `AtmPressure0`, in pascals.
    pub pressure: f64,
    /// `AtmDensity0`, in kilograms per cubic meter.
    pub density: f64,
    /// `AtmGasConstant`, in J/(kg K).
    pub gas_constant: f64,
    /// `AtmGamma`, without unit.
    pub gamma: f64,
    /// `AtmAltLimit`, in meters.
    pub limit: f64,
}

/// All of them.
pub const WORLDS: [SimpleAir; 10] = [
    air("Venus", 9.2e6, 65.0, [188.92, 1.2857, 600e3]),
    air("Mars", 610.0, 0.02, [188.92, 1.2941, 280e3]),
    air("Jupiter", 2.014e6, 1.3293, [194.92, 1.3333, 3_200e3]),
    air("Saturn", 7.54e5, 0.7293, [174.92, 1.3333, 2_900e3]),
    air("Uranus", 4.54e5, 0.5293, [194.92, 1.3333, 2_600e3]),
    air("Neptune", 4.14e5, 0.5093, [144.92, 1.3333, 1_800e3]),
    air("Io", 1e-4, 1e-4, [1.92, 0.3333, 20e3]),
    air("Titan", 1.46e5, 6.131, [285.92, 1.3941, 600e3]),
    air("Triton", 1.45, 1e-4, [297.0, 1.4, 20e3]),
    air("Earth", 101_325.0, 1.293, [286.91, 1.4, 200e3]),
];

const fn air(
    name: &'static str,
    pressure: f64,
    density: f64,
    [gas_constant, gamma, limit]: [f64; 3],
) -> SimpleAir {
    SimpleAir {
        name,
        pressure,
        density,
        gas_constant,
        gamma,
        limit,
    }
}

impl SimpleAir {
    /// The air of a world by its name.
    pub fn of(name: &str) -> Option<Exponential> {
        let world = WORLDS.iter().find(|world| world.name == name)?;
        Some(world.air())
    }

    /// The atmosphere that follows from the numbers.
    ///
    /// # Panics
    ///
    /// If the catalogue of bodies does not know the world. It knows all of [`WORLDS`].
    pub fn air(&self) -> Exponential {
        let body = find(self.name).expect("a body of the catalogue");
        Exponential {
            pressure: self.pressure,
            density: self.density,
            gravity: body.surface_gravity(),
        }
    }

    /// The speed of sound, at every altitude the same.
    pub fn speed_of_sound(&self) -> f64 {
        (self.gamma * self.gas_constant * Exponential::TEMPERATURE).sqrt()
    }
}
