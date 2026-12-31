//! What people can choose: a file with settings, which contains only what somebody has
//! changed.
//!
//! Port of: Src/Orbiter/Config.cpp, Src/Orbiter/Config.h
//! Not ported: settings for things that this program does in another way, or not yet.
//!   Appendix C of Volume 4 has the complete list

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use toml::{Table, Value};

use crate::config::{Config, Mistake};
use crate::encke::LongSteps;
use crate::sound::{Bus, Fading};
use crate::stick::Assignment;
use crate::vessel::FlightModel;

// ANCHOR: settings
/// All settings. The default is what somebody gets who has never changed anything.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Settings {
    /// Where files are.
    pub folders: Folders,
    /// The rules of the game.
    pub rules: Rules,
    /// What the simulation takes into account.
    pub physics: Physics,
    /// What the pilot sees.
    pub view: View,
    /// How much work a picture is.
    pub picture: Picture,
    /// The stick and its levers.
    pub controller: Controller,
    /// How flights are recorded and shown again.
    pub recorder: Recorder,
    /// What the pilot hears.
    pub sound: Sound,
    /// The window of the program.
    pub window: Window,
}

/// Where files are.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Folders {
    /// The files of the original. Without it the program searches in the usual places.
    pub data: Option<PathBuf>,
    /// The names of add-ons that stay on the shelf.
    pub without: Vec<String>,
}

// ANCHOR: rules
/// The rules of the game. C++: `CFG_LOGICPRM`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Rules {
    /// Whether every flight begins with a pause. C++: `bStartPaused`.
    pub start_paused: bool,
    /// How the engines of ships behave. C++: `FlightModelLevel`.
    #[serde(with = "FlightModelName")]
    pub flight_model: FlightModel,
    /// Whether ships can break. C++: `DamageSetting`.
    pub damage: bool,
    /// Whether tanks stay full. C++: `bLimitedFuel`, the other way round.
    pub unlimited_fuel: bool,
    /// Whether a ship that lands on a pad gets new propellant. C++: `bPadRefuel`.
    pub refuel_on_pad: bool,
    /// Whether ports catch only what comes slowly and straight.
    pub strict_docking: bool,
}
// ANCHOR_END: rules

impl Default for Rules {
    fn default() -> Self {
        Self {
            start_paused: false,
            flight_model: FlightModel::default(),
            damage: false,
            unlimited_fuel: false,
            refuel_on_pad: true,
            strict_docking: false,
        }
    }
}
// ANCHOR_END: settings

/// What the simulation takes into account. C++: `CFG_PHYSICSPRM`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Physics {
    /// Whether planets pull as they are, and not as if they were perfect balls.
    /// C++: `bNonsphericalGrav`.
    pub uneven_gravity: bool,
    /// Whether gravity turns long ships. C++: `bDistributedMass`.
    pub tides: bool,
    /// Whether ships collide with each other and with buildings. C++: `bVesselCollision`,
    /// `bBaseCollision`.
    pub collisions: bool,
    /// Whether cargo pulls where it hangs, and not in the center of the ship.
    pub cargo_in_place: bool,
    /// Whether sunlight pushes every ship, and not only sails. C++: `bRadiationPressure`.
    pub radiation: bool,
    /// How ships move if a step is long. C++: `bOrbitStabilise`.
    #[serde(with = "LongStepsName")]
    pub long_steps: LongSteps,
}

impl Default for Physics {
    fn default() -> Self {
        Self {
            uneven_gravity: false,
            tides: false,
            collisions: true,
            cargo_in_place: false,
            radiation: false,
            long_steps: LongSteps::default(),
        }
    }
}

/// The words for [`FlightModel`], which knows nothing about files.
#[derive(Serialize, Deserialize)]
#[serde(remote = "FlightModel", rename_all = "kebab-case")]
enum FlightModelName {
    Easy,
    Complex,
}

/// The words for [`LongSteps`].
#[derive(Serialize, Deserialize)]
#[serde(remote = "LongSteps", rename_all = "kebab-case")]
enum LongStepsName {
    Integrate,
    Ellipse,
    Encke,
}

