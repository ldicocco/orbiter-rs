//! The simulation's clock: time that can be stopped, stretched and moved.
//!
//! Port of: Src/Orbiter/TimeData.h, Src/Orbiter/TimeData.cpp
//! Not ported: the counter of frames per second, which is in `timing.rs`

use crate::constants::DAY;

// ANCHOR: clock
/// The time of the simulation, in seconds since its start.
///
/// While a step is computed, the world has two times: the one it shows ([`now`]) and the
/// one it is moving to ([`next`]). C++: `TimeData`, with `SimT0`, `SimT1` and `SimDT`.
///
/// [`now`]: SimClock::now
/// [`next`]: SimClock::next
#[derive(Clone, Debug)]
pub struct SimClock {
    epoch: f64,
    now: f64,
    /// The next time in two parts, so that small steps survive a large total.
    next: SplitTime,
    step: f64,
    warp: Warp,
    fixed_step: Option<f64>,
}
// ANCHOR_END: clock

// ANCHOR: split
#[derive(Clone, Copy, Debug, Default)]
struct SplitTime {
    offset: f64,
    increment: f64,
}

impl SplitTime {
    /// Seconds after which the increment moves to the offset.
    const CARRY: f64 = 1e6;

    fn advance(&mut self, step: f64) {
        self.increment += step;
        if self.increment > Self::CARRY {
            self.offset += Self::CARRY;
            self.increment -= Self::CARRY;
        }
    }

    fn total(self) -> f64 {
        self.offset + self.increment
    }
}
// ANCHOR_END: split

#[derive(Clone, Copy, Debug)]
struct Warp {
    factor: f64,
    target: f64,
    /// Seconds of real time for a factor of ten.
    delay: f64,
}

impl Warp {
    // ANCHOR: approach
    fn approach(&mut self, frame: f64) {
        let growth = if self.delay == 0.0 {
            f64::INFINITY
        } else {
            10_f64.powf(frame / self.delay)
        };
        self.factor = if self.target > self.factor {
            self.target.min(self.factor * growth)
        } else {
            self.target.max(self.factor / growth)
        };
    }
    // ANCHOR_END: approach
}

impl SimClock {
    /// A clock that starts at the Modified Julian Date `epoch`, at normal speed.
    pub fn new(epoch: f64) -> Self {
        Self {
            epoch,
            now: 0.0,
            next: SplitTime::default(),
            step: 0.0,
            warp: Warp {
                factor: 1.0,
                target: 1.0,
                delay: 0.0,
            },
            fixed_step: None,
        }
    }

    /// The time that the world shows, in seconds since the start.
    pub fn now(&self) -> f64 {
        self.now
    }

    /// The time at the end of the current step. Outside a step it equals [`Self::now`].
    pub fn next(&self) -> f64 {
        self.next.total()
    }

    /// The length of the current or last step, in seconds of the simulation.
    pub fn step(&self) -> f64 {
        self.step
    }

    /// The Modified Julian Date of [`Self::now`].
    pub fn date(&self) -> f64 {
        self.epoch + self.now / DAY
    }

    /// The Modified Julian Date of [`Self::next`].
    pub fn next_date(&self) -> f64 {
        self.epoch + self.next() / DAY
    }

    /// How many seconds pass in the simulation for one second of real time.
    pub fn warp(&self) -> f64 {
        self.warp.factor
    }

    /// Where the warp factor is going, and in how many seconds of real time it changes by a
    /// factor of ten.
    pub fn wanted_warp(&self) -> (f64, f64) {
        (self.warp.target, self.warp.delay)
    }

    /// Changes the warp factor to `target`, a factor of ten in `delay` seconds of real
    /// time, or at once if `delay` is zero.
    pub fn set_warp(&mut self, target: f64, delay: f64) {
        self.warp.target = target;
        self.warp.delay = delay;
        if delay == 0.0 {
            self.warp.factor = target;
        }
    }

    /// The slowest and the fastest time that the keys lead to.
    /// C++: `MinWarpLimit`, `MaxWarpLimit`.
    pub const WARP_LIMITS: [f64; 2] = [0.1, 1e5];

    // ANCHOR: powers
    /// Changes to the next power of ten. C++: `Orbiter::IncWarpFactor`.
    pub fn speed_up(&mut self) {
        self.set_power(|power| (power + 1e-6).floor() + 1.0);
    }

