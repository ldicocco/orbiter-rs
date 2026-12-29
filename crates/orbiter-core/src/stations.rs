//! Radio stations on the ground: beacons for the way to a place, and transmitters at
//! landing pads and runways.
//!
//! Port of: Src/Orbiter/Nav.cpp, Src/Orbiter/Base.cpp, Src/Orbiter/MfdHsi.cpp
//!
//! What a receiver hears, and how strong, is in [`radio`](crate::radio).

use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::fmt;

use crate::base::{Base, Object, Site};
use crate::config::{Config, Item, Mistake};
use crate::frames::Place;
use crate::radio::{Channel, GROUND_RANGE};

// ANCHOR: beacon
/// A beacon as it is in a file: `VOR KSCX -80.53835 28.43352 112.70 500`.
/// C++: `Nav_VOR`.
#[derive(Clone, Debug, PartialEq)]
pub struct Beacon {
    /// Its letters.
    pub id: String,
    /// The longitude and the latitude, in degrees.
    pub location: [f64; 2],
    /// In megahertz.
    pub frequency: f64,
    /// How far it can be heard, in kilometers.
    pub range: f64,
}

impl Beacon {
    /// The list `NAVBEACON` of a file. C++: `NavManager::Read`, `ParseNav`.
    pub fn read(config: &Config) -> Result<Vec<Self>, Mistake> {
        let lines = config.list("NAVBEACON").into_iter().flatten();
        let beacons = lines.map(|line| line.entry()).filter(|line| line.is("VOR"));
        let read = |line: Item| {
            let id = line.entry();
            let [longitude, latitude, frequency, range] = id.numbers()?;
            Ok(Self {
                id: id.key.to_owned(),
                location: [longitude, latitude],
                frequency,
                range,
            })
        };
        beacons.map(read).collect()
    }
}
// ANCHOR_END: beacon

// ANCHOR: station
/// A transmitter on the ground of a body.
#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    /// What it is for.
    pub kind: Kind,
    /// Where it is, at the mean radius of the body.
    // DIVERGES: the original asks the terrain for the height of every antenna. The
    // Earth has more than three thousand of them, and all of them count as standing at
    // sea level here.
    pub place: Place,
    /// The channel on which it sends.
    pub channel: Channel,
    /// How far it can be heard, in meters.
    pub range: f64,
}

/// What a station on the ground is for.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// It says where it is, and everybody can fly there. C++: `Nav_VOR`.
    Beacon(String),
    /// It stands on a landing pad. C++: `Nav_VTOL`.
    Pad {
        /// The number of the pad.
        number: usize,
        /// The name of the base.
        base: String,
    },
    /// It stands at the beginning of a runway. C++: `Nav_ILS`.
    Runway {
        /// The course of a landing, in radians.
        course: f64,
        /// The name of the base.
        base: String,
    },
}

/// The name on the instruments. C++: `Nav::IdString`.
impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Beacon(id) => write!(f, "VOR {id}"),
            Self::Pad { number, base } => write!(f, "VTOL Pad-{number:02} {base}"),
            Self::Runway { course, base } => {
                write!(f, "ILS Rwy {:02.0} {base}", course.to_degrees() / 10.0)
            }
        }
    }
}
// ANCHOR_END: station

impl Station {
    /// A beacon on a body with this radius.
    pub fn new(beacon: &Beacon, radius: f64) -> Self {
        let [longitude, latitude] = beacon.location.map(f64::to_radians);
        Self {
            kind: Kind::Beacon(beacon.id.clone()),
            place: Place {
                longitude,
                latitude,
                radius,
            },
            channel: Channel::nearest(beacon.frequency),
            range: 1e3 * beacon.range,
        }
    }
}

// ANCHOR: of_base
impl Base {
    /// All transmitters of the base: its beacons, and those of its pads and runways.
    /// C++: `Base::Setup`.
    pub fn stations(&self, radius: f64) -> Vec<Station> {
        let site = Site {
            center: self.location,
            radius,
        };
        let on_ground = |kind, place, frequency| Station {
            kind,
            place,
            channel: Channel::nearest(frequency),
            range: GROUND_RANGE,
        };
        let objects = self.objects.iter().flat_map(|object| match object {
            Object::Pad(pad) => {
                let kind = Kind::Pad {
                    number: pad.number,
                    base: self.name.clone(),
                };
                let place = site.below(pad.stand.place);
                let station = pad.frequency.map(|mhz| on_ground(kind, place, mhz));
                station.into_iter().collect()
            }
            Object::Runway(runway) => {
                let [one, other] = runway.ends.map(|end| site.below(end));
                let there = one.course_to(other).bearing;
                let back = (there + PI).rem_euclid(TAU);
                let ends = [(one, there), (other, back)].into_iter();
                ends.zip(runway.frequencies)
                    .filter_map(|((place, course), frequency)| {
                        let base = self.name.clone();
                        let kind = Kind::Runway { course, base };
                        Some(on_ground(kind, place, frequency?))
                    })
                    .collect()
            }
            _ => Vec::new(),
        });
        let beacons = self.beacons.iter();
        beacons
            .map(|beacon| Station::new(beacon, radius))
            .chain(objects)
            .collect()
    }
}
// ANCHOR_END: of_base

// ANCHOR: fix
/// The way to a place on the ground, as a pilot sees it on the instruments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fix {
    /// How far it is over the ground, in meters.
    pub distance: f64,
    /// In which direction: 0 is north, and π/2 is east.
    pub bearing: f64,
}

