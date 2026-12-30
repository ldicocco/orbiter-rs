//! The Space Shuttle as a stack of four ships: who burns, who steers, and who leaves when.
//!
//! Port of: Src/Vessel/Atlantis/Atlantis/Atlantis.cpp,
//!   Src/Vessel/Atlantis/Atlantis/AscentAP.cpp,
//!   Src/Vessel/Atlantis/Atlantis_SRB/Atlantis_SRB.cpp,
//!   Src/Vessel/Atlantis/Atlantis_Tank/Atlantis_Tank.cpp
//! Not ported: the end of a tank that has fallen below the mean radius (it stays where it
//!   comes down)

use std::{fmt, mem};

use bevy::prelude::*;
use orbiter_core::ascent::{self, BOOSTERS_LEAVE, START};
use orbiter_core::config::Mistake;
use orbiter_core::gimbal::{Gimbal, Swing, thrusters};
use orbiter_core::glam::DVec3;
use orbiter_core::scenario::{self, Notes, Whereabouts};
use orbiter_core::ships::atlantis::{
    CHARGE, CLAMP, ENGINES_IN_ORBIT, ENGINES_OF_THE_STACK, MOTOR, NOZZLES,
    NOZZLES_DOWN, PORT_BELOW, PORT_FOR_ORBITER, PORTS_FOR_BOOSTERS,
};
use orbiter_core::vessel::{Device, Group, Role};

use crate::air::{Nearby, Rudders};
use crate::animations::{AnimationStates, Locked, Shape};
use crate::arm::{Arm, push_out};
use crate::ascent::AscentPilot;
use crate::autopilots::TURNS;
use crate::bay::BayPanel;
use crate::displays::Cockpit;
use crate::docking::{Connection, PARTING, undock};
use crate::engines::{Thrust, hold, lever, parts_with};
use crate::pilot::{SmallThrusters, obey};
use crate::playback::Playing;
use crate::pods::Swivel;
use crate::turning::Attitude;
use crate::vessels::{
    Attachment, DockingPort, FedBy, Parts, Tank, Throttle, Thruster, ThrusterGroup,
};
use crate::{Clock, SimStep};

// ANCHOR: stage
// ANCHOR: stages
/// How far the flight of a shuttle is. C++: `Atlantis::status`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stage {
    /// It stands on the pad, and bolts hold it there.
    Pad,
    /// The boosters burn.
    Boosters,
    /// The boosters have left, and the tank is still there.
    Tank,
    /// The orbiter alone.
    #[default]
    Orbit,
    /// The air has it back.
    Entry,
}
// ANCHOR_END: stages

impl Stage {
    /// All of them, in the order of the numbers in a scenario.
    const ALL: [Self; 5] = [
        Self::Pad,
        Self::Boosters,
        Self::Tank,
        Self::Orbit,
        Self::Entry,
    ];

    /// Whether the tank belongs to it.
    pub fn has_tank(self) -> bool {
        self < Self::Orbit
    }

    /// Whether the boosters do.
    pub fn has_boosters(self) -> bool {
        self < Self::Tank
    }
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Pad => "on the pad",
            Self::Boosters => "with boosters",
            Self::Tank => "with its tank",
            Self::Orbit => "in space",
            Self::Entry => "in the air",
        })
    }
}

/// The moments of a flight, in seconds on the [`Clock`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Log {
    /// When it leaves the ground. During the countdown, this moment is ahead.
    /// C++: `AscentAP::t_launch`.
    pub liftoff: Option<f64>,
    /// When the autopilot turned the main engines off. C++: `met_meco`.
    pub cutoff: Option<f64>,
    /// When the small engines began to make the orbit round, and when they were done.
    /// C++: `met_oms_start`, `met_oms_end`.
    pub round: [Option<f64>; 2],
}

/// The orbiter of a shuttle, as long as others fly with it and after that.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Shuttle {
    /// How far the flight is.
    pub stage: Stage,
    /// What has happened.
    pub log: Log,
    /// To where the engines point.
    pub gimbal: Gimbal,
    /// What the hands want: to pitch up, to yaw left and to bank right, from −1 to 1.
    hands: DVec3,
    /// The spin at the last step, and its moment.
    before: Option<(f64, DVec3)>,
}

/// A booster. C++: `Atlantis_SRB`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Booster {
    /// When it was lit.
    pub lit: Option<f64>,
    /// When it left the tank.
    fired: Option<f64>,
    /// To where its nozzle turns after that. C++: `gimbalcmd`.
    goal: Option<DVec3>,
}

/// The tank of a shuttle. C++: `Atlantis_Tank`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShuttleTank;
// ANCHOR_END: stage

impl Shuttle {
    /// Seconds since liftoff, below zero during the countdown.
    pub fn time(&self, now: f64) -> Option<f64> {
        self.log.liftoff.map(|liftoff| now - liftoff)
    }

