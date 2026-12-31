//! The part of a scenario that says where the ships are, and how it is changed.
//!
//! Port of: Src/Orbiter/State.cpp, Src/Orbiter/Vesselstatus.cpp, Src/Orbiter/Vessel.cpp
//! Not ported: what the lines mean that are not about places. They stay as they are

use std::fmt;

use crate::config::{Config, Item, Line, Mistake};
use crate::constants::{DAY, MJD_J2000};
use crate::dates::epoch_to_mjd;
use crate::elements::{Elements, Orbit};
use crate::gravity::StateVector;
use crate::system::EpochElements;

// ANCHOR: scenario
/// The beginning of a flight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scenario {
    /// The name of the planetary system.
    pub system: Option<String>,
    /// The date, as a Modified Julian Date. Without one, the flight begins now.
    pub date: Option<f64>,
    /// The ships, in the order of the file.
    pub ships: Vec<Ship>,
    /// The name of the ship in which the pilot sits. C++: `Orbiter::g_focusobj`.
    pub focus: Option<String>,
    /// The script that runs during the flight, as a path in the folder `Script` without
    /// `.lua`. C++: `State::Script`.
    pub script: Option<String>,
}

/// A ship at the beginning.
#[derive(Clone, Debug, PartialEq)]
pub struct Ship {
    /// The name.
    pub name: String,
    /// The class; the name again, if the file does not say it.
    pub class: String,
    /// Where it is.
    pub place: Whereabouts,
    /// The ships to which it is docked or attached.
    pub partners: Vec<String>,
    /// Everything else that the file says about it.
    pub notes: Notes,
}

/// Where a ship is.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Whereabouts {
    /// The file does not say it.
    #[default]
    Unknown,
    /// On the ground.
    Landed {
        /// The name of the body.
        body: String,
        /// The place on it.
        spot: Spot,
    },
    /// In space, near a body.
    Orbiting {
        /// The name of the body.
        body: String,
        /// The place relative to it, in the axes of the ecliptic. A docked ship may leave
        /// this out: it is where the other ship is.
        relative: Option<Relative>,
    },
}

/// A place in space relative to a body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Relative {
    /// `RPOS` and `RVEL`.
    State(StateVector),
    /// `ELEMENTS`.
    Orbit(EpochElements),
}
// ANCHOR_END: scenario

// ANCHOR: spot
/// A place on the ground, as the lines of a scenario give it, with angles in degrees.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spot {
    /// `BASE`: a surface base, perhaps with the number of a pad.
    pub base: Option<String>,
    /// `POS`: longitude and latitude.
    pub position: Option<[f64; 2]>,
    /// `HEADING`: where the nose points, from north to east.
    pub heading: Option<f64>,
    /// `ALT`: how high the center of the ship is above the ground, in meters.
    pub altitude: Option<f64>,
}
// ANCHOR_END: spot

impl Relative {
    /// The state at a date, near a body with the gravitational parameter `mu`.
    pub fn state_at(self, date: f64, mu: f64) -> StateVector {
        match self {
            Self::State(state) => state,
            Self::Orbit(orbit) => {
                Orbit::new(orbit.elements, mu).state_at((date - orbit.epoch) * DAY)
            }
        }
    }
}

impl Scenario {
    /// Reads a scenario from its text.
    pub fn from_config(config: &Config) -> Result<Self, Mistake> {
        let mut scenario = Self::default();
        for line in config.list("ENVIRONMENT").unwrap_or_default() {
            let entry = line.entry();
            if entry.is("System") {
                scenario.system = Some(entry.value.to_owned());
            } else if entry.is("Date") {
                scenario.date = date(entry)?;
            } else if entry.is("Script") {
                scenario.script = Some(entry.value.to_owned());
            }
        }
        scenario.ships = ships(config.list("SHIPS").unwrap_or_default())?;
        let focus = config.list("FOCUS").unwrap_or_default().iter();
        let mut focus = focus.map(|line| line.entry());
        let ship = focus.find(|entry| entry.is("Ship"));
        scenario.focus = ship.map(|entry| entry.value.to_owned());
        Ok(scenario)
    }
}

