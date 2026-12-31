//! The mixer and the loudspeaker.
//!
//! Port of: Sound/XRSound/src/XRSoundEngine.cpp
//! Not ported: irrKlang and miniaudio, the libraries behind the original. We have Kira

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufWriter};
use std::path::Path;
use std::time::Duration;

use bevy::prelude::*;
use kira::backend::Backend;
use kira::effect::compressor::CompressorBuilder;
use kira::sound::FromFileError;
use kira::sound::PlaybackState;
use kira::sound::static_sound::StaticSoundHandle;
use kira::sound::streaming::{StreamingSoundData, StreamingSoundHandle};
use kira::track::{TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Tween};
use orbiter_core::dice::Dice;
use orbiter_core::files::Installation;
use orbiter_core::sound::{Album, Bus, Sound, WavWriter, decibels};
use orbiter_sim::loading::VesselClass;
use orbiter_sim::noises::Recordings;
use orbiter_sim::session::EndFlight;

use super::cabin::Chance;
use super::library::{Answer, Library, Recorded};
use super::tape::Tape;
use super::{Mixer, Play, Score, Tone, Voice};
use crate::globes::Pictures;

// ANCHOR: loudspeaker
/// Where the sound goes.
#[derive(Resource, Default)]
pub enum Loudspeaker {
    /// Nobody has needed it yet.
    #[default]
    Unused,
    /// There is none, or nobody wants to hear anything.
    None,
    /// The one of this computer.
    Computer(Box<Speaker<DefaultBackend>>),
    /// A file.
    File(Box<Recording>),
}

/// Sound on its way into a file.
pub struct Recording {
    speaker: Speaker<Tape>,
    file: WavWriter<BufWriter<File>>,
    /// The part of a sample that is still missing.
    rest: f64,
    /// Whether the computer has no loudspeaker.
    is_alone: bool,
}
// ANCHOR_END: loudspeaker

// ANCHOR: tween
/// A sound that begins or ends at once clicks. So it needs a few milliseconds.
fn within(milliseconds: u64) -> Tween {
    Tween {
        duration: Duration::from_millis(milliseconds),
        ..default()
    }
}

/// A volume in the unit of the mixer.
fn loudness(volume: f64) -> Decibels {
    let silence = f64::from(Decibels::SILENCE.0);
    Decibels(decibels(volume).max(silence) as f32)
}
// ANCHOR_END: tween

/// A sound that plays.
struct Playing {
    handle: Handle,
    tone: Tone,
}

/// Kira has two kinds of sounds.
enum Handle {
    Short(StaticSoundHandle),
    Long(StreamingSoundHandle<FromFileError>),
}

/// Does the same with both of them.
macro_rules! with {
    ($handle:expr, $name:ident => $what:expr) => {
        match $handle {
            Handle::Short($name) => $what,
            Handle::Long($name) => $what,
        }
    };
}

impl Playing {
    fn change(&mut self, tone: Tone) {
        // Whoever sends the same order for every picture never lets the sound arrive.
        if std::mem::replace(&mut self.tone, tone) != tone {
            with!(&mut self.handle, sound => {
                sound.set_volume(loudness(tone.volume), within(30));
                sound.set_playback_rate(tone.pitch, within(30));
            });
        }
    }

    fn pause(&mut self) {
        with!(&mut self.handle, song => song.pause(within(500)));
    }

    fn resume(&mut self) {
        with!(&mut self.handle, song => song.resume(within(500)));
    }

    fn stop(&mut self, milliseconds: u64) {
        with!(&mut self.handle, sound => sound.stop(within(milliseconds)));
    }

    fn state(&self) -> PlaybackState {
        with!(&self.handle, sound => sound.state())
    }
}

/// The mixer, with everything that it plays.
pub struct Speaker<B: Backend> {
    manager: AudioManager<B>,
    /// Every bus with its volume.
    tracks: BTreeMap<Bus, (TrackHandle, f64)>,
    library: Library,
    lasting: BTreeMap<Voice, Playing>,
    once: BTreeMap<Voice, Playing>,
    /// Single sounds whose recordings are not there yet, and for how many seconds.
    late: Vec<(Voice, Tone, f64)>,
    song: Option<Playing>,
    /// So many seconds are left until the next song.
    interval: f64,
    is_paused: bool,
}

