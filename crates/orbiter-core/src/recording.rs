//! A recorded flight: where every ship was, how it pointed, and what happened to it.
//!
//! Port of: Src/Orbiter/FlightRecorder.cpp
//!
//! A [`Pen`] decides which moments of a flight are written down, and a [`Leg`] computes
//! what was between them. The files are the business of [`files`], and what happened is an
//! [`Event`].

pub mod events;
pub mod files;

use std::collections::BTreeMap;

use glam::{DQuat, DVec3};

use crate::constants::DAY;
use crate::frames::Place;
use crate::gravity::StateVector;
use crate::settings;
use crate::system::Spin;

pub use events::{Cut, Engine, Event};

// ANCHOR: track
/// The axes in which the samples of a [`Leg`] are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Axes {
    /// Those of the stars. C++: `ECLIPTIC`.
    Stars,
    /// For a place, those of the body, which turn with it. For an attitude, those of the
    /// horizon below the ship. C++: `EQUATORIAL` and `HORIZON`.
    #[default]
    Ground,
}

/// Samples that belong to the same body, each with its time in seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Leg<T> {
    /// The body that the ship orbits, or on which it stands.
    pub body: String,
    /// The axes.
    pub axes: Axes,
    /// The samples, in the order of their times.
    pub samples: Vec<(f64, T)>,
}

/// Everything that is known about one ship. C++: the files `.pos`, `.att` and `.atc`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    /// Where it was and how fast. A velocity in the axes of the ground is the one over the
    /// ground.
    pub path: Vec<Leg<StateVector>>,
    /// How it pointed.
    pub turns: Vec<Leg<DQuat>>,
    /// What happened to it.
    pub events: Vec<(f64, Event)>,
}

/// A recorded flight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recording {
    /// The date at time 0, as a Modified Julian Date, if the files know it.
    pub start: Option<f64>,
    /// The ships, by their names.
    pub tracks: BTreeMap<String, Track>,
    /// What happened to nobody in particular, such as a note on the screen.
    /// C++: the file `system.dat`.
    pub events: Vec<(f64, Event)>,
}
// ANCHOR_END: track

impl Track {
    /// The time of the last place, if there is one.
    pub fn end(&self) -> Option<f64> {
        let (time, _) = self.path.last()?.samples.last()?;
        Some(*time)
    }
}

impl Recording {
    /// The time at which nothing is left to show.
    pub fn end(&self) -> f64 {
        let ends = self.tracks.values().filter_map(Track::end);
        ends.fold(0.0, f64::max)
    }
}

// ANCHOR: around
/// The leg that belongs to a time, as an index: the last one that has begun.
pub fn leg_at<T>(legs: &[Leg<T>], time: f64) -> Option<usize> {
    let has_begun = |leg: &Leg<T>| leg.samples.first().is_some_and(|(t, _)| *t <= time);
    let begun = legs.partition_point(has_begun);
    (!legs.is_empty()).then(|| begun.saturating_sub(1))
}

impl<T: Copy> Leg<T> {
    /// The samples before and after a time. Outside of the leg they are the two at its end.
    fn around(&self, time: f64) -> Option<[(f64, T); 2]> {
        let after = self.samples.partition_point(|(t, _)| *t < time);
        let last = self.samples.len().checked_sub(1)?;
        let after = after.clamp(1.min(last), last);
        Some([self.samples[after.saturating_sub(1)], self.samples[after]])
    }
}
// ANCHOR_END: around

// ANCHOR: between
/// The curve of third degree that leaves one state and arrives at another one after some
/// seconds, at a time between them. Before and after them it goes straight on.
pub fn between(ends: [StateVector; 2], seconds: f64, time: f64) -> StateVector {
    let inside = time.clamp(0.0, seconds);
    let [first, last] = ends;
    let state = if seconds > 0.0 {
        let s = inside / seconds;
        let way = last.position - first.position;
        let [v0, v1] = ends.map(|state| state.velocity * seconds);
        let position = first.position
            + s * (v0 + s * ((3.0 * way - 2.0 * v0 - v1) + s * (v0 + v1 - 2.0 * way)));
        let change = v0
            + s * (2.0 * (3.0 * way - 2.0 * v0 - v1) + s * 3.0 * (v0 + v1 - 2.0 * way));
        StateVector {
            position,
            velocity: change / seconds,
        }
    } else {
        last
    };
    StateVector {
        position: state.position + state.velocity * (time - inside),
        ..state
    }
}
// ANCHOR_END: between