/// `MJD 51982.05`, or the same day as `JD` or as a year with a fraction, `JE`. One of the
/// original's flights has `MJD` without a number, and means today.
fn date(entry: Item) -> Result<Option<f64>, Mistake> {
    let scale = entry.entry();
    Ok(if scale.value.is_empty() {
        None
    } else if scale.is("MJD") {
        Some(scale.number()?)
    } else if scale.is("JD") {
        Some(scale.number()? - 2_400_000.5)
    } else if scale.is("JE") {
        Some(epoch_to_mjd(scale.number()?))
    } else {
        None
    })
}

// ANCHOR: notes
/// Lines about a ship that are not about its place: a word, and what follows it. Whoever
/// knows the word reads the rest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notes(Vec<Note>);

#[derive(Clone, Debug)]
struct Note {
    /// The number of the line, for messages. New notes have none.
    line: Option<usize>,
    key: String,
    value: String,
}

/// Where a note stands does not matter.
impl PartialEq for Note {
    fn eq(&self, other: &Self) -> bool {
        self.key.eq_ignore_ascii_case(&other.key) && self.value == other.value
    }
}

impl Notes {
    fn find(&self, key: &str) -> Option<&Note> {
        self.0
            .iter()
            .find(|note| note.key.eq_ignore_ascii_case(key))
    }

    /// What follows a word, if the word is there.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.find(key).map(|note| &*note.value)
    }

    /// Asks a question about what follows a word, if the word is there. The answer may be
    /// that the line is wrong.
    pub fn read<T>(
        &self,
        key: &str,
        question: impl FnOnce(Item) -> Result<T, Mistake>,
    ) -> Result<Option<T>, Mistake> {
        let answer = |note: &Note| {
            let text = format!("{} {}", note.key, note.value);
            let number = note.line.unwrap_or(0);
            let line = Line {
                number,
                text: &text,
            };
            question(line.entry())
        };
        self.find(key).map(answer).transpose()
    }

    /// Writes a note, or exchanges what it says.
    pub fn set(&mut self, key: &str, value: impl fmt::Display) {
        let value = value.to_string();
        let is_it = |note: &&mut Note| note.key.eq_ignore_ascii_case(key);
        match self.0.iter_mut().find(is_it) {
            Some(note) => note.value = value,
            None => self.0.push(Note {
                line: None,
                key: key.to_owned(),
                value,
            }),
        }
    }

    /// Writes a note if there is something to say, and forgets the old one if not.
    pub fn put(&mut self, key: &str, value: Option<impl fmt::Display>) {
        match value {
            Some(value) => self.set(key, value),
            None => self.remove(key),
        }
    }

    /// Forgets all notes with this word.
    pub fn remove(&mut self, key: &str) {
        self.0.retain(|note| !note.key.eq_ignore_ascii_case(key));
    }
}

impl<'a> FromIterator<Item<'a>> for Notes {
    fn from_iter<I: IntoIterator<Item = Item<'a>>>(entries: I) -> Self {
        let note = |entry: Item| Note {
            line: Some(entry.line.number),
            key: entry.key.to_owned(),
            value: entry.value.to_owned(),
        };
        Self(entries.into_iter().map(note).collect())
    }
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  {}", format!("{} {}", self.key, self.value).trim_end())
    }
}

impl fmt::Display for Notes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|note| note.fmt(f))
    }
}
// ANCHOR_END: notes

// ANCHOR: ships
/// Every ship begins with a line `Name:Class` and ends with `END`.
fn ships(lines: &[Line]) -> Result<Vec<Ship>, Mistake> {
    lines
        .split(|line| line.is("END"))
        .filter_map(|block| block.split_first())
        .map(|(first, rest)| {
            let (name, class) = first
                .text
                .split_once(':')
                .unwrap_or((first.text, first.text));
            let place = rest
                .iter()
                .try_fold(Whereabouts::default(), |place, line| {
                    place.with(line.entry())
                })?;
            Ok(Ship {
                name: name.trim().to_owned(),
                class: class.trim().to_owned(),
                place,
                partners: rest
                    .iter()
                    .flat_map(|line| partners(line.entry()))
                    .collect(),
                notes: rest
                    .iter()
                    .filter(|line| !line.is_about_places())
                    .map(|line| line.entry())
                    .collect(),
            })
        })
        .collect()
}
// ANCHOR_END: ships

// ANCHOR: partners
/// The names in `DOCKINFO 0:1,ISS 1:0,GL-02` and in `ATTACHED 0:0,STS-101`.
fn partners(entry: Item) -> impl Iterator<Item = String> {
    let connected = entry.is("DOCKINFO") || entry.is("ATTACHED");
    let connections = if connected { entry.value } else { "" };
    connections
        .split_ascii_whitespace()
        .filter_map(|connection| connection.split_once(','))
        .map(|(_, name)| name.to_owned())
}
// ANCHOR_END: partners

