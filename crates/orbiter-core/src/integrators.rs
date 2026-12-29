//! Small steps through time, for motions that no formula can predict.
//!
//! Port of: Src/Orbiter/BodyIntegrator.cpp, Src/Orbiter/Rigidbody.cpp
//! Not ported: the rotation, which only needs another [`Motion`] (Volume 2, Chapter 2);
//!   Encke's method, which is in `encke.rs`; the integrators that the original calls
//!   deprecated

use glam::DVec3;

use crate::gravity::StateVector;

// ANCHOR: motion
/// Something that moves, and how it does so.
pub trait Motion: Copy {
    /// The change per second.
    type Rate: Copy;

    /// The state after `time` seconds with a constant rate.
    fn moved(self, rate: Self::Rate, time: f64) -> Self;
}

/// The change of a [`StateVector`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rate {
    /// The change of the position, in m/s.
    pub velocity: DVec3,
    /// The change of the velocity, in m/s².
    pub acceleration: DVec3,
}

impl Motion for StateVector {
    type Rate = Rate;

    fn moved(self, rate: Rate, time: f64) -> Self {
        Self {
            position: self.position + rate.velocity * time,
            velocity: self.velocity + rate.acceleration * time,
        }
    }
}
// ANCHOR_END: motion

// ANCHOR: tableau
/// A Runge–Kutta method as a table of numbers. The compiler checks its size.
struct Tableau<const STAGES: usize> {
    /// When to look, as fractions of the step.
    nodes: [f64; STAGES],
    /// How to get there: a row of weights for the rates that were seen before.
    coupling: [[f64; STAGES]; STAGES],
    /// What each look counts in the end.
    weights: [f64; STAGES],
}

impl<const STAGES: usize> Tableau<STAGES> {
    fn step<S: Motion>(
        &self,
        start: S,
        step: f64,
        rate: impl Fn(f64, S) -> S::Rate,
    ) -> S {
        let combine = |weights: &[f64], rates: &[S::Rate]| {
            weights
                .iter()
                .zip(rates)
                .fold(start, |state, (weight, &rate)| {
                    state.moved(rate, weight * step)
                })
        };
        let mut rates = [rate(0.0, start); STAGES];
        for stage in 1..STAGES {
            let look = combine(&self.coupling[stage], &rates[..stage]);
            rates[stage] = rate(self.nodes[stage] * step, look);
        }
        combine(&self.weights, &rates)
    }
}
// ANCHOR_END: tableau

// ANCHOR: classic
const EULER: Tableau<1> = Tableau {
    nodes: [0.0],
    coupling: [[0.0]],
    weights: [1.0],
};

const RK2: Tableau<2> = Tableau {
    nodes: [0.0, 1.0 / 2.0],
    coupling: [[0.0; 2], [1.0 / 2.0, 0.0]],
    weights: [0.0, 1.0],
};

