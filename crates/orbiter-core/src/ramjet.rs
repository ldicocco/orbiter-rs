//! Engines that breathe: jets without a compressor, which need speed.
//!
//! Port of: Src/Vessel/DeltaGlider/ScramSubsys.cpp
//!
//! The original calls them scramjets. Its formulas slow the air down completely before it
//! burns, which describes a ramjet.

use crate::atmosphere::Air;

// ANCHOR: ramjet
/// An engine that takes its oxygen from the air. C++: `Scramjet::THDEF`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ramjet {
    /// The area of the intake, in m². C++: `Ai`.
    pub intake: f64,
    /// The heat in a kilogram of its fuel, in joules. C++: `Qr`.
    pub heat: f64,
    /// The temperature that its burner can bear, in kelvins. C++: `Tb_max`.
    pub hottest: f64,
    /// The most fuel that its pump delivers, in kg/s. C++: `dmf_max`.
    pub most_fuel: f64,
    /// The thrust at which its fire is as bright as it can be, in newtons.
    pub bright: f64,
}

/// The air in front of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inflow {
    /// The air at rest.
    pub air: Air,
    /// The speed of the ship as a part of that of sound.
    pub mach: f64,
    /// The heat capacity at constant pressure divided by that at constant volume.
    pub gamma: f64,
    /// The specific gas constant, in J/(kg K).
    pub gas_constant: f64,
}

/// What happens in the engine at the moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cycle {
    /// The thrust, in newtons.
    pub thrust: f64,
    /// The fuel, in kg/s.
    pub fuel: f64,
    /// The air, in kg/s.
    pub air: f64,
    /// The temperatures behind the intake, in the burner and at the exit, in kelvins.
    pub temperatures: [f64; 3],
    /// Why there is not more thrust.
    pub limit: Limit,
}

/// What keeps a ramjet from doing more.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Limit {
    /// There is no air.
    #[default]
    Vacuum,
    /// The ship is too slow: the gas leaves the engine slower than it came.
    Slow,
    /// The burner is as hot as the throttle allows.
    Burner,
    /// The pump cannot deliver more fuel.
    Pump,
    /// Nothing of the pressure survives the shocks in the intake.
    Shocks,
    /// The air is too hot already before it burns.
    Heat,
}
// ANCHOR_END: ramjet

// ANCHOR: run
impl Ramjet {
    /// Runs the engine with a throttle from 0 to 1. C++: `Scramjet::Thrust`.
    pub fn run(&self, inflow: &Inflow, throttle: f64) -> Cycle {
        /// The kilograms of air per second, for a pascal behind the intake and a square
        /// meter of it. C++: `dma_scale`.
        const SWALLOWED: f64 = 2.7e-4;
        let Inflow {
            air,
            mach,
            gamma,
            gas_constant,
        } = *inflow;
        if air.pressure <= 0.0 {
            return Cycle::default();
        }
        let capacity = gamma * gas_constant / (gamma - 1.0);
        let speed = mach * (gamma * gas_constant * air.temperature).sqrt();

        // The intake stops the air, which becomes hot and dense.
        let slowed = air.temperature * (1.0 + 0.5 * (gamma - 1.0) * mach * mach);
        let exponent = gamma / (gamma - 1.0);
        let squeezed = air.pressure * (slowed / air.temperature).powf(exponent);
        let survives = (1.0 - 0.075 * (mach.max(1.0) - 1.0).powf(1.35)).max(0.0);
        let swallowed = SWALLOWED * survives * squeezed * self.intake;
        if slowed >= self.hottest {
            return Cycle {
                temperatures: [slowed; 3],
                limit: Limit::Heat,
                ..Cycle::default()
            };
        }

        // The fuel may heat it up to the temperature that the burner bears.
        let warming = self.heat / capacity;
        let mixture = (self.hottest - slowed) / (warming - self.hottest) * throttle;
        let wanted = mixture * swallowed;
        let (fuel, mixture) = if wanted > self.most_fuel {
            (self.most_fuel, self.most_fuel / swallowed)
        } else {
            (wanted, mixture)
        };
        let burned = (mixture * warming + slowed) / (1.0 + mixture);

        // The nozzle lets it expand to the pressure outside.
        let ratio = (gamma - 1.0) / gamma;
        let cooled = burned * (air.pressure / squeezed).powf(ratio);
        let exhaust_speed = (2.0 * capacity * (burned - cooled)).sqrt();
        let gain = (1.0 + mixture) * exhaust_speed - speed;
        Cycle {
            thrust: (gain * swallowed).max(0.0),
            fuel,
            air: swallowed,
            temperatures: [slowed, burned, cooled],
            limit: match () {
                () if survives == 0.0 => Limit::Shocks,
                () if gain <= 0.0 => Limit::Slow,
                () if wanted > self.most_fuel => Limit::Pump,
                () => Limit::Burner,
            },
        }
    }
}
// ANCHOR_END: run

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, cases, number, numbers, section};

    use super::*;
    use crate::atmosphere::US_STANDARD_1976;
    use crate::ships::glider;
    use crate::vessel::FlightModel;

    // ANCHOR: test_golden
    #[test]
    fn it_burns_as_in_the_original() {
        for case in cases(&section("ships", "ramjet")) {
            let [mach, temperature, pressure, throttle] = numbers(&case["in"]);
            let model = match number(&case["model"]) {
                0.0 => FlightModel::Easy,
                _ => FlightModel::Complex,
            };
            let inflow = Inflow {
                air: Air {
                    temperature,
                    pressure,
                    density: pressure / (286.91 * temperature),
                },
                mach,
                gamma: 1.4,
                gas_constant: 286.91,
            };
            let cycle = glider::ramjet(model).run(&inflow, throttle);
            let [thrust, fuel, intake, burner, exit] = numbers(&case["out"]);
            assert_close(cycle.thrust, thrust, 1e-12);
            assert_close(cycle.fuel, fuel, 1e-12);
            let [slowed, burned, cooled] = cycle.temperatures;
            assert_close(slowed, intake, 1e-14);
            assert_close(burned, burner, 1e-14);
            assert_close(cooled, exit, 1e-14);
        }
    }
    // ANCHOR_END: test_golden

    #[test]
    fn it_needs_speed_but_not_too_much() {
        let engine = glider::ramjet(FlightModel::Complex);
        let run = |mach| {
            let inflow = Inflow {
                air: US_STANDARD_1976.at(20e3),
                mach,
                gamma: 1.4,
                gas_constant: 287.05,
            };
            engine.run(&inflow, 1.0)
        };
        assert_eq!(run(0.0).thrust, 0.0);
        assert_eq!(run(0.0).limit, Limit::Slow);
        assert!(run(3.0).thrust > run(1.0).thrust);
        assert!(run(5.0).thrust > run(3.0).thrust);
        assert_eq!(run(7.9).limit, Limit::Shocks);
        assert_eq!(run(9.0).limit, Limit::Heat);
        assert_eq!(run(9.0).fuel, 0.0);
    }
}