// ANCHOR: place
impl Whereabouts {
    /// What a line of the file adds. Lines about other things change nothing.
    fn with(self, entry: Item) -> Result<Self, Mistake> {
        if entry.is("STATUS") {
            let status = entry.entry();
            let body = status.value.to_owned();
            return Ok(if status.is("Landed") {
                Self::Landed {
                    body,
                    spot: Spot::default(),
                }
            } else if status.is("Orbiting") {
                Self::Orbiting {
                    body,
                    relative: None,
                }
            } else {
                self
            });
        }
        let (body, relative) = match self {
            Self::Orbiting { body, relative } => (body, relative),
            Self::Landed { body, spot } => {
                let spot = spot.with(entry)?;
                return Ok(Self::Landed { body, spot });
            }
            Self::Unknown => return Ok(self),
        };
        let state = match relative {
            Some(Relative::State(state)) => state,
            _ => StateVector::default(),
        };
        let relative = if entry.is("RPOS") {
            Some(Relative::State(StateVector {
                position: entry.numbers()?.into(),
                ..state
            }))
        } else if entry.is("RVEL") {
            Some(Relative::State(StateVector {
                velocity: entry.numbers()?.into(),
                ..state
            }))
        } else if entry.is("ELEMENTS") {
            Some(Relative::Orbit(elements(entry)?))
        } else {
            relative
        };
        Ok(Self::Orbiting { body, relative })
    }
}
// ANCHOR_END: place

impl Whereabouts {
    /// Whether this is enough to find the ship. The place of a docked ship may be missing.
    pub fn is_complete(&self) -> bool {
        match self {
            Self::Unknown => false,
            Self::Landed { spot, .. } => spot.base.is_some() || spot.position.is_some(),
            Self::Orbiting { relative, .. } => relative.is_some(),
        }
    }
}

impl Line<'_> {
    /// Whether the line says where a ship is.
    fn is_about_places(self) -> bool {
        const PLACES: [&str; 8] = [
            "STATUS", "RPOS", "RVEL", "ELEMENTS", "BASE", "POS", "HEADING", "ALT",
        ];
        let entry = self.entry();
        PLACES.into_iter().any(|key| entry.is(key))
    }
}

impl Spot {
    /// What a line of the file adds.
    fn with(mut self, entry: Item) -> Result<Self, Mistake> {
        if entry.is("BASE") {
            self.base = Some(entry.value.to_owned());
        } else if entry.is("POS") {
            self.position = Some(entry.numbers()?);
        } else if entry.is("HEADING") {
            self.heading = Some(entry.number()?);
        } else if entry.is("ALT") {
            self.altitude = Some(entry.number()?);
        }
        Ok(self)
    }
}

// ANCHOR: elements
/// Meters, four angles in degrees, and a date: `ELEMENTS a e i Ω ϖ L MJD`.
fn elements(entry: Item) -> Result<EpochElements, Mistake> {
    let [a, e, i, node, periapsis, longitude, epoch] = entry.numbers()?;
    Ok(EpochElements {
        elements: Elements {
            semi_major_axis: a,
            eccentricity: e,
            inclination: i.to_radians(),
            node: node.to_radians(),
            periapsis: periapsis.to_radians(),
            mean_longitude: longitude.to_radians(),
        },
        epoch,
        parent_equator: false,
    })
}
// ANCHOR_END: elements

// ANCHOR: display
/// The lines of a scenario. `{}` writes a number with as many digits as are necessary to
/// read the same `f64` again. C++: `Vessel::WriteDefault`.
// DIVERGES: the original writes positions in millimeters.
impl fmt::Display for Whereabouts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => Ok(()),
            Self::Landed { body, spot } => {
                writeln!(f, "  STATUS Landed {body}")?;
                write!(f, "{spot}")
            }
            Self::Orbiting { body, relative } => {
                writeln!(f, "  STATUS Orbiting {body}")?;
                match relative {
                    None => Ok(()),
                    Some(Relative::State(StateVector { position, velocity })) => {
                        let [x, y, z] = position.to_array();
                        writeln!(f, "  RPOS {x} {y} {z}")?;
                        let [x, y, z] = velocity.to_array();
                        writeln!(f, "  RVEL {x} {y} {z}")
                    }
                    Some(Relative::Orbit(EpochElements {
                        elements, epoch, ..
                    })) => {
                        write!(f, "  ELEMENTS {}", elements.semi_major_axis)?;
                        write!(f, " {}", elements.eccentricity)?;
                        for angle in [
                            elements.inclination,
                            elements.node,
                            elements.periapsis,
                            elements.mean_longitude,
                        ] {
                            write!(f, " {}", angle.to_degrees())?;
                        }
                        writeln!(f, " {epoch}")
                    }
                }
            }
        }
    }
}