const RK4: Tableau<4> = Tableau {
    nodes: [0.0, 1.0 / 2.0, 1.0 / 2.0, 1.0],
    coupling: [
        [0.0; 4],
        [1.0 / 2.0, 0.0, 0.0, 0.0],
        [0.0, 1.0 / 2.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ],
    weights: [1.0 / 6.0, 1.0 / 3.0, 1.0 / 3.0, 1.0 / 6.0],
};
// ANCHOR_END: classic

// ANCHOR: rk5
const RK5: Tableau<6> = Tableau {
    nodes: [0.0, 1.0 / 5.0, 3.0 / 10.0, 4.0 / 5.0, 8.0 / 9.0, 1.0],
    coupling: [
        [0.0; 6],
        [1.0 / 5.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [3.0 / 40.0, 9.0 / 40.0, 0.0, 0.0, 0.0, 0.0],
        [44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0, 0.0, 0.0, 0.0],
        [
            19_372.0 / 6561.0,
            -25_360.0 / 2187.0,
            64_448.0 / 6561.0,
            -212.0 / 729.0,
            0.0,
            0.0,
        ],
        [
            9017.0 / 3168.0,
            -355.0 / 33.0,
            46_732.0 / 5247.0,
            49.0 / 176.0,
            -5103.0 / 18_656.0,
            0.0,
        ],
    ],
    weights: [
        35.0 / 384.0,
        0.0,
        500.0 / 1113.0,
        125.0 / 192.0,
        -2187.0 / 6784.0,
        11.0 / 84.0,
    ],
};
// ANCHOR_END: rk5

const RK6: Tableau<8> = Tableau {
    nodes: [
        0.0,
        1.0 / 6.0,
        4.0 / 15.0,
        2.0 / 3.0,
        5.0 / 6.0,
        1.0,
        1.0 / 15.0,
        1.0,
    ],
    coupling: [
        [0.0; 8],
        [1.0 / 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [4.0 / 75.0, 16.0 / 75.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [5.0 / 6.0, -8.0 / 3.0, 5.0 / 2.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [
            -165.0 / 64.0,
            55.0 / 6.0,
            -425.0 / 64.0,
            85.0 / 96.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            12.0 / 5.0,
            -8.0,
            4015.0 / 612.0,
            -11.0 / 36.0,
            88.0 / 255.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            -8263.0 / 15_000.0,
            124.0 / 75.0,
            -643.0 / 680.0,
            -81.0 / 250.0,
            2484.0 / 10_625.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            3501.0 / 1720.0,
            -300.0 / 43.0,
            297_275.0 / 52_632.0,
            -319.0 / 2322.0,
            24_068.0 / 84_065.0,
            0.0,
            3850.0 / 26_703.0,
            0.0,
        ],
    ],
    weights: [
        3.0 / 40.0,
        0.0,
        875.0 / 2244.0,
        23.0 / 72.0,
        264.0 / 1955.0,
        0.0,
        125.0 / 11_592.0,
        43.0 / 616.0,
    ],
};

const RK7: Tableau<11> = Tableau {
    nodes: [
        0.0,
        2.0 / 27.0,
        1.0 / 9.0,
        1.0 / 6.0,
        5.0 / 12.0,
        1.0 / 2.0,
        5.0 / 6.0,
        1.0 / 6.0,
        2.0 / 3.0,
        1.0 / 3.0,
        1.0,
    ],
    coupling: [
        [0.0; 11],
        [2.0 / 27.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [
            1.0 / 36.0,
            1.0 / 12.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            1.0 / 24.0,
            0.0,
            1.0 / 8.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            5.0 / 12.0,
            0.0,
            -25.0 / 16.0,
            25.0 / 16.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            1.0 / 20.0,
            0.0,
            0.0,
            1.0 / 4.0,
            1.0 / 5.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            -25.0 / 108.0,
            0.0,
            0.0,
            125.0 / 108.0,
            -65.0 / 27.0,
            125.0 / 54.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            31.0 / 300.0,
            0.0,
            0.0,
            0.0,
            61.0 / 225.0,
            -2.0 / 9.0,
            13.0 / 900.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            2.0,
            0.0,
            0.0,
            -53.0 / 6.0,
            704.0 / 45.0,
            -107.0 / 9.0,
            67.0 / 90.0,
            3.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            -91.0 / 108.0,
            0.0,
            0.0,
            23.0 / 108.0,
            -976.0 / 135.0,
            311.0 / 54.0,
            -19.0 / 60.0,
            17.0 / 6.0,
            -1.0 / 12.0,
            0.0,
            0.0,
        ],
        [
            2383.0 / 4100.0,
            0.0,
            0.0,
            -341.0 / 164.0,
            4496.0 / 1025.0,
            -301.0 / 82.0,
            2133.0 / 4100.0,
            45.0 / 82.0,
            45.0 / 164.0,
            18.0 / 41.0,
            0.0,
        ],
    ],
    weights: [
        41.0 / 840.0,
        0.0,
        0.0,
        0.0,
        0.0,
        34.0 / 105.0,
        9.0 / 35.0,
        9.0 / 35.0,
        9.0 / 280.0,
        9.0 / 280.0,
        41.0 / 840.0,
    ],
};

const RK8: Tableau<13> = Tableau {
    nodes: [
        0.0,
        2.0 / 27.0,
        1.0 / 9.0,
        1.0 / 6.0,
        5.0 / 12.0,
        1.0 / 2.0,
        5.0 / 6.0,
        1.0 / 6.0,
        2.0 / 3.0,
        1.0 / 3.0,
        1.0,
        0.0,
        1.0,
    ],
    coupling: [
        [0.0; 13],
        [
            2.0 / 27.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            1.0 / 36.0,
            1.0 / 12.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            1.0 / 24.0,
            0.0,
            1.0 / 8.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            5.0 / 12.0,
            0.0,
            -25.0 / 16.0,
            25.0 / 16.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            1.0 / 20.0,
            0.0,
            0.0,
            1.0 / 4.0,
            1.0 / 5.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            -25.0 / 108.0,
            0.0,
            0.0,
            125.0 / 108.0,
            -65.0 / 27.0,
            125.0 / 54.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            31.0 / 300.0,
            0.0,
            0.0,
            0.0,
            61.0 / 225.0,
            -2.0 / 9.0,
            13.0 / 900.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            2.0,
            0.0,
            0.0,
            -53.0 / 6.0,
            704.0 / 45.0,
            -107.0 / 9.0,
            67.0 / 90.0,
            3.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            -91.0 / 108.0,
            0.0,
            0.0,
            23.0 / 108.0,
            -976.0 / 135.0,
            311.0 / 54.0,
            -19.0 / 60.0,
            17.0 / 6.0,
            -1.0 / 12.0,
            0.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            2383.0 / 4100.0,
            0.0,
            0.0,
            -341.0 / 164.0,
            4496.0 / 1025.0,
            -301.0 / 82.0,
            2133.0 / 4100.0,
            45.0 / 82.0,
            45.0 / 164.0,
            18.0 / 41.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            3.0 / 205.0,
            0.0,
            0.0,
            0.0,
            0.0,
            -6.0 / 41.0,
            -3.0 / 205.0,
            -3.0 / 41.0,
            3.0 / 41.0,
            6.0 / 41.0,
            0.0,
            0.0,
            0.0,
        ],
        [
            -1777.0 / 4100.0,
            0.0,
            0.0,
            -341.0 / 164.0,
            4496.0 / 1025.0,
            -289.0 / 82.0,
            2193.0 / 4100.0,
            51.0 / 82.0,
            33.0 / 164.0,
            12.0 / 41.0,
            0.0,
            1.0,
            0.0,
        ],
    ],
    weights: [
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        34.0 / 105.0,
        9.0 / 35.0,
        9.0 / 35.0,
        9.0 / 280.0,
        9.0 / 280.0,
        0.0,
        41.0 / 840.0,
        41.0 / 840.0,
    ],
};

// ANCHOR: symplectic
/// A chain of leapfrogs. Every number is the length of a kick, as a fraction of the step;
/// before, between and after the kicks the state drifts.
struct Chain<const KICKS: usize>([f64; KICKS]);

impl<const KICKS: usize> Chain<KICKS> {
    fn step<S: Kicked>(
        &self,
        mut state: S,
        step: f64,
        rate: impl Fn(f64, S) -> S::Rate,
    ) -> S {
        let mut passed = 0.0;
        let mut last = 0.0;
        for kick in self.0 {
            // Half of the leapfrog before and half of the next one.
            let drift = (last + kick) / 2.0;
            passed += drift;
            state = state.drifted(drift * step);
            state = state.kicked(rate(passed * step, state), kick * step);
            last = kick;
        }
        state.drifted(last / 2.0 * step)
    }
}

/// A motion that can be split into a drift and a kick.
pub trait Kicked: Motion {
    /// Moves on with its speed, and keeps it.
    fn drifted(self, time: f64) -> Self;
    /// Changes its speed, and stays where it is.
    fn kicked(self, rate: Self::Rate, time: f64) -> Self;
}

impl Kicked for StateVector {
    fn drifted(self, time: f64) -> Self {
        Self {
            position: self.position + self.velocity * time,
            ..self
        }
    }

    fn kicked(self, rate: Rate, time: f64) -> Self {
        Self {
            velocity: self.velocity + rate.acceleration * time,
            ..self
        }
    }
}
// ANCHOR_END: symplectic

// ANCHOR: chains
const SY2: Chain<1> = Chain([1.0]);

const SY4: Chain<3> = {
    const CUBE_ROOT_OF_2: f64 = 1.259_921_049_894_873_2;
    const OUTER: f64 = 1.0 / (2.0 - CUBE_ROOT_OF_2);
    Chain([OUTER, -CUBE_ROOT_OF_2 / (2.0 - CUBE_ROOT_OF_2), OUTER])
};

/// A chain that reads the same forward and backward, from its outer weights.
const fn mirrored<const HALF: usize, const KICKS: usize>(
    outer: [f64; HALF],
) -> Chain<KICKS> {
    let mut kicks = [0.0; KICKS];
    let mut sum = 0.0;
    let mut i = 0;
    while i < HALF {
        kicks[i] = outer[i];
        kicks[KICKS - 1 - i] = outer[i];
        // From the middle outward, as the original adds them.
        sum += outer[HALF - 1 - i];
        i += 1;
    }
    // All of them together are one step.
    kicks[HALF] = 1.0 - 2.0 * sum;
    Chain(kicks)
}

const SY6: Chain<7> =
    mirrored([0.784513610477560, 0.235573213359357, -1.17767998417887]);

const SY8: Chain<15> = mirrored([
    0.629030650210433,
    1.36934946416871,
    -1.06458714789183,
    1.66335809963315,
    -1.67896928259640,
    -1.55946803821447,
    0.311790812418427,
]);
// ANCHOR_END: chains

// ANCHOR: method
/// The integrators of the original, by the names in its settings, and Euler's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "the name is the method and its order")]
pub enum Method {
    Euler,
    Rk2,
    Rk4,
    Rk5,
    Rk6,
    Rk7,
    Rk8,
    Sy2,
    Sy4,
    Sy6,
    Sy8,
}

impl Method {
    /// Moves a state on by `step` seconds.
    ///
    /// `rate` says how a state changes, at a time in seconds since the start of the step.
    pub fn step<S: Kicked>(
        self,
        state: S,
        step: f64,
        rate: impl Fn(f64, S) -> S::Rate,
    ) -> S {
        match self {
            Self::Euler => EULER.step(state, step, rate),
            Self::Rk2 => RK2.step(state, step, rate),
            Self::Rk4 => RK4.step(state, step, rate),
            Self::Rk5 => RK5.step(state, step, rate),
            Self::Rk6 => RK6.step(state, step, rate),
            Self::Rk7 => RK7.step(state, step, rate),
            Self::Rk8 => RK8.step(state, step, rate),
            Self::Sy2 => SY2.step(state, step, rate),
            Self::Sy4 => SY4.step(state, step, rate),
            Self::Sy6 => SY6.step(state, step, rate),
            Self::Sy8 => SY8.step(state, step, rate),
        }
    }

    /// How often a step asks for the rate.
    pub fn looks(self) -> u32 {
        match self {
            Self::Euler | Self::Sy2 => 1,
            Self::Rk2 => 2,
            Self::Sy4 => 3,
            Self::Rk4 => 4,
            Self::Rk5 => 6,
            Self::Sy6 => 7,
            Self::Rk6 => 8,
            Self::Rk7 => 11,
            Self::Rk8 => 13,
            Self::Sy8 => 15,
        }
    }
}
// ANCHOR_END: method

// ANCHOR: falling
/// The rate of a ship in a field of acceleration, which may change with time.
pub fn falling(
    acceleration: impl Fn(f64, DVec3) -> DVec3,
) -> impl Fn(f64, StateVector) -> Rate {
    move |time, state| Rate {
        velocity: state.velocity,
        acceleration: acceleration(time, state.position),
    }
}
// ANCHOR_END: falling

// ANCHOR: choose
/// A method and the number of parts into which it divides a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    /// The method.
    pub method: Method,
    /// The number of substeps, at least 1.
    pub substeps: u32,
}

impl Plan {
    /// The original's default choice for a step of `step` seconds, in which the ship turns
    /// by `turn` radians. C++: `RigidBody::SetPropagator`.
    pub fn choose(step: f64, turn: f64) -> Self {
        const MOST_SUBSTEPS: f64 = 10.0;
        const DEGREE: f64 = std::f64::consts::PI / 180.0;
        /// A method, the longest step and turn for which it is taken, and the step and
        /// turn that its substeps aim at.
        const LEVELS: [(Method, [f64; 2], [f64; 2]); 4] = [
            (Method::Rk2, [0.5, 1.0 * DEGREE], [0.1, 0.2 * DEGREE]),
            (Method::Rk4, [10.0, 4.0 * DEGREE], [2.0, 2.0 * DEGREE]),
            (Method::Rk6, [100.0, 10.0 * DEGREE], [20.0, 5.0 * DEGREE]),
            (Method::Rk8, [f64::INFINITY; 2], [200.0, 20.0 * DEGREE]),
        ];
        let [.., last] = LEVELS;
        let (method, _, [aim_step, aim_turn]) = LEVELS
            .into_iter()
            .find(|(_, [longest, widest], _)| step < *longest && turn < *widest)
            .unwrap_or(last);
        let parts = (step / aim_step).max(turn / aim_turn).ceil();
        Self {
            method,
            substeps: parts.clamp(1.0, MOST_SUBSTEPS) as u32,
        }
    }
}
// ANCHOR_END: choose

#[cfg(test)]
mod tests {
    use orbiter_golden::{Value, assert_close, cases, number, numbers, section};

    use super::*;
    use crate::elements::{Elements, Orbit};
    use crate::gravity::pull;

    const ORIGINALS: [(&str, Method); 10] = [
        ("RK2", Method::Rk2),
        ("RK4", Method::Rk4),
        ("RK5", Method::Rk5),
        ("RK6", Method::Rk6),
        ("RK7", Method::Rk7),
        ("RK8", Method::Rk8),
        ("SY2", Method::Sy2),
        ("SY4", Method::Sy4),
        ("SY6", Method::Sy6),
        ("SY8", Method::Sy8),
    ];

    fn named(name: &Value) -> Method {
        let name = name.as_str().expect("a name");
        let found = ORIGINALS.iter().find(|(original, _)| *original == name);
        found.expect("a method of the original").1
    }

    #[test]
    fn every_method_takes_the_originals_steps() {
        let golden = section("dynamics", "propagate");
        let [mu, step] = ["mu", "step"].map(|key| number(&golden[key]));
        let rate = falling(|_, position| pull(-position, mu));
        for case in cases(&golden["methods"]) {
            let method = named(&case["method"]);
            let mut state = StateVector {
                position: numbers(&golden["pos0"]).into(),
                velocity: numbers(&golden["vel0"]).into(),
            };
            let mut done = 0;
            for golden in cases(&case["states"]) {
                let steps = number(&golden["steps"]) as u32;
                for _ in done..steps {
                    state = method.step(state, step, &rate);
                }
                done = steps;
                for (ours, golden) in [
                    (state.position, &golden["pos"]),
                    (state.velocity, &golden["vel"]),
                ] {
                    let golden = DVec3::from(numbers::<3>(golden));
                    let error = ours.distance(golden) / golden.length();
                    // Rounding makes a small push at every step, and in a hundred steps
                    // around the Earth it moves the ship along its orbit.
                    let limit = 1e-15 * f64::from(steps * method.looks().max(10));
                    assert!(error < limit, "{method:?}, {steps} steps: {error:e}");
                }
            }
        }
    }

    #[test]
    fn the_plan_is_the_originals() {
        for case in cases(&section("dynamics", "choice")) {
            let [step, spin] = ["simdt", "omega"].map(|key| number(&case[key]));
            let plan = Plan::choose(step, spin * step);
            let level = number(&case["plevel"]) as usize;
            let methods = [Method::Rk2, Method::Rk4, Method::Rk6, Method::Rk8];
            assert_eq!(plan.method, methods[level], "step {step}, spin {spin}");
            assert_eq!(f64::from(plan.substeps), number(&case["nstep"]));
        }
    }

    /// Half the step makes the error 2^order times smaller, as long as the steps are not so
    /// small that the error is only rounding.
    #[test]
    fn every_method_has_its_order() {
        let mu = 3.986e14;
        let elements = Elements {
            semi_major_axis: 1e7,
            ..Elements::default()
        };
        let orbit = Orbit::new(elements, mu);
        let period = orbit.period().unwrap();
        let rate = falling(|_, position| pull(-position, mu));
        let error = |method: Method, steps: u32| {
            let step = period / f64::from(steps);
            let end = (0..steps).fold(orbit.state_at(0.0), |state, _| {
                method.step(state, step, &rate)
            });
            end.position.distance(orbit.state_at(0.0).position)
        };
        for (method, order, steps) in [
            (Method::Euler, 1.0, 100_000),
            (Method::Rk2, 2.0, 2000),
            (Method::Rk4, 4.0, 200),
            (Method::Rk5, 5.0, 400),
            (Method::Rk6, 6.0, 80),
            (Method::Rk7, 7.0, 40),
            (Method::Rk8, 8.0, 40),
            (Method::Sy2, 2.0, 500),
            (Method::Sy4, 4.0, 200),
            (Method::Sy6, 6.0, 100),
            (Method::Sy8, 8.0, 80),
        ] {
            let measured = (error(method, steps) / error(method, 2 * steps)).log2();
            assert!((measured - order).abs() < 0.3, "{method:?}: {measured}");
        }
    }

    #[test]
    fn the_tables_are_consistent() {
        fn check<const N: usize>(table: &Tableau<N>) {
            assert_close(table.weights.iter().sum(), 1.0, 1e-14);
            for (row, node) in table.coupling.iter().zip(table.nodes) {
                assert!((row.iter().sum::<f64>() - node).abs() < 1e-14);
            }
        }
        check(&EULER);
        check(&RK2);
        check(&RK4);
        check(&RK5);
        check(&RK6);
        check(&RK7);
        check(&RK8);
    }
}
