//! The part of a scenario that says where the ships are.
//!
//! Port of: Src/Orbiter/State.cpp, Src/Orbiter/Vesselstatus.cpp
//! Not ported: everything else that a scenario contains (Volume 1, Chapter 19)

use crate::config::{Config, Item, Line, Mistake};
use crate::constants::MJD_J2000;
use crate::dates::epoch_to_mjd;
use crate::elements::Elements;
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
}

/// Where a ship is.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Whereabouts {
    /// The file does not say it.
    #[default]
    Unknown,
    /// On the ground of this body.
    Landed(String),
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
            }
        }
        scenario.ships = ships(config.list("SHIPS").unwrap_or_default())?;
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
            })
        })
        .collect()
}
// ANCHOR_END: ships

// ANCHOR: place
impl Whereabouts {
    /// What a line of the file adds. Lines about other things change nothing.
    fn with(self, entry: Item) -> Result<Self, Mistake> {
        if entry.is("STATUS") {
            let status = entry.entry();
            let body = status.value.to_owned();
            return Ok(if status.is("Landed") {
                Self::Landed(body)
            } else if status.is("Orbiting") {
                Self::Orbiting {
                    body,
                    relative: None,
                }
            } else {
                self
            });
        }
        let Self::Orbiting { body, relative } = self else {
            return Ok(self);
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
        assert_eq!(glider.place, Whereabouts::Landed("Moon".to_owned()));
    }

    #[test]
    fn a_short_line_is_a_mistake() {
        let text = FLIGHT.replace("210 51982.1", "");
        let mistake = Scenario::from_config(&Config::parse(&text)).unwrap_err();
        assert_eq!(mistake.line, 14);
    }
}
