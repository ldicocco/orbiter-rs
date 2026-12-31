//! Ships that dock, and ships that leave.
//!
//! Port of: Src/Orbiter/Vessel.cpp, Src/Orbiter/Psys.cpp
//! Not ported: ports that move with their ship's parts, and those that a module keeps
//!   closed
//!
//! What docked ships do together is in [`composites`](crate::composites).

use std::fmt;

use bevy::prelude::*;
use orbiter_core::composite::Together;
use orbiter_core::docking::{Approach, Capture, Site};
use orbiter_core::frames::Frame;
use orbiter_core::glam::DVec3;
use orbiter_core::mfd::docking::Source;
use orbiter_core::neighbors::{Span, neighbors};
use orbiter_core::radio::Channel;
use orbiter_core::scenario::Notes;

use crate::attachments::{AttachedTo, follow};
use crate::celestials::{Mass, Orbits};
use crate::composites::{company_of, lead_of, motions, regroup, start};
use crate::displays::Cockpit;
use crate::ground::Landed;
use crate::radio::Sender;
use crate::session::FlightResources;
use crate::ships::Course;
use crate::turning::Attitude;
use crate::vessels::{DockingPort, PartOf, Parts};
use crate::{Clock, SimStep, State, StepPhase};

// ANCHOR: docked
/// The port to which a port is docked. Both ports always have this component, and each
/// one names the other. C++: `PortSpec::mate`, `matedock`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockedTo(pub Entity);

/// When a port has let another one go, in seconds of the simulation. C++: `undock_t`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Released(f64);

/// What the ports accept.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DockingRules(pub Capture);

/// If one port lets go, or disappears with its ship, the other one is free, too.
fn let_go(
    removed: On<Remove<DockedTo>>,
    ports: Query<(&DockedTo, Option<&PartOf>)>,
    mut commands: Commands,
) {
    let port = removed.entity;
    let Ok((&DockedTo(other), _)) = ports.get(port) else {
        return;
    };
    // The other one can be on its way out, as well.
    if ports.get(other).is_ok_and(|(back, _)| back.0 == port) {
        commands.entity(other).try_remove::<DockedTo>();
    }
    if let Ok((_, Some(&PartOf(ship)))) = ports.get(port) {
        commands.queue(move |world: &mut World| regroup(world, ship));
    }
}
// ANCHOR_END: docked

/// A port with this does not catch another one by itself. C++: `PortSpec::autodock`, the
/// other way round.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatchesNothing;

// ANCHOR: sites
impl Cockpit<'_> {
    /// The docking ports of a ship, in the order of its design.
    pub fn ports(self, ship: Entity) -> impl Iterator<Item = Entity> {
        let parts = self.world.get::<Parts>(ship);
        parts
            .into_iter()
            .flat_map(Parts::iter)
            .filter(move |&part| self.world.get::<DockingPort>(part).is_some())
    }

    /// The port that holds a port.
    pub fn docked_to(self, port: Entity) -> Option<Entity> {
        self.world.get::<DockedTo>(port).map(|docked| docked.0)
    }

    /// The ship to which a port belongs.
    pub fn ship_of(self, port: Entity) -> Option<Entity> {
        self.world.get::<PartOf>(port).map(|part| part.0)
    }

    /// The ship that is docked at one of the ports, by the number of the port.
    pub fn partner(self, ship: Entity, port: usize) -> Option<Entity> {
        let port = self.ports(ship).nth(port)?;
        self.ship_of(self.docked_to(port)?)
    }

    /// Where a port is and how it moves, relative to the body around which this ship
    /// flies.
    fn site(self, port: Entity) -> Option<Site> {
        let center = self.center(self.ship)?;
        let ship = self.ship_of(port)?;
        let DockingPort(port) = self.world.get(port)?;
        let Attitude(turning) = self.world.get(ship)?;
        Some(Site::new(port, self.course(ship, center)?, *turning))
    }

    /// How a port of this ship stands to a port of another one.
    pub fn approach(self, own: Entity, other: Entity) -> Option<Approach> {
        Some(Approach::new(&self.site(own)?, &self.site(other)?))
    }

    /// The axes of a port, seen from the center of this ship.
    pub fn port_from_here(self, port: Entity) -> Option<Frame> {
        let course = self.world.get::<Course>(self.ship)?;
        let Site { frame, .. } = self.site(port)?;
        Some(Frame {
            origin: frame.origin - course.0.position,
            ..frame
        })
    }

    /// The free port of another ship that is nearest to a port of this one, and its
    /// distance.
    /// C++: `Vessel::closedock`.
    pub fn nearest_port(
        self,
        own: Entity,
        ships: impl IntoIterator<Item = Entity>,
    ) -> Option<(Entity, f64)> {
        let own = self.site(own)?.frame.origin;
        ships
            .into_iter()
            .flat_map(|ship| self.ports(ship))
            .filter(|&port| self.docked_to(port).is_none())
            .filter_map(|port| {
                Some((port, self.site(port)?.frame.origin.distance(own)))
            })
            .min_by(|(_, one), (_, other)| one.total_cmp(other))
    }
}
// ANCHOR_END: sites

