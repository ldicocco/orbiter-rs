//! What a recording tells about a ship besides its way: doors, lamps, programs and
//! partners. One half finds out what has changed, and the other one does it again.
//!
//! Port of: Src/Orbiter/FlightRecorder.cpp, Src/Vessel/DeltaGlider/GearSubsys.cpp,
//!   Src/Vessel/ShuttleA/ShuttleA.cpp, Src/Vessel/Atlantis/Atlantis/Atlantis.cpp,
//!   Src/Vessel/Atlantis/Atlantis/PlBayOp.cpp
//! Not ported: `HUD` (the head-up display belongs to whoever watches), `CARGO GRAPPLE` (a
//!   line `ATTACH` or `DETACH` says the same)

use std::collections::BTreeSet;

use bevy::prelude::*;
use orbiter_core::ascent::START;
use orbiter_core::lamps::Lamp;
use orbiter_core::recording::{Engine, Event};
use orbiter_core::ships::atlantis::ARM;
use orbiter_core::vessel::Device;

use crate::air::Rudders;
use crate::animations::{AnimationStates, Switches, Turn, operate};
use crate::arm::Arm;
use crate::attachments::{AttachedTo, attach, release};
use crate::autopilots::{Autopilot, Program};
use crate::cargo::Clamps;
use crate::celestials::{Orbits, Radius};
use crate::composites::{company_of, lead_of};
use crate::displays::Cockpit;
use crate::docking::{dock, undock};
use crate::engines::parts_with;
use crate::feet::{hold_still, let_go};
use crate::lamps::Lamps;
use crate::loading::VesselClass;
use crate::pilot::SmallThrusters;
use crate::pods::Pods;
use crate::ships::Course;
use crate::stack::{Shuttle, Stage, enter, ignite, leave_boosters, leave_tank};
use crate::vessels::{Tank, Throttle, ThrusterGroup};

// ANCHOR: names
/// The names of the devices in the files. Where there are two, the second one is that of a
/// Shuttle-A.
const DEVICES: [(&str, Device); 16] = [
    ("GEAR", Device::Gear),
    ("NOSECONE", Device::NoseCone),
    ("DOCK", Device::NoseCone),
    ("AIRBRAKE", Device::AirBrake),
    ("RCOVER", Device::RetroDoors),
    ("OLOCK", Device::OuterLock),
    ("AIRLOCK", Device::OuterLock),
    ("ILOCK", Device::InnerLock),
    ("IAIRLOCK", Device::InnerLock),
    ("HATCH", Device::Hatch),
    ("RADIATOR", Device::Radiator),
    ("LADDER", Device::Ladder),
    ("CARGODOOR", Device::CargoDoors),
    ("RADLATCH", Device::RadiatorLatches),
    ("KUBAND", Device::Antenna),
    ("SPEEDBRAKE", Device::Speedbrake),
];

/// The beginning of a word for a device that only one ship has, such as `DEVICE1`.
const OWN: &str = "DEVICE";

/// New: the original records only the lights that shine on something.
const LAMPS: [(&str, Lamp); 6] = [
    ("NAVIGATION", Lamp::Navigation),
    ("COLLISION", Lamp::Collision),
    ("STROBE", Lamp::Strobe),
    ("PORT", Lamp::Port),
    ("DOCKING", Lamp::Docking),
    ("LANDING", Lamp::Landing),
];
// ANCHOR_END: names

/// A partner: the name of its ship, and the number of its port or point.
type Partner = Option<(String, usize)>;

// ANCHOR: look
/// Everything about a ship that a recording tells only when it changes.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Look {
    small_thrusters: Option<SmallThrusters>,
    rudders: Option<[bool; 3]>,
    programs: Vec<Program>,
    /// Where each device will stop, and whether it stands still.
    devices: Vec<(Device, f64, bool)>,
    lit: BTreeSet<Lamp>,
    /// The angles to which the pods turn.
    pods: Vec<f64>,
    are_clamps_armed: Option<bool>,
    /// Who is at the ports.
    ports: Vec<Partner>,
    /// What hangs at the holds.
    holds: Vec<Partner>,
    stage: Option<Stage>,
    /// When the shuttle leaves the ground, on the clock.
    liftoff: Option<f64>,
}
// ANCHOR_END: look

