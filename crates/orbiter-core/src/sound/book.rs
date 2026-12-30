//! The files that say which recording belongs to which sound: one for all ships, and
//! one for every class that has sounds of its own.
//!
//! Port of: Sound/XRSound/src/XRSoundConfigFileParser.cpp,
//!   Sound/XRSound/src/Utils/ConfigFileParser.cpp
//! Not ported: what the settings of this program decide (the volume of everything, silence
//!   in space), and the logs

use std::collections::BTreeMap;

use super::{Reach, Sound, Swing};
use crate::vessel::Device;

// ANCHOR: record
/// Where the recording of a sound is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Record {
    /// In this file.
    File(String),
    /// In a file of this folder that has this name before its ending.
    Named(String, String),
    /// In any file of this folder.
    Any(String),
}

/// The recordings for the ships of one class. C++: `XRSoundConfigFileParser`.
#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    /// The files by the names of the sounds. An empty one means silence.
    files: BTreeMap<String, String>,
    /// The files of the doors.
    doors: BTreeMap<Device, BTreeMap<String, String>>,
    /// Below this altitude the voice warns about the wheels, in meters.
    pub gear_warning: f64,
    /// The shortest and the longest time between two noises of the cabin, in seconds.
    pub ambience: [f64; 2],
    /// When one hears people on the radio.
    pub chatter: Chatter,
    /// When there is music.
    pub music: Music,
}
// ANCHOR_END: record

/// When one hears people on the radio. C++: the section `[ATC]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chatter {
    /// How loud they are.
    pub volume: f64,
    /// The shortest and the longest time between two calls, in seconds.
    pub pause: [f64; 2],
    /// Whether they call a ship that has landed.
    pub on_ground: bool,
    /// Whether they call one that comes back from orbit.
    pub in_entry: bool,
    /// Whether they call one that flies in the air.
    pub in_air: bool,
    /// From this altitude on they call less often, in meters.
    pub far: f64,
    /// So many times longer are the pauses then.
    pub patience: f64,
}

/// When there is music. C++: `MusicPlay`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Music {
    /// Never.
    Off,
    /// Only outside of all air, and only if the camera is outside of the ship.
    Space,
    /// Whenever the camera is outside of the ship.
    Outside,
}

impl Default for Book {
    /// Without files, but with the numbers of the original.
    fn default() -> Self {
        Self {
            files: BTreeMap::new(),
            doors: BTreeMap::new(),
            gear_warning: 275.0,
            ambience: [7.0, 35.0],
            chatter: Chatter {
                volume: 1.0,
                pause: [15.0, 120.0],
                on_ground: true,
                in_entry: false,
                in_air: true,
                far: 400e3,
                patience: 5.0,
            },
            music: Music::Space,
        }
    }
}

// ANCHOR: read
impl Book {
    /// This book, changed by a file for a class. The file has only what is different
    /// from the one for all. C++: `XRSoundConfigFileParser::ParseLine`.
    pub fn changed_by(mut self, text: &str, class: &str) -> Self {
        let mut section = String::new();
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if let Some(name) = line.strip_prefix('[') {
                section = name.trim_end_matches(']').to_lowercase();
            } else if let Some((key, value)) = line.split_once('=') {
                let [key, value] = [key, value].map(str::trim);
                match section.strip_prefix("animation_") {
                    Some(number) => self.change_door(class, number, key, value),
                    None => self.change(&section, key, value),
                }
            }
        }
        self
    }

    /// A line about the door whose animation has this number.
    fn change_door(&mut self, class: &str, number: &str, key: &str, value: &str) {
        let mut doors = numbers(class).iter();
        if let Some((device, _)) = doors.find(|(_, other)| *other == number) {
            // In the original, the skids of a Shuttle-A are closed when they are down.
            let is_turned_round = class == "ShuttleA" && *device == Device::Gear;
            let key = match key {
                "Opening" if is_turned_round => "Closing",
                "Open" if is_turned_round => "Closed",
                "Closing" if is_turned_round => "Opening",
                "Closed" if is_turned_round => "Open",
                _ => key,
            };
            let door = self.doors.entry(*device).or_default();
            door.insert(key.to_owned(), file(value));
        }
    }

    /// Any other line. What means nothing here changes nothing.
    fn change(&mut self, section: &str, key: &str, value: &str) {
        let number = value.parse::<f64>().ok();
        let put = |place: &mut f64| *place = number.unwrap_or(*place);
        let flag = |place: &mut bool| *place = value.starts_with('1');
        let file = file(value);
        match (section, key) {
            ("sound_files", "WarningGearIsUpAltitude") => put(&mut self.gear_warning),
            ("sound_files", "MusicPlayExternal") => {
                self.music = match value {
                    "on" => Music::Outside,
                    "space" => Music::Space,
                    _ => Music::Off,
                }
            }
            ("sound_groups", "CabinAmbienceMin") => put(&mut self.ambience[0]),
            ("sound_groups", "CabinAmbienceMax") => put(&mut self.ambience[1]),
            ("atc", "Folder") => {
                self.files.insert("ATCFolder".to_owned(), file);
            }
            ("atc", "Volume") => put(&mut self.chatter.volume),
            ("atc", "MinDelay") => put(&mut self.chatter.pause[0]),
            ("atc", "MaxDelay") => put(&mut self.chatter.pause[1]),
            ("atc", "AllowWhileLanded") => flag(&mut self.chatter.on_ground),
            ("atc", "AllowDuringReentry") => flag(&mut self.chatter.in_entry),
            ("atc", "AllowInAtmosphere") => flag(&mut self.chatter.in_air),
            ("atc", "DelayPlanetDistance") => {
                self.chatter.far = number.map_or(self.chatter.far, |far| far * 1e3);
            }
            ("atc", "DelayPlanetMultiplier") => put(&mut self.chatter.patience),
            ("sound_files" | "sound_groups" | "vessel", _)
            | ("system", "MusicFolder") => {
                self.files.insert(key.to_owned(), file);
            }
            _ => {}
        }
    }
}

