//! The radios of ships and of the ground: transponders, the beams of docking ports,
//! beacons, and receivers.
//!
//! Port of: Src/Orbiter/Vessel.cpp, Src/Orbiter/Nav.cpp

use bevy::prelude::*;
use orbiter_core::config::{Item, Mistake};
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::radio::{BEACON_RANGE, Channel, TRANSPONDER_RANGE, strength};
use orbiter_core::scenario::Notes;
use orbiter_core::stations::{Fix, Station};
use orbiter_core::surroundings::Surroundings;

use crate::air::Nearby;
use crate::displays::Cockpit;

// ANCHOR: radios
/// The navigation receivers of a ship, `NAV1` first. C++: `Vessel::nav`.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct Receivers(pub Vec<Channel>);

/// Tells everybody on this channel the name of the ship. C++: `Nav_XPDR`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transponder(pub Channel);

/// The radio beam of a docking port. C++: `Nav_IDS`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Beacon {
    /// Its channel.
    pub channel: Channel,
    /// How far it can be heard, in meters.
    pub range: f64,
}

impl Beacon {
    /// A beam with the usual range.
    pub fn new(channel: Channel) -> Self {
        Self {
            channel,
            range: BEACON_RANGE,
        }
    }
}
// ANCHOR_END: radios

// ANCHOR: stations
/// All transmitters on the ground of a body. C++: `Planet::navlist`.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Stations(pub Vec<Station>);
// ANCHOR_END: stations

// ANCHOR: signal
/// What a receiver hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Signal {
    /// Who sends.
    pub sender: Sender,
    /// How strong it is, from 1 on.
    pub strength: f64,
}

/// Who sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sender {
    /// The transponder of a ship.
    Transponder(Entity),
    /// A docking port.
    Port {
        /// The ship to which it belongs.
        ship: Entity,
        /// The port itself.
        port: Entity,
    },
    /// A station on the ground.
    Station {
        /// The body.
        body: Entity,
        /// The number of the station among all [`Stations`] of the body.
        number: usize,
    },
}

impl Sender {
    /// What the instruments call it. C++: `Nav::IdString`.
    pub fn name(self, cockpit: Cockpit) -> String {
        match self {
            Self::Transponder(ship) => format!("XPDR {}", cockpit.name(ship)),
            Self::Port { ship, port } => {
                let number = cockpit.ports(ship).position(|other| other == port);
                let number = number.map_or(0, |number| number + 1);
                format!("IDS D-{number:02} {}", cockpit.name(ship))
            }
            Self::Station { .. } => {
                let station = self.station(cockpit);
                station.map_or_else(String::new, |station| station.kind.to_string())
            }
        }
    }

    /// The station on the ground, if it is one.
    pub fn station(self, cockpit: Cockpit<'_>) -> Option<&Station> {
        let Self::Station { body, number } = self else {
            return None;
        };
        cockpit.world.get::<Stations>(body)?.0.get(number)
    }
}

impl<'w> Cockpit<'w> {
    /// The channels of the receivers in this cockpit.
    pub fn receivers(&self) -> &'w [Channel] {
        let receivers = self.world.get::<Receivers>(self.ship);
        receivers.map_or(&[], |receivers| &receivers.0)
    }

    /// What the cockpit hears on a channel: the strongest of all transmitters.
    /// C++: `Vessel::UpdateReceiverStatus`.
    // DIVERGES: the original looks for transmitters every few seconds.
    pub fn signal(self, channel: Channel) -> Option<Signal> {
        let ships = self.ships().into_iter();
        let ships = ships.flat_map(|ship| self.heard_from(ship, channel));
        let signals = ships.chain(self.heard_from_below(channel));
        signals
            .filter(|signal| signal.strength >= 1.0)
            .max_by(|one, other| one.strength.total_cmp(&other.strength))
    }

    /// The transmitters of another ship.
    fn heard_from(self, ship: Entity, channel: Channel) -> Vec<Signal> {
        let transponder = self.world.get::<Transponder>(ship);
        let own = transponder
            .filter(|sender| sender.0 == channel)
            .and_then(|_| {
                let away = self.motion(ship, self.ship)?.position;
                Some(Signal {
                    sender: Sender::Transponder(ship),
                    strength: strength(TRANSPONDER_RANGE, away.length()),
                })
            });
        let beams = self.ports(ship).filter_map(|port| {
            let beacon = self.world.get::<Beacon>(port)?;
            let beacon = Some(beacon).filter(|beacon| beacon.channel == channel)?;
            let away = self.port_from_here(port)?.origin;
            Some(Signal {
                sender: Sender::Port { ship, port },
                strength: strength(beacon.range, away.length()),
            })
        });
        own.into_iter().chain(beams).collect()
    }

    /// The transmitters on the body around which the ship flies.
    fn heard_from_below(self, channel: Channel) -> impl Iterator<Item = Signal> {
        let below = self.center(self.ship).and_then(|body| {
            let Stations(stations) = self.world.get(body)?;
            Some((body, DVec3::from(self.nearby()?.place), stations))
        });
        below.into_iter().flat_map(move |(body, here, stations)| {
            let stations = stations.iter().enumerate();
            stations
                .filter(move |(_, station)| station.channel == channel)
                .map(move |(number, station)| Signal {
                    sender: Sender::Station { body, number },
                    strength: strength(
                        station.range,
                        here.distance(station.place.into()),
                    ),
                })
        })
    }

    /// What the ship finds around itself, if it is near a body.
    pub fn nearby(self) -> Option<&'w Surroundings> {
        self.world.get::<Nearby>(self.ship)?.0.as_ref()
    }

    /// The way over the ground to a place.
    pub fn fix(self, there: Place) -> Option<Fix> {
        Some(Fix::new(self.nearby()?.place, there))
    }
}
// ANCHOR_END: signal

