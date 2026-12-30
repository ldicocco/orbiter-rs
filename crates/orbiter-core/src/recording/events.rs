//! What happens during a recorded flight, and how the files write it.
//!
//! Port of: Src/Orbiter/FlightRecorder.cpp, Src/Orbiter/PlaybackEd.cpp

use std::fmt;
use std::str::FromStr;

use crate::camera::Preset;
use crate::vessel::Group;

// ANCHOR: event
/// Something that happens at a moment.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// Engines work with another thrust, from 0 to 1. C++: `ENG`.
    Engines(Vec<(Engine, f64)>),
    /// How full the tanks are, from 0 to 1. New: `FUEL`.
    Fuel(Vec<(usize, f64)>),
    /// The ship leaves the ground of a body. C++: `TAKEOFF`.
    TakeOff(String),
    /// It comes to rest there. C++: `LANDED`.
    Landed(String),
    /// A program of the autopilot begins or ends, by its number. C++: `NAVMODE`,
    /// `NAVMODECLR`.
    Program(usize, bool),
    /// What the small thrusters do: nothing, turn, or move. C++: `RCSMODE`.
    SmallThrusters(u8),
    /// Which rudders obey, one bit for each axis. C++: `ADCMODE`.
    Rudders(u8),
    /// Ports let go. C++: `UNDOCK`.
    Undock(Vec<usize>),
    /// A port has caught the port of another ship. New: `DOCK_TO`.
    Dock {
        /// The own port.
        port: usize,
        /// The other ship.
        ship: String,
        /// Its port.
        other: usize,
    },
    /// Something is attached to a hold. C++: `ATTACH`.
    Attach {
        /// The load.
        ship: String,
        /// The place on this ship.
        hold: usize,
        /// The place on the load.
        hook: usize,
        /// Whether the two do not count as one body.
        is_loose: bool,
    },
    /// A hold lets go, with a speed in m/s. C++: `DETACH`.
    Release {
        /// The place on this ship.
        hold: usize,
        /// The speed.
        speed: f64,
    },
    /// The ship begins to exist, with a class. New: `NEW`.
    Born(String),
    /// It does not exist any more. New: `GONE`.
    Gone,
    /// Something that only this kind of ship knows, such as `GEAR UP`.
    Own(String, String),
    /// The time runs with another speed, after a delay in seconds. C++: `TACC`.
    Warp(f64, f64),
    /// The pilot sits in another ship. C++: `FOCUS`.
    Focus(String),
    /// The camera goes somewhere else. C++: `CAMERA`.
    Camera(Cut),
    /// A text appears. C++: `NOTE`.
    Note(String),
    /// It goes. C++: `NOTEOFF`.
    NoteOff,
    /// Where texts are: left, top, right and bottom, as parts of the picture.
    /// C++: `NOTEPOS`.
    NotePlace([f64; 4]),
    /// The color of texts. C++: `NOTECOL`.
    NoteColor([f64; 3]),
    /// The size of texts. 1 is usual. C++: `NOTESIZE`.
    NoteSize(f64),
    /// The world jumps to a time. C++: `JUMPTOTIME`.
    Jump(f64),
    /// The program ends. C++: `ENDSESSION`.
    End,
}

/// An engine, or several of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Engine {
    /// By its number in the design of the ship.
    Number(usize),
    /// All engines of a group.
    Group(Group),
}

/// Where a camera goes.
#[derive(Clone, Debug, PartialEq)]
pub enum Cut {
    /// To a view in the list of the scenario.
    Preset(usize),
    /// To this one.
    Set(Box<Preset>),
}
// ANCHOR_END: event