/// The path of a file. `none` is the word for silence, and here an empty path.
fn file(value: &str) -> String {
    let is_silent = value.eq_ignore_ascii_case("none");
    let file = (!is_silent).then(|| value.replace('\\', "/"));
    file.unwrap_or_default()
}
// ANCHOR_END: read

// ANCHOR: find
impl Book {
    /// Whether there are no recordings at all.
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// Where the recording of a sound is. Without a line about it, or with the word `none`,
    /// the sound is silent.
    pub fn find(&self, sound: Sound) -> Option<Record> {
        let files = match sound {
            Sound::Door(device, _) => self.doors.get(&device)?,
            _ => &self.files,
        };
        let file = files.get(sound.key()).filter(|file| !file.is_empty())?;
        let named = |name| Some(Record::Named(file.clone(), name));
        match sound {
            Sound::Altitude(meters) | Sound::Distance(meters) => {
                named(meters.to_string())
            }
            Sound::Mach(27) => named("Mach 27 Plus".to_owned()),
            Sound::Mach(number) => named(format!("Mach {number}")),
            Sound::Ambience | Sound::Chatter | Sound::Music => {
                Some(Record::Any(file.clone()))
            }
            _ => Some(Record::File(file.clone())),
        }
    }

    /// Who can hear a sound.
    pub fn reach(&self, sound: Sound) -> Reach {
        let door = match sound {
            Sound::Door(device, _) => self.doors.get(&device),
            _ => None,
        };
        match door
            .and_then(|door| door.get("PlaybackType"))
            .map(|word| &**word)
        {
            Some("InternalOnly") => Reach::Cabin,
            Some("Radio") => Reach::Radio,
            Some("Wind") => Reach::Wind,
            Some("BothViewFar") => Reach::Far,
            Some("BothViewMedium") => Reach::Medium,
            _ => sound.reach(),
        }
    }
}

/// The numbers of the animations in the original, which the files use. Our ships have other
/// ones, because their cockpits do not take part.
fn numbers(class: &str) -> &'static [(Device, &'static str)] {
    match class {
        "DeltaGlider" | "DG-S" => &[
            (Device::Gear, "7"),
            (Device::Radiator, "16"),
            (Device::NoseCone, "17"),
            (Device::Hatch, "13"),
            (Device::Ladder, "20"),
            (Device::AirBrake, "4"),
            (Device::RetroDoors, "2"),
            (Device::OuterLock, "11"),
            (Device::InnerLock, "12"),
        ],
        "Atlantis" => &[
            (Device::Gear, "2"),
            (Device::CargoDoors, "0"),
            (Device::Speedbrake, "8"),
            (Device::Antenna, "3"),
        ],
        "ShuttleA" => &[
            (Device::Gear, "5"),
            (Device::NoseCone, "2"),
            (Device::OuterLock, "3"),
            (Device::InnerLock, "4"),
        ],
        _ => &[],
    }
}
// ANCHOR_END: find

