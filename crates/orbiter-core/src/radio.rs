//! Radio channels, and who can be heard how well.
//!
//! Port of: Src/Orbiter/Nav.cpp, Src/Orbiter/Vessel.cpp
//!
//! The transmitters on the ground are in [`stations`](crate::stations).

use std::fmt;

// ANCHOR: channel
/// A channel of the navigation radios: 0 is 108.00 MHz, and every step is 0.05 MHz.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Channel(u32);

impl Channel {
    /// How many there are. C++: `NAV_RADIO_NSTEP`.
    const COUNT: u32 = 640;
    /// How many of them fill a megahertz.
    const PER_MEGAHERTZ: u32 = 20;

    /// The channel with a number, if there is one.
    pub fn new(number: u32) -> Option<Self> {
        (number < Self::COUNT).then_some(Self(number))
    }

    /// The number of the channel. C++: `GetStep`.
    pub fn number(self) -> u32 {
        self.0
    }

    /// The channel that is nearest to a frequency in megahertz. C++: `Nav::SetFreq`.
    pub fn nearest(frequency: f64) -> Self {
        let number = (frequency - 108.0) * f64::from(Self::PER_MEGAHERTZ);
        // `as` ends at the limits of the type.
        Self((number.round() as u32).min(Self::COUNT - 1))
    }

    /// The frequency, in megahertz.
    pub fn frequency(self) -> f64 {
        108.0 + f64::from(self.0) / f64::from(Self::PER_MEGAHERTZ)
    }

    /// The channel so many steps higher. After the last one comes the first.
    /// C++: `Vessel::IncRadioChannel`.
    pub fn stepped(self, steps: i32) -> Self {
        let number = i64::from(self.0) + i64::from(steps);
        let number = number.rem_euclid(i64::from(Self::COUNT));
        Self(u32::try_from(number).unwrap_or_default())
    }

    /// The channel so many steps higher within the same megahertz, as if there were a
    /// knob for the digits behind the point. C++: `Instrument_Comms::SwitchFreq`.
    pub fn stepped_fine(self, steps: i32) -> Self {
        let whole = self.0 / Self::PER_MEGAHERTZ * Self::PER_MEGAHERTZ;
        let part = i64::from(self.0 - whole) + i64::from(steps);
        let part = part.rem_euclid(i64::from(Self::PER_MEGAHERTZ));
        Self(whole + u32::try_from(part).unwrap_or_default())
    }
}

/// The frequency as the instruments show it.
impl fmt::Display for Channel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2}", self.frequency())
    }
}
// ANCHOR_END: channel

// ANCHOR: strength
/// The range of a transponder, in meters. C++: `Nav_XPDR`.
pub const TRANSPONDER_RANGE: f64 = 1000e3;
/// The range of the radio beam of a port, if nobody says otherwise. C++: `Nav_IDS`.
pub const BEACON_RANGE: f64 = 20e3;
/// The range of the transmitters at landing pads and runways. C++: `Nav_VTOL`, `Nav_ILS`.
pub const GROUND_RANGE: f64 = 30e3;

/// How strong a transmitter is at a distance. From 1 on a receiver hears it.
/// C++: `Nav::FieldStrength`.
// DIVERGES: near the end of the range, between 0.9 and 1.1, the original throws dice.
pub fn strength(range: f64, distance: f64) -> f64 {
    (range / distance.max(1.0)).powi(2)
}

/// How many of the five bars on the screen are full. C++: `Instrument_Comms::UpdateDraw`.
pub fn bars(strength: f64) -> usize {
    (1..5)
        .take_while(|&bars| strength.ln() >= 2.0 * f64::from(bars))
        .count()
        + 1
}
// ANCHOR_END: strength

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_go_around_in_a_circle() {
        let iss = Channel::new(588).unwrap();
        assert_eq!(iss.to_string(), "137.40");
        assert_eq!(Channel::new(640), None);
        let last = Channel::default().stepped(-1);
        assert_eq!(last.to_string(), "139.95");
        assert_eq!(last.stepped(1), Channel::default());
        // The knob for the digits behind the point leaves the others alone.
        assert_eq!(Channel::default().stepped_fine(-1).to_string(), "108.95");
        assert_eq!(iss.stepped_fine(12).to_string(), "137.00");
        assert_eq!(iss.stepped(-20).to_string(), "136.40");
        assert_eq!(Channel::nearest(137.4), iss);
        assert_eq!(Channel::nearest(0.0), Channel::default());
        assert_eq!(Channel::nearest(1e3), last);
    }

    #[test]
    fn a_signal_becomes_weaker_with_the_square_of_the_distance() {
        assert_eq!(strength(BEACON_RANGE, 20e3), 1.0);
        assert_eq!(strength(BEACON_RANGE, 10e3), 4.0);
        // Nobody can come closer than one meter to an antenna.
        assert_eq!(strength(BEACON_RANGE, 0.0), 4e8);
        // One bar more for every e-fold distance.
        let bars = [20e3, 8e3, 7.3e3, 2.7e3, 300.0, 1.0]
            .map(|distance| bars(strength(BEACON_RANGE, distance)));
        assert_eq!(bars, [1, 1, 2, 3, 5, 5]);
    }
}