// ANCHOR: guide
/// How an instrument finds the port to which it shall lead. C++: `NAV`, `VIS`, `DIRECT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guide {
    /// What this receiver hears. The first one is 0.
    Receiver(usize),
    /// The free port that the pilot sees nearby.
    Sight,
    /// A ship that the pilot has chosen.
    Ship(Entity),
    /// A port that the pilot has chosen.
    Port(Entity),
}

impl Default for Guide {
    fn default() -> Self {
        Self::Receiver(0)
    }
}

/// Where a guide leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Goal {
    /// The ship.
    pub ship: Entity,
    /// The port, if anything is known about it.
    pub port: Option<Entity>,
    /// What the instruments call it.
    pub name: String,
    /// How it was found.
    pub source: Source,
}

impl Guide {
    /// Reads the guide of a display from its notes in a scenario. A ship can have the
    /// number of a port behind its name. C++: `HUD_Docking::ReadParams`.
    pub(crate) fn read(
        notes: &Notes,
        target: &str,
        find: &dyn Fn(&str) -> Option<Entity>,
    ) -> Self {
        if notes.get("VIS").is_some() {
            return Self::Sight;
        }
        let Some(target) = notes.get(target) else {
            let number = notes.get("NAV").and_then(|text| text.trim().parse().ok());
            return Self::Receiver(number.unwrap_or(0));
        };
        match target.split_once(char::is_whitespace) {
            Some((ship, _)) => find(target)
                .map(Self::Port)
                .or_else(|| find(ship).map(Self::Ship)),
            None => find(target).map(Self::Ship),
        }
        .unwrap_or_default()
    }

    /// Writes it down. C++: `HUD_Docking::WriteParams`.
    pub(crate) fn write(
        self,
        notes: &mut Notes,
        target: &str,
        name: &dyn Fn(Entity) -> String,
    ) {
        let [mut receiver, mut sight, mut goal] = [None, None, None];
        match self {
            Self::Receiver(number) => receiver = Some(number.to_string()),
            Self::Sight => sight = Some(String::new()),
            Self::Ship(thing) | Self::Port(thing) => goal = Some(name(thing)),
        }
        notes.put("NAV", receiver);
        notes.put("VIS", sight);
        notes.put(target, goal);
    }

    /// Where it leads, for a pilot who wants to dock with the port `own`.
    pub fn goal(self, cockpit: Cockpit, own: Option<Entity>) -> Option<Goal> {
        /// How near a port must be to be seen, in meters.
        const IN_SIGHT: f64 = 100.0;
        let (port, source) = match self {
            Self::Receiver(_) => {
                let (_, channel) = self.receiver(cockpit)?;
                let sender = cockpit.signal(channel)?.sender;
                let (ship, port, source) = match sender {
                    Sender::Port { ship, port } => (ship, Some(port), Source::Beam),
                    Sender::Transponder(ship) => (ship, None, Source::Transponder),
                    // Nobody can dock on the ground.
                    Sender::Station { .. } => return None,
                };
                return Some(Goal {
                    ship,
                    port,
                    name: sender.name(cockpit),
                    source,
                });
            }
            Self::Sight => {
                let own = own?;
                let near = || cockpit.nearest_port(own, cockpit.ships());
                let seen = || near().filter(|(_, away)| *away < IN_SIGHT);
                let port = cockpit.docked_to(own).or_else(|| Some(seen()?.0));
                (port?, Source::Sight)
            }
            Self::Port(port) => (port, Source::Choice),
            Self::Ship(ship) => {
                return Some(Goal {
                    ship,
                    port: None,
                    name: cockpit.name(ship).to_owned(),
                    source: Source::Choice,
                });
            }
        };
        let ship = cockpit.ship_of(port)?;
        let number = cockpit.ports(ship).position(|other| other == port)? + 1;
        Some(Goal {
            ship,
            port: Some(port),
            name: format!("D-{number:02} {}", cockpit.name(ship)),
            source,
        })
    }

