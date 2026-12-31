//! What there is to hear of every ship. The ships do not know that somebody listens.
//!
//! Port of: Sound/XRSound/src/SoundPreSteps.cpp,
//!   Sound/XRSound/src/DefaultSoundGroupPreSteps.cpp, Sound/XRSound/src/AnimationState.h
//! Not ported: what goes on in real time and depends on the camera (the fans, the
//!   radio, the music, the radar), which is in `orbiter-view`; switching off the
//!   autopilots at a high time warp, which has nothing to do with sound

use std::collections::BTreeMap;

use bevy::prelude::*;
use orbiter_core::sound::{Album, Sound, Swing, plasma, swell};
use orbiter_core::vessel::Group;

use crate::air::{Nearby, Rudders};
use crate::animations::{AnimationStates, Switches};
use crate::attachments::follow;
use crate::autopilots::{Autopilot, Program};
use crate::collisions::collide;
use crate::displays::Cockpit;
use crate::docking::{DockedTo, catch};
use crate::engines::parts_with;
use crate::feet::{Brakes, Feet, Footing};
use crate::loading::VesselClass;
use crate::modules::Moment;
use crate::pilot::SmallThrusters;
use crate::playback::{is_playing, tell};
use crate::radio::Sender;
use crate::session::EndFlight;
use crate::ships::Ship;
use crate::vessels::{Throttle, ThrusterGroup};
use crate::{Clock, SimStep, StepPhase};

/// What the files of the original say about the sounds of each class.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Recordings(pub Album);

// ANCHOR: noises
/// What a ship sounds like at the moment: everything that lasts, with its volume at the
/// ship from 0 to 1.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Noises {
    /// The sounds. None of them is there twice.
    pub lasting: Vec<(Sound, f64)>,
    /// The distance to the port to which the pilot has tuned a receiver, in meters.
    pub to_port: Option<f64>,
}

/// Something that happens once, and that one can hear.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Noise {
    /// The ship.
    pub ship: Entity,
    /// What it is.
    pub sound: Sound,
    /// How loud it is at the ship, from 0 to 1.
    pub volume: f64,
}

/// Listens to the ships. It is not a part of [`SimulationPlugin`](crate::SimulationPlugin):
/// without it, everything flies as with it.
pub struct NoisePlugin;

impl Plugin for NoisePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Recordings>()
            .init_resource::<Memory>()
            .add_message::<Noise>()
            .add_systems(
                SimStep,
                listen
                    .after(StepPhase::Publish)
                    .after(catch)
                    .after(follow)
                    .after(collide)
                    .after(tell)
                    .before(Moment::Watch),
            )
            .add_systems(EndFlight, forget);
    }
}
// ANCHOR_END: noises

/// What the listener remembers of each ship.
#[derive(Resource, Default)]
struct Memory(BTreeMap<Entity, Ear>);

/// Forgets all ships: what the listener remembers belongs to another flight, or to a time
/// from which the world has jumped away.
pub(crate) fn forget(world: &mut World) {
    if let Some(mut memory) = world.get_resource_mut::<Memory>() {
        *memory = Memory::default();
    }
}

// ANCHOR: listen
/// Listens to all ships after a step. C++: `XRSoundDLL::clbkPreStep`.
fn listen(world: &mut World, ships: &mut QueryState<Entity, With<Ship>>) {
    if world.resource::<Clock>().step() == 0.0 {
        return;
    }
    world.resource_scope(|world, mut memory: Mut<Memory>| {
        let now = world.resource::<Clock>().next();
        let ships: Vec<_> = ships.iter(world).collect();
        memory.0.retain(|ship, _| ships.contains(ship));
        for ship in ships {
            let sight = Sight::of(world, ship);
            // Of a ship that has just appeared nobody knows what has changed.
            let ear = memory
                .0
                .entry(ship)
                .or_insert_with(|| Ear::new(now, &sight));
            let mut heard = Heard::default();
            ear.listen(now, sight, &mut heard);
            let Heard { noises, happened } = heard;
            let mut noise = world.resource_mut::<Messages<Noise>>();
            noise.write_batch(happened.into_iter().map(|(sound, volume)| Noise {
                ship,
                sound,
                volume,
            }));
            world.entity_mut(ship).insert(noises);
        }
    });
}
// ANCHOR_END: listen

/// What there was to hear in one step.
#[derive(Default)]
struct Heard {
    noises: Noises,
    happened: Vec<(Sound, f64)>,
}