// ANCHOR: limiter
/// Several engines together are louder than the loudest sound that a loudspeaker can
/// play. Then it cuts off the tops of the waves, and that sounds ugly. So whatever is
/// louder than a quarter of its limit grows only an eighth as fast. That also leaves
/// room for the voice.
fn limiter() -> CompressorBuilder {
    CompressorBuilder::new()
        .threshold(-12.0)
        .ratio(8.0)
        .attack_duration(Duration::from_millis(5))
        .release_duration(Duration::from_millis(200))
}
// ANCHOR_END: limiter

impl<B: Backend> Speaker<B>
where
    B::Settings: Default,
{
    // ANCHOR: mixer
    /// Opens a loudspeaker and builds the mixer, with a slider for every bus.
    fn new() -> Result<Self, B::Error> {
        let mut manager = AudioManager::new(AudioManagerSettings::default())?;
        let tracks = Bus::ALL.into_iter().filter_map(|bus| {
            let track = match bus {
                Bus::Ships => TrackBuilder::new().with_effect(limiter()),
                _ => TrackBuilder::new(),
            };
            // It fails only if there are more than 128 of them.
            Some((bus, (manager.add_sub_track(track).ok()?, 1.0)))
        });
        Ok(Self {
            tracks: tracks.collect(),
            manager,
            library: Library::default(),
            lasting: BTreeMap::new(),
            once: BTreeMap::new(),
            late: Vec::new(),
            song: None,
            interval: 0.0,
            is_paused: false,
        })
    }

    /// Moves the sliders. C++: `XRSoundConfigFileParser::MasterVolume`.
    fn set_sliders(&mut self, mixer: &Mixer, is_inside: bool) {
        for (&bus, (track, before)) in &mut self.tracks {
            let is_closed = bus == Bus::Cabin && !is_inside;
            let volume = if is_closed {
                0.0
            } else {
                mixer.settings.volume_of(bus)
            };
            if std::mem::replace(before, volume) != volume {
                track.set_volume(loudness(volume), within(50));
            }
        }
        if std::mem::replace(&mut self.is_paused, mixer.is_paused) != mixer.is_paused {
            for (track, _) in self.tracks.values_mut() {
                if mixer.is_paused {
                    track.pause(within(50));
                } else {
                    track.resume(within(50));
                }
            }
        }
    }
    // ANCHOR_END: mixer

    // ANCHOR: play
    /// Plays what is in the score, for a picture that is so many seconds long.
    fn play(&mut self, seconds: f64, score: &Score, mixer: &Mixer, shop: &mut Shop) {
        self.set_sliders(mixer, score.is_inside);
        if mixer.is_paused {
            return;
        }
        // What is no longer in the score stops.
        for (_, mut sound) in self
            .lasting
            .extract_if(.., |voice, _| !score.lasting.contains_key(voice))
        {
            sound.stop(50);
        }
        for (&voice, &tone) in &score.lasting {
            if voice.1 == Sound::Music {
                continue;
            }
            if let Some(sound) = self.lasting.get_mut(&voice) {
                sound.change(tone);
            } else if let Ok(Some(sound)) = self.begin(voice, tone, true, shop) {
                self.lasting.insert(voice, sound);
            }
        }
        self.once
            .retain(|_, sound| sound.state() != PlaybackState::Stopped);
        let late = std::mem::take(&mut self.late);
        let late = late.into_iter().map(|(voice, tone, age)| {
            // What comes much too late is no longer true.
            (voice, tone, age + seconds)
        });
        let now = score.once.iter().map(|&(voice, tone)| (voice, tone, 0.0));
        for (voice, tone, age) in late.chain(now).collect::<Vec<_>>() {
            self.play_once(voice, tone, age, shop);
        }
        let music = (None, Sound::Music);
        self.play_music(seconds, score.lasting.get(&music).copied(), shop);
    }
    // ANCHOR_END: play

    /// Plays something that ends alone. C++: `XRSoundEngine::PlayWav`.
    fn play_once(&mut self, voice: Voice, tone: Tone, age: f64, shop: &mut Shop) {
        /// So late a sound can be, in seconds.
        const LATEST: f64 = 0.5;
        let slot = (voice.0, slot(voice.1));
        if let Some(sound) = self.once.get_mut(&slot) {
            // The same sound does not begin again before it has ended. But whoever says
            // "nine" stops saying "ten".
            if slot == voice && voice.1 != Sound::Radar {
                return;
            }
            sound.stop(5);
        }
        match self.begin(voice, tone, false, shop) {
            Ok(Some(sound)) => {
                self.once.insert(slot, sound);
            }
            Err(IsLate) if age < LATEST => self.late.push((voice, tone, age)),
            _ => {}
        }
    }

    /// One song after the other, and two seconds between them. If nobody wants music
    /// now, the song waits. C++: `MusicDefaultSoundGroupPreStep::clbkPreStep`.
    fn play_music(&mut self, seconds: f64, wanted: Option<Tone>, shop: &mut Shop) {
        const INTERVAL: f64 = 2.0;
        use PlaybackState::*;
        if let Some(song) = &mut self.song {
            match (song.state(), wanted) {
                (Stopped, _) => {
                    self.song = None;
                    self.interval = INTERVAL;
                }
                (Playing | Resuming, None) => song.pause(),
                (Paused | Pausing, Some(_)) => song.resume(),
                _ => {}
            }
        } else if let Some(tone) = wanted {
            self.interval -= seconds;
            if self.interval <= 0.0 {
                let voice = (None, Sound::Music);
                let song = self.begin(voice, tone, false, shop);
                self.song = song.ok().flatten();
            }
        }
    }

    // ANCHOR: begin
    /// Begins to play a sound, if there is a recording of it.
    fn begin(
        &mut self,
        voice: Voice,
        tone: Tone,
        is_endless: bool,
        shop: &mut Shop,
    ) -> Result<Option<Playing>, IsLate> {
        let (ship, sound) = voice;
        let class = ship.and_then(shop.class_of).unwrap_or_default();
        let book = (class, shop.album.book(class));
        let recorded = match self.library.take(shop.orbiter, book, sound, shop.chance) {
            Answer::Here(recorded) => recorded,
            Answer::Later => return Err(IsLate),
            Answer::Never => return Ok(None),
        };
        let Some((track, _)) = self.tracks.get_mut(&sound.bus()) else {
            return Ok(None);
        };
        let volume = loudness(tone.volume);
        let fade = within(if is_endless { 50 } else { 2 });
        // The two kinds have the same methods, but no trait for them.
        let handle = match recorded {
            Recorded::Short(data) => {
                let data = data.volume(volume).playback_rate(tone.pitch);
                let data = data.fade_in_tween(fade);
                let data = if is_endless {
                    data.loop_region(..)
                } else {
                    data
                };
                track.play(data).ok().map(Handle::Short)
            }
            Recorded::Long(path) => {
                let data = StreamingSoundData::from_file(path).ok().map(|data| {
                    let data = data.volume(volume).playback_rate(tone.pitch);
                    let data = data.fade_in_tween(fade);
                    if is_endless {
                        data.loop_region(..)
                    } else {
                        data
                    }
                });
                data.and_then(|data| track.play(data).ok().map(Handle::Long))
            }
        };
        Ok(handle.map(|handle| Playing { handle, tone }))
    }
    // ANCHOR_END: begin

    /// Stops everything. The recordings stay for the next flight.
    fn fall_silent(&mut self) {
        let single = std::mem::take(&mut self.once).into_values();
        let lasting = std::mem::take(&mut self.lasting).into_values();
        for mut sound in single.chain(lasting) {
            sound.stop(100);
        }
        self.late.clear();
        if let Some(mut song) = self.song.take() {
            song.stop(300);
        }
    }
}

