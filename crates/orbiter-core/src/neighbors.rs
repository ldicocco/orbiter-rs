//! Who is near whom, without looking at every pair.
//!
//! New: the original looks at all pairs of ships after every step (`Vessel.cpp`)

use glam::DVec3;

// ANCHOR: span
/// A box along the axes, with everything that a thing touches during a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    /// The corner with the smallest coordinates.
    pub low: DVec3,
    /// The corner with the largest ones.
    pub high: DVec3,
}

impl Span {
    /// The box of a ball that has moved straight for `way` and is now at `place`.
    pub fn new(place: DVec3, way: DVec3, radius: f64) -> Self {
        let start = place - way;
        Self {
            low: place.min(start) - radius,
            high: place.max(start) + radius,
        }
    }

    /// Whether two boxes have a point in common.
    pub fn meets(&self, other: &Self) -> bool {
        self.low.cmple(other.high).all() && other.low.cmple(self.high).all()
    }
}
// ANCHOR_END: span

// ANCHOR: neighbors
/// All pairs of boxes that meet, as places in the list: the smaller one first, and the
/// pairs in order.
pub fn neighbors(spans: &[Span]) -> Vec<[usize; 2]> {
    // From left to right. Whoever begins after the end of a box cannot meet it.
    let mut order: Vec<_> = (0..spans.len()).collect();
    order.sort_by(|&a, &b| spans[a].low.x.total_cmp(&spans[b].low.x));
    let mut pairs = Vec::new();
    for (place, &one) in order.iter().enumerate() {
        let after = order[place + 1..].iter().copied();
        let near = after
            .take_while(|&other| spans[other].low.x <= spans[one].high.x)
            .filter(|&other| spans[other].meets(&spans[one]));
        pairs.extend(near.map(|other| [one.min(other), one.max(other)]));
    }
    pairs.sort_unstable();
    pairs
}
// ANCHOR_END: neighbors

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::Dice;

    // ANCHOR: test_pairs
    #[test]
    fn nobody_is_forgotten() {
        let mut dice = Dice(13);
        let spans: Vec<_> = (0..300)
            .map(|_| {
                let [place, way] = [25.0, 5.0].map(|size| dice.vector() * size);
                Span::new(place, way, 2.0 * dice.roll())
            })
            .collect();
        let all = (0..spans.len()).flat_map(|a| (0..a).map(move |b| [b, a]));
        let mut expected: Vec<_> =
            all.filter(|&[a, b]| spans[a].meets(&spans[b])).collect();
        expected.sort_unstable();
        assert!(expected.len() > 100, "{}", expected.len());
        assert_eq!(neighbors(&spans), expected);
    }
    // ANCHOR_END: test_pairs

    #[test]
    fn a_fast_ship_meets_whoever_was_on_its_way() {
        let [here, there] = [DVec3::ZERO, DVec3::X * 1000.0];
        let stone = Span::new(DVec3::X * 500.0, DVec3::ZERO, 1.0);
        assert!(Span::new(there, there - here, 1.0).meets(&stone));
        assert!(!Span::new(there, DVec3::ZERO, 1.0).meets(&stone));
        assert_eq!(neighbors(&[]), Vec::<[usize; 2]>::new());
    }
}