// ANCHOR: notes
/// What the notes of a ship say about its radios.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Radios {
    receivers: Vec<Channel>,
    transponder: Option<Channel>,
    /// The number of a port, its channel, and its range in kilometers.
    beacons: Vec<(usize, Channel, Option<f64>)>,
}

impl Radios {
    /// Reads `NAVFREQ`, `XPDR` and `IDS`. C++: `Vessel::ParseScenarioLineEx`.
    pub fn read(notes: &Notes) -> Result<Self, Mistake> {
        let channels = |line: Item| {
            let numbers = line.all_numbers();
            // A channel that does not exist counts as the first one.
            let channel = |number: f64| Channel::new(number as u32).unwrap_or_default();
            Ok(numbers.map(channel).collect::<Vec<_>>())
        };
        let transponder = notes.read("XPDR", channels)?.unwrap_or_default();
        Ok(Self {
            receivers: notes.read("NAVFREQ", channels)?.unwrap_or_default(),
            transponder: transponder.first().copied(),
            beacons: notes.get("IDS").map(beacons).unwrap_or_default(),
        })
    }

    /// Tunes the radios of a ship that is in the world already.
    pub fn tune(&self, world: &mut World, ship: Entity) {
        if let Some(mut receivers) = world.get_mut::<Receivers>(ship) {
            for (receiver, channel) in receivers.0.iter_mut().zip(&self.receivers) {
                *receiver = *channel;
            }
        }
        if let (Some(channel), Some(mut transponder)) =
            (self.transponder, world.get_mut::<Transponder>(ship))
        {
            transponder.0 = channel;
        }
        let ports: Vec<_> = Cockpit { world, ship }.ports(ship).collect();
        for &(number, channel, range) in &self.beacons {
            if let Some(&port) = ports.get(number) {
                let range = range.map_or(BEACON_RANGE, |range| range * 1e3);
                world.entity_mut(port).insert(Beacon { channel, range });
            }
        }
    }

    /// Writes into the notes what has changed. C++: `Vessel::WriteDefault`.
    pub fn write(world: &World, ship: Entity, notes: &mut Notes) {
        let old = Self::read(notes).unwrap_or_default();
        let cockpit = Cockpit { world, ship };
        let receivers = cockpit.receivers();
        if !receivers.is_empty() && old.receivers != receivers {
            let numbers = receivers.iter().map(|channel| channel.number().to_string());
            notes.set("NAVFREQ", numbers.collect::<Vec<_>>().join(" "));
        }
        let transponder = world.get::<Transponder>(ship).map(|sender| sender.0);
        if let Some(channel) = transponder.filter(|_| old.transponder != transponder) {
            notes.set("XPDR", channel.number());
        }
    }
}

/// The pairs in `0:588 10 1:586 10`.
fn beacons(text: &str) -> Vec<(usize, Channel, Option<f64>)> {
    let mut words = text.split_ascii_whitespace().peekable();
    let mut beacons = Vec::new();
    while let Some(word) = words.next() {
        let Some((port, channel)) = word.split_once(':') else {
            continue;
        };
        if let (Ok(port), Some(channel)) =
            (port.parse(), channel.parse().ok().and_then(Channel::new))
        {
            let range = words.next_if(|word| !word.contains(':'));
            beacons.push((port, channel, range.and_then(|range| range.parse().ok())));
        }
    }
    beacons
}
// ANCHOR_END: notes

#[cfg(test)]
mod tests {
    use super::*;
    use orbiter_core::config::Config;

    #[test]
    fn a_line_names_ports_channels_and_ranges() {
        let channel = |number| Channel::new(number).unwrap();
        assert_eq!(
            beacons("0:588 10 1:586 2:584 100"),
            [
                (0, channel(588), Some(10.0)),
                (1, channel(586), None),
                (2, channel(584), Some(100.0))
            ]
        );
        assert_eq!(beacons("0:9999 10 x"), []);
    }

    #[test]
    fn notes_are_read_as_channels() {
        let config = Config::parse("BEGIN_GL\nNAVFREQ 94 524\nXPDR 466\nEND_GL\n");
        let lines = config.list("GL").unwrap().iter();
        let notes: Notes = lines.map(|line| line.entry()).collect();
        let radios = Radios::read(&notes).unwrap();
        let numbers: Vec<_> = radios.receivers.iter().map(|c| c.number()).collect();
        assert_eq!(numbers, [94, 524]);
        assert_eq!(radios.transponder, Channel::new(466));
    }
}