/// What the pilot sees. The program remembers it from one flight to the next.
/// C++: `CFG_VISHELPPRM`, `CFG_CAMERAPRM`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct View {
    /// The orbits of planets, moons and ships.
    pub orbits: bool,
    /// The names of all bodies.
    pub names: bool,
    /// Lines and names in the sky. C++: `flagPlanetarium`.
    pub planetarium: bool,
    /// The names of cities, craters and bases. C++: `flagMarkers`.
    pub places: bool,
    /// The forces on the ship. C++: `flagBodyForce`.
    pub forces: bool,
    /// The axes of the ship or the body. C++: `flagCrdAxes`.
    pub axes: bool,
    /// The number of the color of the head-up display, from 0 to 3. C++: `HUDCol`.
    pub head_up_color: usize,
}

impl Default for View {
    fn default() -> Self {
        Self {
            orbits: true,
            names: true,
            planetarium: false,
            places: false,
            forces: false,
            axes: false,
            head_up_color: 0,
        }
    }
}

/// How much work a picture is for the graphics processor. C++: `CFG_VISUALPRM`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Picture {
    /// Whether ships and buildings throw shadows. C++: `bShadows`, `bVesselShadows`.
    pub shadows: bool,
    /// Whether every point of an edge is computed four times.
    pub smooth_edges: bool,
}

impl Default for Picture {
    fn default() -> Self {
        Self {
            shadows: true,
            smooth_edges: true,
        }
    }
}

/// The stick and its levers. C++: `CFG_JOYSTICKPRM`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Controller {
    /// Whether the program listens to sticks at all.
    pub enabled: bool,
    /// The part of the way of a stick that does nothing, from 0 to 1. C++: `Deadzone`.
    pub dead_zone: f64,
    /// Whether the engines wait until somebody moves the throttle. C++: `bThrottleIgnore`.
    pub throttle_waits: bool,
    /// What the axes do, by their names. An axis that is not here does the usual.
    /// C++: `ThrottleAxis`, for one of them.
    pub axes: BTreeMap<String, Assignment>,
}

impl Default for Controller {
    fn default() -> Self {
        Self {
            enabled: true,
            dead_zone: 0.25,
            throttle_waits: true,
            axes: BTreeMap::new(),
        }
    }
}

impl Controller {
    /// What this axis does.
    pub fn assignment(&self, axis: &str) -> Assignment {
        let chosen = self.axes.get(axis).copied();
        chosen.unwrap_or_else(|| Assignment::usual(axis))
    }
}

// ANCHOR: recorder
/// How flights are recorded and shown again. C++: `CFG_RECPLAYPRM`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Recorder {
    /// Whether places are recorded as those over the ground, and not among the stars.
    /// C++: `RecordPosFrame`.
    pub over_ground: bool,
    /// Whether attitudes are recorded against the horizon, and not among the stars.
    /// C++: `RecordAttFrame`.
    pub against_horizon: bool,
    /// Whether samples are so many seconds of real time apart, and not of the simulation.
    /// C++: `bSysInterval`.
    pub real_time: bool,
    /// Whether changes of the time warp are recorded. C++: `bRecordWarp`.
    pub warp: bool,
    /// Whether changes to another ship are recorded. C++: `bRecordFocus`.
    pub focus: bool,
    /// Whether a recording decides how fast the time runs. C++: `bReplayWarp`.
    pub replay_warp: bool,
    /// Whether it decides in which ship the pilot sits. C++: `bReplayFocus`.
    pub replay_focus: bool,
    /// Whether it moves the camera. C++: `bReplayCam`.
    pub replay_camera: bool,
    /// Whether its notes are on the screen. C++: `bShowNotes`.
    pub notes: bool,
}

impl Default for Recorder {
    fn default() -> Self {
        Self {
            over_ground: true,
            against_horizon: true,
            real_time: true,
            warp: true,
            focus: true,
            replay_warp: true,
            replay_focus: true,
            replay_camera: true,
            notes: true,
        }
    }
}
// ANCHOR_END: recorder