    /// The number of the receiver, beginning with 1, and its channel.
    pub fn receiver(self, cockpit: Cockpit) -> Option<(usize, Channel)> {
        let Self::Receiver(number) = self else {
            return None;
        };
        Some((number + 1, *cockpit.receivers().get(number)?))
    }

    /// The next receiver, or the first one again.
    pub fn next_receiver(self, cockpit: Cockpit) -> Self {
        let count = cockpit.receivers().len().max(1);
        match self {
            Self::Receiver(number) => Self::Receiver((number + 1) % count),
            _ => Self::default(),
        }
    }
}
// ANCHOR_END: guide

// ANCHOR: catch
/// A free port of a flying ship.
struct Free {
    port: Entity,
    lead: Entity,
    center: Entity,
    site: Site,
}

/// Looks at all free ports after every step, and docks those that have met.
/// C++: `Vessel::PostUpdate`.
pub(crate) fn catch(world: &World, mut commands: Commands) {
    /// So long a port does not catch anything after it has let go, in seconds.
    const PAUSE: f64 = 1.0;
    let clock = world.resource::<Clock>();
    let DockingRules(rules) = *world.resource();
    let Some(mut ports) =
        world.try_query_filtered::<(Entity, &PartOf), With<DockingPort>>()
    else {
        return;
    };
    let mut free: Vec<_> = ports
        .iter(world)
        .filter(|(port, _)| {
            // If the time has jumped back, a port was not released a moment ago.
            let is_new = world
                .get(*port)
                .is_some_and(|&Released(at)| (at..=at + PAUSE).contains(&clock.now()));
            let is_open = world.get::<CatchesNothing>(*port).is_none();
            is_open && !is_new && world.get::<DockedTo>(*port).is_none()
        })
        .filter_map(|(port, &PartOf(ship))| {
            let cockpit = Cockpit { world, ship };
            let flies = world.get::<Landed>(ship).is_none()
                && world.get::<AttachedTo>(ship).is_none();
            Some(Free {
                port,
                lead: lead_of(world, ship),
                center: cockpit.center(ship).filter(|_| flies)?,
                site: cockpit.site(port)?,
            })
        })
        .collect();
    // A query promises no order.
    free.sort_by_key(|port| port.port);
    for [own, other] in near(&free, clock.step()) {
        if own.lead == other.lead || own.center != other.center {
            continue;
        }
        let approach = Approach::new(&own.site, &other.site);
        if rules.holds(&approach, clock.step()) {
            let [own, other] = [own.port, other.port];
            commands.queue(move |world: &mut World| dock(world, own, other));
        }
    }
}

/// All pairs of ports that were perhaps near each other during the step, in order.
fn near(free: &[Free], step: f64) -> impl Iterator<Item = [&Free; 2]> {
    let first = free.first().map(|port| port.site);
    let first = first.map_or(DVec3::ZERO, |site| site.velocity);
    let spins = free.iter().map(|port| port.site.spin.length());
    let fastest = spins.fold(0.0, f64::max);
    let spans = free.iter().map(|Free { site, .. }| {
        let way = (site.velocity - first) * step;
        // For somebody who turns, a straight way is a curve.
        let curve = way.length() * fastest * step;
        Span::new(site.frame.origin, way, Capture::REACH + curve)
    });
    let pairs = neighbors(&spans.collect::<Vec<_>>());
    pairs.into_iter().map(|pair| pair.map(|place| &free[place]))
}
// ANCHOR_END: catch

