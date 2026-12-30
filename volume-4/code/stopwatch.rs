//! How long something takes.

use std::hint::black_box;
use std::time::Instant;

// ANCHOR: fastest
/// The time of one call, in nanoseconds. It is that of the fastest of twenty attempts,
/// because everything else in the computer can only make a program slower.
pub fn fastest<T>(calls: u32, mut work: impl FnMut() -> T) -> f64 {
    let attempt = |_| {
        let began = Instant::now();
        for _ in 0..calls {
            black_box(work());
        }
        began.elapsed().as_secs_f64() * 1e9 / f64::from(calls)
    };
    (0..20).map(attempt).fold(f64::INFINITY, f64::min)
}
// ANCHOR_END: fastest