// ANCHOR: ground
/// A state in the axes of the stars, from one in those of a body and over its ground.
pub fn from_ground(state: StateVector, spin: &Spin, date: f64) -> StateVector {
    let ground = spin.velocity_of_ground(state.position);
    let to_stars = spin.attitude_at(date);
    StateVector {
        position: to_stars * state.position,
        velocity: to_stars * (state.velocity + ground),
    }
}

/// The way back.
pub fn over_ground(state: StateVector, spin: &Spin, date: f64) -> StateVector {
    let to_ground = spin.attitude_at(date).inverse();
    let position = to_ground * state.position;
    StateVector {
        position,
        velocity: to_ground * state.velocity - spin.velocity_of_ground(position),
    }
}
// ANCHOR_END: ground

// ANCHOR: state_at
/// Slower than this over the ground, in m/s, a ship stands.
const STANDING: f64 = 0.1;

impl Leg<StateVector> {
    /// Where the ship was at a time, in the axes of the stars and as seen from the body.
    /// The body turns with `spin`, and at time 0 it was `start`.
    /// C++: `Vessel::FRecorder_Play`.
    pub fn state_at(&self, time: f64, start: f64, spin: &Spin) -> Option<StateVector> {
        let ends = self.around(time)?;
        let [(begin, first), (end, last)] = ends;
        let date = |time: f64| start + time / DAY;
        let at = |ends| between(ends, end - begin, time - begin);
        Some(match self.axes {
            Axes::Stars => at([first, last]),
            // DIVERGES: the original computes the curve among the stars here, too. For a
            // ship that stands for a long time, it leads through the ground.
            Axes::Ground if stands(first) && stands(last) => {
                from_ground(at([first, last]), spin, date(time))
            }
            Axes::Ground => {
                at(ends.map(|(time, state)| from_ground(state, spin, date(time))))
            }
        })
    }
}

fn stands(state: StateVector) -> bool {
    state.velocity.length() < STANDING
}
// ANCHOR_END: state_at

// ANCHOR: attitude_at
/// The axes of the horizon below a place, as seen from the stars.
fn horizon(position: DVec3, spin: &Spin, date: f64) -> DQuat {
    let planet = spin.attitude_at(date);
    let place = Place::from(planet.inverse() * position);
    planet * place.horizon().rotation
}

impl Leg<DQuat> {
    /// How the ship pointed at a time when it was at a position, both as seen from the
    /// body and in the axes of the stars.
    pub fn attitude_at(
        &self,
        time: f64,
        start: f64,
        spin: &Spin,
        position: DVec3,
    ) -> Option<DQuat> {
        let [(begin, first), (end, last)] = self.around(time)?;
        let part = if end > begin {
            ((time - begin) / (end - begin)).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let turn = first.slerp(last, part);
        Some(match self.axes {
            Axes::Stars => turn,
            Axes::Ground => horizon(position, spin, start + time / DAY) * turn,
        })
    }
}
// ANCHOR_END: attitude_at

// ANCHOR: sight
/// What a recorder sees of a ship at the end of a step.
pub struct Sight<'a> {
    /// The time since the beginning of the recording, in seconds of the simulation.
    pub time: f64,
    /// The same in seconds of real time, which do not depend on the time warp.
    pub real_time: f64,
    /// The date.
    pub date: f64,
    /// The body that the ship orbits.
    pub body: &'a str,
    /// The state of the ship as seen from a body, and how this body turns.
    pub seen_from: &'a dyn Fn(&str) -> Option<(StateVector, Spin)>,
    /// The attitude, in the axes of the stars.
    pub attitude: DQuat,
    /// Whether it stands on the ground.
    pub is_landed: bool,
    /// How much its engines do, from 0 to 1.
    pub engines: &'a [f64],
    /// How full its tanks are, from 0 to 1.
    pub tanks: &'a [f64],
}
// ANCHOR_END: sight