impl fmt::Display for Spot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(base) = &self.base {
            writeln!(f, "  BASE {base}")?;
        }
        if let Some([longitude, latitude]) = self.position {
            writeln!(f, "  POS {longitude} {latitude}")?;
        }
        if let Some(heading) = self.heading {
            writeln!(f, "  HEADING {heading}")?;
        }
        if let Some(altitude) = self.altitude {
            writeln!(f, "  ALT {altitude}")?;
        }
        Ok(())
    }
}
// ANCHOR_END: display

// ANCHOR: write
impl Scenario {
    /// Writes this scenario into the text of an older one, and changes only what is not
    /// the same any more: the date, the places of the ships that have moved, and the
    /// notes about them. Every other line stays as it is, also those that nobody here
    /// understands.
    // DIVERGES: the original writes a new file from everything that it knows.
    pub fn write_into(&self, text: &str) -> Result<String, Mistake> {
        let config = Config::parse(text);
        let old = Self::from_config(&config)?;
        let mut page = Page::new(text);

        let ships = config.list("SHIPS").unwrap_or_default();
        if let Some(last) = ships.last().filter(|line| !line.is("END")) {
            // The file breaks off in a ship. It needs an end before anything can follow.
            page.append(*last, "END\n");
            return self.write_into(&page.finish());
        }

        if let Some(date) = self.date.filter(|_| self.date != old.date) {
            let line = format!("  Date MJD {date}\n");
            let environment = config.list("ENVIRONMENT").unwrap_or_default();
            let mut lines = environment.iter();
            if let Some(old) = lines.rfind(|line| line.entry().is("Date")) {
                page.replace(*old, &line);
            } else if let Some(last) = config.last_of("ENVIRONMENT") {
                page.append(last, &line);
            } else {
                let system = self.system.iter();
                let system: String =
                    system.map(|name| format!("  System {name}\n")).collect();
                page.end +=
                    &format!("BEGIN_ENVIRONMENT\n{system}{line}END_ENVIRONMENT\n");
            }
        }

        if let Some(focus) = self.focus.as_ref().filter(|_| self.focus != old.focus) {
            let line = format!("  Ship {focus}\n");
            let block = config.list("FOCUS").unwrap_or_default();
            if let Some(old) = block.iter().find(|line| line.entry().is("Ship")) {
                page.replace(*old, &line);
            } else if let Some(last) = config.last_of("FOCUS") {
                page.append(last, &line);
            } else {
                page.end += &format!("BEGIN_FOCUS\n{line}END_FOCUS\n");
            }
        }

        let blocks = ships.split_inclusive(|line| line.is("END"));
        // An `END` without a ship is no block.
        let blocks = blocks.filter(|block| !block[0].is("END"));
        for (before, block) in old.ships.iter().zip(blocks) {
            let now = self.ships.iter().find(|ship| ship.name == before.name);
            let Some(now) = now else {
                for line in block {
                    page.replace(*line, "");
                }
                continue;
            };
            let [first, inside @ .., last] = block else {
                continue;
            };
            let mut new = now.notes.0.clone();
            for line in inside {
                let entry = line.entry();
                if line.is_about_places() {
                    if now.place != before.place {
                        page.replace(*line, "");
                    }
                    continue;
                }
                let note = new
                    .iter()
                    .position(|note| entry.is(&note.key))
                    .map(|index| new.remove(index));
                match note {
                    Some(note) if note.value == entry.value => {}
                    Some(note) => page.replace(*line, &note.to_string()),
                    None => page.replace(*line, ""),
                }
            }
            if now.place != before.place {
                page.append(*first, &now.place.to_string());
            }
            page.insert(*last, &Notes(new).to_string());
        }

        let is_new = |ship: &&Ship| old.ships.iter().all(|old| old.name != ship.name);
        let new = self.ships.iter().filter(is_new).map(|ship| {
            let Ship {
                name,
                class,
                place,
                notes,
                ..
            } = ship;
            format!("{name}:{class}\n{place}{notes}END\n")
        });
        let new: String = new.collect();
        match config.last_of("SHIPS") {
            _ if new.is_empty() => {}
            Some(last) => page.append(last, &new),
            None => page.end += &format!("\nBEGIN_SHIPS\n{new}END_SHIPS\n"),
        }
        Ok(page.finish())
    }
}