impl Heard {
    /// Something that goes on, if it is not silent.
    fn lasts(&mut self, sound: Sound, volume: f64) {
        if volume > 0.0 {
            self.noises.lasting.push((sound, volume));
        }
    }

    /// Something that happens in this step.
    fn once(&mut self, sound: Sound) {
        self.happened.push((sound, 1.0));
    }
}

// ANCHOR: sight
/// Everything about a ship that matters here, after a step.
#[derive(Clone, Debug, Default)]
struct Sight {
    /// The levels of the engines, by their groups.
    levels: Vec<(Group, f64)>,
    small_thrusters: Option<SmallThrusters>,
    /// The mode of the rudders: 0 for none, 1 for pitch, and more for all.
    rudders: Option<u8>,
    /// Whether a program steers. The one that only stops a rotation does not count.
    is_steered: bool,
    /// How far each device is.
    doors: Vec<(Sound, f64)>,
    touches: bool,
    /// Whether a film moves the ship.
    is_film: bool,
    /// Whether the wheels are down, if there are any.
    wheels: Option<bool>,
    brakes: f64,
    /// The altitude of the wheels above the ground, in meters.
    height: Option<f64>,
    /// The speed through the air, the part of it along the ground, and how fast the
    /// ship goes up, in m/s.
    speed: f64,
    along: f64,
    climb: f64,
    mach: f64,
    /// The pressure and the temperature of the air, and the pressure of the wind.
    pressure: f64,
    temperature: f64,
    wind: f64,
    is_docked: bool,
    to_port: Option<f64>,
    /// Below this altitude somebody says that the wheels are up.
    gear_warning: f64,
}
// ANCHOR_END: sight

/// So far a ship of a film can be above our ground while it stands on its own, in meters.
const UNEVEN: f64 = 3.0;

impl Sight {
    fn of(world: &World, ship: Entity) -> Self {
        let cockpit = Cockpit { world, ship };
        let groups = parts_with::<ThrusterGroup>(world, ship).into_iter();
        let groups = groups.filter_map(|group| world.get::<ThrusterGroup>(group));
        let levels = groups.map(|ThrusterGroup { kind, thrusters }| {
            let throttles = thrusters.iter().filter_map(|&one| world.get(one));
            let sum: f64 = throttles.map(|throttle: &Throttle| throttle.level).sum();
            (*kind, sum / thrusters.len().max(1) as f64)
        });
        let switches = world.get::<Switches>(ship);
        let states = world.get::<AnimationStates>(ship);
        let doors = switches.zip(states).into_iter();
        let doors = doors.flat_map(|(switches, states)| {
            switches.0.iter().filter_map(|switch| {
                let state = states.0.get(switch.animation)?.state;
                Some((Sound::Door(switch.device, Swing::Moving), state))
            })
        });
        let feet = world.get::<Feet>(ship);
        let nearby = world.get::<Nearby>(ship).and_then(|nearby| nearby.0);
        let class = world.get::<VesselClass>(ship);
        let class = class.map_or("", |class| &class.0);
        let climb = nearby.map_or(0.0, |nearby| nearby.velocity.y);
        // C++: `VesselXRSoundEngine::GetGearAdjustedAltitude`.
        let lowest = feet.map_or(0.0, |feet| feet.gear().legs()[1].place.y);
        let height = nearby.map(|nearby| nearby.height() + lowest);
        let footing = world.get::<Footing>(ship);
        let touches = if is_playing(world, ship) {
            // Who recorded the film had another map. Its runway can be meters above or
            // below ours, but a ship on it hardly moves up or down.
            height.is_some_and(|height| height < UNEVEN) && climb.abs() < 1.0
        } else {
            footing.is_some_and(|footing| footing.touches) || height <= Some(0.0)
        };
        let programs = world.get::<Autopilot>(ship);
        let programs = programs.into_iter().flat_map(Autopilot::programs);
        Self {
            levels: levels.collect(),
            small_thrusters: world.get(ship).copied(),
            rudders: world
                .get(ship)
                .map(|rudders: &Rudders| Rudders::mode_of(rudders.listening)),
            is_steered: programs
                .into_iter()
                .any(|program| program != Program::KillRotation),
            doors: doors.collect(),
            touches,
            is_film: is_playing(world, ship),
            wheels: feet.and_then(Feet::wheels),
            brakes: world.get(ship).map_or(0.0, |brakes: &Brakes| {
                brakes.levels().iter().sum::<f64>() / 2.0
            }),
            height: height.map(|height| if touches { 0.0 } else { height }),
            speed: nearby.map_or(0.0, |nearby| nearby.speed()),
            along: nearby.map_or(0.0, |nearby| nearby.velocity.xz().length()),
            climb,
            mach: nearby.map_or(0.0, |nearby| nearby.stream.mach),
            pressure: nearby.map_or(0.0, |nearby| nearby.pressure()),
            temperature: nearby
                .and_then(|nearby| nearby.air)
                .map_or(0.0, |air| air.temperature),
            wind: nearby.map_or(0.0, |nearby| nearby.stream.dynamic_pressure()),
            is_docked: cockpit
                .ports(ship)
                .any(|port| world.get::<DockedTo>(port).is_some()),
            to_port: distance_to_port(cockpit),
            gear_warning: world.resource::<Recordings>().0.book(class).gear_warning,
        }
    }