/// A recording is still on its way.
struct IsLate;

/// Sounds with the same slot stop each other.
fn slot(sound: Sound) -> Sound {
    match sound {
        Sound::Altitude(_) => Sound::Altitude(0),
        Sound::Distance(_) => Sound::Distance(0),
        Sound::Mach(_) => Sound::Mach(0),
        sound => sound,
    }
}

/// Where the recordings come from.
struct Shop<'a> {
    orbiter: Option<&'a Installation>,
    album: &'a Album,
    /// The class of a ship.
    class_of: &'a dyn Fn(Entity) -> Option<&'a str>,
    chance: &'a mut Dice,
}

impl Recording {
    /// Begins a file.
    fn new(path: &Path, is_alone: bool) -> io::Result<Self> {
        let Ok(mut speaker) = Speaker::<Tape>::new();
        // Here, time passes only when we want it.
        speaker.library.waits = true;
        let file = BufWriter::new(File::create(path)?);
        Ok(Self {
            speaker,
            file: WavWriter::new(file, Tape::RATE)?,
            rest: 0.0,
            is_alone,
        })
    }

    /// Writes so many seconds.
    fn write(&mut self, seconds: f64) -> io::Result<()> {
        let samples = seconds * f64::from(Tape::RATE) + self.rest;
        self.rest = samples.fract();
        let samples = self.speaker.manager.backend_mut().turn(samples as usize);
        self.file.write(&samples)
    }
}