impl Swing {
    /// Its name in the files.
    fn key(self) -> &'static str {
        match self {
            Self::Opening => "Opening",
            Self::Open => "Open",
            Self::Moving => "Moving",
            Self::Closing => "Closing",
            Self::Closed => "Closed",
        }
    }
}

impl Sound {
    /// Its name in the files, or that of the folder with all of its kind.
    fn key(self) -> &'static str {
        /// The names of the valves: those that open, and those that shut.
        const VALVES: [[&str; 2]; 6] = [
            ["RCSAttackPlusX", "RCSClosePlusX"],
            ["RCSAttackMinusX", "RCSCloseMinusX"],
            ["RCSAttackPlusY", "RCSClosePlusY"],
            ["RCSAttackMinusY", "RCSCloseMinusY"],
            ["RCSAttackPlusZ", "RCSClosePlusZ"],
            ["RCSAttackMinusZ", "RCSCloseMinusZ"],
        ];
        match self {
            Self::Fans => "AirConditioning",
            Self::LandedWind => "LandedWind",
            Self::MainEngines => "MainEngines",
            Self::RetroEngines => "RetroEngines",
            Self::HoverEngines => "HoverEngines",
            Self::Ramjets => "CustomEngines",
            Self::SmallThrusters => "RCSSustain",
            Self::Wind => "FlightWind",
            Self::Plasma => "ReentryPlasma",
            Self::Tires => "TiresRolling",
            Self::Brakes => "Wheelbrakes",
            Self::Door(_, swing) => swing.key(),
            Self::Valve(direction, opens) => {
                VALVES[direction % VALVES.len()][usize::from(!opens)]
            }
            Self::Click(true) => "SwitchOn",
            Self::Click(false) => "SwitchOff",
            Self::Rotation => "RCSRotation",
            Self::Translation => "RCSTranslation",
            Self::ThrustersOff => "RCSOff",
            Self::RuddersPitch => "AFPitch",
            Self::RuddersOn => "AFOn",
            Self::RuddersOff => "AFOff",
            Self::AutopilotOn => "AutopilotOn",
            Self::AutopilotOff => "AutopilotOff",
            Self::Crash => "Crash",
            Self::Crunch => "MetalCrunch",
            Self::Chirp => "WheelChirp",
            Self::Touchdown => "Touchdown",
            Self::WheelStop => "WheelStop",
            Self::Liftoff => "Liftoff",
            Self::HundredKnots => "OneHundredKnots",
            Self::GearIsUp => "WarningGearIsUp",
            Self::ClearedToLand => "YouAreClearedToLand",
            Self::Docking => "Docking",
            Self::Contact => "DockingCallout",
            Self::Undocking => "Undocking",
            Self::UndockingConfirmed => "UndockingCallout",
            Self::Radar => "DockingRadarBeep",
            Self::Boom => "SonicBoom",
            Self::Subsonic => "SubsonicCallout",
            Self::Altitude(_) => "AltitudeCalloutsGroup",
            Self::Distance(_) => "DockingDistanceCalloutsGroup",
            Self::Mach(_) => "MachCalloutsGroup",
            Self::Greeting => "AudioGreeting",
            Self::Ambience => "CabinAmbienceGroup",
            Self::Chatter => "ATCFolder",
            Self::Music => "MusicFolder",
        }
    }
}

/// All books: the one for everybody, and those of single classes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Album {
    /// The book for every class that has none.
    pub common: Book,
    /// The others, by the names of the classes.
    pub classes: BTreeMap<String, Book>,
}