// ANCHOR: sound
/// What the pilot hears. The volumes are numbers from 0 to 1. C++: the section
/// `[SYSTEM]` of `XRSound.cfg`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Sound {
    /// Whether the program makes any sound.
    pub enabled: bool,
    /// The volume of everything. C++: `MasterVolume`.
    pub volume: f64,
    /// That of the ships.
    pub ships: f64,
    /// That of the cabin.
    pub cabin: f64,
    /// That of the voice of the computer.
    pub voice: f64,
    /// That of the people on the radio.
    pub radio: f64,
    /// That of the music. C++: `MusicVolume`.
    pub music: f64,
    /// Whether a camera in space hears nothing. C++: `SilenceOfSpace`.
    pub silent_space: bool,
    /// Whether sound needs time for its way through the air.
    pub takes_time: bool,
    /// How sounds get quieter with the distance.
    #[serde(with = "FadingName")]
    pub fading: Fading,
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            enabled: true,
            volume: 1.0,
            ships: 1.0,
            cabin: 1.0,
            voice: 1.0,
            radio: 1.0,
            music: 0.7,
            silent_space: true,
            takes_time: true,
            fading: Fading::default(),
        }
    }
}

impl Sound {
    /// The volume of a slider together with that of everything.
    pub fn volume_of(&self, bus: Bus) -> f64 {
        let volume = match bus {
            Bus::Ships => self.ships,
            Bus::Cabin => self.cabin,
            Bus::Voice => self.voice,
            Bus::Radio => self.radio,
            Bus::Music => self.music,
        };
        self.volume * volume
    }
}
// ANCHOR_END: sound

/// The words for [`Fading`].
#[derive(Serialize, Deserialize)]
#[serde(remote = "Fading", rename_all = "kebab-case")]
enum FadingName {
    Nature,
    Square,
}

/// The window of the program. C++: `CFG_DEVPRM`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Window {
    /// Whether it fills the screen. C++: `bFullscreen`.
    pub full_screen: bool,
    /// Its width, in points. C++: `WinW`.
    pub width: u32,
    /// Its height, in points. C++: `WinH`.
    pub height: u32,
    /// Whether pictures wait for the screen. C++: `bNoVsync`, the other way round.
    pub vsync: bool,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            full_screen: false,
            width: 1280,
            height: 720,
            vsync: true,
        }
    }
}

// ANCHOR: file
impl Settings {
    /// Reads a file. The second part of the answer has the names in it that mean nothing.
    /// They may come from a later version, so they are no reason to stop.
    pub fn read(text: &str) -> Result<(Self, Vec<String>), toml::de::Error> {
        let table: Table = text.parse()?;
        let mut strange = Vec::new();
        find_strange(&table, &Self::default().complete(), "", &mut strange);
        // From the text and not from the table, because then a mistake has a line.
        Ok((toml::from_str(text)?, strange))
    }

    // ANCHOR: changes
    /// The text of a file with everything that is not as in a new installation.
    /// C++: `Config::Write`.
    pub fn changes(&self) -> String {
        difference(self.complete(), &Self::default().complete()).to_string()
    }

    /// All settings, whether somebody has changed them or not. C++: `EchoAllParams`.
    pub fn complete(&self) -> Table {
        // Everything in here is a number, a word, a switch or a table of them.
        Table::try_from(self).unwrap_or_default()
    }
    // ANCHOR_END: changes
}

// ANCHOR: overlay
impl Settings {
    /// Changes one setting, as in `physics.tides=true`. C++: `Config::Load` with a line
    /// of the standard input.
    pub fn set(&mut self, assignment: &str) -> Result<(), WrongSetting> {
        let quoted = || {
            // Nobody wants to type quotation marks on a command line.
            let (key, value) = assignment.split_once('=')?;
            format!("{key}={}", Value::from(value.trim())).parse().ok()
        };
        let table: Table = match assignment.parse() {
            Ok(table) => table,
            Err(mistake) => quoted().ok_or(mistake)?,
        };
        let mut strange = Vec::new();
        find_strange(&table, &Self::default().complete(), "", &mut strange);
        if let Some(name) = strange.pop() {
            return Err(WrongSetting::Unknown(name));
        }
        *self = overlay(self.complete(), table).try_into()?;
        Ok(())
    }