    /// The level of a group of engines, from 0 to 1.
    fn level(&self, group: Group) -> f64 {
        let mut levels = self.levels.iter();
        levels
            .find(|(other, _)| *other == group)
            .map_or(0.0, |(_, level)| *level)
    }
}

/// The distance from the first port to the nearest one that a receiver hears, in meters.
/// C++: `VesselXRSoundEngine::GetDockingDistance`.
fn distance_to_port(cockpit: Cockpit) -> Option<f64> {
    let own = cockpit.ports(cockpit.ship).next()?;
    let own = cockpit.port_from_here(own)?.origin;
    let channels = cockpit.receivers().iter();
    let ports = channels.filter_map(|&channel| match cockpit.signal(channel)?.sender {
        Sender::Port { port, .. } => {
            Some(cockpit.port_from_here(port)?.origin.distance(own))
        }
        _ => None,
    });
    ports.min_by(f64::total_cmp)
}

/// The listener's memory of one ship.
struct Ear {
    /// When it saw the ship for the first time.
    since: f64,
    before: Sight,
    /// Which of the twelve small thrusters have been heard.
    valves: [bool; 12],
    wheels: Wheels,
    /// Before these times the voice says no altitude and no distance.
    next_altitude: f64,
    next_distance: f64,
    next_warning: f64,
    /// The Mach number after the last step.
    mach: f64,
    /// When the voice confirms that the ship has left a port.
    confirmation: Option<f64>,
}

impl Ear {
    fn new(now: f64, sight: &Sight) -> Self {
        Self {
            since: now,
            before: sight.clone(),
            valves: [false; 12],
            wheels: Wheels::default(),
            next_altitude: now,
            next_distance: now,
            next_warning: now,
            mach: 0.0,
            confirmation: None,
        }
    }

    // ANCHOR: ear
    /// Listens to a ship after a step.
    fn listen(&mut self, now: f64, sight: Sight, heard: &mut Heard) {
        engines(&sight, heard);
        self.small_thrusters(&sight, heard);
        self.switches(&sight, heard);
        self.doors(&sight, heard);
        air(&sight, heard);
        let age = now - self.since;
        self.wheels.listen(age, &sight, &self.before, heard);
        self.altitude(now, &sight, heard);
        self.ports(now, &sight, heard);
        self.mach(&sight, heard);
        heard.noises.to_port = sight.to_port.filter(|_| !sight.is_docked);
        self.before = sight;
    }
    // ANCHOR_END: ear
}

// ANCHOR: engines
/// C++: `EngineDefaultSoundPreStep`, `CustomEnginesDefaultSoundPreStep`.
fn engines(sight: &Sight, heard: &mut Heard) {
    /// The engines, and their volumes at the lowest and the highest level.
    const ENGINES: [(Group, Sound, [f64; 2]); 4] = [
        (Group::Main, Sound::MainEngines, [0.2, 1.0]),
        (Group::Retro, Sound::RetroEngines, [0.1, 0.6]),
        (Group::Hover, Sound::HoverEngines, [0.2, 1.0]),
        (Group::Ramjet, Sound::Ramjets, [0.4, 1.0]),
    ];
    for (group, sound, volumes) in ENGINES {
        let level = sight.level(group);
        if level > 0.0 {
            heard.lasts(sound, swell(volumes, level));
        }
    }
}