impl Look {
    /// How a ship looks now.
    pub(crate) fn of(world: &World, ship: Entity) -> Self {
        let cockpit = Cockpit { world, ship };
        let states = world.get::<AnimationStates>(ship);
        let devices = world.get::<Switches>(ship).zip(states);
        let devices = devices.map(|(switches, states)| {
            let devices = switches.0.iter().filter_map(|switch| {
                let progress = states.0.get(switch.animation)?;
                Some((switch.device, progress.bound(), progress.speed == 0.0))
            });
            devices.collect()
        });
        let number = |ship, other, ports: Vec<Entity>| {
            let number = ports.iter().position(|port| *port == other)?;
            Some((cockpit.name(ship).to_owned(), number))
        };
        let ports = cockpit.ports(ship).map(|port| {
            let other = cockpit.docked_to(port)?;
            let partner = cockpit.ship_of(other)?;
            number(partner, other, cockpit.ports(partner).collect())
        });
        let holds = cockpit.holds(ship).map(|hold| {
            let load = cockpit.load_at(hold)?;
            let hook = world.get::<AttachedTo>(load)?.hook;
            Some((cockpit.name(load).to_owned(), hook))
        });
        let shuttle = world.get::<Shuttle>(ship);
        let pods = world.get::<Pods>(ship).zip(states);
        Self {
            small_thrusters: world.get(ship).copied(),
            rudders: world.get(ship).map(|rudders: &Rudders| rudders.listening),
            programs: world
                .get::<Autopilot>(ship)
                .map(|autopilot| autopilot.programs().collect())
                .unwrap_or_default(),
            devices: devices.unwrap_or_default(),
            lit: world
                .get::<Lamps>(ship)
                .map(|lamps| lamps.lit.clone())
                .unwrap_or_default(),
            pods: pods.map_or_else(Vec::new, |(pods, states)| pods.goals(states)),
            are_clamps_armed: world.get(ship).map(|clamps: &Clamps| clamps.is_armed),
            ports: ports.collect(),
            holds: holds.collect(),
            stage: shuttle.map(|shuttle| shuttle.stage),
            liftoff: shuttle.and_then(|shuttle| shuttle.log.liftoff),
        }
    }

    // ANCHOR: changes
    /// What has happened to a ship that looked like `before`. At time 0 of the recording,
    /// the clock showed `start`.
    pub(crate) fn changes(
        &self,
        before: &Self,
        names: Names,
        start: f64,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        self.crew_changes(before, &mut events);
        for (now, before) in self.devices.iter().zip(&before.devices) {
            let &(device, goal, rests) = now;
            let &(_, old_goal, did_rest) = before;
            let turn = if goal == old_goal {
                continue;
            } else if rests && !did_rest {
                // It has not arrived where it was sent.
                Turn::Stop
            } else if goal > old_goal {
                Turn::Open
            } else {
                Turn::Close
            };
            events.push(names.event(device, turn));
        }
        for (name, lamp) in LAMPS {
            let [was_on, is_on] = [before, self].map(|look| look.lit.contains(&lamp));
            if was_on != is_on {
                let word = if is_on { "ON" } else { "OFF" };
                events.push(Event::Own("LAMP".to_owned(), format!("{name} {word}")));
            }
        }
        for (number, (now, before)) in self.pods.iter().zip(&before.pods).enumerate() {
            if now != before {
                let which = 1 << number;
                events.push(Event::Own("POD".to_owned(), format!("{which} SET {now}")));
            }
        }
        if let Some(are_armed) = self.are_clamps_armed
            && self.are_clamps_armed != before.are_clamps_armed
        {
            let word = if are_armed { "ARM" } else { "DISARM" };
            events.push(Event::Own("CARGO".to_owned(), word.to_owned()));
        }
        self.shuttle_changes(before, start, &mut events);
        self.partner_changes(before, names.own, &mut events);
        events
    }
    // ANCHOR_END: changes

