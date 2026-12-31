//! The command line.
//!
//! Port of: Src/Orbiter/cmdline.cpp
//! Not ported: short options in one word, such as `-Px`; settings from the standard
//!   input; the options for the display and for modules

use std::error::Error;
use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use bevy::log::Level;
use bevy::prelude::Resource;
use orbiter_core::camera::Aperture;
use orbiter_core::dates::{Date, utc_to_tt};
use orbiter_core::hud::Mode;
use orbiter_core::settings::Settings;
use orbiter_core::time::SimClock;
use orbiter_view::panels::Interior;

// ANCHOR: options
/// What the program should do. Everything is optional.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Options {
    /// The folder with the original's files.
    pub(crate) data: Option<PathBuf>,
    /// Folders of add-ons, besides those on the shelf.
    pub(crate) add_ons: Vec<PathBuf>,
    /// Another file with settings.
    pub(crate) config: Option<PathBuf>,
    /// Whether the file with the settings stays as it is.
    pub(crate) config_read_only: bool,
    /// Settings for this time only, such as `physics.tides=true`.
    pub(crate) settings: Vec<String>,
    /// How much the program tells in the terminal.
    pub(crate) log: Option<Level>,
    /// Something else than flying.
    pub(crate) errand: Option<Errand>,
    /// The flight that begins at once, without the Launchpad.
    pub(crate) start: Option<Start>,
    /// When it ends by itself, and what happens then.
    pub(crate) limits: Limits,
}

/// What the program can do instead of opening its window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Errand {
    /// Prints the options.
    Help,
    /// Prints the keys.
    Keys,
    /// Prints all settings.
    Settings,
    /// Prints the version.
    Version,
    /// Flies without a window. C++: `bDiableGraphics`.
    Headless,
}

/// How a flight begins.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Start {
    /// A scenario, such as `Delta-glider/Docked at ISS`.
    pub(crate) scenario: Option<String>,
    /// A script that runs besides that of the scenario, such as `Demos/AtmAutopilot`.
    pub(crate) script: Option<String>,
    /// The date at the beginning, in terrestrial time.
    pub(crate) date: Option<f64>,
    /// The time warp at the beginning.
    pub(crate) warp: Option<f64>,
    /// Whether the time stands still at the beginning. Otherwise the settings know.
    pub(crate) paused: Option<bool>,
    /// The name of the body to look at.
    pub(crate) look_at: Option<String>,
    /// The body in whose light, or from whose direction, to look.
    pub(crate) from: Option<String>,
    /// The distance, in radii of the body.
    pub(crate) distance: Option<f64>,
    /// Two angles around the body, in degrees. In a cockpit, those of the head.
    pub(crate) direction: Option<[f64; 2]>,
    /// Whether to begin in the cockpit.
    pub(crate) cockpit: bool,
    /// What is around the pilot.
    pub(crate) interior: Option<Interior>,
    /// How far a panel is shifted up, in its own units.
    pub(crate) lift: f64,
    /// What the head-up display shows.
    pub(crate) hud: Option<Mode>,
    /// The field of view.
    pub(crate) aperture: Option<Aperture>,
    /// Whether lines and names are shown.
    pub(crate) planetarium: bool,
    /// By how many steps the camera is open more than it would be by itself.
    pub(crate) exposure: f64,
    /// Nothing but the world: no panels, names or orbits.
    pub(crate) bare: bool,
}

/// When a flight ends by itself.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub(crate) struct Limits {
    /// The length of every step in seconds, however long it takes. C++: `FixedStep`.
    pub(crate) step: Option<f64>,
    /// It ends after so many simulated seconds. C++: `MaxSimTime`.
    pub(crate) time: Option<f64>,
    /// ... or after so many real ones. C++: `MaxSysTime`.
    pub(crate) real_time: Option<f64>,
    /// ... or after so many frames. C++: `FrameLimit`.
    pub(crate) frames: Option<u64>,
    /// A file for the world as it is at the end.
    pub(crate) save: Option<PathBuf>,
    /// Whether the program ends with the flight. C++: `bFastExit`.
    pub(crate) exit: bool,
    /// Whether it tells how long its frames have taken.
    pub(crate) times: bool,
}

