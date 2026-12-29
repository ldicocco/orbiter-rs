//! The radios of ships: transponders, the beams of docking ports, and receivers.
//!
//! Port of: Src/Orbiter/Vessel.cpp, Src/Orbiter/Nav.cpp
//! Not ported: the transmitters of surface bases (Volume 3)

use bevy::prelude::*;
use orbiter_core::config::{Item, Mistake};
use orbiter_core::radio::{BEACON_RANGE, Channel, TRANSPONDER_RANGE, strength};
use orbiter_core::scenario::Notes;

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

// ANCHOR: signal
/// What a receiver hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Signal {
    /// The ship that sends.
    pub ship: Entity,
    /// The port that sends, unless it is the transponder of the ship.
    pub port: Option<Entity>,
    /// How strong it is, from 1 on.
    pub strength: f64,
}

impl Signal {
    /// What the instruments call it. C++: `Nav::IdString`.
    pub fn name(&self, cockpit: Cockpit) -> String {
        let ship = cockpit.name(self.ship);
        let is_it = |port| Some(port) == self.port;
        match cockpit.ports(self.ship).position(is_it) {
            Some(number) => format!("IDS D-{:02} {ship}", number + 1),
            None => format!("XPDR {ship}"),
        }
    }
}

impl Cockpit<'_> {
    /// The channels of the receivers in this cockpit.
    pub fn receivers(&self) -> &[Channel] {
        let receivers = self.world.get::<Receivers>(self.ship);
        receivers.map_or(&[], |receivers| &receivers.0)
    }

    /// What the cockpit hears on a channel: the strongest of all transmitters.
    /// C++: `Vessel::UpdateReceiverStatus`.
    // DIVERGES: the original looks for transmitters every few seconds.
    pub fn signal(self, channel: Channel) -> Option<Signal> {
        let signals = self.ships().into_iter().flat_map(|ship| {
            let transponder = self.world.get::<Transponder>(ship);
            let own = transponder
                .filter(|sender| sender.0 == channel)
                .map(|_| (None, TRANSPONDER_RANGE));
            let beams = self.ports(ship).filter_map(|port| {
                let beacon = self.world.get::<Beacon>(port)?;
                (beacon.channel == channel).then_some((Some(port), beacon.range))
            });
            own.into_iter()
                .chain(beams)
                .filter_map(move |(port, range)| {
                    let away = match port {
                        Some(port) => self.port_from_here(port)?.origin,
                        None => self.motion(ship, self.ship)?.position,
                    };
                    let strength = strength(range, away.length());
                    Some(Signal {
                        ship,
                        port,
                        strength,
                    })
                })
        });
        signals
            .filter(|signal| signal.strength >= 1.0)
            .max_by(|one, other| one.strength.total_cmp(&other.strength))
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
