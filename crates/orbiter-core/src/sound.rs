//! What one hears of a ship, how loud it is, and in which file it is recorded.
//!
//! Port of: Sound/XRSound/src/VesselXRSoundEngine.cpp, Sound/XRSound/src/XRSoundEngine.cpp,
//!   Sound/XRSound/src/XRSound.h
//! Not ported: sounds that belong to a program and not to a ship, and those that a ship
//!   brings itself (they need plugins)

mod book;
mod homemade;
mod trail;
mod wav;

pub use book::{Album, Book, Chatter, Music, Record};
pub use homemade::{RATE, homemade};
pub use trail::{Arrival, Puff, Trail};
pub use wav::WavWriter;

use crate::vessel::Device;

// ANCHOR: sound
/// Everything that one can hear. C++: `XRSound::DefaultSoundID`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Sound {
    /// The fans of the cabin.
    Fans,
    /// The wind around a ship that stands on the ground.
    LandedWind,
    /// The main engines.
    MainEngines,
    /// The engines that brake.
    RetroEngines,
    /// The engines that lift.
    HoverEngines,
    /// The engines that breathe air.
    Ramjets,
    /// The small thrusters, as long as they work.
    SmallThrusters,
    /// The air along the hull.
    Wind,
    /// The glowing gas in front of a ship that comes back.
    Plasma,
    /// The wheels on the runway.
    Tires,
    /// The brakes of the wheels.
    Brakes,
    /// A door, a wheel or whatever else a motor moves.
    Door(Device, Swing),
    // ANCHOR_END: sound
    /// The valve of a small thruster opens (`true`) or shuts, for one of six directions.
    Valve(usize, bool),
    /// A switch goes on or off.
    Click(bool),
    /// The voice says "rotation".
    Rotation,
    /// The voice says "translation".
    Translation,
    /// The voice says that the small thrusters are off.
    ThrustersOff,
    /// The voice says "pitch", for the rudders.
    RuddersPitch,
    /// The voice says that all rudders work.
    RuddersOn,
    /// The voice says that no rudder does.
    RuddersOff,
    /// A program begins to steer.
    AutopilotOn,
    /// And it stops.
    AutopilotOff,
    /// The ship falls to pieces.
    Crash,
    /// Metal bends.
    Crunch,
    /// The wheels meet the runway at high speed.
    Chirp,
    /// The voice says that the ship is on the ground.
    Touchdown,
    /// The voice says that the wheels stand still.
    WheelStop,
    /// The voice says that the ship flies.
    Liftoff,
    /// The voice says "100 knots".
    HundredKnots,
    /// The voice warns that the wheels are not out.
    GearIsUp,
    /// The voice allows the pilot to land.
    ClearedToLand,
    /// Two ports catch each other.
    Docking,
    /// The voice says "contact".
    Contact,
    /// Two ports let go.
    Undocking,
    /// The voice says so.
    UndockingConfirmed,
    /// The radar tells how near the port is.
    Radar,
    /// A ship that is faster than its sound has passed.
    Boom,
    /// The voice says that the ship is slower than sound.
    Subsonic,
    /// The voice says an altitude in meters.
    Altitude(u32),
    /// The voice says a distance in meters.
    Distance(u32),
    /// The voice says a Mach number.
    Mach(u32),
    /// The voice welcomes the pilot.
    Greeting,
    /// Things in the cabin that creak and hum.
    Ambience,
    /// People on the ground talk to people in space.
    Chatter,
    /// Music.
    Music,
}

/// What a door does. C++: `AnimationState::StateType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Swing {
    /// It leaves its closed state.
    Opening,
    /// It is completely open.
    Open,
    /// It is on its way.
    Moving,
    /// It leaves its open state.
    Closing,
    /// It is shut.
    Closed,
}

impl Swing {
    /// What a door does whose state, from 0 to 1, was `before` and is `now`. Of a door that
    /// rests there is nothing to hear. C++: `VesselXRSoundEngine::PollAllAnimationStates`.
    pub fn between(before: f64, now: f64) -> Option<Self> {
        match (before, now) {
            _ if before == now => None,
            (0.0, _) => Some(Self::Opening),
            (1.0, _) => Some(Self::Closing),
            (_, 0.0) => Some(Self::Closed),
            (_, 1.0) => Some(Self::Open),
            _ => Some(Self::Moving),
        }
    }
}