    // ANCHOR: updated
    /// These settings, but with everything that is not in `now` as it was `before`.
    pub fn updated(&self, before: &Self, now: &Self) -> Self {
        let news = difference(now.complete(), &before.complete());
        let updated = overlay(self.complete(), news).try_into();
        updated.unwrap_or_else(|_| self.clone())
    }
    // ANCHOR_END: updated
}

/// A table with the values of another one in the places of its own.
fn overlay(mut table: Table, other: Table) -> Table {
    for (key, value) in other {
        let value = match (table.remove(&key), value) {
            (Some(Value::Table(old)), Value::Table(new)) => {
                Value::Table(overlay(old, new))
            }
            (_, value) => value,
        };
        table.insert(key, value);
    }
    table
}
// ANCHOR_END: overlay

/// Why a setting cannot be changed.
#[derive(Clone, Debug, PartialEq)]
pub enum WrongSetting {
    /// There is no setting with this name.
    Unknown(String),
    /// It cannot have this value.
    Value(toml::de::Error),
}

impl From<toml::de::Error> for WrongSetting {
    fn from(error: toml::de::Error) -> Self {
        Self::Value(error)
    }
}

impl fmt::Display for WrongSetting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(name) => write!(f, "there is no setting `{name}`"),
            Self::Value(error) => f.write_str(error.message()),
        }
    }
}

impl Error for WrongSetting {}

// ANCHOR: difference
/// The part of a table that is not the same in another one.
fn difference(table: Table, other: &Table) -> Table {
    let changed =
        table
            .into_iter()
            .filter_map(|(key, value)| match (value, other.get(&key)) {
                (Value::Table(inner), Some(Value::Table(other))) => {
                    let inner = difference(inner, other);
                    (!inner.is_empty()).then_some((key, Value::Table(inner)))
                }
                (value, other) => (Some(&value) != other).then_some((key, value)),
            });
    changed.collect()
}
// ANCHOR_END: difference
// ANCHOR_END: file

/// Collects the names that `known` does not have.
fn find_strange(table: &Table, known: &Table, path: &str, strange: &mut Vec<String>) {
    /// It has no default value, so the table with all defaults does not know it.
    const WITHOUT_DEFAULT: [&str; 1] = ["folders.data"];
    /// The names in here are those of the device.
    const FREE: [&str; 1] = ["controller.axes"];
    for (key, value) in table {
        let path = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };
        match (value, known.get(key)) {
            _ if FREE.contains(&&*path) => {}
            (Value::Table(inner), Some(Value::Table(known))) => {
                find_strange(inner, known, &path, strange);
            }
            (_, Some(_)) => {}
            (_, None) if WITHOUT_DEFAULT.contains(&&*path) => {}
            (_, None) => strange.push(path),
        }
    }
}