    /// The stick, during the next step.
    pub(crate) fn hold(&mut self, group: Group, strength: f64) {
        self.hands += strength
            * match group {
                Group::PitchUp => DVec3::X,
                Group::PitchDown => DVec3::NEG_X,
                Group::YawLeft => DVec3::Y,
                Group::YawRight => DVec3::NEG_Y,
                Group::BankRight => DVec3::Z,
                Group::BankLeft => DVec3::NEG_Z,
                _ => DVec3::ZERO,
            };
    }
}

/// Gives a ship the part that it has in a shuttle.
pub(crate) fn cast(ship: &mut EntityWorldMut, role: Option<Role>) {
    ship.remove::<(Shuttle, AscentPilot, Arm, BayPanel)>();
    ship.remove::<(Booster, ShuttleTank, Locked)>();
    match role {
        Some(Role::Orbiter) => {
            let shuttle = Shuttle::default();
            ship.insert((
                shuttle,
                AscentPilot::default(),
                Arm::default(),
                BayPanel::default(),
            ));
        }
        Some(Role::Tank) => {
            ship.insert(ShuttleTank);
        }
        Some(Role::Booster) => {
            ship.insert(Booster::default());
        }
        None => {}
    }
}

// ANCHOR: neighbors
/// The tank at the belly of an orbiter.
pub(crate) fn tank_of(world: &World, orbiter: Entity) -> Option<Entity> {
    let cockpit = Cockpit {
        world,
        ship: orbiter,
    };
    let tank = cockpit.partner(orbiter, PORT_BELOW)?;
    world.get::<ShuttleTank>(tank).map(|_| tank)
}

/// The boosters at this tank: the left and the right one.
fn boosters_of(world: &World, orbiter: Entity) -> [Option<Entity>; 2] {
    let cockpit = Cockpit {
        world,
        ship: orbiter,
    };
    let tank = tank_of(world, orbiter);
    PORTS_FOR_BOOSTERS.map(|port| {
        let booster = cockpit.partner(tank?, port)?;
        world.get::<Booster>(booster).map(|_| booster)
    })
}

/// The propellant in the tank of a shuttle, in kilograms.
/// C++: `Atlantis_Tank::GetMainPropellantMass`.
pub(crate) fn propellant(world: &World, orbiter: Entity) -> f64 {
    let tank = tank_of(world, orbiter);
    let tanks = tank.map(|tank| parts_with::<Tank>(world, tank));
    let contents = tanks.into_iter().flatten();
    contents
        .filter_map(|tank| Some(world.get::<Tank>(tank)?.contents))
        .sum()
}
// ANCHOR_END: neighbors

// ANCHOR: arrange
/// Connects the engines and the controls as the stage wants it.
/// C++: `Atlantis::EnableSSME`, `EnableOMS`, `EnableRCS`.
// DIVERGES: in the original the engines for the orbit work until the landing, but not if a
// flight begins during the descent. Here they always do.
pub(crate) fn arrange(world: &mut World, orbiter: Entity) {
    let Some(&Shuttle { stage, .. }) = world.get(orbiter) else {
        return;
    };
    let first_tank = |ship| parts_with::<Tank>(world, ship).first().copied();
    let own = first_tank(orbiter);
    let below = tank_of(world, orbiter).and_then(first_tank);
    let engines = parts_with::<Thruster>(world, orbiter);
    for (number, &engine) in engines.iter().enumerate() {
        let tank = if ENGINES_OF_THE_STACK.contains(&number) {
            below.filter(|_| stage.has_tank())
        } else if ENGINES_IN_ORBIT.contains(&number) {
            own.filter(|_| !stage.has_tank())
        } else {
            own.filter(|_| stage == Stage::Orbit)
        };
        let mut engine = world.entity_mut(engine);
        match tank {
            Some(tank) => engine.insert(FedBy(tank)),
            None => engine.remove::<FedBy>(),
        };
    }
    // One lever for both kinds of engines.
    let numbers = match stage.has_tank() {
        true => &ENGINES_OF_THE_STACK[..],
        false => &ENGINES_IN_ORBIT[..],
    };
    let members = numbers.iter().filter_map(|&number| engines.get(number));
    let members: Vec<_> = members.copied().collect();
    for part in parts_with::<ThrusterGroup>(world, orbiter) {
        if let Some(mut group) = world.get_mut::<ThrusterGroup>(part)
            && group.kind == Group::Main
        {
            group.thrusters.clone_from(&members);
        }
    }
    let port = parts_with::<DockingPort>(world, orbiter)
        .get(PORT_BELOW)
        .copied();
    if let Some(port) = port.filter(|_| !stage.has_tank()) {
        world.despawn(port);
    }
    if let Some(mut mode) = world.get_mut::<SmallThrusters>(orbiter) {
        *mode = match stage {
            Stage::Orbit => SmallThrusters::Turn,
            _ => SmallThrusters::Off,
        };
    }
    if let Some(mut rudders) = world.get_mut::<Rudders>(orbiter) {
        rudders.listening = [stage == Stage::Entry; 3];
    }
    // The wheels are behind the tank.
    let locked = stage.has_tank().then_some(Device::Gear);
    world
        .entity_mut(orbiter)
        .insert(Locked(locked.into_iter().collect()));
    if stage.has_tank() {
        point(world, orbiter);
    }
}
// ANCHOR_END: arrange

