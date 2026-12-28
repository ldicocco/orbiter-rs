// harness: run
//! The numbers and the programs for Volume 1, Appendix J, Chapter 4.
//!
//! Run with: `cargo run -p volume-1 --example appj_chapter_4`

use std::f64::consts::FRAC_PI_2;
use std::iter::Sum;

use orbiter_core::frames::Place;

/// Exercise 1: how many digits bring an f32 back.
fn digits_of_an_f32() {
    println!("Exercise 1: of all f32 between 1000 and 1024");
    let numbers: Vec<_> = (1000_f32.to_bits()..1024_f32.to_bits())
        .map(f32::from_bits)
        .collect();
    for digits in 7..=9 {
        let same = numbers
            .iter()
            .filter(|&&number| {
                format!("{number:.*e}", digits - 1).parse() == Ok(number)
            })
            .count();
        println!("  with {digits} digits {same} of {} survive", numbers.len());
    }
}

/// Exercise 2: a formula that loses its digits, and one that does not.
fn cancellation() {
    println!("Exercise 2: (1 - cos x) / x²");
    for power in [1, 2, 4, 6, 8] {
        let x = 10_f64.powi(-power);
        let naive = (1.0 - x.cos()) / x.powi(2);
        let stable = 2.0 * ((x / 2.0).sin() / x).powi(2);
        println!("  x = 1e-{power}: {naive:.16}  {stable:.16}");
    }
}

/// Exercise 3: a quarter of the way around the globe, along a parallel and directly.
fn along_a_parallel() {
    println!("Exercise 3: 90 degrees of longitude, in kilometers");
    const RADIUS: f64 = 6371.01;
    for degrees in [0.0_f64, 30.0, 52.5, 89.0] {
        let latitude = degrees.to_radians();
        let place = |longitude| Place {
            longitude,
            latitude,
            radius: RADIUS,
        };
        let shortest = place(0.0).course_to(place(FRAC_PI_2)).angle * RADIUS;
        let parallel = FRAC_PI_2 * latitude.cos() * RADIUS;
        let original = FRAC_PI_2 * RADIUS;
        println!(
            "  at {degrees:>4}°: shortest {shortest:>6.0}, \
             along the parallel {parallel:>6.0}, original {original:.0}"
        );
    }
}

// ANCHOR: kahan
/// A sum that remembers what rounding took away.
#[derive(Clone, Copy, Debug, Default)]
struct Kahan {
    sum: f64,
    lost: f64,
}

impl Sum<f64> for Kahan {
    fn sum<I: Iterator<Item = f64>>(numbers: I) -> Self {
        numbers.fold(Self::default(), |Self { sum, lost }, number| {
            let number = number - lost;
            let next = sum + number;
            Self {
                sum: next,
                lost: (next - sum) - number,
            }
        })
    }
}
// ANCHOR_END: kahan

fn compensated_sum() {
    println!("Exercise 4: a million times 0.7");
    let numbers = std::iter::repeat_n(0.7, 1_000_000);
    println!("  f64:   {:.10}", numbers.clone().sum::<f64>());
    println!("  Kahan: {:.10}", numbers.sum::<Kahan>().sum);
}

fn main() {
    digits_of_an_f32();
    println!();
    cancellation();
    println!();
    along_a_parallel();
    println!();
    compensated_sum();
}
