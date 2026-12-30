//! Numbers that look like chance and are the same in every run.
//!
//! New: the original asks the C library, whose numbers nobody can repeat.

use glam::DVec3;

// ANCHOR: dice
/// A source of such numbers (SplitMix64, by Guy Steele, Doug Lea and Christine Flood).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dice(pub u64);

impl Dice {
    /// The next number, with all its bits.
    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// The next number from 0 to 1.
    pub fn roll(&mut self) -> f64 {
        (self.bits() >> 48) as f64 / 65_535.0
    }

    /// A vector whose parts are between −1 and 1.
    pub fn vector(&mut self) -> DVec3 {
        DVec3::from_array(std::array::from_fn(|_| 2.0 * self.roll() - 1.0))
    }

    /// Whether something happens that has this probability.
    pub fn hits(&mut self, probability: f64) -> bool {
        self.roll() < probability
    }
}
// ANCHOR_END: dice

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fair_dice_can_be_repeated() {
        let mut dice = Dice(7);
        let rolls: Vec<_> = (0..10_000).map(|_| dice.roll()).collect();
        let mean = rolls.iter().sum::<f64>() / 1e4;
        assert!((mean - 0.5).abs() < 0.01, "{mean}");
        assert!(rolls.iter().all(|roll| (0.0..=1.0).contains(roll)));
        let mut again = Dice(7);
        assert!(rolls.iter().all(|&roll| again.roll() == roll));
    }
}