// ANCHOR: point
/// Turns the engines of the orbiter and of its boosters to where the gimbal says.
/// C++: `Atlantis::SetSSMEGimbal`, `Atlantis_Tank::SetSRBGimbal`.
fn point(world: &mut World, orbiter: Entity) {
    let Some(&Shuttle { stage, gimbal, .. }) = world.get(orbiter) else {
        return;
    };
    let engines = parts_with::<Thruster>(world, orbiter);
    let ways = gimbal.main_engines(stage.has_boosters());
    for (engine, way) in engines.into_iter().zip(ways) {
        turn(world, engine, way);
    }
    for (booster, way) in boosters_of(world, orbiter)
        .into_iter()
        .zip(gimbal.boosters())
    {
        let engines = booster.map(|booster| parts_with::<Thruster>(world, booster));
        if let Some(&motor) = engines.as_ref().and_then(|all| all.get(MOTOR)) {
            turn(world, motor, way);
        }
    }
    if let Some(mut states) = world.get_mut::<AnimationStates>(orbiter)
        && let Some(nozzles) = states.0.get_mut(NOZZLES)
    {
        nozzles.state = gimbal.0.x / NOZZLES_DOWN;
    }
}

/// Turns an engine at its place.
fn turn(world: &mut World, engine: Entity, way: DVec3) {
    if let Ok((mut swivel, mut thruster)) = world
        .entity_mut(engine)
        .get_components_mut::<(&mut Swivel, &mut Thruster)>()
    {
        thruster.0 = swivel.pointed(way.normalize());
    }
}
// ANCHOR_END: point

// ANCHOR: steer
/// Lets every shuttle do what its stage wants. C++: `Atlantis::clbkPreStep`.
pub(crate) fn steer(
    world: &mut World,
    shuttles: &mut QueryState<Entity, (With<Shuttle>, Without<Playing>)>,
) {
    let shuttles: Vec<_> = shuttles.iter(world).collect();
    for shuttle in shuttles {
        fly(world, shuttle);
    }
}

fn fly(world: &mut World, orbiter: Entity) {
    /// How fast the stick turns the shuttle, in rad/s.
    const BY_HAND: f64 = 0.07;
    /// From this pressure of the wind on, in pascals, the rudders do the work.
    const WINDY: f64 = 1000.0;
    let clock = world.resource::<Clock>();
    let (now, step) = (clock.now(), clock.step());
    let Some(&Attitude(turning)) = world.get(orbiter) else {
        return;
    };
    let pilot = world.get::<AscentPilot>(orbiter);
    let pilot = pilot.filter(|pilot| pilot.is_on);
    let has_pilot = pilot.is_some();
    let wanted = pilot.map_or(DVec3::ZERO, |pilot| pilot.wanted);
    let Some(mut shuttle) = world.get_mut::<Shuttle>(orbiter) else {
        return;
    };
    let spin = turning.spin;
    let change = match shuttle.before.replace((now, spin)) {
        Some((then, before)) if now > then => (spin - before) / (now - then),
        _ => DVec3::ZERO,
    };
    let hands = mem::take(&mut shuttle.hands);
    let swing = Swing {
        spin,
        change,
        wanted: DVec3::select(hands.cmpne(DVec3::ZERO), hands * BY_HAND, wanted),
    };
    let time = shuttle.time(now).unwrap_or(0.0);
    match shuttle.stage {
        Stage::Pad => {
            if !has_pilot && lever(world, orbiter, Group::Main) > 0.95 {
                ignite(world, orbiter, now + START);
            }
        }
        Stage::Boosters if time > BOOSTERS_LEAVE => leave_boosters(world, orbiter),
        stage @ (Stage::Boosters | Stage::Tank) => {
            shuttle.gimbal.follow(&swing, step, stage.has_boosters());
            point(world, orbiter);
        }
        Stage::Orbit => {
            if has_pilot {
                let levels = thrusters(&swing).to_array();
                for ([plus, minus], level) in TURNS.into_iter().zip(levels) {
                    let group = if level < 0.0 { minus } else { plus };
                    hold(world, orbiter, group, level.abs());
                }
            }
            let around = world.get::<Nearby>(orbiter).and_then(|nearby| nearby.0);
            if around.is_some_and(|around| around.stream.dynamic_pressure() > WINDY) {
                enter(world, orbiter, Stage::Entry);
            }
        }
        Stage::Entry => {}
    }
}

/// The next stage of a flight.
pub(crate) fn enter(world: &mut World, orbiter: Entity, stage: Stage) {
    if let Some(mut shuttle) = world.get_mut::<Shuttle>(orbiter) {
        shuttle.stage = stage;
    }
    arrange(world, orbiter);
}
// ANCHOR_END: steer