    /// What the pilot has switched.
    fn crew_changes(&self, before: &Self, events: &mut Vec<Event>) {
        if let Some(mode) = self.small_thrusters
            && self.small_thrusters != before.small_thrusters
        {
            events.push(Event::SmallThrusters(match mode {
                SmallThrusters::Off => 0,
                SmallThrusters::Turn => 1,
                SmallThrusters::Move => 2,
            }));
        }
        if let Some(listening) = self.rudders
            && self.rudders != before.rudders
        {
            events.push(Event::Rudders(Rudders::mode_of(listening)));
        }
        for (number, program) in (1..).zip(Program::ALL) {
            let [was_on, is_on] =
                [before, self].map(|look| look.programs.contains(&program));
            if was_on != is_on {
                events.push(Event::Program(number, is_on));
            }
        }
    }

    /// How far the flight of a shuttle is.
    fn shuttle_changes(&self, before: &Self, start: f64, events: &mut Vec<Event>) {
        if self.stage != before.stage {
            let what = match self.stage {
                Some(Stage::Boosters) => Some(("STATUS", "SRB_IGNITION")),
                Some(Stage::Tank) => Some(("JET", "SRB")),
                Some(Stage::Orbit) => Some(("JET", "ET")),
                Some(Stage::Entry) => Some(("STATUS", "ENTRY")),
                Some(Stage::Pad) | None => None,
            };
            let what =
                what.map(|(name, word)| Event::Own(name.to_owned(), word.to_owned()));
            events.extend(what);
        }
        if let Some(liftoff) = self.liftoff
            && self.liftoff != before.liftoff
        {
            let time = liftoff - start;
            let event = Event::Own("ADJUST_LAUNCHTIME".to_owned(), time.to_string());
            events.push(event);
        }
    }

    /// Who has come and who has gone.
    fn partner_changes(&self, before: &Self, own: &str, events: &mut Vec<Event>) {
        for (port, (now, before)) in self.ports.iter().zip(&before.ports).enumerate() {
            if now == before {
                continue;
            }
            // Both ships see it, but one line is enough.
            let is_first = |(name, _): &&(String, usize)| own <= name.as_str();
            if before.as_ref().is_some_and(|partner| is_first(&partner)) {
                events.push(Event::Undock(vec![port]));
            }
            if let Some((ship, other)) = now.as_ref().filter(is_first) {
                events.push(Event::Dock {
                    port,
                    ship: ship.clone(),
                    other: *other,
                });
            }
        }
        for (hold, (now, before)) in self.holds.iter().zip(&before.holds).enumerate() {
            if now == before {
                continue;
            }
            if before.is_some() {
                events.push(Event::Release { hold, speed: 0.0 });
            }
            if let Some((ship, hook)) = now {
                events.push(Event::Attach {
                    ship: ship.clone(),
                    hold,
                    hook: *hook,
                    is_loose: false,
                });
            }
        }
    }
}

/// How a ship calls its devices.
#[derive(Clone, Copy)]
pub(crate) struct Names<'a> {
    /// The name of the ship.
    own: &'a str,
    is_shuttle_a: bool,
}

impl<'a> Names<'a> {
    /// The names for a ship of the world.
    pub(crate) fn new(world: &World, ship: Entity, own: &'a str) -> Self {
        let class = world.get::<VesselClass>(ship);
        let is_shuttle_a = class.is_some_and(|VesselClass(class)| class == "ShuttleA");
        Self { own, is_shuttle_a }
    }

