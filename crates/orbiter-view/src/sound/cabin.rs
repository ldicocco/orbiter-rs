//! What goes on in the cabin and on the radio. All of this follows the clock on the wall: a
//! song and a voice do not get faster if the simulation does.
//!
//! Port of: Sound/XRSound/src/SoundPreSteps.cpp,
//!   Sound/XRSound/src/DefaultSoundGroupPreSteps.cpp

use std::time::SystemTime;

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use orbiter_core::dice::Dice;
use orbiter_core::sound::{Book, Chatter, Music, Sound, swell};
use orbiter_sim::air::Nearby;
use orbiter_sim::feet::Footing;
use orbiter_sim::ground::Landed;
use orbiter_sim::loading::VesselClass;
use orbiter_sim::noises::{Noises, Recordings};
use orbiter_sim::pilot::Focus;
use orbiter_sim::session::FlightResources;

use super::{Hear, Mixer, SPACE, Score, Tone, hear};
use crate::camera::Observer;

// ANCHOR: chance
/// Chance for everything that has no effect on the simulation: each start of the program is
/// different.
#[derive(Resource)]
pub(super) struct Chance(pub(super) Dice);

impl Default for Chance {
    fn default() -> Self {
        let time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        Self(Dice(time.map_or(0, |time| time.as_nanos() as u64)))
    }
}

impl Chance {
    /// Some time between two others, in seconds.
    fn between(&mut self, [least, most]: [f64; 2]) -> f64 {
        least + (most - least).max(0.0) * self.0.roll()
    }
}
// ANCHOR_END: chance

/// When something happens next, in seconds since the beginning of the flight.
#[derive(Resource, Debug, Default)]
struct Diary {
    now: f64,
    is_welcome: bool,
    ambience: Option<f64>,
    chatter: Option<f64>,
    beep: Option<f64>,
}

/// What matters here of the ship of the pilot.
#[derive(Clone, Copy, Debug, Default)]
struct Own {
    is_in_cabin: bool,
    has_landed: bool,
    is_in_air: bool,
    /// The pressure of the wind, in pascals.
    wind: f64,
    /// In meters.
    altitude: f64,
    /// The distance to the port in the receiver, in meters.
    to_port: Option<f64>,
}

// ANCHOR: diary
impl Diary {
    /// What there is to hear after some seconds of real time: sounds that last, and
    /// those that begin now, with their volumes.
    fn turn(
        &mut self,
        seconds: f64,
        own: &Own,
        book: &Book,
        chance: &mut Chance,
    ) -> [Vec<(Sound, f64)>; 2] {
        self.now += seconds;
        let now = self.now;
        let mut lasting = Vec::new();
        let mut once = Vec::new();
        if own.is_in_cabin {
            lasting.push((Sound::Fans, 1.0));
        }
        let wants_music = match book.music {
            Music::Off => false,
            Music::Space => !own.is_in_air,
            Music::Outside => true,
        };
        // C++: `MusicDefaultSoundGroupPreStep`.
        if wants_music && !own.is_in_cabin && now >= 2.0 {
            lasting.push((Sound::Music, 1.0));
        }
        if now > 1.0 && !std::mem::replace(&mut self.is_welcome, true) {
            once.push((Sound::Greeting, 1.0));
        }

        // C++: `RandomDefaultSoundGroupPreStep`.
        let mut is_time = |next: &mut Option<f64>, pause| {
            let is_time = next.is_some_and(|next| now >= next);
            if is_time || next.is_none() {
                *next = Some(now + chance.between(pause));
            }
            is_time
        };
        if is_time(&mut self.ambience, book.ambience) && own.is_in_cabin {
            once.push((Sound::Ambience, 1.0));
        }
        let pause = pause(&book.chatter, own.altitude);
        if is_time(&mut self.chatter, pause) && may_talk(&book.chatter, own) {
            once.push((Sound::Chatter, book.chatter.volume));
        }

        match own.to_port.filter(|&distance| distance <= RADAR) {
            None => self.beep = None,
            Some(distance) if self.beep.is_none_or(|next| now >= next) => {
                self.beep = Some(now + swell([0.5, 4.0], distance / RADAR));
                if own.is_in_cabin {
                    once.push((Sound::Radar, 0.4));
                }
            }
            Some(_) => {}
        }
        [lasting, once]
    }
}

/// The radar beeps from this distance on, in meters. C++: `maxBeepDistance`.
const RADAR: f64 = 500.0;

/// The time between two calls. Far away from a planet it is longer.
/// C++: `ATCDefaultSoundGroupPreStep::GetMinMaxDelay`.
fn pause(chatter: &Chatter, altitude: f64) -> [f64; 2] {
    let is_far = altitude >= chatter.far;
    let factor = if is_far { chatter.patience } else { 1.0 };
    chatter.pause.map(|seconds| factor * seconds)
}

/// Whether somebody on the ground wants to talk now. C++: `ShouldPlayNow`.
fn may_talk(chatter: &Chatter, own: &Own) -> bool {
    /// Such a wind makes the air glow, in pascals. C++: `VesselXRSoundEngine::InReentry`.
    const ENTRY: f64 = 75e3;
    if own.has_landed {
        chatter.on_ground
    } else if own.wind > ENTRY {
        chatter.in_entry
    } else {
        chatter.in_air || !own.is_in_air
    }
}
// ANCHOR_END: diary