impl Album {
    /// Reads the files of an installation. `read` gives the text of a file of the folder
    /// `XRSound`, if there is one. C++: `ParseVesselSoundConfig`.
    pub fn read<'a>(
        classes: impl IntoIterator<Item = &'a str>,
        read: impl Fn(&str) -> Option<String>,
    ) -> Self {
        let common = read("XRSound.cfg").unwrap_or_default();
        let common = Book::default().changed_by(&common, "");
        let classes = classes.into_iter().filter_map(|class| {
            let text = read(&format!("XRSound-{class}.cfg"))?;
            Some((class.to_owned(), common.clone().changed_by(&text, class)))
        });
        Self {
            classes: classes.collect(),
            common,
        }
    }

    /// The book for the ships of a class.
    pub fn book(&self, class: &str) -> &Book {
        self.classes.get(class).unwrap_or(&self.common)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMON: &str = "[SYSTEM]\nMusicFolder = XRSound\\Default\\Music\n\
        [SOUND_FILES]\n# Default = nothing\nLiftoff = XRSound\\Default\\Liftoff.wav\n\
        WarningGearIsUpAltitude = 275   # meters\nMusicPlayExternal = on\n\
        [SOUND_GROUPS]\nMachCalloutsGroup = XRSound\\Default\nCabinAmbienceMax=40\n\
        [ATC]\nFolder = XRSound\\Default\\Altea STS\nMinDelay = 20\nMaxDelay= 90\n\
        AllowWhileLanded = 0\nDelayPlanetDistance = 100\n";
    const SHUTTLE: &str = "[SOUND_FILES]\nLiftoff = none\nWarningGearIsUpAltitude = 90\n\
        [animation_2]\n PlaybackType = BothViewMedium\n   Open = XRSound\\Default\\Thump.wav\n";

    fn album() -> Album {
        Album::read(["Atlantis", "MMU"], |name| match name {
            "XRSound.cfg" => Some(COMMON.to_owned()),
            "XRSound-Atlantis.cfg" => Some(SHUTTLE.to_owned()),
            _ => None,
        })
    }

    // ANCHOR: test_book
    #[test]
    fn a_class_has_the_sounds_of_all_except_its_own() {
        let album = album();
        let find = |class, sound| album.book(class).find(sound);
        let file = |name: &str| Some(Record::File(format!("XRSound/Default/{name}")));
        assert_eq!(find("MMU", Sound::Liftoff), file("Liftoff.wav"));
        assert_eq!(find("Atlantis", Sound::Liftoff), None, "none");
        let gear = Sound::Door(Device::Gear, Swing::Open);
        assert_eq!(find("Atlantis", gear), file("Thump.wav"));
        assert_eq!(find("MMU", gear), None);
        let mach = Record::Named("XRSound/Default".to_owned(), "Mach 3".to_owned());
        assert_eq!(find("Atlantis", Sound::Mach(3)), Some(mach));
        assert_eq!(album.book("MMU").gear_warning, 275.0);
        assert_eq!(album.book("Atlantis").gear_warning, 90.0);
    }
    // ANCHOR_END: test_book

    #[test]
    fn numbers_and_words_arrive() {
        let album = album();
        let Book {
            chatter,
            music,
            ambience,
            ..
        } = album.common;
        assert_eq!(chatter.pause, [20.0, 90.0]);
        assert!(!chatter.on_ground && chatter.in_air);
        assert_eq!(chatter.far, 100e3);
        assert_eq!(music, Music::Outside);
        assert_eq!(ambience, [7.0, 40.0]);
        let gear = Sound::Door(Device::Gear, Swing::Open);
        let reach = ["Atlantis", "MMU"].map(|class| album.book(class).reach(gear));
        assert_eq!(reach, [Reach::Medium, Reach::Close]);
    }

    #[test]
    #[ignore = "needs the original's files: tools/upstream.py sounds"]
    fn every_sound_of_the_original_has_a_file() {
        let folder =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let orbiter = crate::files::Installation::new(folder);
        let read =
            |name: &str| Some(orbiter.read(&format!("XRSound/{name}")).ok()?.text);
        let classes = ["DeltaGlider", "DG-S", "ShuttleA", "Atlantis"];
        let album = Album::read(classes, read);
        assert_eq!(album.classes.len(), 4);
        for class in classes {
            let book = album.book(class);
            let swings = [Swing::Opening, Swing::Open, Swing::Closing, Swing::Closed];
            let gear = swings.map(|swing| Sound::Door(Device::Gear, swing));
            let lasting = [Sound::MainEngines, Sound::Wind, Sound::Fans, Sound::Tires];
            let valves =
                (0..6).flat_map(|way| [true, false].map(|on| Sound::Valve(way, on)));
            for sound in gear.into_iter().chain(lasting).chain(valves) {
                let Some(Record::File(file)) = book.find(sound) else {
                    panic!("{class} has no {sound:?}");
                };
                assert!(orbiter.find(&file).is_ok(), "{file}");
            }
        }
        // Whatever is down is open, also the skids of a Shuttle-A.
        for class in ["DeltaGlider", "ShuttleA", "Atlantis"] {
            let gear = Sound::Door(Device::Gear, Swing::Open);
            let file = "XRSound/Default/Gear Down and Locked.wav".to_owned();
            assert_eq!(album.book(class).find(gear), Some(Record::File(file)));
        }
        assert!(album.book("DG-S").find(Sound::Ramjets).is_some());
        assert!(album.book("ShuttleA").find(Sound::Ramjets).is_none());
    }
}