// ANCHOR: leave
/// Lights the boosters, and lets the bolts go that hold them on the pad. Nobody can put
/// this fire out. C++: `Atlantis_Tank::IgniteSRBs`.
pub(crate) fn ignite(world: &mut World, orbiter: Entity, liftoff: f64) {
    let now = world.resource::<Clock>().now();
    for booster in boosters_of(world, orbiter).into_iter().flatten() {
        // Somebody may have used up one of them already.
        let tanks = parts_with::<Tank>(world, booster);
        let mut tanks = tanks.iter().filter_map(|&tank| world.get::<Tank>(tank));
        let is_full = tanks.all(|tank| tank.contents == tank.capacity);
        if let Some(mut booster) = world.get_mut::<Booster>(booster) {
            booster.lit = is_full.then_some(now);
        }
    }
    if let Some(mut shuttle) = world.get_mut::<Shuttle>(orbiter) {
        shuttle.log.liftoff = Some(liftoff);
    }
    enter(world, orbiter, Stage::Boosters);
}

// ANCHOR: boosters
/// Lets the boosters go. A charge in each of them throws it away from the tank, and its
/// nozzle turns so that it does not come back.
/// C++: `Atlantis::SeparateBoosters`, `Atlantis_Tank::SeparateSRBs`.
pub(crate) fn leave_boosters(world: &mut World, orbiter: Entity) {
    let now = world.resource::<Clock>().now();
    for (booster, side) in boosters_of(world, orbiter).into_iter().zip([1.0, -1.0]) {
        let Some(booster) = booster else { continue };
        if let Some(&port) = parts_with::<DockingPort>(world, booster).first() {
            undock(world, port, PARTING);
        }
        if let Some(&charge) = parts_with::<Thruster>(world, booster).get(CHARGE) {
            turn(world, charge, DVec3::new(-0.4, -side * 0.9165, 0.0));
        }
        if let Some(mut booster) = world.get_mut::<Booster>(booster) {
            booster.fired = Some(now);
            booster.goal = Some(DVec3::new(0.0, side * 0.04, 0.9992));
        }
    }
    enter(world, orbiter, Stage::Tank);
}
// ANCHOR_END: boosters

/// Lets the tank go. C++: `Atlantis::SeparateTank`.
pub(crate) fn leave_tank(world: &mut World, orbiter: Entity) {
    let ports = parts_with::<DockingPort>(world, orbiter);
    if let Some(&port) = ports.get(PORT_BELOW) {
        undock(world, port, PARTING);
    }
    enter(world, orbiter, Stage::Orbit);
}

/// Throws away what the shuttle needs least: the boosters, then the tank, then the load in
/// its bay. C++: the key `J` in `Atlantis::clbkConsumeBufferedKey`.
// DIVERGES: the original remembers the key on the pad, and drops the boosters when they
// burn.
pub(crate) fn jettison(world: &mut World, orbiter: Entity) {
    match world.get::<Shuttle>(orbiter).map(|shuttle| shuttle.stage) {
        Some(Stage::Boosters) => leave_boosters(world, orbiter),
        Some(Stage::Tank) => leave_tank(world, orbiter),
        Some(Stage::Orbit) => {
            push_out(world, orbiter);
        }
        Some(Stage::Pad | Stage::Entry) | None => {}
    }
}
// ANCHOR_END: leave

// ANCHOR: short
/// The longest step in seconds that the world can take now. The computer of a shuttle
/// looks only once in a step how it turns, and if it looks too rarely, it steers too late.
// New: in the original, a shuttle misses its orbit if somebody lets the time run ten times
// faster on a computer with 60 pictures per second.
pub(crate) fn longest_step(world: &mut World) -> Option<f64> {
    const SHORT: f64 = 0.02;
    let mut shuttles = world.query_filtered::<&Shuttle, Without<Playing>>();
    let climbs = shuttles.iter(world).any(|shuttle| {
        // The countdown needs to be exact, too.
        let counts = shuttle.log.liftoff.is_some();
        matches!(shuttle.stage, Stage::Boosters | Stage::Tank)
            || (shuttle.stage == Stage::Pad && counts)
    });
    climbs.then_some(SHORT)
}
// ANCHOR_END: short