/// A text whose lines can be exchanged, by the numbers that [`Config`] has given them.
struct Page {
    lines: Vec<String>,
    /// What comes after the last line.
    end: String,
    /// Files from Windows have two characters at the end of a line.
    line_end: &'static str,
}

impl Page {
    fn new(text: &str) -> Self {
        Self {
            lines: text.split_inclusive('\n').map(str::to_owned).collect(),
            end: String::new(),
            line_end: if text.contains("\r\n") { "\r\n" } else { "\n" },
        }
    }

    fn replace(&mut self, line: Line, new: &str) {
        self.lines[line.number - 1] = new.replace('\n', self.line_end);
    }

    fn insert(&mut self, line: Line, new: &str) {
        let new = new.replace('\n', self.line_end);
        self.lines[line.number - 1].insert_str(0, &new);
    }

    fn append(&mut self, line: Line, new: &str) {
        let line = &mut self.lines[line.number - 1];
        if !line.ends_with('\n') {
            line.push_str(self.line_end);
        }
        line.push_str(&new.replace('\n', self.line_end));
    }

    fn finish(self) -> String {
        let mut text = self.lines.concat();
        if !(self.end.is_empty() || text.is_empty() || text.ends_with('\n')) {
            text += self.line_end;
        }
        text + &self.end.replace('\n', self.line_end)
    }
}
// ANCHOR_END: write