// ANCHOR: dock
/// Connects two free ports of two ships that do not belong together yet. The ships move
/// into their places, and from then on they fly as one. C++: `Vessel::Dock`,
/// `PlanetarySystem::DockVessels`.
pub fn dock(world: &mut World, own: Entity, other: Entity) {
    let ships = [own, other].map(|port| world.get::<PartOf>(port).map(|part| part.0));
    let [Some(own_ship), Some(other_ship)] = ships else {
        return;
    };
    let is_free = |port| world.get::<DockedTo>(port).is_none();
    let leads = [own_ship, other_ship].map(|ship| lead_of(world, ship));
    if !is_free(own) || !is_free(other) || leads[0] == leads[1] {
        return;
    }
    let Some(center) = world.get::<Orbits>(leads[0]).copied() else {
        return;
    };
    let groups = leads.map(|lead| company_of(world, lead));
    let motions = groups.map(|ships| motions(world, &ships, center.0));
    let together = Together::new(&motions.concat());
    // The lighter ones move into their places, and the heavier ones stay as they are.
    let masses = motions.map(|ships| ships.iter().map(|(mass, ..)| mass).sum::<f64>());
    let lead = if masses[0] < masses[1] {
        leads[1]
    } else {
        leads[0]
    };

    world.entity_mut(own).insert(DockedTo(other));
    world.entity_mut(other).insert(DockedTo(own));
    regroup(world, lead);
    start(world, lead, center, &together);
}
// ANCHOR_END: dock

// ANCHOR: undock
/// How fast two ships fly apart that let each other go, in m/s.
pub const PARTING: f64 = 0.2;

/// Opens a port. The two parts fly apart, and the lighter one takes more of the speed.
/// Returns whether there was something to open. C++: `Vessel::Undock`,
/// `SuperVessel::Detach`.
pub fn undock(world: &mut World, port: Entity, speed: f64) -> bool {
    let (Some(&DockedTo(other)), Some(&PartOf(ship))) =
        (world.get(port), world.get::<PartOf>(port))
    else {
        return false;
    };
    let Some(&PartOf(partner)) = world.get::<PartOf>(other) else {
        return false;
    };
    let now = world.resource::<Clock>().now();
    // The observer frees the other port and finds out who still belongs together.
    world
        .entity_mut(port)
        .remove::<DockedTo>()
        .insert(Released(now));
    world.entity_mut(other).insert(Released(now));
    world.flush();

    let away = match (world.get::<Attitude>(ship), world.get::<DockingPort>(port)) {
        (Some(Attitude(turning)), Some(DockingPort(port))) => {
            turning.attitude * port.direction
        }
        _ => DVec3::ZERO,
    };
    let groups = [ship, partner].map(|ship| company_of(world, lead_of(world, ship)));
    let mass = |ships: &Vec<Entity>| {
        let masses = ships.iter().filter_map(|&ship| world.get::<Mass>(ship));
        masses.map(|mass| mass.0).sum::<f64>()
    };
    let masses = [mass(&groups[0]), mass(&groups[1])];
    let share = speed / (masses[0] + masses[1]);
    accelerate(world, &groups[0], -away * share * masses[1]);
    accelerate(world, &groups[1], away * share * masses[0]);
    true
}

/// Changes the velocity of ships that fly. Who stands on the ground stays there.
pub(crate) fn accelerate(world: &mut World, ships: &[Entity], change: DVec3) {
    for &ship in ships {
        if world.get::<Landed>(ship).is_some() {
            continue;
        }
        if let Some(mut course) = world.get_mut::<Course>(ship) {
            course.0.velocity += change;
        }
        if let Some(&(mut state)) = world.get::<State>(ship) {
            state.velocity += change;
            world.entity_mut(ship).insert(state);
        }
    }
}

/// Opens the first port of a ship that is docked. C++: `Vessel::UndockInteractive`.
// DIVERGES: a ship with several docked ports asks for a number in the original.
pub fn undock_first(world: &mut World, ship: Entity) -> bool {
    let cockpit = Cockpit { world, ship };
    let port = cockpit
        .ports(ship)
        .find(|&port| cockpit.docked_to(port).is_some());
    port.is_some_and(|port| undock(world, port, PARTING))
}
// ANCHOR_END: undock

// ANCHOR: notes
/// A connection in a scenario: the number of the own port, that of the other one, and the
/// name of its ship.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    pub(crate) own: usize,
    pub(crate) other: usize,
    pub(crate) ship: String,
}