    /// Changes to the power of ten below. C++: `Orbiter::DecWarpFactor`.
    pub fn slow_down(&mut self) {
        self.set_power(|power| (power - 1e-6).ceil() - 1.0);
    }

    fn set_power(&mut self, next: impl Fn(f64) -> f64) {
        let [slowest, fastest] = Self::WARP_LIMITS;
        let warp = 10_f64.powf(next(self.warp().log10()));
        self.set_warp(warp.clamp(slowest, fastest), 0.0);
    }
    // ANCHOR_END: powers

    /// Makes every frame count as `seconds`, however long it took; `None` returns to
    /// real time. Runs with a fixed step can be repeated exactly.
    pub fn set_fixed_step(&mut self, seconds: Option<f64>) {
        self.fixed_step = seconds;
    }

    // ANCHOR: step
    /// Starts a step, for a frame that took `frame` seconds of real time.
    pub fn begin_step(&mut self, frame: f64) {
        self.warp.approach(frame);
        self.step = self.fixed_step.unwrap_or(frame) * self.warp.factor;
        self.next.advance(self.step);
    }

    /// Ends the step: the next time becomes the present.
    pub fn end_step(&mut self) {
        self.now = self.next();
    }
    // ANCHOR_END: step

    /// Moves the clock to a date, forward or back, and returns the seconds it jumped.
    pub fn jump_to(&mut self, date: f64) -> f64 {
        let jump = (date - self.date()) * DAY;
        self.now = (date - self.epoch) * DAY;
        self.next = SplitTime {
            offset: self.now,
            increment: 0.0,
        };
        jump
    }
}

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, cases, number, section};

    use super::*;

    /// The same steps as `section_timedata` in `oracle/dynamics.cpp`.
    #[test]
    fn the_clock_keeps_the_originals_time() {
        let golden = section("dynamics", "timedata");
        let mut clock = SimClock::new(number(&golden["mjd_ref"]));

        clock.set_warp(100.0, 4.0);
        for step in cases(&golden["steps"]) {
            clock.begin_step(number(&step["deltat"]));
            assert_close(clock.warp(), number(&step["warp"]), 1e-14);
            assert_close(clock.step(), number(&step["simdt"]), 1e-14);
            assert_close(clock.next(), number(&step["simt1"]), 1e-14);
            assert_close(clock.next_date(), number(&step["mjd1"]), 1e-15);
            clock.end_step();
        }

        clock.set_warp(10.0, 0.0);
        clock.set_fixed_step(Some(0.05));
        for step in cases(&golden["fixed"]) {
            clock.begin_step(0.033);
            assert_close(clock.step(), number(&step["simdt"]), 1e-14);
            assert_close(clock.next(), number(&step["simt1"]), 1e-14);
            clock.end_step();
        }
        assert_close(clock.now(), number(&golden["paused_simt0"]), 1e-14);

        let jump = clock.jump_to(51_545.25);
        assert_close(jump, number(&golden["jump_dt"]), 1e-9);
        assert_close(clock.now(), number(&golden["jump_simt0"]), 1e-14);
        assert_close(clock.date(), number(&golden["jump_mjd0"]), 1e-15);
    }

    #[test]
    fn a_step_shorter_than_the_rounding_of_a_century_still_counts() {
        let mut clock = SimClock::new(0.0);
        clock.jump_to(36_525.0);
        let start = clock.now();
        clock.set_fixed_step(Some(1e-7));
        for _ in 0..100_000 {
            clock.begin_step(1.0);
            clock.end_step();
        }
        // Added to one number, every step would be lost: near 3e9, the next f64 is
        // 4.8e-7 away.
        assert_close(clock.now() - start, 0.01, 1e-4);
    }

    #[test]
    fn the_warp_goes_through_the_powers_of_ten() {
        let mut clock = SimClock::new(0.0);
        clock.set_warp(30.0, 0.0);
        clock.speed_up();
        assert_close(clock.warp(), 100.0, 1e-14);
        clock.set_warp(30.0, 0.0);
        clock.slow_down();
        assert_close(clock.warp(), 10.0, 1e-14);
        for _ in 0..9 {
            clock.speed_up();
        }
        assert_close(clock.warp(), 1e5, 1e-14);
        for _ in 0..9 {
            clock.slow_down();
        }
        assert_close(clock.warp(), 0.1, 1e-14);
    }
}
