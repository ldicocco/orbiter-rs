//! How long something takes, again and again: what is typical, and what is the worst.
//!
//! Port of: Src/Plugin/Framerate/Framerate.cpp

use std::collections::VecDeque;

// ANCHOR: durations
/// The last durations of something, in seconds.
// DIVERGES: the original keeps the mean rate of every tenth of a second. A single slow
// frame disappears in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Durations {
    last: VecDeque<f64>,
    most: usize,
}

impl Durations {
    /// Remembers so many of them, and forgets the oldest ones. C++: `NDATA`.
    pub fn new(most: usize) -> Self {
        let last = VecDeque::new();
        Self { last, most }
    }

    /// Notes the next one.
    pub fn push(&mut self, seconds: f64) {
        if self.last.len() >= self.most {
            self.last.pop_front();
        }
        self.last.push_back(seconds);
    }

    /// All of them, the oldest one first.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = f64> {
        self.last.iter().copied()
    }

    /// The duration that a part of them did not exceed: with 0.5 the typical one, with
    /// 0.99 that of the best 99 of a hundred, and with 1 the worst. `None` if there are
    /// none.
    pub fn within(&self, part: f64) -> Option<f64> {
        let mut sorted: Vec<_> = self.iter().collect();
        sorted.sort_unstable_by(f64::total_cmp);
        let count = (part * sorted.len() as f64).ceil() as usize;
        sorted.get(count.max(1) - 1).copied()
    }
}
// ANCHOR_END: durations

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: test_worst
    #[test]
    fn a_mean_hides_what_everybody_sees() {
        let mut frames = Durations::new(1000);
        for number in 0..101 {
            frames.push(if number == 50 { 0.100 } else { 0.005 });
        }
        let mean = frames.iter().sum::<f64>() / 101.0;
        assert!((mean - 0.005_94).abs() < 1e-5, "{mean}");
        assert_eq!(frames.within(0.5), Some(0.005));
        assert_eq!(frames.within(0.99), Some(0.005));
        assert_eq!(frames.within(1.0), Some(0.100));
    }
    // ANCHOR_END: test_worst

    #[test]
    fn the_oldest_ones_are_forgotten() {
        let mut frames = Durations::new(3);
        assert_eq!(frames.within(0.5), None);
        for seconds in [9.0, 1.0, 2.0, 3.0] {
            frames.push(seconds);
        }
        assert_eq!(frames.iter().collect::<Vec<_>>(), [1.0, 2.0, 3.0]);
        assert_eq!(frames.within(0.0), Some(1.0));
        assert_eq!(frames.within(1.0), Some(3.0));
    }
}
