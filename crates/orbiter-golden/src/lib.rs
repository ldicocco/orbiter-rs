//! The golden vectors: inputs and results of the original Orbiter's C++ functions.
//!
//! New: the original has no such tests. `oracle/` compiles its sources and writes
//!   `golden/*.json`; the tests of the other crates replay them through this crate.
//!
//! ```
//! let light = orbiter_golden::section("math", "constants")["speed_of_light"].clone();
//! orbiter_golden::assert_close(299_792_458.0, orbiter_golden::number(&light), 0.0);
//! ```

use std::path::Path;

pub use serde_json::Value;

/// One section of a golden file, such as `("math", "element")`.
///
/// # Panics
///
/// If the file or the section does not exist: a test cannot do without them.
pub fn section(file: &str, name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../golden")
        .join(file)
        .with_extension("json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let mut sections: Value = serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    match sections[name].take() {
        Value::Null => panic!("{} has no section {name:?}", path.display()),
        section => section,
    }
}

/// The cases of a section or of a list inside one.
///
/// # Panics
///
/// If the value is not a list.
#[track_caller]
pub fn cases(value: &Value) -> &[Value] {
    value.as_array().expect("a list of cases")
}

/// A number.
///
/// # Panics
///
/// If the value is something else.
#[track_caller]
pub fn number(value: &Value) -> f64 {
    value.as_f64().expect("a number")
}

/// A fixed number of components: `numbers::<3>` for a vector.
///
/// # Panics
///
/// If the value is not a list of exactly `N` numbers.
#[track_caller]
pub fn numbers<const N: usize>(value: &Value) -> [f64; N] {
    let list: Vec<f64> = cases(value).iter().map(number).collect();
    list.try_into().expect("a list of the expected length")
}

/// The first ten degrees of the field of gravity of the Earth (0) or the Moon (1), as the
/// original has read them from its files, in the format of these files.
///
/// # Panics
///
/// If there is no such field.
pub fn gravity_file(body: usize) -> String {
    let field = &section("dynamics", "pines")[body];
    let [radius, mu] = ["radius", "mu"].map(|key| number(&field[key]));
    let header = format!("{radius:e}, {mu:e}, 0.0, 10, 10, 1, 0.0, 0.0\n");
    let waves =
        (0..=10).flat_map(|degree| (0..=degree).map(move |order| (degree, order)));
    let lines = waves.zip(cases(&field["coefficients"])).skip(1).map(
        |((degree, order), pair)| {
            let [c, s] = numbers(pair);
            format!("{degree}, {order}, {c:e}, {s:e}, 0.0, 0.0\n")
        },
    );
    std::iter::once(header).chain(lines).collect()
}

/// The states of a body in `golden/horizons.json`: dates, as Modified Julian Dates in
/// Terrestrial Time, each with a position and a velocity relative to the parent. The section
/// is `centuries` for four dates between 1900 and 2090, or `from_2010` for the first days of
/// three years.
///
/// # Panics
///
/// If the section has no such body.
#[track_caller]
pub fn horizons(name: &str, body: &str) -> Vec<(f64, [f64; 6])> {
    let section = section("horizons", name);
    let states = cases(&section["bodies"])
        .iter()
        .find(|entry| entry["name"] == body)
        .map(|entry| cases(&entry["state"]))
        .expect("a body of Horizons");
    cases(&section["mjd"])
        .iter()
        .map(number)
        .zip(states.iter().map(numbers))
        .collect()
}

/// Asserts that two numbers agree up to a relative `tolerance`.
///
/// Two zeros agree; a NaN agrees with nothing.
///
/// # Panics
///
/// If they do not agree.
#[track_caller]
pub fn assert_close(actual: f64, golden: f64, tolerance: f64) {
    let scale = actual.abs().max(golden.abs());
    let difference = (actual - golden).abs();
    assert!(
        difference <= tolerance * scale,
        "got {actual:?}, golden {golden:?}: relative difference {:.1e} exceeds {tolerance:.0e}",
        difference / scale,
    );
}

/// Asserts that two vectors agree: the length of their difference is at most `tolerance`
/// times the length of the golden one.
///
/// # Panics
///
/// If they do not agree.
#[track_caller]
pub fn assert_near<const N: usize>(
    actual: impl Into<[f64; N]>,
    golden: [f64; N],
    tolerance: f64,
) {
    let actual = actual.into();
    let length = |numbers: [f64; N]| numbers.iter().map(|x| x * x).sum::<f64>().sqrt();
    let difference = length(std::array::from_fn(|i| actual[i] - golden[i]));
    let scale = length(golden);
    assert!(
        difference <= tolerance * scale,
        "got {actual:?}, golden {golden:?}: relative difference {:.1e} exceeds {tolerance:.0e}",
        difference / scale,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_numbers_pass() {
        assert_close(1.0, 1.0 + 1e-13, 1e-12);
        assert_close(0.0, 0.0, 0.0);
    }

    #[test]
    #[should_panic(expected = "exceeds")]
    fn distant_numbers_fail() {
        assert_close(1.0, 1.0 + 1e-11, 1e-12);
    }

    #[test]
    fn small_components_do_not_count() {
        assert_near([1.0, 1e-17], [1.0, 0.0], 1e-15);
    }

    #[test]
    #[should_panic(expected = "exceeds")]
    fn nan_fails() {
        assert_close(f64::NAN, f64::NAN, 1.0);
    }
}