/// How a recorder writes. C++: `CFG_RECPLAYPRM`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    /// The axes for places. C++: `RecordPosFrame`.
    pub path: Axes,
    /// The axes for attitudes. C++: `RecordAttFrame`.
    pub turns: Axes,
    /// Whether the longest pause between two samples is in real time.
    /// C++: `bSysInterval`.
    pub real_time: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            path: Axes::Ground,
            turns: Axes::Ground,
            real_time: true,
        }
    }
}

impl From<&settings::Recorder> for Style {
    fn from(wishes: &settings::Recorder) -> Self {
        let axes = |is_ground| if is_ground { Axes::Ground } else { Axes::Stars };
        Self {
            path: axes(wishes.over_ground),
            turns: axes(wishes.against_horizon),
            real_time: wishes.real_time,
        }
    }
}

// ANCHOR: pen
/// Writes the track of one ship.
#[derive(Clone, Debug, Default)]
pub struct Pen {
    style: Style,
    track: Track,
    place: Mark,
    turn: Mark,
    engines: Vec<f64>,
    engines_at: f64,
    tanks: Vec<f64>,
    was_landed: Option<bool>,
}

/// When something was written for the last time.
#[derive(Clone, Copy, Debug, Default)]
struct Mark {
    time: f64,
    real_time: f64,
}

impl Mark {
    fn new(sight: &Sight) -> Self {
        Self {
            time: sight.time,
            real_time: sight.real_time,
        }
    }

    /// The seconds since then.
    fn age(&self, sight: &Sight, style: Style) -> f64 {
        if style.real_time {
            sight.real_time - self.real_time
        } else {
            sight.time - self.time
        }
    }
}

impl Pen {
    /// A pen with a style.
    pub fn new(style: Style) -> Self {
        Self {
            style,
            ..Self::default()
        }
    }

    /// Writes down what is new. If a sample `is_due`, everything is written.
    /// C++: `Vessel::FRecorder_Save`.
    pub fn note(&mut self, sight: &Sight, is_due: bool) {
        let has_changed = self.was_landed.replace(sight.is_landed);
        let is_due = is_due || has_changed != Some(sight.is_landed);
        if has_changed == Some(true) && !sight.is_landed {
            self.event(sight.time, Event::TakeOff(sight.body.to_owned()));
        }
        if has_changed == Some(false) && sight.is_landed {
            self.event(sight.time, Event::Landed(sight.body.to_owned()));
        }
        self.note_place(sight, is_due);
        self.note_turn(sight, is_due);
        self.note_engines(sight, is_due);
    }

    /// Writes down that something has happened.
    pub fn event(&mut self, time: f64, event: Event) {
        self.track.events.push((time, event));
    }

    /// What was written.
    pub fn finish(self) -> Track {
        self.track
    }
}
// ANCHOR_END: pen

/// Adds a sample to the last leg, or begins a new one if the body is another.
fn put<T>(legs: &mut Vec<Leg<T>>, body: &str, axes: Axes, sample: (f64, T)) {
    match legs.last_mut().filter(|leg| leg.body == body) {
        Some(leg) => leg.samples.push(sample),
        None => legs.push(Leg {
            body: body.to_owned(),
            axes,
            samples: vec![sample],
        }),
    }
}

/// The body of the last leg, if the ship has left it.
fn left<T>(legs: &[Leg<T>], sight: &Sight) -> Option<String> {
    let last = legs.last()?;
    (last.body != sight.body).then(|| last.body.clone())
}

