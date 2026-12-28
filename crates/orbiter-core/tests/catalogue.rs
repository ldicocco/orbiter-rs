//! The built-in catalogue has the numbers of the original's configuration files.

use std::path::{Path, PathBuf};

use orbiter_core::bodies::BODIES;
use orbiter_golden::assert_close;

/// The value of `Key = value ; comment`, if the line has this key.
fn value(line: &str, key: &str) -> Option<f64> {
    let (name, rest) = line.split(';').next()?.split_once('=')?;
    let same = name.trim().eq_ignore_ascii_case(key);
    same.then(|| rest.trim().parse().expect("a number"))
}

/// Looks for the file in the folder and its subfolders, but not among the bodies of the
/// SPICE module: they have the same names and the masses of another ephemeris.
fn config_file(folder: &Path, name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(folder).ok()?;
    entries
        .map(|entry| entry.expect("a readable folder").path())
        .filter(|path| !path.ends_with("SPICE"))
        .find_map(|path| match path.is_dir() {
            true => config_file(&path, name),
            false => path.file_name()?.eq_ignore_ascii_case(name).then_some(path),
        })
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch"]
fn the_catalogue_matches_the_configuration_files() {
    let sources =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../upstream/Src/Celbody");
    for body in BODIES {
        let path = config_file(&sources, &format!("{}.cfg", body.name))
            .unwrap_or_else(|| panic!("no configuration file for {}", body.name));
        let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
        let read = |key| text.lines().find_map(|line| value(line, key));
        assert_close(body.mass, read("Mass").expect("a mass"), 1e-15);
        assert_close(body.radius, read("Size").expect("a size"), 1e-15);
        assert_close(body.rotation, read("SidRotPeriod").unwrap_or(0.0), 1e-15);
    }
}
