//! Simple sounds that the program makes itself, for people without recordings.
//!
//! New: the original has only recordings.

use std::f64::consts::TAU;

use super::{Sound, Swing};
use crate::dice::Dice;

// ANCHOR: samples
/// So many samples are in a second of these sounds.
pub const RATE: u32 = 22_050;

/// A sound as a list of samples from −1 to 1.
type Samples = Vec<f64>;

/// So many seconds of numbers, each made from its time.
fn over(seconds: f64, wave: impl FnMut(f64) -> f64) -> Samples {
    let count = (seconds * f64::from(RATE)) as u32;
    let times = (0..count).map(|number| f64::from(number) / f64::from(RATE));
    times.map(wave).collect()
}

/// Every pitch at once, like water.
fn hiss(seconds: f64) -> Samples {
    let mut dice = Dice(1);
    over(seconds, |_| 2.0 * dice.roll() - 1.0)
}

/// What is left of a sound below a pitch: each sample goes only a part of the way to
/// the next one.
fn below(pitch: f64, samples: &[f64]) -> Samples {
    let part = 1.0 - (-TAU * pitch / f64::from(RATE)).exp();
    let mut last = 0.0;
    let follow = |&sample: &f64| {
        last += part * (sample - last);
        last
    };
    samples.iter().map(follow).collect()
}

/// What is left of it above a pitch.
fn above(pitch: f64, samples: &[f64]) -> Samples {
    let low = below(pitch, samples);
    samples
        .iter()
        .zip(low)
        .map(|(all, low)| all - low)
        .collect()
}

/// Several tones, with their pitches and their volumes.
fn tones<const N: usize>(seconds: f64, tones: [(f64, f64); N]) -> Samples {
    over(seconds, |time| {
        let tones = tones.iter();
        tones
            .map(|(pitch, volume)| volume * (TAU * pitch * time).sin())
            .sum()
    })
}

/// Two sounds at once.
fn both(one: Samples, other: Samples) -> Samples {
    one.iter()
        .zip(other)
        .map(|(one, other)| one + other)
        .collect()
}

/// A sound that is loud at the beginning and falls to a third within so many seconds.
fn fading(seconds: f64, samples: Samples) -> Samples {
    let time = |number: usize| number as f64 / f64::from(RATE);
    let samples = samples.iter().enumerate();
    samples
        .map(|(number, sample)| sample * (-time(number) / seconds).exp())
        .collect()
}
// ANCHOR_END: samples

// ANCHOR: loop
/// Makes the end of a sound fit to its beginning. The last quarter of a second goes
/// away while it is mixed into the first one.
fn endless(mut samples: Samples) -> Samples {
    let overlap = (RATE / 4) as usize;
    let end = samples.split_off(samples.len() - overlap);
    for (number, (start, end)) in samples.iter_mut().zip(end).enumerate() {
        // These two do not add up to 1, but their squares do. Two parts of a hiss have
        // nothing in common, so it is their energies that add up.
        let (new, old) = (TAU / 4.0 * number as f64 / overlap as f64).sin_cos();
        *start = *start * new + end * old;
    }
    samples
}

/// Gives a sound the loudness that it shall have: the root of its mean square.
fn as_loud_as(loudness: f64, samples: Samples) -> Vec<f32> {
    let mean = samples.iter().map(|it| it * it).sum::<f64>() / samples.len() as f64;
    let factor = loudness / mean.sqrt();
    let louder = samples.iter().map(|sample| sample * factor);
    louder.map(|it| it.clamp(-1.0, 1.0) as f32).collect()
}
// ANCHOR_END: loop

// ANCHOR: homemade
/// A sound without a recording, or `None` for a voice. The loudness of each is about
/// that of the recording.
pub fn homemade(sound: Sound) -> Option<Vec<f32>> {
    use Sound::*;
    // A rocket is a hiss without its high tones: the nearer, the more thunder.
    let rocket = || both(below(90.0, &hiss(4.0)), below(9.0, &hiss(4.0)));
    let (samples, loudness) = match sound {
        MainEngines | RetroEngines | HoverEngines => (endless(rocket()), 0.4),
        Ramjets => {
            let whine = tones(4.0, [(610.0, 0.03), (1230.0, 0.02)]);
            (endless(both(below(300.0, &hiss(4.0)), whine)), 0.2)
        }
        SmallThrusters => (endless(above(500.0, &hiss(2.0))), 0.06),
        Wind => (endless(below(400.0, &below(400.0, &hiss(6.0)))), 0.11),
        LandedWind => (endless(below(700.0, &hiss(6.0))), 0.012),
        Plasma => (endless(below(120.0, &below(300.0, &hiss(6.0)))), 0.22),
        Fans => {
            let hum = tones(4.0, [(120.0, 0.04), (240.0, 0.02), (356.0, 0.01)]);
            (endless(both(below(800.0, &hiss(4.0)), hum)), 0.02)
        }
        Tires => (endless(below(250.0, &hiss(4.0))), 0.05),
        Brakes => (endless(above(1500.0, &below(3000.0, &hiss(3.0)))), 0.03),
        Door(_, Swing::Moving) => {
            let motor = [(180.0, 0.3), (360.0, 0.2), (541.0, 0.1), (900.0, 0.05)];
            (
                endless(both(tones(3.0, motor), below(900.0, &hiss(3.0)))),
                0.05,
            )
        }
        Door(_, Swing::Open | Swing::Closed) => (thump(0.05, 90.0), 0.2),
        Docking => (thump(0.25, 55.0), 0.2),
        Undocking => (thump(0.12, 75.0), 0.15),
        Valve(_, true) => (fading(0.02, above(400.0, &hiss(0.1))), 0.12),
        Valve(_, false) => (fading(0.02, above(900.0, &hiss(0.1))), 0.08),
        Click(is_on) => {
            let pitch = if is_on { 2400.0 } else { 1700.0 };
            (fading(0.004, tones(0.05, [(pitch, 1.0)])), 0.05)
        }
        AutopilotOn => ([beep(440.0), beep(660.0)].concat(), 0.1),
        AutopilotOff => ([beep(660.0), beep(440.0)].concat(), 0.1),
        Radar => (beep(1000.0), 0.05),
        Chirp => (fading(0.1, above(1200.0, &hiss(0.4))), 0.14),
        Crash => (fading(1.5, below(500.0, &hiss(5.0))), 0.2),
        Crunch => (fading(0.4, below(900.0, &hiss(1.5))), 0.15),
        Boom => (boom(), 0.2),
        _ => return None,
    };
    Some(as_loud_as(loudness, samples))
}