// ANCHOR: places
impl Pen {
    /// Writes the place, if the ship flies in another direction than at the last time, or
    /// if this was long ago.
    fn note_place(&mut self, sight: &Sight, is_due: bool) {
        /// The longest pause, in seconds. C++: `max_step`.
        const PAUSE: f64 = 2.0;
        /// The cosine of the largest turn of the velocity.
        const STRAIGHT: f64 = 0.995;
        let axes = self.style.path;
        let state = |body: &str| {
            let (state, spin) = (sight.seen_from)(body)?;
            Some(match axes {
                Axes::Stars => state,
                Axes::Ground => over_ground(state, &spin, sight.date),
            })
        };
        // A leg that ends has a last sample, and the next one begins at the same time.
        let old = left(&self.track.path, sight);
        let is_new = old.is_some();
        if let Some(body) = old
            && let Some(state) = state(&body)
        {
            put(&mut self.track.path, &body, axes, (sight.time, state));
        }
        let Some(now) = state(sight.body) else { return };
        let last = self.track.path.last().and_then(|leg| leg.samples.last());
        // DIVERGES: the original asks also a ship that stands, whose direction is noise.
        let has_turned = || {
            let last = last.filter(|(_, last)| !stands(*last) && !stands(now));
            last.is_some_and(|(_, last)| {
                let [now, last] = [now, *last].map(|state| state.velocity.normalize());
                now.dot(last) < STRAIGHT
            })
        };
        let is_late = || self.place.age(sight, self.style) > PAUSE;
        if is_due || is_new || (!sight.is_landed && (is_late() || has_turned())) {
            put(&mut self.track.path, sight.body, axes, (sight.time, now));
            self.place = Mark::new(sight);
        }
    }
}
// ANCHOR_END: places

// ANCHOR: turns
impl Pen {
    /// Writes the attitude, if it is another one.
    fn note_turn(&mut self, sight: &Sight, is_due: bool) {
        /// After so many seconds, small changes count, too. C++: `att_step`.
        const PAUSE: f64 = 1.0;
        /// Differences of two quaternions: half the angle between the attitudes.
        const LARGE: f64 = 1e-2;
        const SMALL: f64 = 1e-3;
        let axes = self.style.turns;
        let turn = |body: &str| {
            Some(match axes {
                Axes::Stars => sight.attitude,
                Axes::Ground => {
                    let (state, spin) = (sight.seen_from)(body)?;
                    let horizon = horizon(state.position, &spin, sight.date);
                    horizon.inverse() * sight.attitude
                }
            })
        };
        let old = left(&self.track.turns, sight);
        let is_new = old.is_some();
        if let Some(body) = old
            && let Some(turn) = turn(&body)
        {
            put(&mut self.track.turns, &body, axes, (sight.time, turn));
        }
        let Some(now) = turn(sight.body) else { return };
        let last = self.track.turns.last().and_then(|leg| leg.samples.last());
        let difference = last.map_or(f64::INFINITY, |(_, last)| {
            // DIVERGES: a quaternion and its negative are the same attitude. The original
            // takes them for a large change.
            (now - *last).length().min((now + *last).length())
        });
        let is_late = self.turn.age(sight, self.style) > PAUSE;
        let limit = if is_late { SMALL } else { LARGE };
        if is_due || is_new || (!sight.is_landed && difference > limit) {
            put(&mut self.track.turns, sight.body, axes, (sight.time, now));
            self.turn = Mark::new(sight);
        }
    }
}
// ANCHOR_END: turns

// ANCHOR: engines
impl Pen {
    /// Writes the engines whose thrust has changed: a large change at once, and a small
    /// one after a while.
    fn note_engines(&mut self, sight: &Sight, is_due: bool) {
        /// A part of a tank that is worth a line.
        const LITTLE: f64 = 1e-3;
        let limit = (0.1 / (sight.time - self.engines_at)).min(0.2);
        let is_due = is_due || self.engines.len() != sight.engines.len();
        self.engines.resize(sight.engines.len(), 0.0);
        let mut changed = Vec::new();
        let levels = self.engines.iter_mut().zip(sight.engines).enumerate();
        for (number, (last, now)) in levels {
            if is_due || (*now - *last).abs() > limit {
                *last = *now;
                changed.push((Engine::Number(number), *now));
            }
        }
        if changed.is_empty() {
            return;
        }
        self.engines_at = sight.time;
        self.event(sight.time, Event::Engines(changed));
        // New: in the original, the tanks are only nearly right when a film ends, because
        // small changes of the engines are not in it.
        let is_less = |(last, now): (&f64, &f64)| (now - last).abs() > LITTLE;
        let has_changed = self.tanks.iter().zip(sight.tanks).any(is_less);
        if (is_due && self.tanks != sight.tanks) || has_changed {
            self.tanks = sight.tanks.to_vec();
            let levels = sight.tanks.iter().copied().enumerate().collect();
            self.event(sight.time, Event::Fuel(levels));
        }
    }
}
// ANCHOR_END: engines