/// What the diary wants to know about a ship.
#[derive(QueryData)]
struct Visited {
    class: Option<&'static VesselClass>,
    nearby: &'static Nearby,
    noises: &'static Noises,
    footing: Option<&'static Footing>,
    landed: Has<Landed>,
}

/// Adds everything to the score that does not come from the simulation.
fn live(
    time: Res<Time<Real>>,
    (mixer, recordings): (Res<Mixer>, Res<Recordings>),
    observer: Res<Observer>,
    focus: Res<Focus>,
    ships: Query<Visited>,
    (mut diary, mut chance): (ResMut<Diary>, ResMut<Chance>),
    mut score: ResMut<Score>,
) {
    let Some((ship, visited)) = focus.0.and_then(|it| Some((it, ships.get(it).ok()?)))
    else {
        return;
    };
    let around = visited.nearby.0;
    let own = Own {
        is_in_cabin: observer.cockpit() == Some(ship),
        has_landed: visited.landed
            || visited.footing.is_some_and(|footing| footing.touches)
                && around.is_some_and(|around| around.speed() < 0.04),
        is_in_air: visited.nearby.pressure() > SPACE,
        wind: around.map_or(0.0, |around| around.stream.dynamic_pressure()),
        altitude: around.map_or(f64::INFINITY, |around| around.altitude),
        to_port: visited.noises.to_port,
    };
    let class = visited.class.map_or("", |class| &class.0);
    let book = recordings.0.book(class);
    let [lasting, once] = diary.turn(mixer.seconds(&time), &own, book, &mut chance);
    let name = |(sound, volume)| {
        // A song goes on if the pilot changes to another ship.
        let ship = (sound != Sound::Music).then_some(ship);
        ((ship, sound), Tone::plain(volume))
    };
    score.lasting.extend(lasting.into_iter().map(name));
    score.once.extend(once.into_iter().map(name));
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Chance>()
        .init_flight_resource::<Diary>()
        .add_systems(
            PostUpdate,
            live.in_set(Hear)
                .after(hear)
                .run_if(|mixer: Res<Mixer>| !mixer.is_paused),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything that begins within some seconds, with the time.
    fn listen(own: Own, book: &Book, seconds: f64) -> Vec<(f64, Sound)> {
        const PICTURE: f64 = 0.02;
        let mut diary = Diary::default();
        let mut chance = Chance(Dice(3));
        let pictures = 0..(seconds / PICTURE) as usize;
        let heard = pictures.flat_map(|_| {
            let [_, once] = diary.turn(PICTURE, &own, book, &mut chance);
            let now = diary.now;
            once.into_iter().map(move |(sound, _)| (now, sound))
        });
        heard.collect()
    }

    fn times(heard: &[(f64, Sound)], wanted: Sound) -> Vec<f64> {
        let heard = heard.iter().filter(|(_, sound)| *sound == wanted);
        heard.map(|&(time, _)| time).collect()
    }

    #[test]
    fn a_cabin_creaks_and_a_radio_talks_at_random() {
        let book = Book::default();
        let cabin = Own {
            is_in_cabin: true,
            ..default()
        };
        let heard = listen(cabin, &book, 3600.0);
        assert_eq!(times(&heard, Sound::Greeting).len(), 1);
        for (sound, [least, most]) in [
            (Sound::Ambience, book.ambience),
            (Sound::Chatter, book.chatter.pause),
        ] {
            let times = times(&heard, sound);
            let pauses = times.windows(2).map(|pair| pair[1] - pair[0]);
            let pauses: Vec<_> = pauses.collect();
            let range = least - 0.03..most + 0.03;
            assert!(pauses.iter().all(|pause| range.contains(pause)));
            // On average they are half way between the two.
            let mean = pauses.iter().sum::<f64>() / pauses.len() as f64;
            assert!((mean / (least + most) - 0.5).abs() < 0.1, "{mean}");
        }
        // In the high orbits nobody calls as often.
        let far = Own {
            altitude: 1e6,
            ..cabin
        };
        let calls = times(&listen(far, &book, 3600.0), Sound::Chatter).len();
        assert!((5..=20).contains(&calls), "{calls}");
    }

    #[test]
    fn a_radar_beeps_faster_when_the_port_is_near() {
        let count = |distance: f64, is_in_cabin| {
            let own = Own {
                is_in_cabin,
                to_port: Some(distance),
                ..default()
            };
            times(&listen(own, &Book::default(), 60.0), Sound::Radar).len()
        };
        // Every 4 seconds, every 2.25, and every half second.
        let counts = [500.0, 250.0, 0.0].map(|distance| count(distance, true));
        assert_eq!(counts[0], 15);
        assert_eq!(counts[1], 27);
        assert!((115..=120).contains(&counts[2]), "{}", counts[2]);
        assert_eq!([count(501.0, true), count(100.0, false)], [0, 0]);
    }

    #[test]
    fn nobody_talks_to_a_ship_that_glows() {
        let chatter = Book::default().chatter;
        let entry = Own {
            wind: 80e3,
            is_in_air: true,
            ..default()
        };
        assert!(!may_talk(&chatter, &entry));
        assert!(may_talk(&chatter, &Own { wind: 0.0, ..entry }));
        assert!(may_talk(&chatter, &Own::default()));
    }
}