/// C++: `FlightWindAndPlasmaSoundPreStep`, `LandedWindDefaultSoundPreStep`.
fn air(sight: &Sight, heard: &mut Heard) {
    /// At this pressure the wind is as loud as it can be, in pascals.
    const FULL: f64 = 40e3;
    let wind = swell([0.0, 1.0], sight.wind / FULL);
    let plasma = plasma(sight.pressure, sight.temperature, sight.speed);
    let plasma = swell([0.0, 1.0], plasma);
    // The wind makes room for the plasma.
    heard.lasts(Sound::Wind, wind.min(1.0 - plasma));
    heard.lasts(Sound::Plasma, plasma);
    if sight.touches && sight.pressure > 0.0 {
        heard.lasts(Sound::LandedWind, 1.0);
    }
}
// ANCHOR_END: engines

impl Ear {
    // ANCHOR: valves
    /// C++: `RCSDefaultSoundPreStep`.
    fn small_thrusters(&mut self, sight: &Sight, heard: &mut Heard) {
        /// Below this level one hears no valve.
        const VALVE: f64 = 0.2;
        /// And below this one, nothing at all.
        const LEAST: f64 = 0.05;
        /// The groups that work against each other, first those that turn the ship.
        /// C++: `VESSEL::GetAttitudeRotLevel`, `VESSEL::GetAttitudeLinLevel`.
        const PAIRS: [[Group; 2]; 6] = [
            [Group::PitchUp, Group::PitchDown],
            [Group::YawLeft, Group::YawRight],
            [Group::BankRight, Group::BankLeft],
            [Group::Right, Group::Left],
            [Group::Up, Group::Down],
            [Group::Forward, Group::Back],
        ];
        let levels = PAIRS.map(|[one, other]| sight.level(one) - sight.level(other));
        let both = levels.iter().flat_map(|&level| [level, -level]);
        for (number, (level, is_open)) in both.zip(&mut self.valves).enumerate() {
            let was_open = std::mem::replace(is_open, level >= VALVE);
            // Turning and moving along an axis have the same sound.
            let direction = number % 6;
            if *is_open && !was_open {
                let volume = swell([VALVE, 1.0], level);
                heard.happened.push((Sound::Valve(direction, true), volume));
            } else if was_open && !*is_open {
                heard.once(Sound::Valve(direction, false));
            }
        }
        let sum: f64 = levels.iter().map(|level| level.abs()).sum();
        if sum > LEAST {
            heard.lasts(Sound::SmallThrusters, swell([VALVE, 1.0], sum));
        }
    }
    // ANCHOR_END: valves

    /// What the pilot switches. C++: `RCSModeDefaultSoundPreStep`,
    /// `AFCtrlModeDefaultSoundPreStep`, `AutopilotOnOffSoundPreStep`.
    fn switches(&mut self, sight: &Sight, heard: &mut Heard) {
        if let Some(mode) = sight.small_thrusters
            && sight.small_thrusters != self.before.small_thrusters
        {
            heard.once(Sound::Click(mode != SmallThrusters::Off));
            heard.once(match mode {
                SmallThrusters::Turn => Sound::Rotation,
                SmallThrusters::Move => Sound::Translation,
                SmallThrusters::Off => Sound::ThrustersOff,
            });
        }
        if let Some(mode) = sight.rudders
            && sight.rudders != self.before.rudders
        {
            heard.once(Sound::Click(mode != 0));
            heard.once(match mode {
                0 => Sound::RuddersOff,
                1 => Sound::RuddersPitch,
                _ => Sound::RuddersOn,
            });
        }
        if sight.is_steered != self.before.is_steered {
            let sound = if sight.is_steered {
                Sound::AutopilotOn
            } else {
                Sound::AutopilotOff
            };
            heard.happened.push((sound, 0.86));
        }
    }

    // ANCHOR: doors
    /// C++: `AnimationSoundPreStep`.
    fn doors(&mut self, sight: &Sight, heard: &mut Heard) {
        for ((door, now), (_, before)) in sight.doors.iter().zip(&self.before.doors) {
            let Sound::Door(device, _) = *door else {
                continue;
            };
            match Swing::between(*before, *now) {
                Some(Swing::Moving) => heard.lasts(*door, 1.0),
                Some(swing) => heard.once(Sound::Door(device, swing)),
                None => {}
            }
        }
    }
    // ANCHOR_END: doors