#[cfg(test)]
mod tests {
    use orbiter_golden::{
        Value, assert_close, assert_near, cases, number, numbers, section,
    };

    use super::*;
    use crate::frames::turn;

    const START: f64 = 55_000.5;

    /// The planet of `oracle/recorder.cpp`, which turns about the y axis.
    fn planet() -> Spin {
        let [period, offset] = numbers(&section("recorder", "spin"));
        Spin {
            period,
            offset,
            epoch: START,
            node_date: START,
            ..Spin::default()
        }
    }

    /// A text that the original has written.
    fn text(flight: &Value, name: &str) -> String {
        let lines = cases(&flight[name]).iter();
        let lines = lines.map(|line| line.as_str().expect("a line").to_owned() + "\n");
        lines.collect()
    }

    /// The flight of `fly` in `oracle/recorder.cpp`: the state, the attitude and the
    /// engines of a ship that leaves the ground at `launch`.
    fn fly(time: f64, launch: f64) -> (StateVector, DQuat, [f64; 2]) {
        let engines = [
            match time {
                time if time < launch + 3.0 || time >= 40.0 => 0.0,
                time => ((time - launch) / 20.0).min(1.0),
            },
            (0.5 + 0.003 * (time - launch)).min(1.0),
        ];
        let spin = planet();
        let date = START + time / DAY;
        if time < launch {
            let place = Place {
                longitude: -1.4,
                latitude: 0.5,
                radius: 6.371e6,
            };
            let standing = StateVector {
                position: place.into(),
                velocity: DVec3::ZERO,
            };
            let state = from_ground(standing, &spin, date);
            return (state, spin.attitude_at(date), engines);
        }
        let (radius, tilt) = (6.8e6_f64, 0.9_f64);
        let rate = (3.986e14 / (radius * radius * radius)).sqrt();
        let (sin, cos) = (rate * time).sin_cos();
        let [up, along] = [tilt.sin(), tilt.cos()];
        let state = StateVector {
            position: radius * DVec3::new(cos, sin * up, sin * along),
            velocity: radius * rate * DVec3::new(-sin, cos * up, cos * along),
        };
        let yaw = 0.3 * (time / 20.0).sin() + 0.002 * time;
        let roll = if time < 60.0 { 0.05 * time } else { 3.0 };
        (
            state,
            turn(DVec3::Y * yaw) * turn(-DVec3::Z * roll),
            engines,
        )
    }

    /// The same flight as our recorder writes it.
    fn record(flight: &Value, axes: Axes) -> Track {
        let [launch, warp, steps] =
            ["launch", "warp", "steps"].map(|key| number(&flight[key]));
        let mut pen = Pen::new(Style {
            path: axes,
            turns: axes,
            real_time: warp > 1.0,
        });
        for step in 1..=steps as u32 {
            let real_time = f64::from(step) * 0.125;
            let time = real_time * warp;
            let (state, attitude, engines) = fly(time, launch);
            let sight = Sight {
                time,
                real_time,
                date: START + time / DAY,
                body: "Earth",
                seen_from: &|_| Some((state, planet())),
                attitude,
                is_landed: time < launch,
                engines: &engines,
                tanks: &[],
            };
            pen.note(&sight, f64::from(step) == steps);
        }
        pen.finish()
    }

    /// The angle between two attitudes. The arc cosine of `glam` loses small ones.
    fn angle(one: DQuat, other: DQuat) -> f64 {
        2.0 * (one - other).length().min((one + other).length())
    }

    /// The samples of the only leg after a time.
    fn after<T: Copy>(legs: &[Leg<T>], time: f64) -> Vec<(f64, T)> {
        let [leg] = legs else {
            panic!("{} legs", legs.len())
        };
        let samples = leg.samples.iter().copied();
        samples.filter(|(t, _)| *t >= time).collect()
    }

