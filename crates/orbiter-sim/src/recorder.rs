//! Records a flight while it happens.
//!
//! Port of: Src/Orbiter/FlightRecorder.cpp, Src/Orbiter/Orbiter.cpp, Src/Orbiter/Vessel.cpp
//!
//! In the original, everything that a recording has to know calls the recorder by itself.
//! Here the recorder looks at every ship after each step and finds out what has changed, so
//! that nobody else has to think of it.

use std::collections::BTreeMap;

use bevy::prelude::*;
use orbiter_core::config::Mistake;
use orbiter_core::constants::DAY;
use orbiter_core::gravity::StateVector;
use orbiter_core::recording::{Event, Pen, Recording, Sight, Style};
use orbiter_core::settings;
use orbiter_core::system::Spin;

use crate::attachments::follow;
use crate::celestials::{Orbits, Rotation, Sky};
use crate::collisions::collide;
use crate::cues::{ARM_PAUSE, Look, Names, arm_event, joints};
use crate::docking::catch;
use crate::engines::parts_with;
use crate::ground::Landed;
use crate::loading::{VesselClass, save_as_film};
use crate::modules;
use crate::pilot::Focus;
use crate::playback::Film;
use crate::session::EndFlight;
use crate::ships::{Course, Ship};
use crate::turning::Attitude;
use crate::vessels::{Tank, Throttle};
use crate::{Clock, SimStep, State, StepPhase};

/// What somebody wants from the recorder and from the player.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Wishes(pub settings::Recorder);

// ANCHOR: recorder
/// The recording that is being made. Without this resource, nobody records.
#[derive(Resource)]
pub struct Recorder {
    /// The world when it began, as a scenario. The program can add its camera.
    pub scenario: String,
    /// What the clock showed then, and the date.
    start: f64,
    date: f64,
    /// Seconds of real time since then.
    real_time: f64,
    /// One for every ship, by its name.
    reels: BTreeMap<String, Reel>,
    /// What happens to nobody in particular.
    events: Vec<(f64, Event)>,
    warp: Option<(f64, f64)>,
    focus: Option<Entity>,
    /// Whether every ship shall write a sample in this step.
    is_due: bool,
}

/// What is known about one ship.
struct Reel {
    /// The ship, as long as it exists.
    ship: Option<Entity>,
    pen: Pen,
    /// How it looked after the last step.
    look: Look,
    /// The joints of its arm after the last step.
    arm: Option<[f64; 6]>,
    /// The last line about them, and its time.
    arm_line: ([f64; 6], f64),
}
// ANCHOR_END: recorder

// ANCHOR: start
/// Begins to record. Returns whether that is possible: nobody can record a recording.
/// C++: `Orbiter::ToggleRecorder`, `FRecorder_Activate`.
pub fn start(world: &mut World) -> Result<bool, Mistake> {
    if world.contains_resource::<Film>() || world.contains_resource::<Recorder>() {
        return Ok(false);
    }
    let scenario = save_as_film(world)?;
    let clock = world.resource::<Clock>();
    let mut recorder = Recorder {
        scenario,
        start: clock.now(),
        date: clock.date(),
        real_time: 0.0,
        reels: BTreeMap::new(),
        events: Vec::new(),
        warp: None,
        focus: world.resource::<Focus>().0,
        is_due: true,
    };
    recorder.look_around(world, clock.now());
    world.insert_resource(recorder);
    Ok(true)
}

/// Ends the recording. What it has can be written into files: the scenario at the
/// beginning, and the flight.
pub fn stop(world: &mut World) -> Option<(String, Recording)> {
    let mut recorder = world.remove_resource::<Recorder>()?;
    // Every ship needs a sample at the end.
    recorder.is_due = true;
    let now = world.resource::<Clock>().now();
    recorder.look_around(world, now);
    let tracks = recorder.reels.into_iter();
    let recording = Recording {
        start: Some(recorder.date),
        tracks: tracks
            .map(|(name, reel)| (name, reel.pen.finish()))
            .collect(),
        events: recorder.events,
    };
    Some((recorder.scenario, recording))
}
// ANCHOR_END: start