/// The names of the groups in the files. C++: `THGROUPSTR`.
const GROUPS: [(&str, Group); 15] = [
    ("MAIN", Group::Main),
    ("RETRO", Group::Retro),
    ("HOVER", Group::Hover),
    ("RCS_PITCHUP", Group::PitchUp),
    ("RCS_PITCHDOWN", Group::PitchDown),
    ("RCS_YAWLEFT", Group::YawLeft),
    ("RCS_YAWRIGHT", Group::YawRight),
    ("RCS_BANKLEFT", Group::BankLeft),
    ("RCS_BANKRIGHT", Group::BankRight),
    ("RCS_RIGHT", Group::Right),
    ("RCS_LEFT", Group::Left),
    ("RCS_UP", Group::Up),
    ("RCS_DOWN", Group::Down),
    ("RCS_FORWARD", Group::Forward),
    ("RCS_BACK", Group::Back),
];

// ANCHOR: read
/// An event that cannot be understood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoEvent;

impl FromStr for Event {
    type Err = NoEvent;

    /// Reads what stands behind the time. C++: `Vessel::FRecorder_PlayEvent`,
    /// `Orbiter::FRecorder_Play`.
    fn from_str(line: &str) -> Result<Self, NoEvent> {
        let line = line.trim_start();
        let (word, rest) = line.split_once([' ', '\t']).unwrap_or((line, ""));
        let mut words = rest.split_whitespace();
        let event = match word.trim_end().to_ascii_uppercase().as_str() {
            "" => return Err(NoEvent),
            "ENG" => Self::Engines(words.filter_map(engine).collect()),
            "FUEL" => Self::Fuel(words.filter_map(pair).collect()),
            "TAKEOFF" => Self::TakeOff(rest.trim().to_owned()),
            "LANDED" => Self::Landed(rest.trim().to_owned()),
            "NAVMODE" => Self::Program(next(&mut words)?, true),
            "NAVMODECLR" => Self::Program(next(&mut words)?, false),
            "RCSMODE" => Self::SmallThrusters(next(&mut words)?),
            "ADCMODE" => Self::Rudders(next(&mut words)?),
            "UNDOCK" => {
                Self::Undock(words.filter_map(|word| word.parse().ok()).collect())
            }
            "DOCK_TO" => Self::Dock {
                port: next(&mut words)?,
                other: next(&mut words)?,
                ship: words.collect::<Vec<_>>().join(" "),
            },
            "ATTACH" => attach(&words.collect::<Vec<_>>())?,
            "DETACH" => Self::Release {
                hold: next(&mut words)?,
                speed: next(&mut words).unwrap_or(0.0),
            },
            "NEW" => Self::Born(rest.trim().to_owned()),
            "GONE" => Self::Gone,
            "TACC" => Self::Warp(next(&mut words)?, next(&mut words).unwrap_or(0.0)),
            "FOCUS" => Self::Focus(rest.trim().to_owned()),
            "CAMERA" => Self::Camera(rest.parse()?),
            "NOTE" => Self::Note(rest.trim_end().to_owned()),
            "NOTEOFF" => Self::NoteOff,
            "NOTEPOS" => Self::NotePlace(numbers(&mut words)?),
            "NOTECOL" => Self::NoteColor(numbers(&mut words)?),
            "NOTESIZE" => Self::NoteSize(next(&mut words)?),
            "JUMPTOTIME" => Self::Jump(next(&mut words)?),
            "ENDSESSION" => Self::End,
            word => Self::Own(word.to_owned(), rest.trim().to_owned()),
        };
        Ok(event)
    }
}
// ANCHOR_END: read

impl FromStr for Cut {
    type Err = NoEvent;

    /// Reads what stands behind `CAMERA`.
    fn from_str(text: &str) -> Result<Self, NoEvent> {
        let (word, rest) = text.trim().split_once(' ').ok_or(NoEvent)?;
        if word.eq_ignore_ascii_case("PRESET") {
            let number = rest.trim().parse().map_err(|_| NoEvent)?;
            Ok(Self::Preset(number))
        } else if word.eq_ignore_ascii_case("SET") {
            let preset = Preset::read(rest).ok_or(NoEvent)?;
            Ok(Self::Set(Box::new(preset)))
        } else {
            Err(NoEvent)
        }
    }
}

