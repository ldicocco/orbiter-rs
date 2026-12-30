//! The files of a recorded flight: a folder with three files for every ship, and one for
//! everything else.
//!
//! Port of: Src/Orbiter/FlightRecorder.cpp

use std::fmt::Write as _;
use std::path::Path;
use std::{fs, io};

use glam::{DQuat, DVec3};

use crate::attitude::{Leveled, angles};
use crate::files::Installation;
use crate::frames::{Place, attitude};
use crate::gravity::StateVector;

use super::{Axes, Event, Leg, Recording, Track};

/// The folder with the recorded flights of an installation.
pub const FLIGHTS: &str = "Flights";

/// The file for everything that belongs to no ship.
const SYSTEM: &str = "system.dat";

// ANCHOR: read
impl Recording {
    /// Reads the flight with a name. There is none if the folder has no file `.pos`.
    pub fn read(folder: &Installation, name: &str) -> Option<Self> {
        let path = format!("{FLIGHTS}/{name}");
        let text = |file: &str| {
            let file = folder.read(&format!("{path}/{file}"));
            file.map(|file| file.text).unwrap_or_default()
        };
        let mut recording = Self {
            events: events(&text(SYSTEM)),
            ..Self::default()
        };
        for file in folder.names(&path, "pos") {
            let ship = &file[..file.len() - ".pos".len()];
            let [places, turns, events] =
                ["pos", "att", "atc"].map(|end| text(&format!("{ship}.{end}")));
            let (start, track) = Track::parse(&places, &turns, &events);
            recording.start = recording.start.or(start);
            recording.tracks.insert(ship.to_owned(), track);
        }
        (!recording.tracks.is_empty()).then_some(recording)
    }
}

impl Track {
    /// Reads the three texts about a ship, and the date at which they begin.
    /// C++: `Vessel::FRecorder_Read`.
    pub fn parse(places: &str, turns: &str, happened: &str) -> (Option<f64>, Self) {
        let (start, path) = legs(places, |_, is_polar, line: [f64; 7]| {
            let [time, x, y, z, vx, vy, vz] = line;
            let [place, velocity] = [[x, y, z], [vx, vy, vz]];
            let state = if is_polar {
                from_polar(place, velocity)
            } else {
                StateVector {
                    position: place.into(),
                    velocity: velocity.into(),
                }
            };
            (time, state)
        });
        let (other_start, turns) = legs(turns, |axes, _, line: [f64; 4]| {
            let [time, x, y, z] = line;
            (time, from_angles(axes, [x, y, z]))
        });
        let track = Self {
            path,
            turns,
            events: events(happened),
        };
        (start.or(other_start), track)
    }
}
// ANCHOR_END: read

/// The lines of a file as legs. A line with another word at its beginning changes what the
/// next ones mean.
fn legs<T, const N: usize>(
    text: &str,
    sample: impl Fn(Axes, bool, [f64; N]) -> (f64, T),
) -> (Option<f64>, Vec<Leg<T>>) {
    let mut legs: Vec<Leg<T>> = Vec::new();
    let (mut start, mut body) = (None, "Sun".to_owned());
    let (mut axes, mut is_polar, mut is_new) = (Axes::Stars, false, true);
    for line in text.lines() {
        let line = line.trim();
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let rest = rest.trim();
        match word {
            "STARTMJD" => start = rest.parse().ok(),
            "REF" => (body, is_new) = (rest.to_owned(), true),
            "FRM" => {
                let is_ground = ["EQUATORIAL", "HORIZON"].contains(&rest);
                axes = if is_ground { Axes::Ground } else { Axes::Stars };
                is_new = true;
            }
            "CRD" => is_polar = rest == "POLAR",
            _ => {
                let mut words = line.split_whitespace().map_while(|w| w.parse().ok());
                let numbers = [0.0; N].map(|_| words.next());
                if numbers.contains(&None) {
                    continue;
                }
                let sample =
                    sample(axes, is_polar, numbers.map(Option::unwrap_or_default));
                if is_new {
                    legs.push(Leg {
                        body: body.clone(),
                        axes,
                        samples: Vec::new(),
                    });
                    is_new = false;
                }
                if let Some(leg) = legs.last_mut() {
                    leg.samples.push(sample);
                }
            }
        }
    }
    (start, legs)
}

/// The lines of a file with events.
fn events(text: &str) -> Vec<(f64, Event)> {
    let events = text.lines().filter_map(|line| {
        let (time, event) = line.trim_start().split_once(char::is_whitespace)?;
        Some((time.parse().ok()?, event.parse().ok()?))
    });
    events.collect()
}