/// Whether a course leads to a place or away from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    /// To the place.
    To,
    /// Away from it.
    From,
}

impl Fix {
    /// The way from one place to another one.
    pub fn new(here: Place, there: Place) -> Self {
        let way = here.course_to(there);
        Self {
            distance: way.angle * there.radius,
            bearing: way.bearing,
        }
    }

    /// The angle from a course to the station, between −π and π.
    fn off(self, course: f64) -> f64 {
        (self.bearing - course + PI).rem_euclid(TAU) - PI
    }

    /// On which side is the line that goes through the station with this course? The
    /// angle is positive if the line is on the right, and never more than a quarter of
    /// a turn.
    pub fn deviation(self, course: f64) -> f64 {
        match self.off(course) {
            off if off > FRAC_PI_2 => PI - off,
            off if off < -FRAC_PI_2 => -PI - off,
            off => off,
        }
    }

    /// Whether this course leads to the station. Beside it, nobody can say.
    pub fn leg(self, course: f64) -> Option<Leg> {
        match self.off(course).cos() {
            0.1.. => Some(Leg::To),
            ..-0.1 => Some(Leg::From),
            _ => None,
        }
    }

    /// The angle under which somebody at the beginning of the runway sees a ship at this
    /// height, if one looks along the runway.
    pub fn slope(self, course: f64, height: f64) -> f64 {
        height.atan2(self.distance * self.off(course).cos())
    }
}
// ANCHOR_END: fix

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Problem;

    const EARTH: f64 = 6.371_01e6;

    fn place(longitude: f64, latitude: f64) -> Place {
        Place {
            longitude: longitude.to_radians(),
            latitude: latitude.to_radians(),
            radius: EARTH,
        }
    }

    #[test]
    fn a_list_of_beacons_is_read() {
        let text = "BEGIN_NAVBEACON\nVOR KSCX -80.5 28.4 112.70 500 ; at the Cape\n\
                    NDB X 1 2 3 4\nEND_NAVBEACON\n";
        let beacons = Beacon::read(&Config::parse(text)).unwrap();
        let [beacon] = beacons.as_slice() else {
            panic!("one beacon: {beacons:?}");
        };
        assert_eq!(beacon.id, "KSCX");
        let station = Station::new(beacon, EARTH);
        assert_eq!(station.kind.to_string(), "VOR KSCX");
        assert_eq!(station.channel.to_string(), "112.70");
        assert_eq!(station.range, 500e3);

        let text = "BEGIN_NAVBEACON\nVOR KSCX -80.5 28.4\nEND_NAVBEACON\n";
        let mistake = Beacon::read(&Config::parse(text)).unwrap_err();
        assert_eq!(mistake.line, 2);
        assert_eq!(
            mistake.problem,
            Problem::Numbers {
                wanted: 4,
                found: 2
            }
        );
    }

    #[test]
    fn a_base_has_stations_at_its_pads_and_runways() {
        let text = "BASE-V2.0\nName = Here\nLocation = 10 0\nBEGIN_OBJECTLIST\n\
                    LPAD1\nPOS 0 0 0\nEND\nLPAD1\nPOS 0 0 100\nNAV 131.3\nEND\n\
                    RUNWAY\nEND1 0 0 0\nEND2 0 0 3000\nILS1 134.2\nILS2 134.2\nEND\n\
                    END_OBJECTLIST\n";
        let base = Base::read(text).unwrap();
        let names = |station: &Station| station.kind.to_string();
        let stations = base.stations(EARTH);
        let names: Vec<_> = stations.iter().map(names).collect();
        // The runway leads to the east, or to the west.
        assert_eq!(
            names,
            ["VTOL Pad-02 Here", "ILS Rwy 09 Here", "ILS Rwy 27 Here"]
        );
        let [_, west, east] = stations.as_slice() else {
            panic!("three");
        };
        let fix = Fix::new(west.place, east.place);
        assert!((fix.distance - 3000.0).abs() < 1e-6);
        assert!(stations.iter().all(|station| station.range == 30e3));
    }

    // ANCHOR: test_needle
    #[test]
    fn the_needle_shows_where_the_line_is() {
        let station = place(0.0, 0.0);
        let course = 0.0;
        let look = |longitude, latitude| {
            let fix = Fix::new(place(longitude, latitude), station);
            (fix.deviation(course).to_degrees(), fix.leg(course))
        };
        let near = |(angle, leg): (f64, _), other: f64, other_leg| {
            assert!((angle - other).abs() < 0.01, "{angle} is not {other}");
            assert_eq!(leg, other_leg);
        };
        // South of the station and left of the line: it is on the right.
        near(look(-0.1, -1.0), 5.71, Some(Leg::To));
        near(look(0.1, -1.0), -5.71, Some(Leg::To));
        // North of the station the course leads away, and the sides are the same.
        near(look(-0.1, 1.0), 5.71, Some(Leg::From));
        near(look(0.1, 1.0), -5.71, Some(Leg::From));
        // Beside the station it does neither.
        near(look(-1.0, 0.0), 90.0, None);
    }

    #[test]
    fn the_slope_counts_along_the_runway() {
        let station = place(0.0, 0.0);
        let fix = Fix::new(place(-0.1, -1.0), station);
        let along = 1_f64.to_radians() * EARTH;
        let slope = fix.slope(0.0, along * 4_f64.to_radians().tan());
        assert!((slope.to_degrees() - 4.0).abs() < 1e-3);
    }
    // ANCHOR_END: test_needle
}
