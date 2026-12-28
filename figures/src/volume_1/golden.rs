//! How exact two programs can agree.

use orbiter_core::glam::DVec2;

use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, v};
use crate::plot::{Axis, Plot};

/// The size of the last binary digit, relative to a number of size 1.
const LAST_DIGIT: f64 = f64::EPSILON / 2.0;

/// The rounding errors of the sums of the first numbers of a series, at `places`.
fn sum_errors(numbers: impl Iterator<Item = f64>, places: &[usize]) -> Vec<f64> {
    let (mut rounded, mut exact) = (0.0, 0_u128);
    let mut places = places.iter().copied().peekable();
    let mut errors = Vec::new();
    for (index, number) in (1..).zip(numbers) {
        rounded += number;
        exact += (number / LAST_DIGIT) as u128;
        if places.next_if_eq(&index).is_some() {
            let difference = (rounded / LAST_DIGIT) as i128 - exact as i128;
            errors.push(difference as f64 / rounded);
        }
        if places.peek().is_none() {
            break;
        }
    }
    errors
}

/// Numbers between 1/2 and 1, the same in every run (the generator SplitMix64).
fn random(mut state: u64) -> impl Iterator<Item = f64> {
    std::iter::repeat_with(move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut bits = state;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        bits ^= bits >> 31;
        f64::from_bits(0.5_f64.to_bits() | bits >> 12)
    })
}

/// The rounding error of a sum against the number of its terms.
pub fn rounding() -> Canvas {
    const SERIES: u32 = 100;
    let places: Vec<_> = (40..=120)
        .map(|i| 10_f64.powf(f64::from(i) / 20.0).round() as usize)
        .collect();
    let mut squares = vec![0.0; places.len()];
    for seed in 0..SERIES {
        let errors = sum_errors(random(u64::from(seed)), &places);
        for (square, error) in squares.iter_mut().zip(errors) {
            *square += error * error / f64::from(SERIES);
        }
    }
    let equal = sum_errors(std::iter::repeat(0.7), &places);
    let mut plot = Plot::new(
        Axis::log("numbers in the sum", [2, 6]),
        Axis::log("error, in units of the last digit", [0, 6]),
    );
    let points = |errors: Vec<f64>| {
        places
            .iter()
            .map(|&count| count as f64)
            .zip(errors)
            .collect::<Vec<_>>()
    };
    let random = squares.into_iter().map(f64::sqrt).collect();
    plot.curve(
        points(equal.into_iter().map(f64::abs).collect()),
        Color::Motion,
    );
    plot.curve(points(random), Color::Orbit);
    plot.dashed([(1e2, 0.27 * 1e1), (1e6, 0.27 * 1e3)], Color::Neutral);
    for (at, text, color) in [
        (
            [1.5e3, 1.5e3],
            "the same number again and again",
            Color::Motion,
        ),
        ([1e5, 1e1], "random numbers, and √𝑛", Color::Orbit),
    ] {
        plot.label(at, DVec2::ZERO, text, (Anchor::Center, color));
    }
    plot.finish()
}

/// Rounding on the left, mistakes on the right, and the tolerance between them.
pub fn tolerance() -> Canvas {
    let mut c = Canvas::points(560.0, 190.0);
    let x = |exponent: f64| 36.0 + (exponent + 17.0) * 29.0;
    let axis = 62.0;
    let zone = |c: &mut Canvas, [from, to]: [f64; 2], color, text: &str| {
        let corners = rectangle(v(x(from), axis), v(x(to), axis + 34.0));
        c.fill(corners, color, 0.2);
        let style = Text {
            size: 13.0,
            color,
            ..Text::default()
        };
        c.text(v(x((from + to) / 2.0), axis + 17.0), text, style);
    };
    zone(&mut c, [-17.0, -14.7], Color::Orbit, "rounding");
    zone(&mut c, [-9.0, 0.0], Color::Motion, "mistakes");
    c.stroke(
        [v(x(-17.0), axis), v(x(0.0), axis)],
        Color::Neutral,
        1.2,
        "",
    );
    let small = Text {
        size: 11.5,
        ..Text::default()
    };
    for exponent in (-16..=0).step_by(2) {
        let at = x(f64::from(exponent));
        c.stroke([v(at, axis - 4.0), v(at, axis)], Color::Neutral, 1.0, "");
        let text = match exponent {
            0 => "1".to_owned(),
            _ => format!("10^{{−{}}}", -exponent),
        };
        c.text(v(at, axis - 14.0), &text, small);
    }
    let name = Text {
        size: 12.5,
        font: Font::Math,
        ..Text::default()
    };
    c.text(v(x(-8.5), 18.0), "relative difference", name);
    let tolerance = x(-14.0);
    c.stroke(
        [v(tolerance, axis - 2.0), v(tolerance, axis + 62.0)],
        Color::Frame,
        1.8,
        "",
    );
    c.note(
        v(tolerance, axis + 72.0),
        "the tolerance",
        Anchor::Center,
        Color::Frame,
    );
    for (value, height, text) in [
        (2.1e-8, 62.0, "an f32"),
        (1.6e-6, 84.0, "a rounded radius"),
        (0.95, 62.0, "a wrong sign"),
    ] {
        let at = x(f64::log10(value));
        c.stroke(
            [v(at, axis + 34.0), v(at, axis + height - 8.0)],
            Color::Motion,
            1.0,
            "",
        );
        c.note(v(at, axis + height), text, Anchor::Center, Color::Motion);
    }
    c
}
