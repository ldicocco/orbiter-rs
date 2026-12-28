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
    #[should_panic(expected = "exceeds")]
    fn nan_fails() {
        assert_close(f64::NAN, f64::NAN, 1.0);
    }
}