    // ANCHOR: test_record
    #[test]
    fn it_writes_the_moments_that_the_original_writes() {
        let flights = section("recorder", "flights");
        let axes = [
            ("ground", Axes::Ground),
            ("stars", Axes::Stars),
            ("warp", Axes::Ground),
        ];
        let mut compared = 0;
        for (name, axes) in axes {
            let flight = &flights[name];
            let launch = number(&flight["launch"]);
            let [pos, att, atc] = ["pos", "att", "atc"].map(|end| text(flight, end));
            let (start, golden) = Track::parse(&pos, &att, &atc);
            assert_eq!(start, Some(START));
            let ours = record(flight, axes);

            // While the ship stands, the original writes noise.
            let [golden_path, our_path] =
                [&golden, &ours].map(|track| after(&track.path, launch));
            assert_eq!(golden_path.len(), our_path.len(), "{name}");
            for ((golden_time, golden), (time, state)) in
                golden_path.iter().zip(our_path)
            {
                assert_eq!(*golden_time, time, "{name}");
                assert_near(state.position, golden.position.into(), 1e-3);
                assert_near(state.velocity, golden.velocity.into(), 1e-3);
            }
            let [golden_turns, our_turns] =
                [&golden, &ours].map(|track| after(&track.turns, launch));
            // When the angle of a turn goes through half a circle, the original's
            // quaternion changes its sign, and it writes a sample too many.
            let upright = |turn: DQuat| if turn.w < 0.0 { -turn } else { turn };
            let is_flip = |pair: &[(f64, DQuat)]| {
                upright(pair[0].1).dot(upright(pair[1].1)) < 0.0
            };
            let flip = golden_turns.windows(2).position(is_flip);
            let golden_turns = &golden_turns[..flip.unwrap_or(golden_turns.len())];
            compared += golden_turns.len();
            for ((golden_time, golden), (time, turn)) in
                golden_turns.iter().zip(our_turns)
            {
                assert_eq!(*golden_time, time, "{name}");
                assert!(angle(*golden, turn) < 2e-5, "{name} at {time}");
            }
            let events = |track: Track| -> Vec<_> {
                let events = track.events.into_iter();
                events
                    .map(|(time, event)| format!("{time} {event}"))
                    .collect()
            };
            let [golden, ours] = [golden, ours].map(events);
            assert_eq!(golden.len(), ours.len(), "{name}");
            for (golden, ours) in golden.iter().zip(&ours) {
                let words = |line: &str| -> Vec<String> {
                    line.split([' ', ':']).map(ToOwned::to_owned).collect()
                };
                for (golden, ours) in words(golden).iter().zip(words(ours)) {
                    match (golden.parse::<f64>(), ours.parse::<f64>()) {
                        // The original writes two digits of a level.
                        (Ok(golden), Ok(ours)) => {
                            assert!((golden - ours).abs() < 0.0051, "{golden} {ours}");
                        }
                        _ => assert_eq!(*golden, ours),
                    }
                }
            }
        }
        assert!(compared > 80, "{compared}");
    }
    // ANCHOR_END: test_record

    // ANCHOR: test_play
    #[test]
    fn it_plays_what_the_original_plays() {
        let spin = planet();
        let flights = section("recorder", "flights");
        for name in ["ground", "stars", "warp"] {
            let flight = &flights[name];
            let [pos, att] = ["pos", "att"].map(|end| text(flight, end));
            let (_, track) = Track::parse(&pos, &att, "");
            let ([path], [turns]) = (&track.path[..], &track.turns[..]) else {
                panic!("one leg")
            };
            for case in cases(&flight["play"]) {
                let time = number(&case["t"]);
                let state = path.state_at(time, START, &spin).expect("a state");
                assert_near(state.position, numbers(&case["pos"]), 1e-3);
                assert_near(state.velocity, numbers(&case["vel"]), 1e-5);
                let turn = turns.attitude_at(time, START, &spin, state.position);
                // The original's quaternion is the conjugate of `glam`'s.
                let golden = DQuat::from_array(numbers(&case["q"])).conjugate();
                let angle = angle(turn.expect("an attitude"), golden);
                assert!(angle < 1e-9, "{name} at {time}: {angle}");
            }
        }
    }
    // ANCHOR_END: test_play