impl fmt::Display for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{},{}", self.own, self.other, self.ship)
    }
}

impl Connection {
    /// Reads `0:1,ISS`.
    pub(crate) fn new(word: &str) -> Option<Self> {
        let (ports, ship) = word.split_once(',')?;
        let (own, other) = ports.split_once(':')?;
        Some(Self {
            own: own.parse().ok()?,
            other: other.parse().ok()?,
            ship: ship.to_owned(),
        })
    }

    /// Reads `DOCKINFO 0:1,ISS 1:0,GL-02`.
    pub fn read(notes: &Notes) -> Vec<Self> {
        let words = notes.get("DOCKINFO").unwrap_or_default().split_whitespace();
        words.filter_map(Self::new).collect()
    }

    /// Writes into the notes to whom a ship is docked. C++: `Vessel::WriteDefault`.
    pub fn write(world: &World, ship: Entity, notes: &mut Notes) {
        let cockpit = Cockpit { world, ship };
        let words = cockpit.ports(ship).enumerate().filter_map(|(own, port)| {
            let docked = cockpit.docked_to(port)?;
            let partner = cockpit.ship_of(docked)?;
            let connection = Self {
                own,
                other: cockpit.ports(partner).position(|port| port == docked)?,
                ship: cockpit.name(partner).to_owned(),
            };
            Some(connection.to_string())
        });
        let line = words.collect::<Vec<_>>().join(" ");
        // A ship whose class the port does not know has no ports, and its line stays.
        if !line.is_empty() {
            notes.set("DOCKINFO", line);
        } else if cockpit.ports(ship).next().is_some() {
            notes.remove("DOCKINFO");
        }
    }

    /// Connects a ship of a new world with the partners that its scenario names. Where
    /// they are is still what the file says.
    pub fn restore(
        world: &mut World,
        ship: Entity,
        connections: &[Self],
        find: &dyn Fn(&str) -> Option<Entity>,
    ) {
        for connection in connections {
            let cockpit = Cockpit { world, ship };
            let port = |ship, number| cockpit.ports(ship).nth(number);
            let partner = find(&connection.ship).filter(|partner| *partner != ship);
            let own = port(ship, connection.own);
            let other = partner.and_then(|partner| port(partner, connection.other));
            let (Some(own), Some(other)) = (own, other) else {
                continue;
            };
            // Both ships have a line for it, and the first one is enough.
            if [own, other]
                .iter()
                .all(|port| cockpit.docked_to(*port).is_none())
            {
                world.entity_mut(own).insert(DockedTo(other));
                world.entity_mut(other).insert(DockedTo(own));
            }
        }
    }
}
// ANCHOR_END: notes

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<DockingRules>()
        .add_systems(SimStep, catch.after(StepPhase::Publish).after(follow))
        .add_observer(let_go);
}

#[cfg(test)]
pub(crate) mod tests {
    use orbiter_core::docking::mated;
    use orbiter_core::frames::turn;
    use orbiter_core::gravity::StateVector;
    use orbiter_core::rigid::Turning;
    use orbiter_core::ships::{delta_glider, shuttle_pb};
    use orbiter_core::vessel::Design;

