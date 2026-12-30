// harness: run
//! Answers to the exercises of Volume 4, Chapter 9.

use std::f64::consts::{FRAC_PI_4, TAU};

use orbiter_core::atmosphere::{MARS_2006, US_STANDARD_1976, VENUS_2006};
use orbiter_core::dice::Dice;
use orbiter_core::glam::DVec3;
use orbiter_core::sound::{Fading, carried, decibels};

/// A ship flies past at a part of the speed of sound: by which factor does its pitch fall?
fn fall(mach: f64) -> f64 {
    (1.0 + mach) / (1.0 - mach)
}

fn worlds() {
    println!("1. an engine three kilometers away");
    for (name, layers) in [
        ("Earth", &US_STANDARD_1976),
        ("Mars", &MARS_2006),
        ("Venus", &VENUS_2006),
    ] {
        let pressure = layers.at(0.0).pressure;
        let speed = layers.speed_of_sound(0.0);
        let part = carried(pressure);
        let volume = part * Fading::Nature.at(3000.0, 125.0);
        println!(
            "{name:>8}: {speed:5.1} m/s, after {:4.1} s, {:5.1} dB",
            3000.0 / speed,
            decibels(volume),
        );
    }
}

fn intervals() {
    println!("2. a ship flies past");
    for mach in [0.1, 1.0 / 3.0, 0.5, 0.8] {
        let factor = fall(mach);
        let semitones = 12.0 * factor.log2();
        println!("Mach {mach:.2}: {factor:.2} times, {semitones:4.1} semitones");
    }
}

// ANCHOR: mix
/// The loudness in the middle of a transition between two parts of a sound, compared
/// with the sound itself. Both parts have the volume `share` there.
fn middle(sound: &[f64], share: f64) -> f64 {
    let loudness = |samples: &mut dyn Iterator<Item = f64>| {
        let squares = samples.map(|sample| sample * sample);
        squares.sum::<f64>().sqrt()
    };
    // One part begins a hundred periods of the tone after the other.
    let shift = 5000;
    let count = sound.len() - shift;
    let pairs = sound.iter().zip(&sound[shift..]);
    let mixed = loudness(&mut pairs.map(|(one, other)| share * (one + other)));
    mixed / loudness(&mut sound[..count].iter().copied())
}
// ANCHOR_END: mix

fn transitions() {
    println!("3. in the middle of a transition");
    let mut dice = Dice(1);
    let hiss: Vec<_> = (0..200_000).map(|_| 2.0 * dice.roll() - 1.0).collect();
    let tone = (0..200_000).map(|number| (TAU * f64::from(number) / 50.0).sin());
    let tone: Vec<_> = tone.collect();
    for (name, share) in [("a half", 0.5), ("√½", FRAC_PI_4.sin())] {
        let [hiss, tone] =
            [&hiss, &tone].map(|sound| decibels(middle(sound, share)) + 0.0);
        println!("{name:>8} of each: hiss {hiss:4.1} dB, tone {tone:4.1} dB");
    }
}

// ANCHOR: limit
/// The lowest Mach number whose boom reaches the ground from an altitude.
fn limit(altitude: f64) -> f64 {
    US_STANDARD_1976.speed_of_sound(0.0) / US_STANDARD_1976.speed_of_sound(altitude)
}
// ANCHOR_END: limit

fn booms() {
    println!("4. booms that never arrive");
    for altitude in [3e3, 7.6e3, 11e3, 20e3] {
        let mach = limit(altitude);
        println!("{:5.1} km: up to Mach {mach:.2}", altitude / 1e3);
    }
}

// ANCHOR: ears
/// The volumes for the left and the right ear, if a sound comes along `way`. The energy of
/// both together is always the same.
fn ears(way: DVec3, right: DVec3) -> [f64; 2] {
    let side = way.normalize_or_zero().dot(right);
    let (right, left) = ((side + 1.0) * FRAC_PI_4).sin_cos();
    [left, right]
}
// ANCHOR_END: ears

fn sides() {
    println!("5. two ears");
    for (name, way) in [
        ("left", -DVec3::X),
        ("ahead", DVec3::Z),
        ("half right", DVec3::X + DVec3::Z),
        ("right", DVec3::X),
    ] {
        let [left, right] = ears(way, DVec3::X);
        println!("{name:>12}: {left:.2} and {right:.2}");
    }
}

fn main() {
    worlds();
    intervals();
    transitions();
    booms();
    sides();
}