/// Something heavy arrives.
fn thump(seconds: f64, pitch: f64) -> Samples {
    let length = 6.0 * seconds;
    let body = tones(length, [(pitch, 1.0), (1.6 * pitch, 0.4)]);
    fading(seconds, both(body, below(300.0, &hiss(length))))
}

/// A tone without clicks: it comes and goes within a hundredth of a second.
fn beep(pitch: f64) -> Samples {
    const LENGTH: f64 = 0.15;
    let edge = |time: f64| (time.min(LENGTH - time) / 0.01).clamp(0.0, 1.0);
    over(LENGTH, |time| edge(time) * (TAU * pitch * time).sin())
}

/// A sonic boom is a letter N: the pressure jumps up, falls below the normal one while the
/// aircraft passes, and jumps back. A long ship makes two bangs.
fn boom() -> Samples {
    const LENGTH: f64 = 0.12;
    let letter = over(1.5, |time| {
        if time < LENGTH {
            1.0 - 2.0 * time / LENGTH
        } else {
            0.0
        }
    });
    let thunder = below(60.0, &hiss(1.5));
    both(below(2000.0, &letter), fading(0.4, thunder))
}
// ANCHOR_END: homemade

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vessel::Device;

    const LASTING: [Sound; 10] = [
        Sound::MainEngines,
        Sound::Ramjets,
        Sound::SmallThrusters,
        Sound::Wind,
        Sound::LandedWind,
        Sound::Plasma,
        Sound::Fans,
        Sound::Tires,
        Sound::Brakes,
        Sound::Door(Device::Gear, Swing::Moving),
    ];

    fn loudness(samples: &[f32]) -> f32 {
        let sum: f32 = samples.iter().map(|it| it * it).sum();
        (sum / samples.len() as f32).sqrt()
    }

    // ANCHOR: test_seam
    #[test]
    fn nobody_hears_where_a_loop_begins() {
        for sound in LASTING {
            let samples = homemade(sound).expect("a sound");
            // The step from the last sample to the first one is not larger than the others.
            let steps = samples.windows(2).map(|pair| (pair[1] - pair[0]).abs());
            let largest = steps.fold(0.0, f32::max);
            let seam = (samples[0] - samples[samples.len() - 1]).abs();
            assert!(seam <= largest, "{sound:?}: {seam} of {largest}");
            // And the place where two parts are mixed is as loud as the rest.
            let (mixed, rest) = samples.split_at(RATE as usize / 4);
            let ratio = loudness(mixed) / loudness(rest);
            assert!((0.7..1.4).contains(&ratio), "{sound:?}: {ratio}");
        }
    }
    // ANCHOR_END: test_seam

    #[test]
    fn there_is_a_sound_for_everything_except_voices() {
        let once = [
            Sound::Door(Device::Gear, Swing::Open),
            Sound::Docking,
            Sound::Valve(0, true),
            Sound::Click(false),
            Sound::Radar,
            Sound::Crash,
            Sound::Boom,
        ];
        for sound in LASTING.into_iter().chain(once) {
            let samples = homemade(sound).expect("a sound");
            assert!(samples.iter().all(|it| it.abs() <= 1.0), "{sound:?}");
            assert!(loudness(&samples) > 0.005, "{sound:?}");
        }
        for voice in [Sound::Liftoff, Sound::Mach(3), Sound::Chatter] {
            assert_eq!(homemade(voice), None);
        }
    }

    #[test]
    fn a_filter_takes_away_what_it_says() {
        let volume = |samples: Samples| {
            loudness(
                &samples[2000..]
                    .iter()
                    .map(|&it| it as f32)
                    .collect::<Vec<_>>(),
            )
        };
        for (pitch, low, high) in
            [(50.0, 1.0, 0.1), (500.0, 0.7, 0.7), (5000.0, 0.1, 1.0)]
        {
            let tone = tones(1.0, [(pitch, 1.0)]);
            let all = volume(tone.clone());
            let [left, right] = [below(500.0, &tone), above(500.0, &tone)].map(volume);
            assert!((left / all - low).abs() < 0.06, "{pitch}: {}", left / all);
            assert!((right / all - high).abs() < 0.2, "{pitch}: {}", right / all);
        }
    }
}