// ANCHOR: import
impl Settings {
    /// Takes over what an installation of the original has in its file `Orbiter.cfg`. A
    /// line that is not there has its default value. C++: `Config::Load`.
    pub fn import(&mut self, config: &Config) -> Result<(), Mistake> {
        let flag = |key| config.get(key).map(|item| item.flag()).transpose();
        let number = |key| config.number(key);
        let switches = [
            (&mut self.rules.start_paused, "StartPaused"),
            (&mut self.rules.unlimited_fuel, "UnlimitedFuel"),
            (&mut self.rules.refuel_on_pad, "RefuelOnPad"),
            (&mut self.physics.tides, "DistributedVesselMass"),
            (
                &mut self.physics.uneven_gravity,
                "NonsphericalGravitySources",
            ),
            (&mut self.physics.collisions, "VesselCollision"),
            (&mut self.physics.radiation, "RadiationPressure"),
            (&mut self.picture.shadows, "EnableVesselShadows"),
            (&mut self.controller.throttle_waits, "IgnoreThrottleOnStart"),
            (&mut self.recorder.warp, "RecordTimewarp"),
            (&mut self.recorder.focus, "RecordFocusEvent"),
            (&mut self.recorder.replay_warp, "ReplayTimewarp"),
            (&mut self.recorder.replay_focus, "ReplayFocusEvent"),
            (&mut self.recorder.replay_camera, "ReplayCameraEvent"),
            (&mut self.recorder.real_time, "SystimeSampling"),
            (&mut self.recorder.notes, "PlaybackNotes"),
            (&mut self.window.full_screen, "Fullscreen"),
        ];
        for (switch, key) in switches {
            *switch = flag(key)?.unwrap_or(*switch);
        }
        if let Some(level) = number("FlightModel")? {
            let is_easy = level == 0.0;
            self.rules.flight_model = if is_easy {
                FlightModel::Easy
            } else {
                FlightModel::Complex
            };
        }
        if let Some(level) = number("DamageModel")? {
            self.rules.damage = level != 0.0;
        }
        if flag("StabiliseOrbits")? == Some(false) {
            self.physics.long_steps = LongSteps::Integrate;
        }
        if let Some(flags) = number("Planetarium")? {
            // The lowest bit switches everything on. C++: `PLN_ENABLE`.
            self.view.planetarium = flags as u32 & 1 != 0;
        }
        let frames = [
            (&mut self.recorder.over_ground, "RecordPosFrame"),
            (&mut self.recorder.against_horizon, "RecordAttFrame"),
        ];
        for (switch, key) in frames {
            // 0 are the axes of the ecliptic.
            *switch = number(key)?.map_or(*switch, |frame| frame != 0.0);
        }
        if let Some(color) = number("HUDColIdx")? {
            self.view.head_up_color = color.clamp(0.0, 3.0) as usize;
        }
        if let Some(part) = number("JoystickDeadzone")? {
            self.controller.dead_zone = part / 10_000.0;
        }
        if flag("NoVSync")? == Some(true) {
            self.window.vsync = false;
        }
        let size = [number("WindowWidth")?, number("WindowHeight")?];
        if let [Some(width), Some(height)] = size {
            // `as` ends at the limits of the type.
            (self.window.width, self.window.height) = (width as u32, height as u32);
        }
        Ok(())
    }
}
// ANCHOR_END: import

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_file_is_empty() {
        let settings = Settings::default();
        assert_eq!(settings.changes(), "");
        assert_eq!(Settings::read("").expect("a file"), (settings, vec![]));
    }

    // ANCHOR: test_changes
    #[test]
    fn a_file_has_only_what_somebody_has_changed() {
        let mut settings = Settings::default();
        settings.rules.damage = true;
        settings.rules.flight_model = FlightModel::Easy;
        settings.window.width = 1920;
        let text = settings.changes();
        assert_eq!(
            text,
            "[rules]\ndamage = true\nflight-model = \"easy\"\n\n[window]\nwidth = 1920\n"
        );
        assert_eq!(Settings::read(&text).expect("a file").0, settings);
    }
    // ANCHOR_END: test_changes

    #[test]
    fn everything_comes_back() {
        let slider = "-throttle".parse().expect("a role");
        // Every setting has another value than usual.
        let settings = Settings {
            folders: Folders {
                data: Some("/Volumes/Space/Orbiter".into()),
                without: vec!["Old Mars".to_owned()],
            },
            rules: Rules {
                start_paused: true,
                flight_model: FlightModel::Easy,
                damage: true,
                unlimited_fuel: true,
                refuel_on_pad: false,
                strict_docking: true,
            },
            physics: Physics {
                uneven_gravity: true,
                tides: true,
                collisions: false,
                radiation: true,
                cargo_in_place: true,
                long_steps: LongSteps::Encke,
            },
            view: View {
                orbits: false,
                names: false,
                planetarium: true,
                places: true,
                forces: true,
                axes: true,
                head_up_color: 2,
            },
            picture: Picture {
                shadows: false,
                smooth_edges: false,
            },
            controller: Controller {
                enabled: false,
                dead_zone: 0.1,
                throttle_waits: false,
                axes: [("ABS(5)".to_owned(), slider)].into(),
            },
            recorder: Recorder {
                over_ground: false,
                against_horizon: false,
                real_time: false,
                warp: false,
                focus: false,
                replay_warp: false,
                replay_focus: false,
                replay_camera: false,
                notes: false,
            },
            sound: Sound {
                enabled: false,
                volume: 0.5,
                ships: 0.9,
                cabin: 0.8,
                voice: 0.6,
                radio: 0.4,
                music: 0.0,
                silent_space: false,
                takes_time: false,
                fading: Fading::Square,
            },
            window: Window {
                full_screen: true,
                width: 1920,
                height: 1080,
                vsync: false,
            },
        };
        let text = settings.changes();
        assert_eq!(Settings::read(&text).expect("a file"), (settings, vec![]));
        let all = Settings::default().complete();
        let count = |table: &Table| -> usize {
            let tables = table.values().filter_map(Value::as_table);
            tables.map(Table::len).sum()
        };
        // The folder has no default. The table of the axes is empty, but it counts.
        assert_eq!(count(&text.parse().expect("a table")), count(&all) + 1);
    }

    #[test]
    fn unknown_names_are_reported_and_mistakes_have_a_line() {
        let text = "[rules]\ndamage = true\nluck = 7\n[smell]\nvolume = 1\n";
        let (settings, strange) = Settings::read(text).expect("a file");
        assert!(settings.rules.damage);
        assert_eq!(strange, ["rules.luck", "smell"]);
        let mistake = Settings::read("[rules]\ndamage = 7\n").unwrap_err();
        assert!(mistake.to_string().contains("line 2"), "{mistake}");
    }

    #[test]
    fn a_single_setting_can_be_changed() {
        let mut settings = Settings::default();
        for text in [
            "physics.tides=true",
            "rules.flight-model = easy",
            "controller.dead-zone=0.1",
            "folders.data=/Volumes/Space/Orbiter",
        ] {
            settings.set(text).expect("a good setting");
        }
        assert!(settings.physics.tides);
        assert_eq!(settings.rules.flight_model, FlightModel::Easy);
        assert_eq!(settings.controller.dead_zone, 0.1);
        assert_eq!(settings.folders.data, Some("/Volumes/Space/Orbiter".into()));
        let before = settings.clone();
        let mistakes = [
            ("rules.luck=7", "there is no setting `rules.luck`"),
            (
                "rules.damage=7",
                "invalid type: integer `7`, expected a boolean",
            ),
        ];
        for (text, expected) in mistakes {
            assert_eq!(settings.set(text).unwrap_err().to_string(), expected);
        }
        assert!(settings.set("tides").is_err());
        assert_eq!(settings, before);
    }

    #[test]
    fn an_option_of_one_day_does_not_come_into_the_file() {
        let mut file = Settings::default();
        file.view.names = false;
        // Today with damage, and in the program somebody hides the orbits.
        let mut before = file.clone();
        before.rules.damage = true;
        let mut now = before.clone();
        now.view.orbits = false;
        let updated = file.updated(&before, &now);
        assert_eq!(updated.changes(), "[view]\nnames = false\norbits = false\n");
    }

    #[test]
    fn the_file_of_the_original_can_be_read() {
        let config = Config::parse(
            "; === ORBITER Master Configuration File ===\nStartPaused = TRUE\n\
             FlightModel = 0\nDamageModel = 1\nStabiliseOrbits = FALSE\n\
             Planetarium = 3\nHUDColIdx = 2\nJoystickDeadzone = 1000\n\
             NoVSync = TRUE\nWindowWidth = 1400\nWindowHeight = 850\n",
        );
        let mut settings = Settings::default();
        settings.import(&config).expect("a good file");
        assert!(settings.rules.start_paused && settings.rules.damage);
        assert_eq!(settings.rules.flight_model, FlightModel::Easy);
        assert!(settings.rules.refuel_on_pad, "it is the default");
        assert_eq!(settings.physics.long_steps, LongSteps::Integrate);
        assert!(settings.view.planetarium);
        assert_eq!(settings.view.head_up_color, 2);
        assert_eq!(settings.controller.dead_zone, 0.1);
        let Window {
            width,
            height,
            vsync,
            ..
        } = settings.window;
        assert_eq!((width, height, vsync), (1400, 850, false));
        // There are four colors, and a wrong one must not spoil the file of the settings.
        let config = Config::parse("HUDColIdx = 1e30\n");
        settings.import(&config).expect("a good file");
        assert_eq!(settings.view.head_up_color, 3);
        let (again, _) = Settings::read(&settings.changes()).expect("a file");
        assert_eq!(again, settings);
        assert!(
            settings
                .import(&Config::parse("StartPaused = 7\n"))
                .is_err()
        );
    }
}