impl Recorder {
    /// How long the recording is, in seconds of the simulation.
    pub fn length(&self, clock: &Clock) -> f64 {
        clock.now() - self.start
    }

    // ANCHOR: look_around
    /// Looks at all ships when the clock shows `now`.
    fn look_around(&mut self, world: &World, now: f64) {
        let time = now - self.start;
        let bodies = bodies(world);
        let ships = ships(world);
        for (name, ship) in &ships {
            let style = Style::from(&world.resource::<Wishes>().0);
            let is_new = !self.reels.contains_key(name);
            let reel = self.reels.entry(name.clone()).or_insert_with(|| {
                let arm = joints(world, *ship);
                Reel {
                    ship: None,
                    pen: Pen::new(style),
                    look: Look::of(world, *ship),
                    arm,
                    arm_line: (arm.unwrap_or_default(), time),
                }
            });
            if reel.ship != Some(*ship) {
                reel.ship = Some(*ship);
                // Those that are there at the beginning are in the scenario.
                if time > 0.0 {
                    let class = world.get::<VesselClass>(*ship);
                    let class = class.map_or(name.clone(), |class| class.0.clone());
                    reel.pen.event(time, Event::Born(class));
                }
            }
            reel.note(
                world,
                *ship,
                name,
                &Moment {
                    time,
                    real_time: self.real_time,
                    date: self.date + time / DAY,
                    start: self.start,
                    is_due: self.is_due || is_new,
                    bodies: &bodies,
                },
            );
        }
        for (name, reel) in &mut self.reels {
            let is_there = ships.iter().any(|(other, _)| other == name);
            if !is_there && reel.ship.take().is_some() {
                reel.pen.event(time, Event::Gone);
            }
        }
        self.is_due = false;
    }
    // ANCHOR_END: look_around

    /// What the person at the keyboard has done. C++: `Orbiter::SetWarpFactor`,
    /// `SetFocusObject`.
    fn look_at_pilot(&mut self, world: &World, now: f64) {
        let time = now - self.start;
        let Wishes(wishes) = world.resource();
        let warp = world.resource::<Clock>().wanted_warp();
        if wishes.warp && self.warp.replace(warp) != Some(warp) {
            let (factor, delay) = warp;
            self.events.push((time, Event::Warp(factor, delay)));
        }
        let focus = world.resource::<Focus>().0;
        if focus != self.focus {
            self.focus = focus;
            let name = focus.and_then(|ship| world.get::<Name>(ship));
            if let Some(name) = name.filter(|_| wishes.focus) {
                self.events.push((time, Event::Focus(name.to_string())));
            }
        }
    }
}

/// All ships, in the order of their names.
fn ships(world: &World) -> Vec<(String, Entity)> {
    let ships = world.try_query_filtered::<(&Name, Entity), With<Ship>>();
    let ships = ships.into_iter().flat_map(|mut ships| {
        let ships = ships.iter(world);
        ships
            .map(|(name, ship)| (name.to_string(), ship))
            .collect::<Vec<_>>()
    });
    let mut ships: Vec<_> = ships.collect();
    ships.sort_unstable();
    ships
}

/// The names of all bodies, how they move, and how they turn.
fn bodies(world: &World) -> Vec<(String, StateVector, Spin)> {
    let sky = world.get_resource::<Sky>();
    let bodies = sky.into_iter().flat_map(Sky::entities);
    let bodies = bodies.filter_map(|&body| {
        let Rotation(spin) = *world.get(body)?;
        let state = *world.get::<State>(body)?;
        Some((world.get::<Name>(body)?.to_string(), state.into(), spin))
    });
    bodies.collect()
}

/// What is the same for all ships.
struct Moment<'a> {
    time: f64,
    real_time: f64,
    date: f64,
    start: f64,
    is_due: bool,
    bodies: &'a [(String, StateVector, Spin)],
}