// ANCHOR: reach
/// Who can hear a sound. C++: `XRSound::PlaybackType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reach {
    /// Only the people in the cabin. C++: `InternalOnly`.
    Cabin,
    /// The pilot, wherever the camera is. C++: `Radio`.
    Radio,
    /// Everybody, and at up to 125 meters it is as loud as it can be. C++: `BothViewFar`.
    Far,
    /// The same with 50 meters. C++: `BothViewMedium`.
    Medium,
    /// The same with 20 meters. C++: `BothViewClose`.
    Close,
    /// Only people outside. C++: `Wind`.
    Wind,
}

impl Reach {
    /// The distance up to which a sound is as loud as it can be, in meters.
    pub fn full(self) -> Option<f64> {
        match self {
            Self::Far => Some(125.0),
            Self::Medium => Some(50.0),
            Self::Close => Some(20.0),
            Self::Cabin | Self::Radio | Self::Wind => None,
        }
    }
}

impl Sound {
    /// Who can hear it, unless a file says something else about a door.
    pub fn reach(self) -> Reach {
        use Sound::*;
        match self {
            MainEngines | RetroEngines | HoverEngines | Ramjets | Wind | Plasma
            | Crash | Crunch | Boom => Reach::Far,
            SmallThrusters | Chirp => Reach::Medium,
            Tires | Brakes | Door(..) | Valve(..) => Reach::Close,
            Fans | Click(_) | AutopilotOn | AutopilotOff | Docking | Undocking
            | Radar | Ambience => Reach::Cabin,
            LandedWind => Reach::Wind,
            _ => Reach::Radio,
        }
    }
}
// ANCHOR_END: reach

// ANCHOR: bus
/// Sounds that have a slider of their own in the mixer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Bus {
    /// What ships do, whether somebody listens or not.
    Ships,
    /// Everything that can only be heard in the cabin.
    Cabin,
    /// The voice of the computer.
    Voice,
    /// Other people on the radio.
    Radio,
    /// Music.
    Music,
}

impl Bus {
    /// All of them.
    pub const ALL: [Self; 5] = [
        Self::Ships,
        Self::Cabin,
        Self::Voice,
        Self::Radio,
        Self::Music,
    ];
}

impl Sound {
    /// The slider that changes it.
    pub fn bus(self) -> Bus {
        match (self, self.reach()) {
            (Self::Music, _) => Bus::Music,
            (Self::Chatter, _) => Bus::Radio,
            (_, Reach::Cabin) => Bus::Cabin,
            (_, Reach::Radio) => Bus::Voice,
            _ => Bus::Ships,
        }
    }
}
// ANCHOR_END: bus

// ANCHOR: loudness
/// How the loudness falls with the distance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Fading {
    /// With the distance, by six decibels when it doubles.
    // DIVERGES: the original has only the other one.
    #[default]
    Nature,
    /// With the square of the distance, by twelve. C++: `FadeVolumeForDistanceAndPressure`.
    Square,
}

impl Fading {
    /// The part of the full volume that is left at a distance, if the sound is at its
    /// loudest up to `full`. What nobody would notice any more is silence.
    pub fn at(self, distance: f64, full: f64) -> f64 {
        let ratio = (full / distance.max(full)).min(1.0);
        let (volume, least) = match self {
            Self::Nature => (ratio, 0.01),
            Self::Square => (ratio * ratio, 0.04),
        };
        if volume < least { 0.0 } else { volume }
    }

    /// The distance from which on nobody hears anything.
    pub fn end(self, full: f64) -> f64 {
        match self {
            Self::Nature => full / 0.01,
            Self::Square => full / 0.04_f64.sqrt(),
        }
    }
}

/// The part of the volume that the air carries, for its pressure in pascals. From a
/// tenth of the pressure at sea level on, it carries everything.
/// C++: `FadeVolumeForPressure`.
pub fn carried(pressure: f64) -> f64 {
    const AT_SEA_LEVEL: f64 = 101_325.0;
    (pressure / (AT_SEA_LEVEL / 10.0)).clamp(0.0, 1.0)
}

/// The volume of something that has a level from 0 to 1, between those of its lowest
/// and its highest level. C++: `XRSoundEngine::ComputeVariableVolume`.
pub fn swell([low, high]: [f64; 2], level: f64) -> f64 {
    let volume = low + (high - low) * level.clamp(0.0, 1.0);
    if volume < 0.02 { 0.0 } else { volume }
}