    // ANCHOR: altitude
    /// C++: `AltitudeCalloutsDefaultSoundGroupPreStep`.
    fn altitude(&mut self, now: f64, sight: &Sight, heard: &mut Heard) {
        /// From here on somebody may land, in meters.
        const CLEARANCE: f64 = 1500.0;
        /// The voice repeats its warning after so many seconds.
        // New: the original says it without a pause.
        const PATIENCE: f64 = 4.0;
        let (Some(height), Some(before)) = (sight.height, self.before.height) else {
            return;
        };
        let climb = if sight.touches { 0.0 } else { sight.climb };
        let is_low = height > 0.0 && height < sight.gear_warning;
        if sight.wheels == Some(false) && is_low && height < before && climb <= -0.25 {
            if now >= self.next_warning {
                self.next_warning = now + PATIENCE;
                heard.once(Sound::GearIsUp);
            }
            return;
        }
        // Over a runway that is not even, a ship that rolls also gets lower.
        if now < self.next_altitude || !self.wheels.flies {
            return;
        }
        let sound = if before > CLEARANCE && height <= CLEARANCE {
            // Nobody allows a crash.
            (climb > -150.0).then_some(Sound::ClearedToLand)
        } else {
            passed(before, height).map(Sound::Altitude)
        };
        if let Some(sound) = sound {
            self.next_altitude = now + 1.0;
            heard.once(sound);
        }
    }
    // ANCHOR_END: altitude

    // ANCHOR: ports
    /// C++: `DockingCalloutsDefaultSoundGroupPreStep`.
    fn ports(&mut self, now: f64, sight: &Sight, heard: &mut Heard) {
        match (self.before.is_docked, sight.is_docked) {
            // DIVERGES: the original is silent if no receiver hears the port.
            (false, true) => {
                heard.once(Sound::Docking);
                heard.once(Sound::Contact);
                return;
            }
            (true, false) => {
                heard.once(Sound::Undocking);
                self.confirmation = Some(now + 0.667);
            }
            (true, true) => return,
            (false, false) => {}
        }
        if self.confirmation.is_some_and(|time| now >= time) {
            self.confirmation = None;
            heard.once(Sound::UndockingConfirmed);
        }
        if let (Some(before), Some(distance)) = (self.before.to_port, sight.to_port)
            && now >= self.next_distance
            && let Some(meters) = passed(before, distance)
        {
            self.next_distance = now + 1.0;
            heard.once(Sound::Distance(meters));
        }
    }
    // ANCHOR_END: ports

    // ANCHOR: mach
    /// C++: `MachCalloutsDefaultSoundGroupPreStep`.
    fn mach(&mut self, sight: &Sight, heard: &mut Heard) {
        /// Below this pressure the temperature of the air means nothing, in pascals.
        const THIN: f64 = 0.02;
        /// Nobody has recorded more.
        const LAST: u32 = 27;
        let now = sight.mach;
        if sight.pressure <= 0.0 {
            // Who comes back into the air slows down.
            self.mach = f64::INFINITY;
            return;
        }
        let before = std::mem::replace(&mut self.mach, now);
        if before <= 0.0 || now <= 0.0 || sight.pressure < THIN {
            return;
        }
        // DIVERGES: in the original there is a bang now, also in the cockpit. But a boom is
        // for others: they hear it when the cone passes, see `orbiter_core::sound::Trail`.
        if before >= 1.0 && now < 1.0 {
            heard.once(Sound::Subsonic);
            return;
        }
        let is_passed = |number: &u32| {
            let mark = f64::from(*number);
            let is_faster = before < mark && now >= mark;
            let is_slower = before > mark && now <= mark;
            is_faster || is_slower && (2..LAST).contains(number)
        };
        if let Some(number) = (1..=LAST).find(is_passed) {
            heard.once(Sound::Mach(number));
        }
    }
    // ANCHOR_END: mach
}

// ANCHOR: passed
/// The mark that something has passed on its way down, if the voice knows its name.
fn passed(before: f64, now: f64) -> Option<u32> {
    /// In meters.
    const MARKS: [u32; 30] = [
        5000, 4000, 3000, 2000, 1000, 900, 800, 700, 600, 500, 400, 300, 200, 100, 75,
        50, 40, 30, 20, 15, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1,
    ];
    let mut marks = MARKS.into_iter();
    marks.find(|&mark| before > f64::from(mark) && now <= f64::from(mark))
}
// ANCHOR_END: passed

// ANCHOR: wheels
/// How a ship meets the ground. C++: `TakeoffAndLandingCalloutsAndCrashPreStep`.
#[derive(Debug, Default)]
struct Wheels {
    /// Whether the ship flies. A jump of less than half a second is none.
    flies: bool,
    /// When it left the ground, if nobody knows yet whether it flies.
    left: Option<f64>,
    /// The greatest height since then, in meters.
    highest: f64,
    /// Whether it has come down and still rolls.
    has_landed: bool,
    /// Whether it is fast enough to be heard on the ground.
    rolls: bool,
}