    #[test]
    fn a_track_comes_back_from_its_files() {
        let flight = &section("recorder", "flights")["ground"];
        for axes in [Axes::Ground, Axes::Stars] {
            let track = record(flight, axes);
            let [places, turns, events] = track.texts(Some(START));
            let (start, back) = Track::parse(&places, &turns, &events);
            assert_eq!(start, Some(START));
            assert_eq!(back.events.len(), track.events.len());
            for (one, other) in back.path[0].samples.iter().zip(&track.path[0].samples)
            {
                assert_eq!(one.0, other.0);
                assert_near(one.1.position, other.1.position.into(), 1e-6);
                assert_near(one.1.velocity, other.1.velocity.into(), 2e-6);
            }
            for (one, other) in
                back.turns[0].samples.iter().zip(&track.turns[0].samples)
            {
                assert!(one.1.angle_between(other.1) < 1e-7);
            }
        }
    }

    // ANCHOR: test_curve
    #[test]
    fn a_curve_of_third_degree_is_exact_for_itself() {
        let state = |t: f64| StateVector {
            position: DVec3::new(1.0 + 2.0 * t - t * t * t, 3.0 * t * t, 5.0),
            velocity: DVec3::new(2.0 - 3.0 * t * t, 6.0 * t, 0.0),
        };
        for t in [2.0, 2.5, 3.1, 5.0] {
            let curve = between([state(2.0), state(5.0)], 3.0, t - 2.0);
            assert_near(curve.position, state(t).position.into(), 1e-12);
            assert_near(curve.velocity, state(t).velocity.into(), 1e-12);
        }
        // Outside it goes straight on.
        let after = between([state(2.0), state(5.0)], 3.0, 4.0);
        let end = state(5.0);
        assert_near(after.position, (end.position + end.velocity).into(), 1e-12);
    }
    // ANCHOR_END: test_curve

    #[test]
    fn a_ship_that_leaves_a_body_is_seen_from_both() {
        let mut pen = Pen::new(Style::default());
        let far = |x| StateVector {
            position: DVec3::X * x,
            velocity: DVec3::Z * 1e3,
        };
        for (time, body) in
            [(0.0, "Earth"), (1.0, "Earth"), (1.5, "Moon"), (4.0, "Moon")]
        {
            let sight = Sight {
                time,
                real_time: time,
                date: START,
                body,
                seen_from: &|body| {
                    let distance = if body == "Moon" { 5e7 } else { 3e8 };
                    Some((far(distance), Spin::default()))
                },
                attitude: DQuat::IDENTITY,
                is_landed: false,
                engines: &[],
                tanks: &[],
            };
            pen.note(&sight, false);
        }
        let track = pen.finish();
        let legs = track.path.iter().map(|leg| {
            let times: Vec<_> = leg.samples.iter().map(|(time, _)| *time).collect();
            (leg.body.as_str(), times)
        });
        let legs: Vec<_> = legs.collect();
        assert_eq!(legs, [("Earth", vec![0.0, 1.5]), ("Moon", vec![1.5, 4.0])]);
        assert_eq!(
            [0.0, 1.4, 1.5, 9.0].map(|t| leg_at(&track.path, t)),
            [Some(0), Some(0), Some(1), Some(1)]
        );
        assert_eq!(track.end(), Some(4.0));
        assert_close(track.path[0].samples[0].1.position.length(), 3e8, 1e-15);
    }

    #[test]
    fn a_ship_that_stands_is_not_in_the_ground() {
        // Two samples with four hours between them, on the equator of a planet that turns.
        let standing = StateVector {
            position: DVec3::X * 6.371e6,
            velocity: DVec3::ZERO,
        };
        let leg = Leg {
            body: "Earth".to_owned(),
            axes: Axes::Ground,
            samples: vec![(0.0, standing), (14_400.0, standing)],
        };
        let state = leg.state_at(7_200.0, START, &planet()).expect("a state");
        assert_close(state.position.length(), 6.371e6, 1e-14);
    }
}