/// What `--help` answers.
pub(crate) const HELP: &str = "\
orbiter-rs, a space flight simulator. Without options it opens the Launchpad.

A flight at once:
  -S, --scenario NAME    begin with a scenario, such as \"Delta-glider/Docked at ISS\"
  -s NAME                the same, and end the program with the flight
      --script NAME      run a script from the folder Script, such as Demos/AtmAutopilot
      --date DATE        begin at a date in universal time, such as 2026-08-12T17:46
      --warp FACTOR      begin with a time warp, from 0.1 to 100000
  -P, --paused           begin with a pause
  -R, --unpaused         begin without one
      --look-at NAME     look at a planet, a moon or a ship
      --from NAME        ... from the direction of another body
      --distance RADII   ... from this distance, in radii of the body
      --direction AZ,EL  ... in this direction, two angles in degrees; in a cockpit, how
                         far the head is turned to the left and up
      --cockpit          sit in the cockpit of the ship
      --panel NUMBER     ... behind an instrument panel; the first one is 0
      --seat NUMBER      ... in the virtual cockpit; the pilot has seat 0
      --lift PIXELS      ... that is shifted up so far
      --hud MODE         ... with the head-up display for orbit, surface or docking
      --fov DEGREES      the field of view, from 10 to 90
      --exposure STEPS   open the camera more; every step doubles the brightness
      --planetarium      show lines and names in the sky
      --bare             show no panels, names and orbits

The end of a flight:
  -t, --max-time S       after so many simulated seconds
  -T, --max-real-time S  after so many real ones
      --max-frames N     after so many pictures
  -f, --fixed-step S     let every step have this length, in seconds
      --save FILE        write the world into a scenario at the end
      --exit             end the program with the flight
      --times            tell how long the frames have taken
      --headless         fly without a window, as fast as possible

Settings, for this time only:
      --easy             ships have stronger engines that do not mind the air
      --damage           ships break if they fly too fast or too hard
      --cargo-in-place   cargo pulls where it hangs, not in the center of the ship
      --strict-docking   ports catch only what comes slowly and straight
      --set KEY=VALUE    any other setting, such as physics.tides=true
      --config FILE      take the settings from another file
      --config-read-only do not write settings
      --print-config     print all settings

Others:
      --data FOLDER      the files of the original Orbiter
      --add-on FOLDER    files that go before those of the original
      --log LEVEL        tell more or less: error, warn, info, debug or trace
      --keys             print the keys, as they can stand in the file keymap.cfg
  -h, --help             show this text
  -V, --version          say which version this is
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

impl BadOption {
    fn value(name: &str, reason: &impl fmt::Display) -> Self {
        Self::Value(name.to_owned(), reason.to_string())
    }
}

impl Limits {
    /// Whether one of the limits is reached.
    pub(crate) fn are_reached(&self, time: f64, real_time: f64, frames: u64) -> bool {
        self.time.is_some_and(|most| time >= most)
            || self.real_time.is_some_and(|most| real_time >= most)
            || self.frames.is_some_and(|most| frames >= most)
    }
}

// ANCHOR: parse
impl Options {
    /// Reads the words behind the name of the program. A value follows its option, or
    /// stands behind `=` as in the original.
    pub(crate) fn parse(
        words: impl IntoIterator<Item = OsString>,
    ) -> Result<Self, BadOption> {
        let mut options = Self::default();
        let mut words = words.into_iter();
        while let Some(word) = words.next() {
            let word = word.to_string_lossy();
            let (name, behind) = match word.split_once('=') {
                Some((name, value)) => (name, Some(OsString::from(value))),
                None => (&*word, None),
            };
            let value = || {
                let value = behind.or_else(|| words.next());
                value.ok_or_else(|| BadOption::WithoutValue(name.to_owned()))
            };
            let known = options.general(name, value)?;
            // An option about a flight begins one.
            let Some(value) = known else { continue };
            let start = options.start.get_or_insert_default();
            start.read(name, value)?;
        }
        Ok(options)
    }