impl Reel {
    // ANCHOR: note
    /// Writes down what is new about a ship. C++: `Vessel::FRecorder_Save`.
    fn note(&mut self, world: &World, ship: Entity, name: &str, moment: &Moment) {
        let look = Look::of(world, ship);
        let names = Names::new(world, ship, name);
        let changes = look.changes(&self.look, names, moment.start);
        self.look = look;
        for event in changes {
            self.pen.event(moment.time, event);
        }
        self.note_arm(joints(world, ship), moment.time);

        let (Some(&State { position, velocity }), Some(&Attitude(turning))) =
            (world.get(ship), world.get(ship))
        else {
            return;
        };
        let center = world.get::<Orbits>(ship).map(|orbits| orbits.0);
        let center = center.and_then(|center| world.get::<Name>(center));
        let course = world.get::<Course>(ship);
        let seen_from = |body: &str| {
            let is_it = |(name, ..): &&(String, StateVector, Spin)| name == body;
            let (_, state, spin) = moment.bodies.iter().find(is_it)?;
            // The ship itself knows this better.
            let own = course.filter(|_| center.is_some_and(|it| it.as_str() == body));
            let state =
                own.map_or(StateVector { position, velocity } - *state, |c| c.0);
            Some((state, *spin))
        };
        let engines = parts_with::<Throttle>(world, ship).into_iter();
        let engines = engines.filter_map(|one| Some(world.get::<Throttle>(one)?.level));
        let tanks = parts_with::<Tank>(world, ship).into_iter();
        let tanks = tanks.filter_map(|tank| {
            let tank = world.get::<Tank>(tank)?;
            Some(tank.contents / tank.capacity.max(f64::MIN_POSITIVE))
        });
        let sight = Sight {
            time: moment.time,
            real_time: moment.real_time,
            date: moment.date,
            body: center.map_or("", Name::as_str),
            seen_from: &seen_from,
            attitude: turning.attitude,
            is_landed: world.get::<Landed>(ship).is_some(),
            engines: &engines.collect::<Vec<_>>(),
            tanks: &tanks.collect::<Vec<_>>(),
        };
        self.pen.note(&sight, moment.is_due);
    }
    // ANCHOR_END: note

    /// Writes a line about an arm every now and then while it moves, and one when it stops.
    fn note_arm(&mut self, now: Option<[f64; 6]>, time: f64) {
        let rests = self.arm == now;
        self.arm = now;
        let Some(now) = now else { return };
        let (last, at) = self.arm_line;
        if now != last && (rests || time - at >= ARM_PAUSE) {
            self.arm_line = (now, time);
            self.pen.event(time, arm_event(now));
        }
    }
}

// ANCHOR: record
/// Looks at the world after every step.
pub(crate) fn record(world: &mut World) {
    world.try_resource_scope(|world, mut recorder: Mut<Recorder>| {
        let clock = world.resource::<Clock>();
        if clock.step() == 0.0 {
            return;
        }
        let now = clock.next();
        recorder.real_time += clock.step() / clock.warp();
        recorder.look_around(world, now);
        recorder.look_at_pilot(world, now);
    });
}

/// Before the world jumps to a date, every ship needs a sample, and another one after it.
/// New: the original forgets jumps in a recording.
pub(crate) fn note_jump(world: &mut World, date: f64) {
    world.try_resource_scope(|world, mut recorder: Mut<Recorder>| {
        let now = world.resource::<Clock>().now();
        recorder.is_due = true;
        recorder.look_around(world, now);
        let there = (date - recorder.date) * DAY;
        let time = now - recorder.start;
        recorder.events.push((time, Event::Jump(there)));
        recorder.is_due = true;
    });
}
// ANCHOR_END: record

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Wishes>()
        .add_systems(
            SimStep,
            record
                .after(StepPhase::Publish)
                .after(catch)
                .after(follow)
                .after(collide)
                .before(modules::Moment::Watch),
        )
        .add_systems(EndFlight, |mut commands: Commands| {
            commands.remove_resource::<Recorder>();
        });
}