/// What stands behind `ATTACH`.
// DIVERGES: the original does not find a load whose name has a space.
fn attach(words: &[&str]) -> Result<Event, NoEvent> {
    let (words, is_loose) = match words {
        [words @ .., last] if last.eq_ignore_ascii_case("LOOSE") => (words, true),
        _ => (words, false),
    };
    let [ship @ .., hold, hook] = words else {
        return Err(NoEvent);
    };
    let number = |word: &str| word.parse().map_err(|_| NoEvent);
    Ok(Event::Attach {
        ship: ship.join(" "),
        hold: number(hold)?,
        hook: number(hook)?,
        is_loose,
    })
}

/// The next word as a value.
fn next<'a, T: FromStr>(
    words: &mut impl Iterator<Item = &'a str>,
) -> Result<T, NoEvent> {
    words
        .next()
        .and_then(|word| word.parse().ok())
        .ok_or(NoEvent)
}

/// The next words as numbers.
fn numbers<'a, const N: usize>(
    words: &mut impl Iterator<Item = &'a str>,
) -> Result<[f64; N], NoEvent> {
    let mut numbers = [0.0; N];
    for number in &mut numbers {
        *number = next(words)?;
    }
    Ok(numbers)
}

/// A pair such as `3:0.5`.
fn pair(word: &str) -> Option<(usize, f64)> {
    let (number, level) = word.split_once(':')?;
    Some((number.parse().ok()?, level.parse().ok()?))
}

/// A pair such as `3:0.5` or `MAIN:1`.
fn engine(word: &str) -> Option<(Engine, f64)> {
    if let Some((number, level)) = pair(word) {
        return Some((Engine::Number(number), level));
    }
    let (name, level) = word.split_once(':')?;
    let is_it = |(other, _): &&(&str, Group)| other.eq_ignore_ascii_case(name);
    let (_, group) = GROUPS.iter().find(is_it)?;
    Some((Engine::Group(*group), level.parse().ok()?))
}

// ANCHOR: write
/// A number without the digits that nobody needs.
pub(super) fn short(value: f64, digits: usize) -> String {
    let text = format!("{value:.digits$}");
    let text = match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.'),
        false => &text,
    };
    if text == "-0" { "0" } else { text }.to_owned()
}

impl fmt::Display for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(number) => number.fmt(f),
            Self::Group(group) => {
                let name = GROUPS.iter().find(|(_, other)| other == group);
                f.write_str(name.map_or("USER", |(name, _)| name))
            }
        }
    }
}

impl fmt::Display for Event {
    /// Writes the line without its time. C++: `FRecorder_SaveEvent`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Engines(levels) => {
                f.write_str("ENG")?;
                levels.iter().try_for_each(|(one, level)| {
                    write!(f, " {one}:{}", short(*level, 3))
                })
            }
            Self::Fuel(levels) => {
                f.write_str("FUEL")?;
                levels.iter().try_for_each(|(one, level)| {
                    write!(f, " {one}:{}", short(*level, 6))
                })
            }
            Self::TakeOff(body) => write!(f, "TAKEOFF {body}"),
            Self::Landed(body) => write!(f, "LANDED {body}"),
            Self::Program(number, true) => write!(f, "NAVMODE {number}"),
            Self::Program(number, false) => write!(f, "NAVMODECLR {number}"),
            Self::SmallThrusters(mode) => write!(f, "RCSMODE {mode}"),
            Self::Rudders(mode) => write!(f, "ADCMODE {mode}"),
            Self::Undock(ports) => {
                f.write_str("UNDOCK")?;
                ports.iter().try_for_each(|port| write!(f, " {port}"))
            }
            Self::Dock { port, ship, other } => {
                write!(f, "DOCK_TO {port} {other} {ship}")
            }
            Self::Attach {
                ship,
                hold,
                hook,
                is_loose,
            } => {
                write!(f, "ATTACH {ship} {hold} {hook}")?;
                f.write_str(if *is_loose { " LOOSE" } else { "" })
            }
            Self::Release { hold, speed } => {
                write!(f, "DETACH {hold} {}", short(*speed, 3))
            }
            Self::Born(class) => write!(f, "NEW {class}"),
            Self::Gone => f.write_str("GONE"),
            Self::Own(name, value) => write!(f, "{name} {value}"),
            Self::Warp(warp, delay) => {
                write!(f, "TACC {}", short(*warp, 6))?;
                match *delay {
                    0.0 => Ok(()),
                    delay => write!(f, " {}", short(delay, 6)),
                }
            }
            Self::Focus(ship) => write!(f, "FOCUS {ship}"),
            Self::Camera(Cut::Preset(number)) => write!(f, "CAMERA PRESET {number}"),
            Self::Camera(Cut::Set(preset)) => write!(f, "CAMERA SET {preset}"),
            Self::Note(text) => write!(f, "NOTE {text}"),
            Self::NoteOff => f.write_str("NOTEOFF"),
            Self::NotePlace(place) => written(f, "NOTEPOS", place),
            Self::NoteColor(color) => written(f, "NOTECOL", color),
            Self::NoteSize(size) => write!(f, "NOTESIZE {}", short(*size, 3)),
            Self::Jump(time) => write!(f, "JUMPTOTIME {}", short(*time, 3)),
            Self::End => f.write_str("ENDSESSION"),
        }
    }
}