    /// What happens to a device.
    // New: the original does not record that somebody has stopped a door.
    fn event(self, device: Device, turn: Turn) -> Event {
        let mut names = DEVICES.iter().filter(|(_, other)| *other == device);
        let own = match device {
            Device::Own(number) => format!("{OWN}{number}"),
            _ => OWN.to_owned(),
        };
        let name = match self.is_shuttle_a {
            true => names.next_back(),
            false => names.next(),
        };
        let word = match (turn, device) {
            (Turn::Stop, _) => "STOP",
            (Turn::Close, Device::Gear) => "UP",
            (Turn::Close, _) => "CLOSE",
            (_, Device::Gear) => "DOWN",
            _ => "OPEN",
        };
        let name = name.map_or(own, |(name, _)| (*name).to_owned());
        Event::Own(name, word.to_owned())
    }
}

// ANCHOR: arm
/// How many seconds are between two lines about an arm that moves.
pub(crate) const ARM_PAUSE: f64 = 0.5;

/// The joints of the arm of a shuttle, each from 0 to 1.
// New: the original does not record its arm.
pub(crate) fn joints(world: &World, ship: Entity) -> Option<[f64; 6]> {
    world.get::<Arm>(ship)?;
    let states = world.get::<AnimationStates>(ship)?;
    Some(ARM.map(|joint| states.0.get(joint).map_or(0.0, |joint| joint.state)))
}

/// The line about them.
pub(crate) fn arm_event(joints: [f64; 6]) -> Event {
    let joints = joints.map(|joint| format!("{joint:.5}"));
    Event::Own("ARM".to_owned(), joints.join(" "))
}

/// Sends the joints to where they are in the next line. They arrive when it is time for the
/// one after it.
fn bend(states: &mut AnimationStates, goals: impl Iterator<Item = f64>) {
    for (joint, goal) in ARM.into_iter().zip(goals) {
        if let Some(progress) = states.0.get_mut(joint) {
            let way = (goal - progress.state).abs();
            progress.send(goal.clamp(0.0, 1.0), way / ARM_PAUSE);
        }
    }
}
// ANCHOR_END: arm

// ANCHOR: happen
/// Lets something happen to a ship again. At time 0 of the recording, the clock showed
/// `start`. C++: `Vessel::FRecorder_PlayEvent`, `clbkPlaybackEvent` of all ships.
pub(crate) fn happen(
    world: &mut World,
    ship: Entity,
    (time, event): &(f64, Event),
    start: f64,
) {
    match event {
        Event::Engines(levels) => run_engines(world, ship, levels),
        Event::Fuel(levels) => {
            let tanks = parts_with::<Tank>(world, ship);
            for (number, level) in levels {
                let tank = tanks.get(*number);
                if let Some(mut tank) =
                    tank.and_then(|&tank| world.get_mut::<Tank>(tank))
                {
                    tank.contents = tank.capacity * level.clamp(0.0, 1.0);
                }
            }
        }
        Event::TakeOff(_) => take_off(world, ship, start + time),
        // DIVERGES: the original does nothing here, and lets the ship follow its samples on
        // the ground until the next takeoff.
        Event::Landed(_) => hold_still(world, ship),
        Event::Program(number, is_on) => {
            let program = number.checked_sub(1).and_then(|n| Program::ALL.get(n));
            if let Some((mut autopilot, program)) =
                world.get_mut::<Autopilot>(ship).zip(program.copied())
            {
                match is_on {
                    true => autopilot.start(program),
                    false => autopilot.end(program),
                }
            }
            show_altitude(world, ship);
        }
        Event::SmallThrusters(mode) => {
            if let Some(mut small) = world.get_mut::<SmallThrusters>(ship) {
                *small = match mode {
                    0 => SmallThrusters::Off,
                    2 => SmallThrusters::Move,
                    _ => SmallThrusters::Turn,
                };
            }
        }
        Event::Rudders(mode) => {
            if let Some(mut rudders) = world.get_mut::<Rudders>(ship) {
                rudders.listening = Rudders::listening_in(*mode);
            }
        }
        Event::Own(name, value) => {
            let words: Vec<_> = value.split_whitespace().collect();
            do_own(world, ship, (name, &words), [start, start + time]);
        }
        _ => connect(world, ship, event),
    }
}
// ANCHOR_END: happen