impl Loudspeaker {
    /// Lets all sounds go into a file from now on. The pilot hears nothing of them, because
    /// the computer may need longer for a second of a video than a second.
    pub fn record(&mut self, path: &Path) -> io::Result<()> {
        let is_alone = matches!(self, Self::None);
        *self = Self::File(Box::new(Recording::new(path, is_alone)?));
        Ok(())
    }

    /// Ends the file, if there is one.
    pub fn stop_recording(&mut self) -> io::Result<()> {
        match std::mem::take(self) {
            Self::File(recording) => {
                if recording.is_alone {
                    *self = Self::None;
                }
                recording.file.finish().map(|_| ())
            }
            other => {
                *self = other;
                Ok(())
            }
        }
    }

    /// Opens the loudspeaker of this computer as soon as there is something to play, or
    /// closes it if the pilot does not want to hear anything.
    fn obey(&mut self, is_wanted: bool, score: &Score) {
        let is_empty = score.lasting.is_empty() && score.once.is_empty();
        match self {
            Self::Unused if is_wanted && !is_empty => {
                *self = match Speaker::new() {
                    Ok(speaker) => Self::Computer(Box::new(speaker)),
                    Err(error) => {
                        warn!("there is no sound: {error}");
                        Self::None
                    }
                }
            }
            Self::Computer(_) if !is_wanted => *self = Self::Unused,
            _ => {}
        }
    }
}

/// Plays what there is to hear.
fn play(
    time: Res<Time<Real>>,
    score: Res<Score>,
    mixer: Res<Mixer>,
    recordings: Res<Recordings>,
    pictures: Option<Res<Pictures>>,
    classes: Query<&VesselClass>,
    (mut chance, mut speaker): (ResMut<Chance>, ResMut<Loudspeaker>),
) {
    let class_of = |ship| classes.get(ship).ok().map(|class| &*class.0);
    let mut shop = Shop {
        orbiter: pictures.as_ref().map(|pictures| &pictures.0),
        album: &recordings.0,
        class_of: &class_of,
        chance: &mut chance.0,
    };
    let seconds = mixer.seconds(&time);
    speaker.obey(mixer.settings.enabled, &score);
    match &mut *speaker {
        Loudspeaker::Computer(speaker) => {
            speaker.play(seconds, &score, &mixer, &mut shop);
        }
        // There are no pictures during a pause.
        Loudspeaker::File(recording) if !mixer.is_paused => {
            recording.speaker.play(seconds, &score, &mixer, &mut shop);
            if let Err(error) = recording.write(seconds) {
                error!("the sound cannot be written: {error}");
                *speaker = Loudspeaker::Unused;
            }
        }
        _ => {}
    }
}

/// Reads which recordings the installation has. C++: `XRSoundDLL::clbkSimulationStart`.
fn read_album(pictures: Option<Res<Pictures>>, mut recordings: ResMut<Recordings>) {
    let Some(pictures) = pictures.filter(|pictures| pictures.is_changed()) else {
        return;
    };
    let orbiter = &pictures.0;
    let names = orbiter.names("XRSound", "cfg");
    let classes = names.iter().filter_map(|name| {
        let (name, _) = name.strip_prefix("XRSound-")?.rsplit_once('.')?;
        Some(name)
    });
    let read = |name: &str| Some(orbiter.read(&format!("XRSound/{name}")).ok()?.text);
    recordings.0 = Album::read(classes, read);
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Loudspeaker>()
        .add_systems(First, read_album)
        .add_systems(PostUpdate, play.in_set(Play))
        .add_systems(EndFlight, |mut speaker: ResMut<Loudspeaker>| {
            if let Loudspeaker::Computer(speaker) = &mut *speaker {
                speaker.fall_silent();
            }
        });
}

#[cfg(test)]
mod tests {
    use orbiter_core::sound::Swing;
    use orbiter_core::vessel::Device;

    use super::*;

    /// A mixer whose samples one can count.
    struct Studio {
        speaker: Speaker<Tape>,
        mixer: Mixer,
        score: Score,
    }

    impl Studio {
        fn new() -> Self {
            let Ok(mut speaker) = Speaker::<Tape>::new();
            speaker.library.waits = true;
            Self {
                speaker,
                mixer: Mixer::default(),
                score: Score {
                    is_inside: true,
                    ..default()
                },
            }
        }

        fn lasts(&mut self, sound: Sound, volume: f64) {
            let voice = (None, sound);
            self.score.lasting.insert(voice, Tone::plain(volume));
        }