impl Default for EpochElements {
    fn default() -> Self {
        Self {
            elements: Elements::default(),
            epoch: MJD_J2000,
            parent_equator: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec3;

    use super::*;

    const FLIGHT: &str = "\
BEGIN_ENVIRONMENT
  System Sol
  Date JD 2451545.0
END_ENVIRONMENT
BEGIN_SHIPS
Probe
  STATUS Orbiting Earth
  RPOS 7e6 0 1
  RVEL 0 0 7500
  AROT 0 0 0
END
ISS:Station
  STATUS Orbiting Earth
  ELEMENTS 6.7e6 0.001 51.6 180 200 210 51982.1
END
GL-01:DeltaGlider
  STATUS Landed Moon
  POS 0 48
  AROT 1 2 3
  DOCKINFO 0:1,ISS 1:0,GL-02
  SEAT warm ; and more that we do not know
END
END_SHIPS
";

    #[test]
    fn ships_are_where_the_file_says() {
        let scenario = Scenario::from_config(&Config::parse(FLIGHT)).expect("a flight");
        assert_eq!(scenario.system.as_deref(), Some("Sol"));
        assert_eq!(scenario.date, Some(MJD_J2000));
        let [probe, station, glider] = scenario.ships.try_into().expect("three ships");
        let state = StateVector {
            position: DVec3::new(7e6, 0.0, 1.0),
            velocity: DVec3::new(0.0, 0.0, 7500.0),
        };
        assert_eq!(
            (probe.name.as_str(), probe.class.as_str()),
            ("Probe", "Probe")
        );
        assert_eq!(glider.partners, ["ISS", "GL-02"]);
        assert_eq!(glider.notes.get("Seat"), Some("warm"));
        let turned = glider.notes.read("AROT", |line| line.numbers());
        assert_eq!(turned, Ok(Some([1.0, 2.0, 3.0])));
        let wrong = glider.notes.read("SEAT", |line| line.number());
        assert_eq!(wrong.map_err(|mistake| mistake.line), Err(21));
        assert_eq!(
            probe.place,
            Whereabouts::Orbiting {
                body: "Earth".to_owned(),
                relative: Some(Relative::State(state)),
            }
        );
        assert_eq!(station.class, "Station");
        let Whereabouts::Orbiting {
            relative: Some(Relative::Orbit(orbit)),
            ..
        } = station.place
        else {
            panic!("the station is not in orbit")
        };
        assert_eq!(orbit.epoch, 51982.1);
        assert_eq!(orbit.elements.node, std::f64::consts::PI);
        let Whereabouts::Landed { body, spot } = glider.place else {
            panic!("the glider is not on the ground")
        };
        assert_eq!((body.as_str(), spot.position), ("Moon", Some([0.0, 48.0])));
    }

    #[test]
    fn a_short_line_is_a_mistake() {
        let text = FLIGHT.replace("210 51982.1", "");
        let mistake = Scenario::from_config(&Config::parse(&text)).unwrap_err();
        assert_eq!(mistake.line, 14);
    }

    fn read(text: &str) -> Scenario {
        Scenario::from_config(&Config::parse(text)).expect("a flight")
    }

    // ANCHOR: test_laws
    #[test]
    fn writing_what_was_read_changes_nothing() {
        let windows = FLIGHT.replace('\n', "\r\n");
        for text in [FLIGHT, &windows, "", "nothing useful"] {
            assert_eq!(read(text).write_into(text).as_deref(), Ok(text));
        }
    }

    #[test]
    fn reading_what_was_written_gives_the_same() {
        let mut flight = read(FLIGHT);
        flight.date = Some(61_403.123_456_789_01);
        let place = |state: f64| Whereabouts::Orbiting {
            body: "Moon".to_owned(),
            relative: Some(Relative::State(StateVector {
                position: DVec3::new(state, -0.1, 1e-9),
                velocity: DVec3::splat(1.0 / 3.0),
            })),
        };
        // One ship moves, one is gone, one takes off, and a new one appears.
        flight.ships[0].place = place(1.0 / 7.0);
        flight.ships.remove(1);
        flight.ships[1].place = place(1e7 / 7.0);
        flight.ships.push(Ship {
            name: "New".to_owned(),
            class: "Class".to_owned(),
            place: place(2.0),
            partners: Vec::new(),
            notes: Notes::default(),
        });
        // Notes come, change and go.
        flight.ships[0].notes.set("arot", "0.5 0 0");
        flight.ships[0].notes.set("PRPLEVEL", "0:1");
        flight.ships[1].notes.remove("AROT");
        for text in [FLIGHT, &FLIGHT.replace('\n', "\r\n"), ""] {
            let written = flight.write_into(text).expect("a flight");
            let ends = |end| written.matches(end).count();
            let windows = text.contains('\r');
            assert_eq!(ends("\r\n"), if windows { ends("\n") } else { 0 });
            assert_eq!(read(&written), flight);
            // What we do not understand is still there, with its comment.
            assert!(written.contains("SEAT warm"));
            assert_eq!(written.contains("; and more"), !text.is_empty());
        }
    }
    // ANCHOR_END: test_laws

    #[test]
    fn a_file_with_a_flaw_can_be_changed_too() {
        let mut flight = read(FLIGHT);
        flight.date = Some(60_000.25);
        flight.focus = Some("ISS".to_owned());
        flight.ships[0].notes.set("AROT", "0.5 0 0");
        // The angles of an orbit lose their last digit on the way from radians to degrees.
        flight.ships[1].place = flight.ships[0].place.clone();
        flight.ships[2].place = flight.ships[0].place.clone();
        flight.ships[2].notes.set("SEAT", "cold");
        flight.ships.push(Ship {
            name: "New".to_owned(),
            ..flight.ships[0].clone()
        });
        let (broken_off, _) = FLIGHT.split_once("END\nEND_SHIPS").expect("an end");
        for text in [
            // The last line has no end.
            FLIGHT.trim_end(),
            // The lists are empty.
            "BEGIN_ENVIRONMENT\nEND_ENVIRONMENT\nBEGIN_FOCUS\nEND_FOCUS\n\
             BEGIN_SHIPS\nEND_SHIPS\n",
            // There is an `END` too many, or too few.
            &FLIGHT.replace("END\nISS", "END\nEND\nISS"),
            &FLIGHT.replace("END\nEND_SHIPS", "END_SHIPS"),
            &format!("BEGIN_FOCUS\nEND_FOCUS\n{broken_off}"),
            // The last of two dates counts.
            &FLIGHT.replace("  Date", "  Date MJD 5\n  Date"),
        ] {
            let same = read(text).write_into(text).expect("a flight");
            assert_eq!(read(&same), read(text));
            let written = flight.write_into(text).expect("a flight");
            let again = read(&written);
            assert_eq!(again.ships, flight.ships, "{written}");
            assert_eq!(
                (again.date, again.focus),
                (flight.date, flight.focus.clone())
            );
        }
    }
}