// ANCHOR: burn
/// Lets the boosters burn as their propellant was poured.
/// C++: `Atlantis_SRB::clbkPostStep`.
pub(crate) fn burn(
    clock: Res<Clock>,
    mut boosters: Query<(&mut Booster, &Parts), Without<Playing>>,
    mut engines: Query<(&mut Throttle, &mut Thruster, &mut Swivel)>,
) {
    /// When the last propellant is gone.
    const EMPTY: f64 = 135.0;
    /// How long the charge burns.
    const SHORT: f64 = 0.5;
    /// How far the nozzle turns in a second.
    const SPEED: f64 = 0.5;
    let (now, step) = (clock.now(), clock.step());
    for (mut booster, parts) in &mut boosters {
        if *booster == Booster::default() || step == 0.0 {
            continue;
        }
        if booster.lit.is_some_and(|lit| now - lit > EMPTY) {
            booster.lit = None;
        }
        let middle = now + step / 2.0;
        let motor = booster.lit.map_or(0.0, |lit| ascent::booster(middle - lit));
        // The part of the step in which it burns.
        let charge = booster.fired.map_or(0.0, |fired| fired + SHORT - now);
        let charge = (charge / step).clamp(0.0, 1.0);
        if charge == 0.0 {
            booster.fired = None;
        }
        let engines_here: Vec<_> = parts
            .iter()
            .filter(|&part| engines.contains(part))
            .collect();
        for (number, level) in [(MOTOR, motor), (CHARGE, charge)] {
            let engine = engines_here.get(number);
            let Some((mut throttle, mut thruster, mut swivel)) =
                engine.and_then(|&engine| engines.get_mut(engine).ok())
            else {
                continue;
            };
            throttle.lever = level;
            if number == MOTOR
                && let Some(goal) = booster.goal
            {
                let way = thruster.0.direction;
                let next = way.move_towards(goal, SPEED * step);
                thruster.0 = swivel.pointed(next.normalize());
                if next == goal {
                    booster.goal = None;
                }
            }
        }
    }
}
// ANCHOR_END: burn

// ANCHOR: complete
/// Adds the tank and the boosters that a scenario does not mention, because every
/// shuttle on a pad has them. C++: `Atlantis::clbkPostCreation`.
pub(crate) fn complete(ships: &mut Vec<scenario::Ship>) {
    let orbiters: Vec<_> = ships
        .iter()
        .enumerate()
        .filter(|(_, ship)| ship.class.eq_ignore_ascii_case("Atlantis"))
        .map(|(place, _)| place)
        .collect();
    for orbiter in orbiters {
        let stage = Stage::read(&ships[orbiter].notes).unwrap_or_default();
        if !stage.has_tank() {
            continue;
        }
        let name = ships[orbiter].name.clone();
        let tank = partner_or_new(
            ships,
            [orbiter, PORT_BELOW],
            PORT_FOR_ORBITER,
            (format!("{name}_ET"), "Atlantis_Tank"),
        );
        if stage.has_boosters() {
            for (number, port) in (1..).zip(PORTS_FOR_BOOSTERS) {
                let booster = (format!("{name}-SRB{number}"), "Atlantis_SRB");
                partner_or_new(ships, [tank, port], 0, booster);
            }
        }
    }
}

/// Who is docked at the port of a ship. If nobody is, this is a ship with a name and a
/// class, which may be new.
fn partner_or_new(
    ships: &mut Vec<scenario::Ship>,
    [ship, port]: [usize; 2],
    other: usize,
    (name, class): (String, &str),
) -> usize {
    let find = |ships: &[scenario::Ship], name: &str| {
        let mut names = ships.iter().map(|ship| &ship.name);
        names.position(|other| other.eq_ignore_ascii_case(name))
    };
    let own_name = ships[ship].name.clone();
    // Either of the two may have a line for it.
    let own = Connection::read(&ships[ship].notes).into_iter();
    let partner = own
        .filter(|connection| connection.own == port)
        .find_map(|connection| find(ships, &connection.ship));
    let partner = partner.or_else(|| {
        ships.iter().position(|other| {
            let theirs = Connection::read(&other.notes);
            theirs.iter().any(|connection| {
                connection.other == port
                    && connection.ship.eq_ignore_ascii_case(&own_name)
            })
        })
    });
    if let Some(partner) = partner {
        return partner;
    }
    let place = find(ships, &name).unwrap_or_else(|| {
        ships.push(scenario::Ship {
            name: name.clone(),
            class: class.to_owned(),
            place: Whereabouts::Unknown,
            partners: Vec::new(),
            notes: Notes::default(),
        });
        ships.len() - 1
    });
    for (one, connection) in [
        (
            ship,
            Connection {
                own: port,
                other,
                ship: name,
            },
        ),
        (
            place,
            Connection {
                own: other,
                other: port,
                ship: own_name,
            },
        ),
    ] {
        let ship = &mut ships[one];
        let line = ship.notes.get("DOCKINFO").unwrap_or_default();
        let line = format!("{line} {connection}").trim().to_owned();
        ship.notes.set("DOCKINFO", line);
        ship.partners.push(connection.ship);
    }
    place
}
// ANCHOR_END: complete

// ANCHOR: notes
impl Stage {
    /// Reads `CONFIGURATION 1`.
    fn read(notes: &Notes) -> Result<Self, Mistake> {
        let number = notes.read("CONFIGURATION", |line| line.number())?;
        let stage = (0_u8..)
            .zip(Self::ALL)
            .find(|(place, _)| number == Some(f64::from(*place)));
        Ok(stage.map(|(_, stage)| stage).unwrap_or_default())
    }
}

