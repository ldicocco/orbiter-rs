//! The command line.
//!
//! Port of: Src/Orbiter/cmdline.cpp
//! Not ported: the options for settings, logs and extensions; a run without a window

use std::error::Error;
use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

use orbiter_core::camera::Aperture;
use orbiter_core::dates::{Date, utc_to_tt};
use orbiter_core::hud::Mode;
use orbiter_core::time::SimClock;

// ANCHOR: options
/// What the program should do. Everything is optional.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Options {
    /// The folder with the original's files.
    pub(crate) data: Option<PathBuf>,
    /// A scenario, such as `Delta-glider/Docked at ISS`.
    pub(crate) scenario: Option<String>,
    /// The date at the beginning, in terrestrial time.
    pub(crate) date: Option<f64>,
    /// The time warp at the beginning.
    pub(crate) warp: Option<f64>,
    /// Whether the time stands still at the beginning.
    pub(crate) paused: bool,
    /// The name of the body to look at.
    pub(crate) look_at: Option<String>,
    /// The body in whose light, or from whose direction, to look.
    pub(crate) from: Option<String>,
    /// The distance, in radii of the body.
    pub(crate) distance: Option<f64>,
    /// Two angles around the body, in degrees.
    pub(crate) direction: Option<[f64; 2]>,
    /// Whether to begin in the cockpit.
    pub(crate) cockpit: bool,
    /// What the head-up display shows.
    pub(crate) hud: Option<Mode>,
    /// Whether a port catches another one only if the pilot has flown well.
    pub(crate) strict_docking: bool,
    /// The field of view.
    pub(crate) aperture: Option<Aperture>,
    /// Whether lines and names are shown.
    pub(crate) planetarium: bool,
    /// By how many steps the camera is open more than it would be by itself.
    pub(crate) exposure: f64,
    /// Nothing but the world: no panels, names or orbits.
    pub(crate) bare: bool,
    /// Whether to print the keymap instead of flying.
    pub(crate) keys: bool,
}

/// What `--help` answers.
pub(crate) const HELP: &str = "\
orbiter-rs, a space flight simulator

  --data FOLDER         the files of the original Orbiter (default: data)
  --scenario NAME       begin with a scenario, such as \"Delta-glider/Docked at ISS\"
  --date DATE           begin at a date in universal time, such as 2026-08-12T17:46
  --warp FACTOR         begin with a time warp, from 0.1 to 100000
  --paused              begin with a pause
  --look-at NAME        look at a planet, a moon or a ship
  --from NAME           ... from the direction of another body
  --distance RADII      ... from this distance, in radii of the body
  --direction AZ,EL     ... in this direction, two angles in degrees
  --cockpit             sit in the cockpit of the ship
  --hud MODE            ... with the head-up display for orbit, surface or docking
  --strict-docking      ports catch only what comes slowly and straight
  --fov DEGREES         the field of view, from 10 to 90
  --exposure STEPS      open the camera more; every step doubles the brightness
  --planetarium         show lines and names in the sky
  --bare                show no panels, names and orbits
  --keys                print the keys, as they can stand in the file keymap.cfg
  --help                show this text
";
// ANCHOR_END: options

/// Something on the command line makes no sense.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BadOption {
    Unknown(String),
    WithoutValue(String),
    Value(String, String),
}

impl fmt::Display for BadOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(option) => write!(f, "there is no option `{option}`"),
            Self::WithoutValue(option) => write!(f, "`{option}` needs a value"),
            Self::Value(option, reason) => write!(f, "`{option}`: {reason}"),
        }
    }
}

impl Error for BadOption {}