impl Wheels {
    /// `age` is the time since somebody listens to this ship.
    fn listen(&mut self, age: f64, sight: &Sight, before: &Sight, heard: &mut Heard) {
        /// So long a ship must be above the ground, in seconds.
        const JUMP: f64 = 0.5;
        /// One knot in m/s.
        const KNOT: f64 = 1852.0 / 3600.0;
        /// The speed at which somebody says something, and the tires are at their loudest.
        const HUNDRED: f64 = 100.0 * KNOT;
        /// Slower than this, a ship stands, in m/s.
        const REST: f64 = 0.04;
        /// Slower than this, neither tires nor brakes make a noise, in m/s. They begin at
        /// twice this speed, or they would flicker while a ship stops.
        const CREEP: f64 = 0.5;
        self.highest = self.highest.max(sight.height.unwrap_or_default());
        if !sight.touches {
            if !self.flies {
                let left = *self.left.get_or_insert(age);
                if age - left >= JUMP {
                    self.flies = true;
                    self.highest = 0.0;
                    self.has_landed = false;
                    // A flight can begin in the air.
                    if age > 3.0 {
                        heard.once(Sound::Liftoff);
                    }
                }
            }
            return;
        }
        self.left = None;
        if self.flies && sight.is_film && self.highest < UNEVEN {
            // It climbs slowly and is still near the ground.
            return;
        }
        if self.flies {
            self.touch_down(sight, before, heard);
            return;
        }
        if sight.along < REST {
            if std::mem::take(&mut self.has_landed) && sight.wheels == Some(true) {
                heard.once(Sound::WheelStop);
            }
            return;
        }
        let limit = if self.rolls { CREEP } else { 2.0 * CREEP };
        self.rolls = sight.along >= limit;
        if sight.wheels == Some(true) && self.rolls {
            heard.lasts(Sound::Tires, swell([0.1, 1.0], sight.along / HUNDRED));
        }
        if (sight.along >= HUNDRED) != (before.along >= HUNDRED) {
            heard.once(Sound::HundredKnots);
        }
        // DIVERGES: in the original, brakes also make a noise in the air.
        if sight.brakes > 0.0 && self.rolls {
            heard.lasts(Sound::Brakes, swell([0.1, 1.0], sight.brakes));
        }
    }

    /// The ship was in the air, and touches the ground.
    fn touch_down(&mut self, sight: &Sight, before: &Sight, heard: &mut Heard) {
        /// Sinking so fast kills the crew, or breaks something, in m/s.
        const DEADLY: f64 = 39.0;
        const HARD: f64 = 4.0;
        /// Wheels scream from here on, in m/s.
        const FAST: f64 = 45.0;
        // The ground has already pushed for a step, so the speed before it counts, too.
        let sinks = (-sight.climb).max(-before.climb);
        let was_above = !before.touches;
        if sinks >= HARD {
            if was_above {
                let is_deadly = sinks >= DEADLY;
                heard.once(if is_deadly {
                    Sound::Crash
                } else {
                    Sound::Crunch
                });
            }
            // It still bounces.
            return;
        }
        if sight.wheels == Some(false) {
            heard.once(Sound::Crunch);
        } else {
            if sight.wheels == Some(true) && sight.along >= FAST {
                heard.once(Sound::Chirp);
            }
            heard.once(Sound::Touchdown);
        }
        self.flies = false;
        self.has_landed = true;
    }
}
// ANCHOR_END: wheels

#[cfg(test)]
mod tests {
    use orbiter_core::ships::{delta_glider, shuttle_pb};
    use orbiter_core::vessel::Device;

    use super::*;
    use crate::advance;
    use crate::animations::{Turn, operate};
    use crate::docking::tests::{before, glider};
    use crate::docking::undock_first;
    use crate::engines::put_lever;
    use crate::feet::tests::standing;
    use crate::jump::jump_to;
    use crate::pilot::Lever;
    use bevy::math::DVec3;