    use super::*;
    use crate::advance;
    use crate::composites::{Company, FliesWith};
    use crate::engines::parts_with;
    use crate::jump::{Moves, Way, jump};
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, seen, world};
    use crate::vessels::equip;

    /// Puts a ship before the port of another one, so that both ports look at each
    /// other. `error` is how far it is away from its place, and `velocity` how it
    /// moves. Both are in the axes of the other ship.
    pub(crate) fn before(
        app: &mut App,
        design: &Design,
        other: Entity,
        error: DVec3,
        velocity: DVec3,
    ) -> Entity {
        let world = app.world_mut();
        let body = world.get::<Orbits>(other).expect("an orbit").0;
        let state = world.get::<Course>(other).expect("a ship").0;
        let Attitude(turning) = *world.get(other).expect("a ship");
        let port = Cockpit { world, ship: other }
            .ports(other)
            .find(|&port| world.get::<DockedTo>(port).is_none())
            .and_then(|port| world.get::<DockingPort>(port))
            .expect("a free port");
        let frame = mated(&port.0, &design.ports[0]);
        let start = StateVector {
            position: state.position + turning.attitude * (frame.origin + error),
            velocity: state.velocity + turning.attitude * velocity,
        };
        let ship = launch(world, "PB-01", body, start).expect("a planet");
        equip(world, ship, design);
        world.entity_mut(ship).insert(Attitude(Turning {
            attitude: turning.attitude * frame.rotation,
            spin: DVec3::ZERO,
        }));
        ship
    }

    /// A Delta-glider in a low orbit.
    pub(crate) fn glider() -> (App, Entity, Entity) {
        let (mut app, [_, planet, _]) = world();
        let world = app.world_mut();
        let ship = launch(world, "GL-01", planet, circle(MU, 7e6)).expect("a planet");
        equip(world, ship, &delta_glider(false));
        let attitude = turn(DVec3::new(0.4, -1.0, 0.2));
        world.entity_mut(ship).insert(Attitude(Turning {
            attitude,
            spin: DVec3::ZERO,
        }));
        (app, planet, ship)
    }

    fn sum(world: &World, ships: &[Entity], center: Entity) -> Together {
        Together::new(&motions(world, ships, center))
    }

    // ANCHOR: test_dock
    #[test]
    fn a_port_catches_a_ship_at_every_time_warp() {
        for step in [0.02, 1.0, 30.0] {
            let (mut app, _, glider) = glider();
            // One meter before the port, a little beside it, with 10 cm/s.
            let error = DVec3::new(0.05, 0.02, 1.0);
            let velocity = DVec3::new(0.01, 0.0, -0.1);
            let ship = before(&mut app, &shuttle_pb(), glider, error, velocity);
            let mut time = 0.0;
            while app.world().get::<FliesWith>(ship).is_none() {
                advance(app.world_mut(), step);
                time += step;
                assert!(time < 40.0, "{time}");
            }
            // It moves sideways, too, and is nearest a little before the ten seconds
            // are over.
            assert!((9.84..40.0).contains(&time), "{time}");
            // The heavier ship leads, and the lighter one is where it belongs.
            let world = app.world();
            assert_eq!(lead_of(world, ship), glider);
            let place = seen(&app, ship, glider).position;
            let Attitude(turning) = world.get(glider).expect("a ship");
            let frame = mated(&delta_glider(false).ports[0], &shuttle_pb().ports[0]);
            assert!(place.distance(turning.attitude * frame.origin) < 1e-4);
        }
    }
    // ANCHOR_END: test_dock

    #[test]
    fn a_port_that_catches_nothing_lets_a_ship_pass() {
        for catches in [true, false] {
            let (mut app, _, glider) = glider();
            let world = app.world_mut();
            if !catches {
                let port = parts_with::<DockingPort>(world, glider)[0];
                world.entity_mut(port).insert(CatchesNothing);
            }
            let velocity = DVec3::new(0.0, 0.0, -0.1);
            let ship = before(&mut app, &shuttle_pb(), glider, DVec3::Z, velocity);
            for _ in 0..15 {
                advance(app.world_mut(), 1.0);
            }
            assert_eq!(app.world().get::<FliesWith>(ship).is_some(), catches);
        }
    }

    // ANCHOR: test_momentum
    #[test]
    fn docking_changes_no_momentum() {
        let (mut app, planet, glider) = glider();
        let error = DVec3::new(0.1, 0.2, 0.05);
        let velocity = DVec3::new(0.3, 0.0, -0.5);
        let ship = before(&mut app, &shuttle_pb(), glider, error, velocity);
        let spin = DVec3::new(0.02, -0.01, 0.03);
        let mut attitude = app.world_mut().get_mut::<Attitude>(ship).expect("a ship");
        attitude.0.spin = spin;

        let world = app.world_mut();
        let before = sum(world, &[glider, ship], planet);
        let ports =
            [glider, ship].map(|ship| Cockpit { world, ship }.ports(ship).next());
        let [Some(own), Some(other)] = ports else {
            panic!("both ships have a port");
        };
        dock(world, own, other);
        let after = sum(world, &[glider, ship], planet);
        let error = after.center - before.center;
        assert!(error.position.length() < 1e-8, "{error:?}");
        assert!(error.velocity.length() < 1e-11, "{error:?}");
        let error = after.momentum.distance(before.momentum) / before.momentum.length();
        assert!(error < 1e-10, "{error}");
    }
    // ANCHOR_END: test_momentum

    #[test]
    fn who_flies_past_does_not_dock() {
        let (mut app, _, glider) = glider();
        let error = DVec3::new(0.8, 0.0, 1.0);
        let ship = before(&mut app, &shuttle_pb(), glider, error, -DVec3::Z);
        for _ in 0..200 {
            advance(app.world_mut(), 0.02);
        }
        assert!(app.world().get::<FliesWith>(ship).is_none());
    }

    #[test]
    fn the_rules_can_be_strict() {
        for (rules, docks) in [(Capture::Forgiving, true), (Capture::Strict, false)] {
            let (mut app, _, glider) = glider();
            app.insert_resource(DockingRules(rules));
            let error = DVec3::Z;
            let ship = before(&mut app, &shuttle_pb(), glider, error, -DVec3::Z);
            for _ in 0..100 {
                advance(app.world_mut(), 0.02);
            }
            assert_eq!(app.world().get::<FliesWith>(ship).is_some(), docks);
        }
    }

    // ANCHOR: test_undock
    #[test]
    fn the_lighter_ship_leaves_faster() {
        let (mut app, planet, glider) = glider();
        let start = DVec3::Z * 0.5;
        let ship = before(&mut app, &shuttle_pb(), glider, start, -DVec3::Z);
        for _ in 0..60 {
            advance(app.world_mut(), 0.02);
        }
        let world = app.world_mut();
        assert!(world.get::<Company>(glider).is_some());
        let before = sum(world, &[glider, ship], planet);
        assert!(undock_first(world, ship));
        assert!(!undock_first(world, ship));
        assert!(world.get::<Company>(glider).is_none());
        let after = sum(world, &[glider, ship], planet);
        let momentum = after.center.velocity.distance(before.center.velocity);
        assert!(momentum < 1e-9, "{momentum}");
        let apart = |app: &App| {
            let cockpit = Cockpit {
                world: app.world(),
                ship,
            };
            let [own, other] = [ship, glider].map(|ship| cockpit.ports(ship).next());
            cockpit.approach(own.unwrap(), other.unwrap()).unwrap()
        };
        assert!((apart(&app).velocity.z + PARTING).abs() < 1e-9);
        for _ in 0..500 {
            advance(app.world_mut(), 0.02);
        }
        // Ten seconds later they are two meters apart, and nobody has docked again.
        assert!((apart(&app).distance() - 2.0).abs() < 0.05);
    }
    // ANCHOR_END: test_undock

    #[test]
    fn a_port_catches_again_after_a_jump_back_in_time() {
        let (mut app, _, glider) = glider();
        let start = DVec3::Z * 0.1;
        let ship = before(&mut app, &shuttle_pb(), glider, start, -DVec3::Z);
        let docks = |app: &mut App| {
            (0..100).any(|_| {
                advance(app.world_mut(), 0.02);
                app.world().get::<FliesWith>(ship).is_some()
            })
        };
        assert!(docks(&mut app));
        assert!(undock_first(app.world_mut(), ship));
        assert!(!docks(&mut app));
        let world = app.world_mut();
        let date = world.resource::<Clock>().date();
        let moves = Moves {
            orbiting: Way::Space,
            ..default()
        };
        jump(world, date - 1.0, moves);
        // It turns back.
        let Attitude(turning) = *world.get(glider).expect("a ship");
        accelerate(world, &[ship], turning.attitude * DVec3::Z * -0.5);
        assert!(docks(&mut app));
    }

    #[test]
    fn a_ship_that_disappears_leaves_a_free_port() {
        let (mut app, _, glider) = glider();
        let start = DVec3::Z * 0.5;
        let ship = before(&mut app, &shuttle_pb(), glider, start, -DVec3::Z);
        for _ in 0..60 {
            advance(app.world_mut(), 0.02);
        }
        // Here the lead goes, and the other ship flies on alone.
        app.world_mut().despawn(glider);
        let world = app.world();
        assert!(world.get::<FliesWith>(ship).is_none());
        let cockpit = Cockpit { world, ship };
        assert!(
            cockpit
                .ports(ship)
                .all(|port| cockpit.docked_to(port).is_none())
        );
        advance(app.world_mut(), 0.02);
    }
}