    /// Reads an option that is not about how a flight begins. If it is one of those, the
    /// answer is its value, which nobody has read yet.
    fn general<V>(&mut self, name: &str, value: V) -> Result<Option<V>, BadOption>
    where
        V: FnOnce() -> Result<OsString, BadOption>,
    {
        let limits = &mut self.limits;
        match name {
            "--help" | "-h" => self.errand = Some(Errand::Help),
            "--keys" => self.errand = Some(Errand::Keys),
            "--print-config" => self.errand = Some(Errand::Settings),
            "--version" | "-V" => self.errand = Some(Errand::Version),
            "--headless" | "--nographics" | "-G" => {
                self.errand = Some(Errand::Headless);
            }
            "--data" => self.data = Some(value()?.into()),
            "--add-on" => self.add_ons.push(value()?.into()),
            "--config" | "--cfgname" | "-n" => self.config = Some(value()?.into()),
            "--config-read-only" | "--cfgreadonly" | "-o" => {
                self.config_read_only = true;
            }
            "--log" => self.log = Some(parse(name, value)?),
            "--easy" => self.set(name, "rules.flight-model=easy")?,
            "--damage" => self.set(name, "rules.damage=true")?,
            "--strict-docking" => self.set(name, "rules.strict-docking=true")?,
            "--cargo-in-place" => self.set(name, "physics.cargo-in-place=true")?,
            "--set" => self.set(name, &text(value)?)?,
            "--fixed-step" | "--fixedstep" | "-f" => {
                limits.step = Some(positive(name, value)?);
            }
            "--max-time" | "--maxsimtime" | "-t" => {
                limits.time = Some(positive(name, value)?);
            }
            "--max-real-time" | "--maxsystime" | "-T" => {
                limits.real_time = Some(positive(name, value)?);
            }
            "--max-frames" | "--maxframes" => limits.frames = Some(parse(name, value)?),
            "--save" => limits.save = Some(value()?.into()),
            "--exit" => limits.exit = true,
            "--times" => limits.times = true,
            "-s" | "--scenariox" => {
                limits.exit = true;
                return Ok(Some(value));
            }
            _ => return Ok(Some(value)),
        }
        Ok(None)
    }

    /// Tries a setting, and remembers it for later.
    fn set(&mut self, name: &str, assignment: &str) -> Result<(), BadOption> {
        let attempt = Settings::default().set(assignment);
        attempt.map_err(|reason| BadOption::value(name, &reason))?;
        self.settings.push(assignment.to_owned());
        Ok(())
    }
}

impl Start {
    /// Reads an option about how a flight begins.
    fn read<V>(&mut self, name: &str, value: V) -> Result<(), BadOption>
    where
        V: FnOnce() -> Result<OsString, BadOption>,
    {
        self.cockpit |= matches!(name, "--cockpit" | "--panel" | "--seat" | "--hud");
        match name {
            "--scenario" | "--scenariox" | "-S" | "-s" => {
                self.scenario = Some(text(value)?);
            }
            "--paused" | "-P" => self.paused = Some(true),
            "--unpaused" | "-R" => self.paused = Some(false),
            "--cockpit" => {}
            "--panel" => self.interior = Some(Interior::Panel(parse(name, value)?)),
            "--seat" => self.interior = Some(Interior::Room(parse(name, value)?)),
            "--lift" => self.lift = parse(name, value)?,
            "--hud" => self.hud = Some(parse(name, value)?),
            "--planetarium" => self.planetarium = true,
            "--bare" => self.bare = true,
            "--script" => self.script = Some(text(value)?),
            "--look-at" => self.look_at = Some(text(value)?),
            "--from" => self.from = Some(text(value)?),
            "--date" => {
                let date: Date = parse(name, value)?;
                self.date = Some(utc_to_tt(date.mjd()));
            }
            "--warp" => {
                let warp: f64 = parse(name, value)?;
                let [slowest, fastest] = SimClock::WARP_LIMITS;
                self.warp = Some(warp.clamp(slowest, fastest));
            }
            "--distance" => {
                let distance: f64 = parse(name, value)?;
                self.distance = Some(distance.max(1.0));
            }
            "--direction" => {
                let angles = text(value)?;
                let (azimuth, elevation) = angles
                    .split_once(',')
                    .ok_or_else(|| BadOption::WithoutValue(name.to_owned()))?;
                let angle = |text: &str| parse(name, || Ok(text.into()));
                self.direction = Some([angle(azimuth)?, angle(elevation)?]);
            }
            "--fov" => {
                let degrees: f64 = parse(name, value)?;
                self.aperture = Some(Aperture::new(degrees.to_radians() / 2.0));
            }
            "--exposure" => self.exposure = parse(name, value)?,
            _ => return Err(BadOption::Unknown(name.to_owned())),
        }
        Ok(())
    }
}