/// All numbers of a line.
pub(crate) fn numbers(notes: &Notes, key: &str) -> Result<Vec<f64>, Mistake> {
    let numbers = notes.read(key, |line| Ok(line.all_numbers().collect()))?;
    Ok(numbers.unwrap_or_default())
}

impl Shuttle {
    /// Reads the notes of an orbiter, for a flight that begins with the clock at zero.
    pub(crate) fn read(notes: &Notes) -> Result<Self, Mistake> {
        let stage = Stage::read(notes)?;
        let times = numbers(notes, "MET")?;
        let time = times.first().copied();
        // On the pad, the clock of the flight may not run yet.
        let runs = numbers(notes, "ASCENTAP")?.get(1) == Some(&1.0);
        let event = |number: usize| {
            let moment = times.get(number).filter(|moment| **moment > 0.0);
            Some(moment? - time?)
        };
        Ok(Self {
            stage,
            log: Log {
                liftoff: time
                    .filter(|_| runs || stage > Stage::Pad)
                    .map(|time| -time),
                cutoff: event(1),
                round: [event(2), event(3)],
            },
            gimbal: notes
                .read("GIMBAL", |line| line.numbers())?
                .map_or_else(Gimbal::default, |angles| {
                    Gimbal(DVec3::from_array(angles))
                }),
            ..default()
        })
    }

    /// Writes the lines about its flight. C++: `AscentAP::SaveState`.
    pub(crate) fn write(&self, now: f64, notes: &mut Notes) {
        let stage = Stage::ALL.iter().position(|stage| *stage == self.stage);
        notes.set("CONFIGURATION", stage.unwrap_or_default());
        let Some(time) = self.time(now) else {
            notes.remove("MET");
            return;
        };
        let [cutoff, start, end] =
            [self.log.cutoff, self.log.round[0], self.log.round[1]]
                .map(|event| event.map_or(-1.0, |event| time + event - now));
        let line = format_args!("{time:.3} {cutoff:.3} {start:.3} {end:.3}");
        notes.set("MET", line);
        // DIVERGES: the original forgets where the engines point. After loading, a shuttle
        // staggers through the sky until its autopilot has turned them again.
        let DVec3 { x, y, z } = self.gimbal.0;
        if self.gimbal != Gimbal::default() {
            notes.set("GIMBAL", format_args!("{x} {y} {z}"));
        }
    }
}

impl Booster {
    /// Reads the notes of a booster, for a flight that begins with the clock at zero.
    pub(crate) fn read(notes: &Notes) -> Result<Self, Mistake> {
        let time = notes.read("MET", |line| line.number())?;
        Ok(Self {
            lit: time.map(|time| -time),
            ..default()
        })
    }

    /// Writes since when it burns. C++: `Atlantis_SRB::clbkSaveState`.
    pub(crate) fn write(&self, now: f64, notes: &mut Notes) {
        match self.lit {
            Some(lit) => notes.set("MET", format_args!("{:.6}", now - lit)),
            None => notes.remove("MET"),
        }
    }
}

/// What a scenario puts into the bay of an orbiter: another place for the clamp, and a mesh
/// that stays there.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Bay {
    clamp: Option<DVec3>,
    cradle: Option<(String, DVec3)>,
}

impl Bay {
    /// Reads `SAT_OFS_Z -5` and `CARGO_STATIC_MESH Carina_cradle`.
    /// C++: `Atlantis::clbkLoadStateEx`.
    pub(crate) fn read(notes: &Notes) -> Result<Self, Mistake> {
        let number = |key| notes.read(key, |line| line.number());
        let place = DVec3::new(
            number("SAT_OFS_X")?.unwrap_or(0.0),
            number("SAT_OFS_Y")?.unwrap_or(0.0),
            number("SAT_OFS_Z")?.unwrap_or(0.0),
        );
        let mesh = notes.get("CARGO_STATIC_MESH").map(str::to_owned);
        let mesh_place = notes.read("CARGO_STATIC_OFS", |line| line.numbers())?;
        let mesh_place = mesh_place.map_or(DVec3::ZERO, DVec3::from_array);
        Ok(Self {
            clamp: (place != DVec3::ZERO).then_some(place),
            cradle: mesh.map(|mesh| (mesh, mesh_place)),
        })
    }

    /// Builds it into an orbiter.
    pub(crate) fn deliver(self, world: &mut World, orbiter: Entity) {
        let holds = parts_with::<Attachment>(world, orbiter);
        let clamp = holds.get(CLAMP).copied();
        if let Some(place) = self.clamp
            && let Some(mut clamp) =
                clamp.and_then(|clamp| world.get_mut::<Attachment>(clamp))
        {
            clamp.0.place = place;
        }
        if let Some(mut shape) = world.get_mut::<Shape>(orbiter) {
            shape.meshes.extend(self.cradle);
        }
    }
}
// ANCHOR_END: notes

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        SimStep,
        (steer, burn).chain().in_set(Thrust::Command).after(obey),
    );
}

