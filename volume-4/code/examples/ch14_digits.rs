// harness: run
//! Chapter 14: which digits are the same on every computer. The shares of rounded results go
//! to the error output, because every system has its own.

use std::array;

use orbiter_core::dice::Dice;
use volume_4::double::nearest;

const COUNT: u32 = 100_000;

/// Mixes the bits of a number into a checksum.
fn mix(sum: u64, number: f64) -> u64 {
    Dice(sum ^ number.to_bits()).bits()
}

fn main() {
    let mut dice = Dice(14);
    let mut roll = || (dice.bits() >> 11) as f64 / 2_f64.powi(53);
    let mut simple = 0;
    let mut wrong = [0_u32; 3];
    let mut sums = [0_u64; 3];
    let mut furthest = 0;
    for _ in 0..COUNT {
        let (a, b) = (roll(), roll());
        // ANCHOR: compare
        for number in [a + b, a - b, a * b, a / b, a.sqrt()] {
            simple = mix(simple, number);
        }
        let ours = [a.sin(), a.cos(), a.exp()];
        let right = nearest(a);
        let away: [u64; 3] =
            array::from_fn(|i| ours[i].to_bits().abs_diff(right[i].to_bits()));
        // ANCHOR_END: compare
        for i in 0..3 {
            wrong[i] += u32::from(away[i] > 0);
            sums[i] = mix(sums[i], ours[i]);
            furthest = furthest.max(away[i]);
        }
    }
    println!("{COUNT} pairs of numbers from 0 to 1");
    println!("+ - * / and roots: checksum {simple:016x}");
    println!("sin, cos and exp are wrong by at most {furthest} in the last place");
    for ((name, count), sum) in ["sin", "cos", "exp"].iter().zip(wrong).zip(sums) {
        let share = 100.0 * f64::from(count) / f64::from(COUNT);
        eprintln!(
            "{name} {share:6.3} % are not the nearest number, checksum {sum:016x}"
        );
    }
}