// ANCHOR: parse
impl Options {
    /// Reads the words behind the name of the program. The answer is `None` if somebody
    /// asks for help. A value follows its option, or stands behind `=` as in the
    /// original.
    pub(crate) fn parse(
        words: impl IntoIterator<Item = OsString>,
    ) -> Result<Option<Self>, BadOption> {
        let mut options = Self::default();
        let mut words = words.into_iter();
        while let Some(word) = words.next() {
            let word = word.to_string_lossy();
            let (option, behind) = match word.split_once('=') {
                Some((option, value)) => (option, Some(OsString::from(value))),
                None => (&*word, None),
            };
            let mut value = || {
                let value = behind.clone().or_else(|| words.next());
                value.ok_or_else(|| BadOption::WithoutValue(option.to_owned()))
            };
            let mut text = || Ok(value()?.to_string_lossy().into_owned());
            match option {
                "--help" | "-h" => return Ok(None),
                "--paused" | "-P" => options.paused = true,
                "--cockpit" => options.cockpit = true,
                "--hud" => {
                    options.cockpit = true;
                    options.hud = Some(parse(option, &text()?)?);
                }
                "--strict-docking" => options.strict_docking = true,
                "--planetarium" => options.planetarium = true,
                "--bare" => options.bare = true,
                "--keys" => options.keys = true,
                "--data" => options.data = Some(value()?.into()),
                "--scenario" | "-S" => options.scenario = Some(text()?),
                "--look-at" => options.look_at = Some(text()?),
                "--from" => options.from = Some(text()?),
                "--date" => {
                    let date: Date = parse(option, &text()?)?;
                    options.date = Some(utc_to_tt(date.mjd()));
                }
                "--warp" => {
                    let warp: f64 = parse(option, &text()?)?;
                    let [slowest, fastest] = SimClock::WARP_LIMITS;
                    options.warp = Some(warp.clamp(slowest, fastest));
                }
                "--distance" => {
                    let distance: f64 = parse(option, &text()?)?;
                    options.distance = Some(distance.max(1.0));
                }
                "--direction" => {
                    let text = text()?;
                    let (azimuth, elevation) = text
                        .split_once(',')
                        .ok_or_else(|| BadOption::WithoutValue(option.to_owned()))?;
                    options.direction =
                        Some([parse(option, azimuth)?, parse(option, elevation)?]);
                }
                "--fov" => {
                    let degrees: f64 = parse(option, &text()?)?;
                    options.aperture = Some(Aperture::new(degrees.to_radians() / 2.0));
                }
                "--exposure" => options.exposure = parse(option, &text()?)?,
                _ => return Err(BadOption::Unknown(option.to_owned())),
            }
        }
        Ok(Some(options))
    }
}

/// Reads the value of an option.
fn parse<T: std::str::FromStr<Err: fmt::Display>>(
    option: &str,
    text: &str,
) -> Result<T, BadOption> {
    text.trim().parse().map_err(|reason: T::Err| {
        BadOption::Value(option.to_owned(), reason.to_string())
    })
}
// ANCHOR_END: parse

#[cfg(test)]
mod tests {
    use super::*;

    fn read(words: &[&str]) -> Result<Option<Options>, BadOption> {
        Options::parse(words.iter().map(OsString::from))
    }

    #[test]
    fn values_stand_behind_an_option_or_an_equals_sign() {
        let expected = Options {
            scenario: Some("Delta-glider/Docked at ISS".to_owned()),
            direction: Some([90.0, -10.0]),
            paused: true,
            ..Options::default()
        };
        let long = [
            "--scenario=Delta-glider/Docked at ISS",
            "--direction=90,-10",
            "--paused",
        ];
        let short = [
            "-S",
            "Delta-glider/Docked at ISS",
            "-P",
            "--direction",
            "90, -10",
        ];
        assert_eq!(read(&long), Ok(Some(expected.clone())));
        assert_eq!(read(&short), Ok(Some(expected)));
        assert_eq!(read(&["--paused", "--help"]), Ok(None));
    }

    #[test]
    fn a_date_is_in_universal_time() {
        let options = read(&["--date", "2026-08-12T17:46"]).expect("a good date");
        let date = options.and_then(|options| options.date).expect("a date");
        // 69 seconds later in the time of the planets.
        let minutes = (date - Date::new(2026, 8, 12).mjd()) * 1440.0;
        assert!((minutes - (17.0 * 60.0 + 46.0 + 69.184 / 60.0)).abs() < 1e-4);
    }

    #[test]
    fn mistakes_have_a_name() {
        let option = |text: &str| text.to_owned();
        assert_eq!(read(&["--fly"]), Err(BadOption::Unknown(option("--fly"))));
        assert_eq!(
            read(&["--data"]),
            Err(BadOption::WithoutValue(option("--data")))
        );
        assert!(matches!(
            read(&["--fov", "wide"]),
            Err(BadOption::Value(..))
        ));
        assert!(matches!(
            read(&["--date", "soon"]),
            Err(BadOption::Value(..))
        ));
    }
}