/// How loud a sonic boom is at a distance from the ship. Its pressure falls more slowly
/// than that of other sounds, because it leaves the ship as a cone and not as a ball.
pub fn boom(distance: f64) -> f64 {
    /// Up to here it is as loud as it can be, in meters.
    const FULL: f64 = 2000.0;
    (FULL / distance.max(FULL)).powf(0.75)
}

/// A factor of the volume in decibels.
pub fn decibels(volume: f64) -> f64 {
    20.0 * volume.log10()
}
// ANCHOR_END: loudness

// ANCHOR: plasma
/// How much of the noise of a reentry there is, from 0 to 1, for the pressure and the
/// temperature of the air and the speed of the ship. The nose gets hot with the cube of the
/// speed. C++: `VesselXRSoundEngine::GetPlasmaLevel`.
pub fn plasma(pressure: f64, temperature: f64, speed: f64) -> f64 {
    /// Kelvins for a pascal and the cube of a meter per second.
    const HEATING: f64 = 3.1034e-10 * 0.642 / 2.0;
    /// The temperature that the nose of an XR1 survives, in kelvins.
    const LIMIT: f64 = 2840.0 + 273.0;
    // Where there is hardly any air, its temperature means nothing.
    let air = temperature * (pressure / 0.02).clamp(0.1, 1.0);
    let nose = air + pressure * speed.powi(3) * HEATING;
    let [first, last] = [0.387, 0.80].map(|part| LIMIT * part);
    ((nose - first) / (last - first)).clamp(0.0, 1.0)
}
// ANCHOR_END: plasma

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: test_loudness
    #[test]
    fn a_doubled_distance_costs_six_decibels_or_twelve() {
        for (fading, expected) in [(Fading::Nature, -6.02), (Fading::Square, -12.04)] {
            assert_eq!(fading.at(20.0, 125.0), 1.0, "nearer is not louder");
            let cost = decibels(fading.at(500.0, 125.0) / fading.at(250.0, 125.0));
            assert!((cost - expected).abs() < 0.01, "{cost}");
            // It ends where it says that it does.
            let end = fading.end(125.0);
            assert!(fading.at(end * 0.999, 125.0) > 0.0);
            assert_eq!(fading.at(end * 1.001, 125.0), 0.0);
        }
        assert_eq!(Fading::Nature.end(125.0), 12_500.0);
        assert_eq!(Fading::Square.end(125.0), 625.0);
    }
    // ANCHOR_END: test_loudness

    #[test]
    fn without_air_there_is_no_sound() {
        assert_eq!(carried(0.0), 0.0);
        assert_eq!(carried(101_325.0), 1.0);
        // On the ground of Mars the pressure is 0.6 percent of ours.
        assert!((carried(610.0) - 0.06).abs() < 0.001);
    }

    #[test]
    fn a_boom_goes_farther_than_an_engine() {
        assert_eq!(boom(500.0), 1.0);
        // Four and a half decibels less at twice the distance, and not six.
        let cost = decibels(boom(8000.0) / boom(4000.0));
        assert!((cost + 4.52).abs() < 0.01, "{cost}");
        assert!(boom(10e3) > 20.0 * Fading::Nature.at(10e3, 125.0));
    }

    #[test]
    fn a_level_swells_between_its_ends() {
        assert_eq!(swell([0.25, 0.75], 0.5), 0.5);
        assert_eq!(swell([0.2, 1.0], 7.0), 1.0);
        assert_eq!(swell([0.0, 1.0], 0.019), 0.0, "too quiet to play it");
    }

    #[test]
    fn a_door_is_heard_when_it_moves() {
        let states = [0.0, 0.0, 0.1, 0.5, 1.0, 1.0, 0.9, 0.4, 0.0];
        let swings = states
            .windows(2)
            .map(|pair| Swing::between(pair[0], pair[1]));
        use Swing::*;
        let expected = [
            None,
            Some(Opening),
            Some(Moving),
            Some(Open),
            None,
            Some(Closing),
            Some(Moving),
            Some(Closed),
        ];
        assert!(swings.eq(expected));
    }

    #[test]
    fn a_glider_glows_only_when_it_comes_back() {
        // At the ground at Mach 1, and about 50 kilometers high at 6 km/s.
        assert_eq!(plasma(101_325.0, 288.0, 340.0), 0.0);
        let level = plasma(75.0, 245.0, 6000.0);
        assert!((level - 0.509).abs() < 0.001, "{level}");
        assert_eq!(plasma(0.0, 1000.0, 7800.0), 0.0);
    }
}