// ANCHOR: polar
/// A place and a velocity from distance, longitude and latitude, and how these change.
fn from_polar(
    [radius, longitude, latitude]: [f64; 3],
    [climb, east, north]: [f64; 3],
) -> StateVector {
    let place = Place {
        longitude,
        latitude,
        radius,
    };
    let horizon = place.horizon().rotation;
    let over = DVec3::new(radius * latitude.cos() * east, climb, radius * north);
    StateVector {
        position: place.into(),
        velocity: horizon * over,
    }
}

/// The way back.
fn to_polar(state: StateVector) -> ([f64; 3], [f64; 3]) {
    let place = Place::from(state.position);
    let over = place.horizon().rotation.inverse() * state.velocity;
    let Place {
        longitude,
        latitude,
        radius,
    } = place;
    let east = over.x / (radius * latitude.cos());
    (
        [radius, longitude, latitude],
        [over.y, east, over.z / radius],
    )
}
// ANCHOR_END: polar

/// The attitude that three angles mean. C++: `Euler2Quaternion`.
fn from_angles(axes: Axes, [x, y, z]: [f64; 3]) -> DQuat {
    match axes {
        Axes::Stars => attitude(DVec3::new(x, y, z)),
        Axes::Ground => Leveled {
            bank: x,
            pitch: y,
            heading: z,
        }
        .into(),
    }
}

/// The way back.
fn to_angles(axes: Axes, turn: DQuat) -> [f64; 3] {
    match axes {
        Axes::Stars => angles(turn).into(),
        Axes::Ground => {
            let Leveled {
                heading,
                pitch,
                bank,
            } = turn.into();
            [bank, pitch, heading]
        }
    }
}

// ANCHOR: write
impl Recording {
    /// Writes the flight into a folder of its own, as the original does it.
    pub fn write(&self, folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        for (ship, track) in &self.tracks {
            let texts = track.texts(self.start);
            for (end, text) in ["pos", "att", "atc"].iter().zip(texts) {
                fs::write(folder.join(format!("{ship}.{end}")), text)?;
            }
        }
        Self::write_events(&self.events, folder)
    }

    /// Writes only the file for what belongs to no ship.
    pub fn write_events(events: &[(f64, Event)], folder: &Path) -> io::Result<()> {
        fs::write(folder.join(SYSTEM), event_lines(events))
    }
}

impl Track {
    /// The three texts about a ship.
    pub fn texts(&self, start: Option<f64>) -> [String; 3] {
        let start = start.map(|start| format!("STARTMJD {}\n", digits(start, 14)));
        let start = start.unwrap_or_default();
        let path = self.path.iter().map(|leg| {
            let axes = match leg.axes {
                Axes::Stars => "ECLIPTIC",
                Axes::Ground => "EQUATORIAL",
            };
            let mut text = format!("REF {}\nFRM {axes}\nCRD POLAR\n", leg.body);
            for (time, state) in &leg.samples {
                let (place, velocity) = to_polar(*state);
                let place = place.map(|number| (number, 14));
                line(
                    &mut text,
                    *time,
                    place.into_iter().chain(velocity.map(|n| (n, 10))),
                );
            }
            text
        });
        let turns = self.turns.iter().map(|leg| {
            let axes = match leg.axes {
                Axes::Stars => "ECLIPTIC",
                Axes::Ground => "HORIZON",
            };
            let mut text = format!("REF {}\nFRM {axes}\n", leg.body);
            for (time, turn) in &leg.samples {
                let angles = to_angles(leg.axes, *turn).map(|angle| (angle, 9));
                line(&mut text, *time, angles.into_iter());
            }
            text
        });
        [
            start.clone() + &path.collect::<String>(),
            start + &turns.collect::<String>(),
            event_lines(&self.events),
        ]
    }
}

/// A line of numbers behind a time, each with so many digits.
fn line(text: &mut String, time: f64, numbers: impl Iterator<Item = (f64, usize)>) {
    text.push_str(&digits(time, 13));
    for (number, count) in numbers {
        text.push(' ');
        text.push_str(&digits(number, count));
    }
    text.push('\n');
}

fn event_lines(events: &[(f64, Event)]) -> String {
    let mut text = String::new();
    for (time, event) in events {
        // A string takes everything.
        let _ = writeln!(text, "{} {event}", digits(*time, 13));
    }
    text
}

/// A number that is rounded to so many digits, wherever its point is.
fn digits(number: f64, count: usize) -> String {
    let rounded = format!("{number:.*e}", count - 1);
    let rounded = rounded.parse().unwrap_or(number);
    // Zero has no sign.
    format!("{}", rounded + 0.0)
}
// ANCHOR_END: write