#[cfg(test)]
pub(crate) mod tests {
    use orbiter_core::ships::atlantis;

    use super::*;
    use crate::advance;
    use crate::animations::{Turn, operate};
    use crate::celestials::Mass;
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, seen, world};
    use crate::vessels::equip;

    /// A shuttle far away from its planet: the orbiter, the tank and the two boosters.
    pub(crate) fn shuttle(stage: Stage) -> (App, [Entity; 4]) {
        let (mut app, [_, planet, _]) = world();
        let world = app.world_mut();
        let designs = [
            ("STS", atlantis::orbiter()),
            ("STS_ET", atlantis::tank()),
            ("STS-SRB1", atlantis::booster()),
            ("STS-SRB2", atlantis::booster()),
        ];
        let mut start = circle(MU, 1e9);
        let ships = designs.map(|(name, design)| {
            // Not so near that their ports catch each other.
            start.position += DVec3::X * 200.0;
            let ship = launch(world, name, planet, start).expect("a planet");
            equip(world, ship, &design);
            ship
        });
        let [orbiter, tank, left, right] = ships;
        let port = |world: &World, ship, number: usize| {
            parts_with::<DockingPort>(world, ship)[number]
        };
        let pairs = [
            (orbiter, PORT_BELOW, tank, PORT_FOR_ORBITER, true),
            (tank, PORTS_FOR_BOOSTERS[0], left, 0, stage.has_boosters()),
            (tank, PORTS_FOR_BOOSTERS[1], right, 0, stage.has_boosters()),
        ];
        for (one, own, two, other, is_there) in pairs {
            if is_there && stage.has_tank() {
                let ports = [port(world, one, own), port(world, two, other)];
                crate::docking::dock(world, ports[0], ports[1]);
            }
        }
        // What is docked to a heavier ship flies with that one.
        crate::composites::regroup(world, orbiter);
        world.get_mut::<Shuttle>(orbiter).unwrap().stage = stage;
        arrange(world, orbiter);
        (app, ships)
    }

    fn stage(app: &App, orbiter: Entity) -> Stage {
        app.world()
            .get::<Shuttle>(orbiter)
            .expect("a shuttle")
            .stage
    }

    // ANCHOR: test_tank
    #[test]
    fn the_engines_drink_from_the_tank() {
        let (mut app, [orbiter, tank, ..]) = shuttle(Stage::Tank);
        let world = app.world_mut();
        let full = propellant(world, orbiter);
        put_main(world, orbiter, 1.0);
        for _ in 0..10 {
            advance(world, 0.1);
        }
        // Three engines with 2.17 MN and 4442 m/s need 1466 kg in a second.
        let burned = full - propellant(world, orbiter);
        assert!((burned - 1466.0).abs() < 1.0, "{burned}");
        let mass = |ship| world.get::<Mass>(ship).expect("a mass").0;
        assert!((mass(tank) - (29_937.0 + full - burned)).abs() < 1e-6);
        assert!((mass(orbiter) - (77_564.3 + 13_446.852)).abs() < 1e-6);
    }
    // ANCHOR_END: test_tank

    fn put_main(world: &mut World, ship: Entity, level: f64) {
        let main = crate::pilot::Lever::Main;
        crate::engines::put_lever(world, ship, main, None, level);
    }

    // ANCHOR: test_leave
    #[test]
    fn one_after_the_other_leaves() {
        let (mut app, [orbiter, tank, left, right]) = shuttle(Stage::Pad);
        let place = |app: &App, ship| {
            let Attitude(turning) = app.world().get(orbiter).expect("an attitude");
            turning.attitude.inverse() * seen(app, ship, orbiter).position
        };
        // One lever lights everything.
        put_main(app.world_mut(), orbiter, 1.0);
        advance(app.world_mut(), 0.1);
        assert_eq!(stage(&app, orbiter), Stage::Boosters);
        operate(app.world_mut(), orbiter, Device::Gear, Turn::Open);
        let start = [left, right].map(|booster| place(&app, booster));
        advance(app.world_mut(), 1.0);
        assert!(place(&app, left).distance(start[0]) < 1e-6);

        // Both boosters fly away from the tank and from the orbiter above it.
        put_main(app.world_mut(), orbiter, 0.0);
        jettison(app.world_mut(), orbiter);
        assert_eq!(stage(&app, orbiter), Stage::Tank);
        for _ in 0..20 {
            advance(app.world_mut(), 0.1);
        }
        let away = |app: &App, ship: Entity, start: DVec3| place(app, ship) - start;
        let ways = [away(&app, left, start[0]), away(&app, right, start[1])];
        assert!(
            (1.5..3.0).contains(&-ways[0].x) && ways[0].y < -3.0,
            "{ways:?}"
        );
        // The left one goes first and pushes the others a little to the right.
        let mirrored = ways[1] * DVec3::new(-1.0, 1.0, 1.0);
        assert!(ways[0].distance(mirrored) < 0.2, "{ways:?}");

        // Then the tank, slowly.
        let speed = |app: &App| seen(app, tank, orbiter).velocity;
        let before = speed(&app);
        jettison(app.world_mut(), orbiter);
        assert_eq!(stage(&app, orbiter), Stage::Orbit);
        assert!(((speed(&app) - before).length() - PARTING).abs() < 1e-9);

        // From now on the lever belongs to the small engines, and the wheels are free.
        put_main(app.world_mut(), orbiter, 1.0);
        operate(app.world_mut(), orbiter, Device::Gear, Turn::Open);
        advance(app.world_mut(), 1.0);
        let world = app.world();
        let levels = parts_with::<Throttle>(world, orbiter);
        let levels = levels
            .iter()
            .map(|&one| world.get::<Throttle>(one).unwrap().level);
        assert_eq!(
            levels.take(5).collect::<Vec<_>>(),
            [0.0, 0.0, 0.0, 1.0, 1.0]
        );
        let gear = &world.get::<AnimationStates>(orbiter).unwrap().0[3];
        assert!((gear.state - 0.3).abs() < 1e-9, "{gear:?}");
    }
    // ANCHOR_END: test_leave

    // ANCHOR: test_charge
    #[test]
    fn a_charge_pushes_the_same_in_long_and_in_short_steps() {
        let speed = |step: f64| {
            let (mut app, [_, _, left, _]) = shuttle(Stage::Orbit);
            let planet = app
                .world()
                .get::<crate::celestials::Orbits>(left)
                .unwrap()
                .0;
            let now = app.world().resource::<Clock>().now();
            app.world_mut().get_mut::<Booster>(left).unwrap().fired = Some(now);
            let before = seen(&app, left, planet).velocity;
            for _ in 0..(2.0 / step).round() as usize {
                advance(app.world_mut(), step);
            }
            (seen(&app, left, planet).velocity - before).length()
        };
        // 3 MN for half a second push 589 t.
        assert!((speed(0.02) - 2.546).abs() < 1e-3, "{}", speed(0.02));
        assert!((speed(0.02) - speed(1.0)).abs() < 1e-3);
    }
    // ANCHOR_END: test_charge

    // ANCHOR: test_complete
    #[test]
    fn a_shuttle_on_the_pad_has_everything() {
        let ship = |name: &str, class: &str, notes: &[(&str, &str)]| {
            let mut lines = Notes::default();
            for (key, value) in notes {
                lines.set(key, value);
            }
            scenario::Ship {
                name: name.to_owned(),
                class: class.to_owned(),
                place: Whereabouts::Unknown,
                partners: Vec::new(),
                notes: lines,
            }
        };
        let names = |ships: &[scenario::Ship]| {
            let names = ships.iter().map(|ship| ship.name.clone());
            names.collect::<Vec<_>>().join(" ")
        };
        let mut ships = vec![ship("A", "Atlantis", &[("CONFIGURATION", "0")])];
        complete(&mut ships);
        assert_eq!(names(&ships), "A A_ET A-SRB1 A-SRB2");
        let docks = |place: usize| ships[place].notes.get("DOCKINFO");
        assert_eq!(docks(0), Some("1:0,A_ET"));
        assert_eq!(docks(1), Some("0:1,A 1:0,A-SRB1 2:0,A-SRB2"));
        assert_eq!(docks(3), Some("0:2,A_ET"));

        // Nothing comes twice, whoever has the line about it.
        let before = ships.clone();
        complete(&mut ships);
        assert_eq!(ships, before);
        ships[0].notes.remove("DOCKINFO");
        complete(&mut ships);
        assert_eq!(ships.len(), 4);

        // In flight, less is there.
        for (stage, wanted) in [("1", 4), ("2", 2), ("3", 1), ("4", 1)] {
            let notes = [("CONFIGURATION", stage)];
            let mut ships = vec![ship("A", "Atlantis", &notes)];
            complete(&mut ships);
            assert_eq!(ships.len(), wanted, "{stage}");
        }
    }
    // ANCHOR_END: test_complete

    #[test]
    fn a_flight_comes_back_from_its_notes() {
        let mut notes = Notes::default();
        notes.set("CONFIGURATION", 3);
        notes.set("MET", "600.000 503.200 -1.000 -1.000");
        notes.set("ASCENTAP", "1 1 1 350000 1.5708 -1.40618 0.49915");
        let shuttle = Shuttle::read(&notes).expect("numbers");
        assert_eq!(shuttle.time(0.0), Some(600.0));
        assert_eq!(shuttle.log.cutoff.map(f64::round), Some(-97.0));
        let pilot = AscentPilot::read(&notes).expect("numbers");
        let mut again = Notes::default();
        shuttle.write(0.0, &mut again);
        pilot.write(true, &mut again);
        assert_eq!(again, notes);
    }
}