    /// Lets time pass and writes down what there was to hear of a ship: with the time, and
    /// for everything that lasts, when it begins and when it ends.
    fn listen_to(app: &mut App, ship: Entity, seconds: f64) -> Vec<(f64, Sound, char)> {
        const STEP: f64 = 0.05;
        let world = app.world_mut();
        let mut heard = Vec::new();
        for _ in 0..(seconds / STEP).round() as usize {
            let lasting = |world: &World| -> Vec<Sound> {
                let noises = world.get::<Noises>(ship).into_iter();
                let lasting = noises.flat_map(|noises| &noises.lasting);
                lasting.map(|&(sound, _)| sound).collect()
            };
            let before = lasting(world);
            advance(world, STEP);
            let now = world.resource::<Clock>().now();
            let after = lasting(world);
            let begins = after.iter().filter(|sound| !before.contains(sound));
            heard.extend(begins.map(|&sound| (now, sound, '+')));
            let ends = before.iter().filter(|sound| !after.contains(sound));
            heard.extend(ends.map(|&sound| (now, sound, '-')));
            let mut noises = world.resource_mut::<Messages<Noise>>();
            let own = noises.drain().filter(|noise| noise.ship == ship);
            heard.extend(own.map(|noise| (now, noise.sound, '!')));
        }
        heard
    }

    fn only_sounds(heard: Vec<(f64, Sound, char)>) -> Vec<(Sound, char)> {
        let sounds = heard.into_iter().map(|(_, sound, kind)| (sound, kind));
        sounds.collect()
    }

    // ANCHOR: test_hop
    #[test]
    fn a_hop_tells_its_story() {
        let (mut app, _, ship) = standing(&delta_glider(false));
        app.add_plugins(NoisePlugin);
        // There is no air on this planet, so that no wind blows around the ship.
        assert_eq!(listen_to(&mut app, ship, 4.0), []);
        put_lever(app.world_mut(), ship, Lever::Hover, None, 1.0);
        let start = only_sounds(listen_to(&mut app, ship, 2.0));
        let hover = Sound::HoverEngines;
        assert_eq!(start, [(hover, '+'), (Sound::Liftoff, '!')]);
        put_lever(app.world_mut(), ship, Lever::Hover, None, 0.0);
        let end = only_sounds(listen_to(&mut app, ship, 30.0));
        assert_eq!(end[0], (hover, '-'));
        // The voice counts the last meters, and then the wheels are on the ground.
        let landing = end
            .iter()
            .position(|&(sound, _)| matches!(sound, Sound::Touchdown | Sound::Crunch));
        let landing = landing.expect("a landing");
        let altitudes: Vec<_> = end[1..landing].iter().collect();
        assert!(!altitudes.is_empty());
        for (sound, _) in altitudes {
            assert!(matches!(sound, Sound::Altitude(1..=15)), "{sound:?}");
        }
    }
    // ANCHOR_END: test_hop

    #[test]
    fn the_voice_goes_on_after_a_jump_back_in_time() {
        let (mut app, _, ship) = standing(&delta_glider(false));
        app.add_plugins(NoisePlugin);
        let hop = |app: &mut App| {
            put_lever(app.world_mut(), ship, Lever::Hover, None, 1.0);
            listen_to(app, ship, 4.0);
            put_lever(app.world_mut(), ship, Lever::Hover, None, 0.0);
            let heard = only_sounds(listen_to(app, ship, 30.0));
            let voice = heard.into_iter().map(|(sound, _)| sound);
            let numbers = voice.filter(|sound| matches!(sound, Sound::Altitude(_)));
            numbers.count()
        };
        assert!(hop(&mut app) > 0);
        let date = app.world().resource::<Clock>().date();
        jump_to(app.world_mut(), date - 1.0);
        assert!(hop(&mut app) > 0);
    }

    #[test]
    fn a_door_begins_moves_and_ends() {
        let (mut app, _, ship) = glider();
        app.add_plugins(NoisePlugin);
        listen_to(&mut app, ship, 0.1);
        for (turn, first, last) in [
            (Turn::Open, Swing::Opening, Swing::Open),
            (Turn::Close, Swing::Closing, Swing::Closed),
        ] {
            operate(app.world_mut(), ship, Device::OuterLock, turn);
            let heard = only_sounds(listen_to(&mut app, ship, 30.0));
            let door = |swing| Sound::Door(Device::OuterLock, swing);
            let expected = [
                (door(first), '!'),
                (door(Swing::Moving), '+'),
                (door(Swing::Moving), '-'),
                (door(last), '!'),
            ];
            assert_eq!(heard, expected);
        }
    }