        /// Plays the score for so many pictures of a fiftieth of a second.
        fn play(&mut self, pictures: usize) -> Vec<f32> {
            let mut samples = Vec::new();
            for _ in 0..pictures {
                let mut shop = Shop {
                    orbiter: None,
                    album: &Album::default(),
                    class_of: &|_| None,
                    chance: &mut Dice(1),
                };
                let Self {
                    speaker,
                    mixer,
                    score,
                } = self;
                speaker.play(0.02, score, mixer, &mut shop);
                score.once.clear();
                samples.extend(speaker.manager.backend_mut().turn(960));
            }
            samples
        }
    }

    /// The root of the mean square.
    fn loud(samples: &[f32]) -> f64 {
        let squares = samples.iter().map(|&sample| f64::from(sample).powi(2));
        (squares.sum::<f64>() / samples.len() as f64).sqrt()
    }

    fn highest(samples: &[f32]) -> f32 {
        samples
            .iter()
            .fold(0.0, |most, sample| most.max(sample.abs()))
    }

    // ANCHOR: test_volume
    #[test]
    fn a_tenth_of_the_volume_is_twenty_decibels_less() {
        let play = |volume| {
            let mut studio = Studio::new();
            studio.lasts(Sound::Wind, volume);
            studio.play(10);
            loud(&studio.play(50))
        };
        let [full, tenth] = [1.0, 0.1].map(play);
        assert!(
            (decibels(tenth / full) + 20.0).abs() < 1.0,
            "{full} {tenth}"
        );
    }
    // ANCHOR_END: test_volume

    // ANCHOR: test_limiter
    #[test]
    fn everything_at_once_does_not_cut_the_waves() {
        let mut studio = Studio::new();
        for engine in [Sound::MainEngines, Sound::HoverEngines, Sound::RetroEngines] {
            studio.lasts(engine, 1.0);
        }
        studio.lasts(Sound::Plasma, 1.0);
        studio.play(50);
        let samples = studio.play(200);
        let cut = samples.iter().filter(|sample| sample.abs() >= 1.0).count();
        assert!(cut * 1000 < samples.len(), "{cut} of {}", samples.len());
        let loudness = loud(&samples);
        assert!((0.2..0.4).contains(&loudness), "{loudness}");
    }
    // ANCHOR_END: test_limiter

    #[test]
    fn a_sound_ends_without_a_click() {
        let mut studio = Studio::new();
        studio.lasts(Sound::Fans, 1.0);
        let before = studio.play(50);
        studio.score.lasting.clear();
        let after = studio.play(50);
        // Between two samples nothing jumps farther than while it plays.
        let jump = |samples: &[f32]| {
            // Left and right take turns.
            let ears = samples.windows(3).map(|three| (three[2] - three[0]).abs());
            ears.fold(0.0, f32::max)
        };
        assert!(jump(&after) <= jump(&before));
        assert_eq!(highest(&after[after.len() / 2..]), 0.0);
        assert!(studio.speaker.lasting.is_empty());
    }

    #[test]
    fn a_door_bangs_only_once_at_a_time() {
        let mut studio = Studio::new();
        let bang = (
            (None, Sound::Door(Device::Gear, Swing::Open)),
            Tone::plain(1.0),
        );
        studio.score.once.push(bang);
        let first = studio.play(1);
        assert!(highest(&first) > 0.01);
        studio.score.once.push(bang);
        studio.play(1);
        assert_eq!(studio.speaker.once.len(), 1);
        studio.play(200);
        assert!(studio.speaker.once.is_empty(), "it is over");
        studio.score.once.push(bang);
        assert!(highest(&studio.play(2)) > 0.01, "and can begin again");
    }

    // ANCHOR: test_silence
    #[test]
    fn it_is_silent_at_the_right_time() {
        let mut studio = Studio::new();
        studio.lasts(Sound::Fans, 1.0);
        let is_silent = |studio: &mut Studio| {
            // The sliders need a moment.
            studio.play(10);
            loud(&studio.play(10)) == 0.0
        };
        assert!(!is_silent(&mut studio));
        // Outside, nobody hears the fans.
        studio.score.is_inside = false;
        assert!(is_silent(&mut studio));
        studio.score.is_inside = true;
        assert!(!is_silent(&mut studio));
        // During a pause, time stands still.
        studio.mixer.is_paused = true;
        assert!(is_silent(&mut studio));
        studio.mixer.is_paused = false;
        assert!(!is_silent(&mut studio));
        // And two sliders are at zero.
        studio.mixer.settings.volume = 0.0;
        assert!(is_silent(&mut studio));
        studio.mixer.settings.volume = 1.0;
        studio.mixer.settings.cabin = 0.0;
        assert!(is_silent(&mut studio));
    }
    // ANCHOR_END: test_silence
}