/// Tells the autopilot of a ship that somebody else flies how high it is, and how fast it
/// climbs. The program for the altitude holds the one that the ship has when it begins.
pub(crate) fn show_altitude(world: &mut World, ship: Entity) {
    let center = world.get::<Orbits>(ship).map(|orbits| orbits.0);
    let radius = center.and_then(|center| world.get::<Radius>(center));
    let course = world.get::<Course>(ship).map(|course| course.0);
    if let Some((radius, course)) = radius.map(|radius| radius.0).zip(course)
        && let Some(mut autopilot) = world.get_mut::<Autopilot>(ship)
    {
        let distance = course.position.length();
        let climb = course.velocity.dot(course.position) / distance;
        autopilot.watch(distance - radius, climb);
    }
}

/// Ships that come together, and ships that part.
fn connect(world: &mut World, ship: Entity, event: &Event) {
    let cockpit = Cockpit { world, ship };
    let find = |name: &str| {
        let is_it = |other: &Entity| cockpit.name(*other).eq_ignore_ascii_case(name);
        cockpit.ships().into_iter().find(is_it)
    };
    match event {
        Event::Undock(numbers) => {
            let ports: Vec<_> = cockpit.ports(ship).collect();
            for port in numbers.iter().filter_map(|&number| ports.get(number)) {
                // The two parts have their own ways to follow.
                undock(world, *port, 0.0);
            }
        }
        Event::Dock {
            port,
            ship: other,
            other: number,
        } => {
            let own = cockpit.ports(ship).nth(*port);
            let other = find(other).and_then(|it| cockpit.ports(it).nth(*number));
            if let (Some(own), Some(other)) = (own, other) {
                dock(world, own, other);
            }
        }
        Event::Attach {
            ship: load,
            hold,
            hook,
            ..
        } => {
            let hold = cockpit.holds(ship).nth(*hold);
            let hook = find(load).and_then(|load| cockpit.hooks(load).nth(*hook));
            if let (Some(hold), Some(hook)) = (hold, hook) {
                attach(world, hold, hook);
            }
        }
        Event::Release { hold, speed } => {
            let hold = cockpit.holds(ship).nth(*hold);
            if let Some(load) = hold.and_then(|hold| cockpit.load_at(hold)) {
                release(world, load, *speed);
            }
        }
        _ => {}
    }
}

/// Puts the levers of engines to where the engines were.
fn run_engines(world: &mut World, ship: Entity, levels: &[(Engine, f64)]) {
    let engines = parts_with::<Throttle>(world, ship);
    for (which, level) in levels {
        let engines = match which {
            Engine::Number(number) => {
                engines.get(*number).copied().into_iter().collect()
            }
            Engine::Group(kind) => {
                let groups = parts_with::<ThrusterGroup>(world, ship).into_iter();
                let mut groups =
                    groups.filter_map(|part| world.get::<ThrusterGroup>(part));
                let group = groups.find(|group| group.kind == *kind);
                group.map_or_else(Vec::new, |group| group.thrusters.clone())
            }
        };
        for engine in engines {
            if let Some(mut throttle) = world.get_mut::<Throttle>(engine) {
                throttle.lever = level.clamp(0.0, 1.0);
            }
        }
    }
}

/// Lets a ship leave the ground.
fn take_off(world: &mut World, ship: Entity, now: f64) {
    for ship in company_of(world, lead_of(world, ship)) {
        // Older recordings do not say that the boosters burn, but the bolts have to
        // know it.
        let shuttle = world.get::<Shuttle>(ship);
        if shuttle.is_some_and(|shuttle| shuttle.stage == Stage::Pad) {
            ignite(world, ship, now);
        }
    }
    let_go(world, ship);
}