/// A word and numbers behind it.
fn written(f: &mut fmt::Formatter<'_>, word: &str, numbers: &[f64]) -> fmt::Result {
    f.write_str(word)?;
    numbers
        .iter()
        .try_for_each(|number| write!(f, " {}", short(*number, 3)))
}
// ANCHOR_END: write

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: test_events
    #[test]
    fn every_event_comes_back() {
        let lines = [
            "ENG 0:1 3:0.25 MAIN:0.5",
            "FUEL 0:0.998123 1:1",
            "TAKEOFF Earth",
            "NAVMODE 7",
            "NAVMODECLR 7",
            "RCSMODE 2",
            "ADCMODE 7",
            "UNDOCK 0 2",
            "DOCK_TO 0 2 Luna OB1",
            "ATTACH Carina 0 1 LOOSE",
            "ATTACH PL-01 0 1",
            "DETACH 3 1.5",
            "ATTACH My first load 2 0 LOOSE",
            "NEW Nasa_MMU",
            "GONE",
            "GEAR UP",
            "TACC 500 1",
            "TACC 0.1",
            "FOCUS GL-01",
            "CAMERA PRESET 3",
            "CAMERA SET Cockpit:GL-01:50.00",
            "CAMERA SET Track:GL-01:30.00:RELATIVE 27.134 -0.002 -0.214",
            "NOTE Rotate.  Gear up.",
            "NOTEOFF",
            "NOTEPOS 0.3 0.14 0.7 0.9",
            "NOTECOL 1 0.95 0.9",
            "NOTESIZE 1.05",
            "JUMPTOTIME 86400",
            "ENDSESSION",
        ];
        for line in lines {
            let event: Event = line.parse().unwrap_or_else(|_| panic!("{line}"));
            assert_eq!(event.to_string(), line);
        }
    }
    // ANCHOR_END: test_events

    #[test]
    fn what_is_wrong_is_no_event() {
        for line in [
            "",
            "  ",
            "TACC",
            "NOTEPOS 1 2 3",
            "CAMERA",
            "CAMERA SET Nothing",
        ] {
            assert_eq!(line.parse::<Event>(), Err(NoEvent), "{line}");
        }
        // Wrong words in a list are left out, as in the original.
        let event: Event = "ENG 0:1 what 1:x NOSUCH:1".parse().expect("an event");
        assert_eq!(event, Event::Engines(vec![(Engine::Number(0), 1.0)]));
    }

    #[test]
    fn a_number_is_as_short_as_it_can_be() {
        let numbers = [1.0, 0.0, -1e-9, 0.5, 100.0, 12.345_678];
        let texts = numbers.map(|number| short(number, 3));
        assert_eq!(texts, ["1", "0", "0", "0.5", "100", "12.346"]);
    }
}
