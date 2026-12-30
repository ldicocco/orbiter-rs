//! The golden vectors: inputs and results of the original Orbiter's C++ functions.
//!
//! New: the original has no such tests. `oracle/` compiles its sources and writes
//!   `golden/*.json`; the tests of the other crates replay them through this crate.
//!
//! ```
//! let light = orbiter_golden::section("math", "constants")["speed_of_light"].clone();
//! orbiter_golden::assert_close(299_792_458.0, orbiter_golden::number(&light), 0.0);
//! ```

use std::cell::RefCell;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::panic::Location;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub use serde_json::Value;

/// A file in the folder with the golden vectors, such as `winter.bsp`.
pub fn file(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../golden")
        .join(name)
}

/// An installation with the Sun, the Earth and the Moon, whose paths come from the kernel
/// `winter.bsp`: December 2026 and January 2027. It is a new folder for each `name`.
///
/// # Panics
///
/// If the folder cannot be written.
pub fn winter(name: &str) -> PathBuf {
    let folder = format!("orbiter-winter-{name}-{}", std::process::id());
    let folder = std::env::temp_dir().join(folder);
    let body = |name: &str, origin: &str, mass: f64, radius: f64| {
        let text = format!(
            "Name = {name}\nModule = spice\nBody = {}\nOrigin = {origin}\n\
             Kernel = Kernels\\naif0012.tls,Kernels\\winter.bsp\n\
             Mass = {mass:e}\nSize = {radius:e}\n",
            name.to_uppercase(),
        );
        (format!("Config/{name}.cfg"), text.into_bytes())
    };
    let system = "Star1 = Sun\nPlanet1 = Earth\nEarth:Moon1 = Moon\n";
    let kernel = std::fs::read(file("winter.bsp")).expect("the golden kernel");
    let files = [
        ("Config/Sol.cfg".to_owned(), system.into()),
        body("Sun", "SSB", 1.988919445691694e30, 6.96e8),
        body("Earth", "SUN", 5.97369890113e24, 6.37101e6),
        body("Moon", "EARTH", 7.347671770631794e22, 1.7382e6),
        ("Kernels/winter.bsp".to_owned(), kernel),
    ];
    for (path, content) in files {
        let path = folder.join(path);
        let parent = path.parent().expect("a folder");
        std::fs::create_dir_all(parent).expect("a new folder");
        std::fs::write(&path, content).expect("a new file");
    }
    folder
}

/// One section of a golden file, such as `("math", "element")`.
///
/// # Panics
///
/// If the file or the section does not exist: a test cannot do without them.
pub fn section(file: &str, name: &str) -> Value {
    GOLDEN.with_borrow_mut(|golden| file.clone_into(golden));
    let path = self::file(file).with_extension("json");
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
    // A test that only needs a field compares nothing with the original.
    let before = GOLDEN.with_borrow(Clone::clone);
    let field = &section("dynamics", "pines")[body];
    GOLDEN.set(before);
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
/// Terrestrial Time, each with a position and a velocity relative to the parent. The
/// section is `centuries` for four dates between 1900 and 2090, or `from_2010` for the
/// first days of three years.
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

// ANCHOR: note
thread_local! {
    /// The golden file that a test has read last. Every test has its own thread.
    static GOLDEN: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Writes down how close a comparison was, if `ORBITER_DEVIATIONS` names a file for it:
/// the golden file, the file of the test, the relative difference and the tolerance.
/// Tests without a golden file do not count. See `tools/verdict.py`.
#[track_caller]
fn note(difference: f64, tolerance: f64) {
    static FILE: LazyLock<Option<File>> = LazyLock::new(|| {
        let path = std::env::var_os("ORBITER_DEVIATIONS")?;
        let file = OpenOptions::new().append(true).create(true).open(path);
        Some(file.expect("a file for the deviations"))
    });
    let golden = GOLDEN.with_borrow(Clone::clone);
    if let Some(mut file) = FILE.as_ref().filter(|_| !golden.is_empty()) {
        let test = Location::caller().file();
        // One line at once, because several tests write into the same file.
        let line = format!("{golden} {test} {difference:e} {tolerance:e}\n");
        file.write_all(line.as_bytes()).expect("a line");
    }
}
// ANCHOR_END: note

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
    note(
        if scale > 0.0 { difference / scale } else { 0.0 },
        tolerance,
    );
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
    note(
        if scale > 0.0 {
            difference / scale
        } else {
            difference
        },
        tolerance,
    );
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