/// The value of an option as a text.
fn text(
    value: impl FnOnce() -> Result<OsString, BadOption>,
) -> Result<String, BadOption> {
    Ok(value()?.to_string_lossy().into_owned())
}

/// Reads the value of an option.
fn parse<T: FromStr<Err: fmt::Display>>(
    name: &str,
    value: impl FnOnce() -> Result<OsString, BadOption>,
) -> Result<T, BadOption> {
    let text = text(value)?;
    let result = text.trim().parse();
    result.map_err(|reason| BadOption::value(name, &reason))
}

/// Reads a number that is greater than zero.
fn positive(
    name: &str,
    value: impl FnOnce() -> Result<OsString, BadOption>,
) -> Result<f64, BadOption> {
    let number = parse(name, value)?;
    if number > 0.0 {
        Ok(number)
    } else {
        Err(BadOption::value(name, &"must be greater than 0"))
    }
}
// ANCHOR_END: parse

#[cfg(test)]
mod tests {
    use super::*;

    fn read(words: &[&str]) -> Result<Options, BadOption> {
        Options::parse(words.iter().map(OsString::from))
    }

    #[test]
    fn values_stand_behind_an_option_or_an_equals_sign() {
        let start = Start {
            scenario: Some("Delta-glider/Docked at ISS".to_owned()),
            direction: Some([90.0, -10.0]),
            paused: Some(true),
            ..Start::default()
        };
        let expected = Options {
            start: Some(start),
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
        assert_eq!(read(&long), Ok(expected.clone()));
        assert_eq!(read(&short), Ok(expected));
        let help = read(&["--paused", "--help"]).expect("good options");
        assert_eq!(help.errand, Some(Errand::Help));
    }

    #[test]
    fn only_an_option_about_a_flight_begins_one() {
        let options = read(&["--data", "x", "--damage", "--set", "physics.tides=true"]);
        let options = options.expect("good options");
        assert_eq!(options.start, None);
        assert_eq!(
            options.settings,
            ["rules.damage=true", "physics.tides=true"]
        );
        let options = read(&["-s", "Moon", "--max-time", "90"]).expect("good options");
        let scenario = options.start.and_then(|start| start.scenario);
        assert_eq!(scenario.as_deref(), Some("Moon"));
        assert!(options.limits.exit);
        assert_eq!(options.limits.time, Some(90.0));
    }

    #[test]
    fn a_date_is_in_universal_time() {
        let options = read(&["--date", "2026-08-12T17:46"]).expect("a good date");
        let date = options.start.and_then(|start| start.date).expect("a date");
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
        let wrong = [
            ["--fov", "wide"],
            ["--date", "soon"],
            ["--max-time", "0"],
            ["--set", "rules.luck=7"],
            ["--log", "loud"],
        ];
        for words in wrong {
            assert!(
                matches!(read(&words), Err(BadOption::Value(..))),
                "{words:?}"
            );
        }
    }

    #[test]
    fn the_help_knows_all_options_of_the_parser() {
        let source = include_str!("options.rs");
        let (_, parser) = source.split_once("// ANCHOR: parse").expect("the parser");
        let (parser, _) = parser.split_once("// ANCHOR_END").expect("its end");
        let words = parser.split('"').filter(|word| word.starts_with("--"));
        // Names of the original that have another one here.
        let old = [
            "--nographics",
            "--cfgname",
            "--cfgreadonly",
            "--fixedstep",
            "--maxsimtime",
            "--maxsystime",
            "--maxframes",
            "--scenariox",
        ];
        for word in words.filter(|word| !old.contains(word)) {
            assert!(HELP.contains(&format!("{word} ")), "{word}");
        }
    }
}