/// What only this kind of ship does. The times on the clock are those at which the
/// recording began and at which this happens.
fn do_own(
    world: &mut World,
    ship: Entity,
    (name, words): (&str, &[&str]),
    [start, now]: [f64; 2],
) {
    let is_it = |(other, _): &&(&str, Device)| other.eq_ignore_ascii_case(name);
    let first = words.first().copied().unwrap_or_default();
    let own = || {
        let number = name.to_ascii_uppercase();
        number.strip_prefix(OWN)?.parse().ok().map(Device::Own)
    };
    let known = DEVICES.iter().find(is_it).map(|&(_, device)| device);
    if let Some(device) = known.or_else(own) {
        let turn = match first.to_ascii_uppercase().as_str() {
            "UP" | "CLOSE" | "ISCLOSED" => Turn::Close,
            "STOP" => Turn::Stop,
            _ => Turn::Open,
        };
        operate(world, ship, device, turn);
        return;
    }
    let stage = world.get::<Shuttle>(ship).map(|shuttle| shuttle.stage);
    match (name.to_ascii_uppercase().as_str(), words) {
        ("LAMP", [name, state]) => {
            let lamp = LAMPS.iter().find(|(other, _)| other == name);
            if let Some((mut lamps, (_, lamp))) = world.get_mut::<Lamps>(ship).zip(lamp)
            {
                match *state {
                    "ON" => lamps.lit.insert(*lamp),
                    _ => lamps.lit.remove(lamp),
                };
            }
        }
        ("POD", [which, rest @ ..]) => {
            let which: u8 = which.parse().unwrap_or(0);
            let angle = match rest {
                ["SET", angle] => angle.parse().ok(),
                // As far as it goes.
                ["FWD"] => Some(std::f64::consts::PI),
                ["BACK"] => Some(0.0),
                _ => None,
            };
            if let Some(angle) = angle
                && let Ok((pods, mut states)) = world
                    .entity_mut(ship)
                    .get_components_mut::<(&Pods, &mut AnimationStates)>()
            {
                for number in (0..pods.0.len()).filter(|n| which >> n & 1 == 1) {
                    pods.turn_to(&mut states, Some(number), angle);
                }
            }
        }
        ("CARGO", ["ARM" | "DISARM"]) => {
            if let Some(mut clamps) = world.get_mut::<Clamps>(ship) {
                clamps.is_armed = first == "ARM";
            }
        }
        ("ARM", joints) => {
            let joints = joints.iter().filter_map(|joint| joint.parse().ok());
            if let Some(mut states) = world.get_mut::<AnimationStates>(ship) {
                bend(&mut states, joints);
            }
        }
        ("STATUS", ["SRB_IGNITION"]) if stage == Some(Stage::Pad) => {
            ignite(world, ship, now + START);
        }
        ("STATUS", ["ENTRY"]) if stage == Some(Stage::Orbit) => {
            enter(world, ship, Stage::Entry);
        }
        ("JET", ["SRB"]) if stage == Some(Stage::Boosters) => {
            leave_boosters(world, ship);
        }
        ("JET", ["ET"]) if stage == Some(Stage::Tank) => leave_tank(world, ship),
        ("ADJUST_LAUNCHTIME", [time]) => {
            if let Some(mut shuttle) = world.get_mut::<Shuttle>(ship)
                && let Ok(time) = time.parse::<f64>()
            {
                shuttle.log.liftoff = Some(start + time);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use orbiter_core::ships::Modules;

    use super::*;
    use crate::vessels::equip;

    #[test]
    fn a_device_that_only_one_ship_has_can_be_recorded() {
        let mut world = World::new();
        let ship = world.spawn_empty().id();
        let hubble = Modules::default().file("HST").expect("a ship");
        equip(&mut world, ship, &hubble.design);
        let names = Names::new(&world, ship, "");
        let event = names.event(Device::Own(3), Turn::Close);
        let expected = Event::Own("DEVICE3".to_owned(), "CLOSE".to_owned());
        assert_eq!(event, expected);
        do_own(&mut world, ship, ("DEVICE3", &["CLOSE"]), [0.0; 2]);
        let states = &world.get::<AnimationStates>(ship).expect("states").0;
        let closing: Vec<_> = states.iter().map(|it| it.speed < 0.0).collect();
        assert_eq!(closing, [false, false, true]);
    }
}
