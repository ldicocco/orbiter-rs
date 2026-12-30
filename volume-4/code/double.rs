//! Numbers with twice as many digits, to see where the digits of others end.

use std::ops::{Add, Div, Mul, Neg};

// ANCHOR: double
/// A number as the sum of a large part and a small one. It has 32 digits instead of 16.
#[derive(Clone, Copy, Debug, Default)]
pub struct Double(pub f64, pub f64);

impl Double {
    /// Two parts as they should be: the first is the number nearest to their sum.
    pub fn new(large: f64, small: f64) -> Self {
        let sum = large + small;
        Self(sum, small - (sum - large))
    }
}

impl Add for Double {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        let sum = self.0 + other.0;
        let part = sum - self.0;
        let lost = (self.0 - (sum - part)) + (other.0 - part);
        Self::new(sum, lost + self.1 + other.1)
    }
}

impl Mul<f64> for Double {
    type Output = Self;
    fn mul(self, factor: f64) -> Self {
        let product = self.0 * factor;
        let lost = self.0.mul_add(factor, -product);
        Self::new(product, lost + self.1 * factor)
    }
}

impl Div<f64> for Double {
    type Output = Self;
    fn div(self, divisor: f64) -> Self {
        let ratio = self.0 / divisor;
        let rest = ratio.mul_add(-divisor, self.0) + self.1;
        Self::new(ratio, rest / divisor)
    }
}
// ANCHOR_END: double

impl Neg for Double {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0, -self.1)
    }
}

// ANCHOR: series
/// The numbers nearest to sin x, cos x and exp x, for x from 0 to 1.
pub fn nearest(x: f64) -> [f64; 3] {
    let [mut sin, mut cos, mut exp] = [Double::default(); 3];
    let mut term = Double(1.0, 0.0);
    for power in 0..30 {
        if power > 0 {
            term = term * x / f64::from(power);
        }
        exp = exp + term;
        let sum = if power % 2 == 0 { &mut cos } else { &mut sin };
        let is_positive = power % 4 < 2;
        *sum = *sum + if is_positive { term } else { -term };
    }
    [sin, cos, exp].map(|sum| sum.0)
}
// ANCHOR_END: series