    // ANCHOR: test_ports
    #[test]
    fn two_ports_catch_each_other_and_let_go() {
        let (mut app, _, station) = glider();
        app.add_plugins(NoisePlugin);
        let [error, velocity] = [1.0, -0.1].map(|z| DVec3::Z * z);
        let ship = before(&mut app, &shuttle_pb(), station, error, velocity);
        let heard = only_sounds(listen_to(&mut app, ship, 12.0));
        assert_eq!(heard, [(Sound::Docking, '!'), (Sound::Contact, '!')]);
        assert!(undock_first(app.world_mut(), ship));
        let heard = listen_to(&mut app, ship, 1.5);
        let [
            (first, Sound::Undocking, _),
            (second, Sound::UndockingConfirmed, _),
        ] = heard[..]
        else {
            panic!("{heard:?}");
        };
        // The voice needs two thirds of a second to notice it.
        assert!((0.65..0.75).contains(&(second - first)), "{first} {second}");
    }
    // ANCHOR_END: test_ports

    /// What the ear hears of a ship that looks so, step by step.
    fn hear(sights: impl IntoIterator<Item = Sight>) -> Vec<Sound> {
        let mut sights = sights.into_iter();
        let mut ear = Ear::new(0.0, &sights.next().expect("a sight"));
        let mut happened = Vec::new();
        for (number, sight) in (1_u32..).zip(sights) {
            let mut heard = Heard::default();
            ear.listen(f64::from(number), sight, &mut heard);
            happened.extend(heard.happened.into_iter().map(|(sound, _)| sound));
        }
        happened
    }

    #[test]
    fn a_warning_comes_only_if_the_wheels_are_up() {
        let fall = |wheels, meters: [f64; 5]| {
            hear(meters.map(|height| Sight {
                height: Some(height),
                climb: -10.0,
                wheels,
                gear_warning: 200.0,
                ..default()
            }))
        };
        let up = fall(Some(false), [220.0, 210.0, 190.0, 180.0, 170.0]);
        assert_eq!(up, [Sound::GearIsUp], "once in four seconds");
        for wheels in [Some(true), None] {
            let down = fall(wheels, [220.0, 210.0, 190.0, 180.0, 95.0]);
            assert_eq!(down, [200, 100].map(Sound::Altitude));
        }
        let high = fall(Some(true), [2200.0, 2100.0, 1900.0, 1400.0, 950.0]);
        let [first, last] = [2000, 1000].map(Sound::Altitude);
        assert_eq!(high, [first, Sound::ClearedToLand, last]);
    }

    #[test]
    fn mach_numbers_are_said_on_the_way_up_and_down() {
        let fly = |numbers: &[f64]| {
            hear(numbers.iter().map(|&mach| Sight {
                mach,
                pressure: 1000.0,
                ..default()
            }))
        };
        let up = fly(&[0.8, 0.9, 1.1, 1.9, 2.1, 2.2]);
        assert_eq!(up, [1, 2].map(Sound::Mach));
        let down = fly(&[3.2, 3.1, 2.9, 2.1, 1.9, 1.1, 0.9]);
        assert_eq!(down, [Sound::Mach(3), Sound::Mach(2), Sound::Subsonic]);
        let hover = fly(&[0.1, 0.0, 0.1, 0.0]);
        assert_eq!(
            hover,
            [],
            "who stands still in the air is not slower than sound again"
        );
    }

    // ANCHOR: test_valves
    #[test]
    fn a_valve_clicks_when_it_opens_and_shuts() {
        let press = |levels: [f64; 4]| {
            hear(levels.map(|level| Sight {
                levels: vec![(Group::YawLeft, level)],
                ..default()
            }))
        };
        // Of the six directions this is the third one: up, down, left …
        let valve = |is_open| Sound::Valve(2, is_open);
        assert_eq!(press([0.0, 1.0, 1.0, 0.0]), [valve(true), valve(false)]);
        assert_eq!(press([0.0, 0.1, 0.1, 0.0]), [], "an autopilot whispers");
    }
    // ANCHOR_END: test_valves

    #[test]
    fn a_hard_landing_is_heard() {
        let land = |climb: f64, speed: f64| {
            let sight = |climb: f64, touches: bool| Sight {
                climb,
                touches,
                along: if touches { speed } else { 50.0 },
                wheels: Some(true),
                ..default()
            };
            hear([
                sight(climb, false),
                sight(climb, false),
                sight(climb, false),
                sight(0.0, true),
                sight(0.0, true),
            ])
        };
        assert_eq!(land(-1.0, 60.0), [Sound::Chirp, Sound::Touchdown]);
        assert_eq!(land(-5.0, 0.0)[0], Sound::Crunch);
        assert_eq!(land(-50.0, 0.0)[0], Sound::Crash);
    }
}
