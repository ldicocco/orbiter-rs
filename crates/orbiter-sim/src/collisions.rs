//! Ships that hit each other.
//!
//! Port of: Src/Orbiter/Vessel.cpp

use std::collections::BTreeMap;
use std::mem::take;
use std::sync::Arc;

use bevy::prelude::*;
use orbiter_core::collision::{Grip, Hit, Solid, bounce};
use orbiter_core::composite::Composite;
use orbiter_core::frames::Frame;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::hull::{Hull, Meeting, Placed};
use orbiter_core::neighbors::{Span, neighbors};
use orbiter_core::rigid::Turning;
use orbiter_core::system::Spin;

use crate::animations::{AnimationStates, Shape};
use crate::attachments::{carry, first_carrier, follow};
use crate::bases::{SurfaceBase, Walls};
use crate::cargo::stow_again;
use crate::celestials::{Orbits, Rotation};
use crate::composites::{frames, lead_of, motions, place, whole};
use crate::displays::Cockpit;
use crate::docking::{DockedTo, catch};
use crate::feet::let_go;
use crate::ground::Landed;
use crate::pilot::{Focus, Pilot};
use crate::playback::is_playing;
use crate::session::FlightResources;
use crate::ships::Ship;
use crate::turning::Attitude;
use crate::{Clock, SimStep, State, StepPhase};

// ANCHOR: shell
/// The shape of a ship for everybody who hits it. A ship without it is a ghost.
#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct Shell {
    hull: Arc<Hull>,
    /// How far it reaches from the center, in meters.
    reach: f64,
}

impl Shell {
    /// The shell of a ship with this hull.
    pub fn new(hull: Hull) -> Self {
        Self {
            reach: hull.reach(),
            hull: Arc::new(hull),
        }
    }
}

/// So near do ships have to be before anybody looks closer, in meters.
const NEAR: f64 = 5.0;

/// So far do ghosts have to part, in meters.
const PARTED: f64 = 0.25;

/// Nobody survives a collision with this speed, in m/s.
const DEADLY: f64 = 500.0;

/// How two ships feel each other that are not connected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pair {
    /// They cannot fly through each other.
    Solid,
    /// They were in each other when they became a pair. Until they have parted, nothing
    /// happens. C++: `s_disabledCollisionPairs`.
    Ghosts,
}

/// What the world knows about collisions.
#[derive(Resource, Debug)]
pub struct Collisions {
    /// Whether there are any. C++: `CfgPhysicsPrm.bVesselCollision`.
    pub enabled: bool,
    /// All pairs that were near each other in the last step.
    pairs: BTreeMap<[Entity; 2], Pair>,
}

impl Default for Collisions {
    fn default() -> Self {
        Self {
            enabled: true,
            pairs: BTreeMap::new(),
        }
    }
}

impl Collisions {
    /// A world of ghosts.
    pub fn none() -> Self {
        Self {
            enabled: false,
            ..Self::default()
        }
    }

    /// After a jump, any two ships can be in each other.
    pub(crate) fn forget(&mut self) {
        self.pairs.clear();
    }
}
// ANCHOR_END: shell

// ANCHOR: collide
/// Finds all ships that have hit each other or a building in this step, and lets them
/// bounce.
/// C++: `Vessel::PostUpdate`.
pub(crate) fn collide(
    world: &mut World,
    ships: &mut QueryState<Entity, (With<Ship>, With<Shell>)>,
    bases: &mut QueryState<Entity, With<Walls>>,
) {
    let mut collisions = world.resource_mut::<Collisions>();
    let before = take(&mut collisions.pairs);
    if !collisions.enabled {
        return;
    }
    let mut ships: Vec<_> = ships.iter(world).collect();
    let mut bases: Vec<_> = bases.iter(world).collect();
    // A query promises no order.
    ships.sort_unstable();
    bases.sort_unstable();
    let mut pairs = BTreeMap::new();
    for pair in near(world, &ships) {
        if let Some(now) = meet(world, pair, before.get(&pair).copied()) {
            pairs.insert(pair, now);
        }
    }
    for pair in ships
        .iter()
        .flat_map(|&ship| bases.iter().map(move |&it| [ship, it]))
    {
        if let Some(now) = meet_walls(world, pair, before.get(&pair).copied()) {
            pairs.insert(pair, now);
        }
    }
    world.resource_mut::<Collisions>().pairs = pairs;
}

/// All pairs of ships that were perhaps near each other during the step, in order.
fn near(world: &World, ships: &[Entity]) -> Vec<[Entity; 2]> {
    let step = world.resource::<Clock>().step();
    let state = |ship: Entity| world.get::<State>(ship).copied();
    let Some(first) = ships.iter().copied().find_map(state) else {
        return Vec::new();
    };
    let spans = ships.iter().map(|&ship| {
        // Seen from the first ship. As seen from the Sun, all of them fly far in a step.
        let State { position, velocity } = state(ship).unwrap_or_default();
        let way = (velocity - first.velocity) * step;
        let reach = world.get::<Shell>(ship).map_or(0.0, |shell| shell.reach);
        Span::new(position - first.position, way, reach + NEAR)
    });
    let pairs = neighbors(&spans.collect::<Vec<_>>());
    pairs
        .into_iter()
        .map(|pair| pair.map(|place| ships[place]))
        .collect()
}

/// Looks at one pair, and says what it is from now on. Ships that are connected, or that
/// both stand on the ground, are none. C++: `Vessel::ResolveCollisionWith`.
fn meet(world: &mut World, pair: [Entity; 2], before: Option<Pair>) -> Option<Pair> {
    let leads = pair.map(|ship| lead_of(world, first_carrier(world, ship)));
    let stand = leads
        .iter()
        .all(|&lead| world.get::<Landed>(lead).is_some());
    // A film goes on as it was recorded.
    let is_shown = leads.iter().any(|&lead| is_playing(world, lead));
    if leads[0] == leads[1] || stand || is_shown {
        return None;
    }
    let (away, way) = between(world, pair)?;
    let [own, other] = pair.map(|ship| world.get::<Shell>(ship));
    if nearest(away, way) > own?.reach + other?.reach + NEAR {
        return None;
    }

    // In axes that do not turn.
    let attitudes = pair.map(|ship| world.get::<Attitude>(ship));
    let own = placed(world, pair[0], attitudes[0]?.0.attitude, DVec3::ZERO)?;
    let there = |place| placed(world, pair[1], attitudes[1]?.0.attitude, place);
    let other = there(away)?;
    let is_ghost = match before {
        // Whoever comes from far away was not in the other when the step began.
        None => own.touches(&there(away - way)?, 0.0),
        Some(Pair::Ghosts) => own.touches(&other, PARTED),
        Some(Pair::Solid) => false,
    };
    if is_ghost {
        return Some(Pair::Ghosts);
    }
    // From here on, a long step could hide too much.
    let mut clock = world.resource_mut::<Clock>();
    if clock.warp() > 1.0 {
        clock.set_warp(1.0, 0.0);
    }
    let ports = meeting_ports(world, pair);
    if let Some(meeting) = own.meet(&other, -way, |hit| !is_docking(&ports, hit)) {
        part(world, pair[0], leads, &meeting);
    }
    Some(Pair::Solid)
}
// ANCHOR_END: collide

// ANCHOR: near
/// The way from the first ship to the second one, and how it has changed during the step.
fn between(world: &World, [one, other]: [Entity; 2]) -> Option<(DVec3, DVec3)> {
    let center = world.get::<Orbits>(one)?.0;
    let motions = motions(world, &[one, other], center);
    let [(_, _, one, _), (_, _, other, _)] = motions[..] else {
        return None;
    };
    let step = world.resource::<Clock>().step();
    let away = other.position - one.position;
    Some((away, (other.velocity - one.velocity) * step))
}

/// The smallest distance during a step that ends at `away`, after a straight way.
fn nearest(away: DVec3, way: DVec3) -> f64 {
    let back = away.dot(way) / way.length_squared();
    // Without a way, this is no number, and the end is as good as every other moment.
    let back = if back.is_nan() {
        0.0
    } else {
        back.clamp(0.0, 1.0)
    };
    (away - way * back).length()
}

/// The hull of a ship with an attitude, at a place.
fn placed(
    world: &World,
    ship: Entity,
    attitude: DQuat,
    position: DVec3,
) -> Option<Placed> {
    let shell = world.get::<Shell>(ship)?;
    let states = world
        .get::<AnimationStates>(ship)
        .map(AnimationStates::states);
    let shape = world.get::<Shape>(ship).zip(states.as_deref());
    let moving = shape.map(|(shape, states)| (&shape.animations, states));
    Some(Placed::new(&shell.hull, moving, attitude, position))
}
// ANCHOR_END: near

// ANCHOR: docking
/// The places of free ports that look at each other, seen from the first ship.
/// C++: `Vessel::ComputeDockApproachMasks`.
fn meeting_ports(world: &World, [one, other]: [Entity; 2]) -> Vec<DVec3> {
    /// In meters.
    const NEAR: f64 = 5.0;
    const TOUCHING: f64 = 0.5;
    let cockpit = Cockpit { world, ship: one };
    let ports = |ship| {
        let free = cockpit
            .ports(ship)
            .filter(|&port| world.get::<DockedTo>(port).is_none());
        let frames = free.filter_map(|port| cockpit.port_from_here(port));
        frames.collect::<Vec<Frame>>()
    };
    let others = ports(other);
    let pairs = ports(one).into_iter().flat_map(|own| {
        let others = others.iter().filter(move |other| {
            let [out, back] = [&own, other].map(|port| port.rotation * DVec3::Z);
            let way = other.origin - own.origin;
            let distance = way.length();
            let ahead = way / distance;
            let faces = ahead.dot(out) > 0.5 && ahead.dot(back) < -0.5;
            distance < NEAR && out.dot(back) < -0.8 && (distance < TOUCHING || faces)
        });
        others.flat_map(move |other| [own.origin, other.origin])
    });
    pairs.collect()
}

/// Ships that dock have to touch, there and nowhere else.
// DIVERGES: the original cuts a hole into the hull around each port. Here a hull is
// complete, and a contact near a port is forgiven.
fn is_docking(ports: &[DVec3], hit: &Hit) -> bool {
    /// In meters.
    const AROUND: f64 = 3.0;
    ports.iter().any(|port| port.distance(hit.place) < AROUND)
}
// ANCHOR_END: docking

// ANCHOR: part
/// Everything that is connected to a ship, as one body.
struct Side {
    lead: Entity,
    center: Orbits,
    ships: Vec<(Entity, Frame)>,
    whole: Composite,
    /// The body with its own axes.
    solid: Solid,
}

impl Side {
    fn new(world: &World, lead: Entity) -> Option<Self> {
        let ships = frames(world, lead);
        let whole = whole(world, &ships);
        let &center = world.get::<Orbits>(lead)?;
        let &(.., state, turning) = motions(world, &[lead], center.0).first()?;
        let (state, turning) = whole.from_first((state, turning));
        Some(Self {
            lead,
            center,
            solid: Solid {
                mass: whole.mass,
                inertia: whole.body.inertia,
                state,
                turning: Turning {
                    attitude: turning.attitude * whole.principal,
                    spin: whole.principal.inverse() * turning.spin,
                },
            },
            ships,
            whole,
        })
    }

    /// Lets the ships fly on from here.
    fn release(self, world: &mut World) {
        let Solid { state, turning, .. } = self.solid;
        let turning = Turning {
            attitude: turning.attitude * self.whole.principal.inverse(),
            spin: self.whole.principal * turning.spin,
        };
        let_go(world, self.lead);
        place(world, &self.ships, self.center, |frame| {
            self.whole.ship((state, turning), frame)
        });
        for (ship, _) in self.ships {
            carry(world, ship);
        }
    }
}

/// Lets two groups of ships bounce off each other. The meeting is seen from `one`.
fn part(
    world: &mut World,
    one: Entity,
    leads: [Entity; 2],
    meeting: &Meeting,
) -> Option<()> {
    let [Some(mut own), Some(mut other)] = leads.map(|lead| Side::new(world, lead))
    else {
        return None;
    };
    // Both have to be seen from the same body, and from the place of the first ship.
    let &(.., here, _) = motions(world, &[one], own.center.0).first()?;
    let &(.., there, _) = motions(world, &[other.lead], own.center.0).first()?;
    let &(.., seen, _) = motions(world, &[other.lead], other.center.0).first()?;
    let shift = |state: StateVector, origin: StateVector| StateVector {
        position: state.position - origin.position,
        velocity: state.velocity - origin.velocity,
    };
    let origin = StateVector {
        position: here.position,
        velocity: DVec3::ZERO,
    };
    let from_other = shift(seen, shift(there, origin));
    let mut bodies = [own.solid, other.solid];
    bodies[0].state = shift(bodies[0].state, origin);
    bodies[1].state = shift(bodies[1].state, from_other);

    if meeting.hit.closing([&bodies[0], &bodies[1]]) > DEADLY {
        for lead in leads {
            destroy(world, lead);
        }
        return None;
    }
    let step = world.resource::<Clock>().step();
    let kicks = bounce([&bodies[0], &bodies[1]], &meeting.hit, Grip::HULLS, step);
    let momentum = |body: &Solid| body.state.velocity * body.mass;
    let common = (momentum(&bodies[0]) + momentum(&bodies[1]))
        / (bodies[0].mass + bodies[1].mass);
    let sides = [&mut own, &mut other].into_iter().zip(&bodies).zip(kicks);
    for ((side, body), kick) in sides {
        let Solid { state, turning, .. } = &mut side.solid;
        // They have flown on without knowing of the collision. Instead, they stay
        // together for the rest of the step.
        let back = (common - body.state.velocity) * (meeting.rest * step);
        state.position += kick.shift + back;
        state.velocity += kick.velocity;
        turning.spin += kick.spin;
    }
    own.release(world);
    other.release(world);
    Some(())
}
// ANCHOR_END: part

// ANCHOR: walls
/// Looks at a ship and the buildings of a base. C++: `Vessel::CheckBaseCollisions`.
fn meet_walls(
    world: &mut World,
    [ship, base]: [Entity; 2],
    before: Option<Pair>,
) -> Option<Pair> {
    let lead = lead_of(world, first_carrier(world, ship));
    let body = world.get::<SurfaceBase>(base)?.body;
    if world.get::<Landed>(lead).is_some() || world.get::<Orbits>(ship)?.0 != body {
        return None;
    }
    let walls = world.get::<Walls>(base)?;
    let clock = world.resource::<Clock>();
    let ground = Ground {
        spin: world.get::<Rotation>(body)?.0,
        base: walls.frame,
        date: clock.next_date(),
    };
    let step = clock.step();
    let &(.., course, turning) = motions(world, &[ship], body).first()?;
    let (course, turning) = ground.seen(course, turning);
    let way = course.velocity * step;
    let reach = world.get::<Shell>(ship)?.reach + walls.reach + NEAR;
    if nearest(course.position, way) > reach || is_playing(world, lead) {
        return None;
    }

    let here = |place| placed(world, ship, turning.attitude, place);
    let own = here(course.position)?;
    let is_ghost = match before {
        None => here(course.position - way)?.touches(&walls.hull, 0.0),
        Some(Pair::Ghosts) => own.touches(&walls.hull, PARTED),
        Some(Pair::Solid) => false,
    };
    if is_ghost {
        return Some(Pair::Ghosts);
    }
    if let Some(meeting) = own.meet(&walls.hull, way, |_| true) {
        strike(world, lead, &ground, &meeting);
    }
    Some(Pair::Solid)
}

// ANCHOR_END: walls

/// The axes of a base at a date.
struct Ground {
    spin: Spin,
    base: Frame,
    date: f64,
}

impl Ground {
    /// From the axes of the base to those of the sky.
    fn rotation(&self) -> DQuat {
        self.spin.attitude_at(self.date) * self.base.rotation
    }

    /// A motion around the center of the body, as somebody in the base sees it.
    fn seen(&self, ship: StateVector, turning: Turning) -> (StateVector, Turning) {
        let place = self.spin.attitude_at(self.date).inverse() * ship.position;
        let back = self.rotation().inverse();
        let of_ground = self.spin.velocity_of_ground(place);
        let state = StateVector {
            position: self.base.point_from_parent(place),
            velocity: back * ship.velocity - self.base.direction_from_parent(of_ground),
        };
        let attitude = back * turning.attitude;
        (
            state,
            Turning {
                attitude,
                ..turning
            },
        )
    }
}

// ANCHOR: strike
/// Lets a ship and everything connected to it bounce off a wall.
fn strike(
    world: &mut World,
    lead: Entity,
    ground: &Ground,
    meeting: &Meeting,
) -> Option<()> {
    let mut side = Side::new(world, lead)?;
    let (state, turning) = ground.seen(side.solid.state, side.solid.turning);
    let body = Solid {
        state,
        turning,
        ..side.solid
    };
    let wall = Solid {
        mass: f64::INFINITY,
        inertia: DVec3::ONE,
        state: StateVector::default(),
        turning: Turning::default(),
    };
    let bodies = [&body, &wall];
    let closing = meeting.hit.closing(bodies);
    if closing > DEADLY {
        destroy(world, lead);
        return None;
    }
    let step = world.resource::<Clock>().step();
    // A ship that only rests against a wall does not bounce.
    let grip = Grip {
        restitution: if closing > 0.5 { 0.1 } else { 0.0 },
        friction: 0.8,
    };
    let [kick, _] = bounce(bodies, &meeting.hit, grip, step);
    let rotation = ground.rotation();
    // For the rest of the step, the ship stays where it hit the wall.
    let back = state.velocity * (meeting.rest * step);
    side.solid.state.position += rotation * (kick.shift - back);
    side.solid.state.velocity += rotation * kick.velocity;
    side.solid.turning.spin += kick.spin;
    side.release(world);
    Some(())
}
// ANCHOR_END: strike

// ANCHOR: destroy
/// Takes a ship out of the world. Whoever was docked to it flies on alone, whoever carried
/// it gets lighter, and its pilot changes to another ship.
/// C++: `Vessel::RequestDestruct`, `PlanetarySystem::DelVessel`.
pub fn destroy(world: &mut World, ship: Entity) {
    let carrier = Cockpit { world, ship }.carrier_of(ship);
    world.despawn(ship);
    world.flush();
    if let Some(carrier) = carrier {
        stow_again(world, carrier);
    }
    if world.resource::<Focus>().0 == Some(ship) {
        let mut pilots = world.query_filtered::<Entity, With<Pilot>>();
        let next = pilots.iter(world).min();
        world.insert_resource(Focus(next));
    }
}
// ANCHOR_END: destroy

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<Collisions>().add_systems(
        SimStep,
        collide.after(StepPhase::Publish).after(catch).after(follow),
    );
}

#[cfg(test)]
mod tests {
    use orbiter_core::base::Base;
    use orbiter_core::composite::Together;
    use orbiter_core::files::Installation;
    use orbiter_core::hull::Piece;
    use orbiter_core::ships::{delta_glider, shuttle_pb};
    use orbiter_core::vessel::Design;

    use super::*;
    use crate::advance;
    use crate::bases::settle;
    use crate::celestials::Mass;
    use crate::composites::FliesWith;
    use crate::docking::tests::{before, glider};
    use crate::docking::{PARTING, undock_first};
    use crate::feet::tests::standing;
    use crate::ships::tests::{MU, circle, seen, world};
    use crate::ships::{Course, launch};
    use crate::vessels::equip;

    /// A box around the center. The numbers are half of its sides, in meters.
    fn shell(half: DVec3) -> Shell {
        let corner = |i: u8| {
            let sign = |bit: u8| if i & bit == 0 { -1.0 } else { 1.0 };
            half * DVec3::new(sign(1), sign(2), sign(4))
        };
        Shell::new(Hull {
            pieces: vec![Piece {
                group: [0, 0],
                points: (0..8).map(corner).collect(),
            }],
        })
    }

    /// A ShuttlePB without a port, because two ports that meet by chance would dock.
    fn closed() -> Design {
        Design {
            ports: Vec::new(),
            ..shuttle_pb()
        }
    }

    /// Two of them in one orbit, as boxes of 4 by 2 by 6 meters. The second one is `away`
    /// from the first one, and flies with `velocity` past it.
    fn boxes(away: DVec3, velocity: DVec3) -> (App, Entity, [Entity; 2]) {
        let (mut app, [_, planet, _]) = world();
        let world = app.world_mut();
        let start = circle(MU, 7e6);
        let other = StateVector {
            position: start.position + away,
            velocity: start.velocity + velocity,
        };
        let ships = [("PB-01", start), ("PB-02", other)].map(|(name, state)| {
            let ship = launch(world, name, planet, state).expect("a planet");
            equip(world, ship, &closed());
            world
                .entity_mut(ship)
                .insert(shell(DVec3::new(2.0, 1.0, 3.0)));
            ship
        });
        world.insert_resource(Focus(Some(ships[0])));
        (app, planet, ships)
    }

    fn fly(app: &mut App, steps: usize, step: f64) {
        for _ in 0..steps {
            advance(app.world_mut(), step);
        }
    }

    // ANCHOR: test_bump
    #[test]
    fn two_ships_bump_into_each_other() {
        // Ten meters away, and not quite in the middle.
        let away = DVec3::new(10.0, 0.5, 1.0);
        let (mut app, planet, ships) = boxes(away, DVec3::NEG_X * 2.0);
        let sum = |app: &App| Together::new(&motions(app.world(), &ships, planet));
        let start = sum(&app);
        // In short steps, because a ship is moved out of the other one by hand.
        fly(&mut app, 2500, 0.002);
        let end = sum(&app);
        // After five seconds, they would be in each other without a collision.
        let apart = seen(&app, ships[1], ships[0]);
        assert!(apart.position.x > 4.0, "{}", apart.position);
        // What is left of 2 m/s has gone into the turn, too.
        assert!((0.0..0.4).contains(&apart.velocity.x), "{}", apart.velocity);
        for ship in ships {
            let Attitude(turning) = app.world().get(ship).expect("a ship");
            assert!(turning.spin.length() > 0.05, "{}", turning.spin);
        }
        // Both together have the same angular momentum as before.
        let error = end.momentum.distance(start.momentum) / start.momentum.length();
        assert!(error < 1e-3, "{error}");
    }
    // ANCHOR_END: test_bump

    // ANCHOR: test_bullet
    #[test]
    fn nobody_flies_through_a_ship() {
        // In one step of a tenth of a second, 40 meters. They hit each other several
        // times, and spin, but nobody comes out on the other side.
        let (mut app, _, ships) = boxes(DVec3::X * 100.0, DVec3::NEG_X * 400.0);
        for _ in 0..10 {
            fly(&mut app, 1, 0.1);
            let apart = seen(&app, ships[1], ships[0]);
            assert!(apart.position.x > 1.0, "{}", apart.position);
        }
        let apart = seen(&app, ships[1], ships[0]);
        assert!(apart.velocity.x > -40.0, "{}", apart.velocity);
    }

    #[test]
    fn a_very_fast_collision_destroys_both() {
        let (mut app, _, ships) = boxes(DVec3::X * 100.0, DVec3::NEG_X * 600.0);
        let third = app.world_mut().spawn(Pilot::default()).id();
        fly(&mut app, 10, 0.1);
        assert!(
            ships
                .iter()
                .all(|&ship| app.world().get_entity(ship).is_err())
        );
        // And the person at the keyboard flies another ship.
        assert_eq!(*app.world().resource::<Focus>(), Focus(Some(third)));
    }
    // ANCHOR_END: test_bullet

    // ANCHOR: test_ghosts
    #[test]
    fn ships_that_begin_in_each_other_are_ghosts_until_they_part() {
        let (mut app, _, ships) = boxes(DVec3::X, DVec3::X);
        fly(&mut app, 100, 0.02);
        let apart = seen(&app, ships[1], ships[0]);
        assert!((apart.velocity.x - 1.0).abs() < 0.01, "{}", apart.velocity);
        fly(&mut app, 150, 0.02);
        // Now they are 6 meters apart, and feel each other when they come back.
        let mut course = app.world_mut().get_mut::<Course>(ships[1]).expect("a ship");
        course.0.velocity.x -= 2.0;
        fly(&mut app, 200, 0.02);
        let apart = seen(&app, ships[1], ships[0]);
        assert!(apart.position.x > 4.0, "{}", apart.position);
        assert!(apart.velocity.x > 0.0, "{}", apart.velocity);
    }
    // ANCHOR_END: test_ghosts

    // ANCHOR: test_walls
    /// A tower of 40 by 60 by 40 meters on the rotating planet, and a ship as a small box
    /// beside it or in it. It moves over the ground, seen in the axes of the base.
    fn tower(place: DVec3, velocity: DVec3) -> (App, Entity, Entity) {
        let (mut app, [_, planet, _]) = world();
        let world = app.world_mut();
        // With so little mass, nothing falls faster than 0.01 m/s².
        world.entity_mut(planet).insert(Mass(1.5e20));
        let mut spin = world.get_mut::<Rotation>(planet).expect("a body");
        spin.0.period = 5400.0;
        let base = Base::read(
            "Name = Tower\nLocation = 30 40\nBEGIN_OBJECTLIST\n\
             BLOCK\nSCALE 40 60 40\nCOLLISION\nEND\nEND_OBJECTLIST",
        );
        let base = Arc::new(base.expect("a base"));
        let nowhere = Installation::new("nowhere");
        let base = settle(world, &nowhere, planet, base).expect("a planet");
        let (frame, spin) = (
            world.get::<Walls>(base).unwrap().frame,
            spin_of(world, planet),
        );
        let place = frame.point_to_parent(place);
        let now = spin.attitude_at(world.resource::<Clock>().date());
        let over_ground = frame.direction_to_parent(velocity);
        let state = StateVector {
            position: now * place,
            velocity: now * (over_ground + spin.velocity_of_ground(place)),
        };
        let ship = launch(world, "PB-01", planet, state).expect("a planet");
        equip(world, ship, &closed());
        let box_ = shell(DVec3::new(2.0, 1.0, 3.0));
        world.entity_mut(ship).insert(box_);
        (app, ship, base)
    }

    fn spin_of(world: &World, body: Entity) -> Spin {
        world.get::<Rotation>(body).expect("a body").0
    }

    /// The motion of the ship as somebody in the base sees it.
    fn seen_from_base(app: &App, ship: Entity, base: Entity) -> StateVector {
        let world = app.world();
        let body = world.get::<SurfaceBase>(base).expect("a base").body;
        let ground = Ground {
            spin: spin_of(world, body),
            base: world.get::<Walls>(base).expect("walls").frame,
            date: world.resource::<Clock>().date(),
        };
        let course = world.get::<Course>(ship).expect("a ship").0;
        ground.seen(course, Turning::default()).0
    }

    #[test]
    fn a_ship_bounces_off_a_building() {
        // Slowly and fast, in steps of 40 centimeters.
        for speed in [5.0, 200.0] {
            let place = DVec3::new(-10.0, 45.0, -50.0);
            let (mut app, ship, base) = tower(place, DVec3::Z * speed);
            let time = 40.0 / speed;
            fly(&mut app, 100, time / 100.0);
            let end = seen_from_base(&app, ship, base);
            assert!(end.position.z < -20.0, "{}", end.position);
            assert!(
                (-0.5 * speed..0.0).contains(&end.velocity.z),
                "{}",
                end.velocity
            );
        }
    }

    #[test]
    fn nobody_flies_through_a_wall() {
        // Steps of 20 meters end in the tower, and steps of 80 meters behind it.
        for step in [0.1, 0.4] {
            let place = DVec3::new(-10.0, 45.0, -50.0);
            let (mut app, ship, base) = tower(place, DVec3::Z * 200.0);
            for _ in 0..3 {
                fly(&mut app, 1, step);
                let now = seen_from_base(&app, ship, base);
                assert!(now.position.z < -20.0, "{}", now.position);
            }
        }
    }

    #[test]
    fn a_ship_leaves_the_building_in_which_it_began() {
        let (mut app, ship, base) = tower(DVec3::Y * 30.0, DVec3::Z * 50.0);
        fly(&mut app, 100, 0.01);
        let end = seen_from_base(&app, ship, base);
        assert!((end.velocity.z - 50.0).abs() < 0.1, "{}", end.velocity);
        assert!(end.position.z > 45.0, "{}", end.position);
    }
    // ANCHOR_END: test_walls

    // ANCHOR: test_port
    #[test]
    fn a_ship_can_still_dock_and_leave() {
        let (mut app, _, glider) = glider();
        let error = DVec3::new(0.05, 0.02, 2.0);
        let ship = before(&mut app, &shuttle_pb(), glider, error, DVec3::NEG_Z * 0.2);
        // Both boxes end half a meter beyond their ports.
        let world = app.world_mut();
        for (ship, design) in [(glider, delta_glider(false)), (ship, shuttle_pb())] {
            let long = design.ports[0].place.length() + 0.5;
            world
                .entity_mut(ship)
                .insert(shell(DVec3::new(1.0, 1.0, long)));
        }
        fly(&mut app, 600, 0.02);
        let is_docked = |app: &App| app.world().get::<FliesWith>(ship).is_some();
        assert!(is_docked(&app));

        undock_first(app.world_mut(), glider);
        fly(&mut app, 500, 0.02);
        assert!(!is_docked(&app));
        let apart = seen(&app, ship, glider);
        let speed = apart.velocity.dot(apart.position.normalize());
        assert!((speed - PARTING).abs() < 0.01, "{speed}");
    }

    #[test]
    fn a_wall_beside_the_port_is_hard() {
        let (mut app, _, glider) = glider();
        // Four meters beside the port, a ship can only hit the wing.
        let error = DVec3::new(4.0, 0.0, 2.0);
        let ship = before(&mut app, &shuttle_pb(), glider, error, DVec3::NEG_Z);
        let world = app.world_mut();
        for (ship, design) in [(glider, delta_glider(false)), (ship, shuttle_pb())] {
            let long = design.ports[0].place.length();
            world
                .entity_mut(ship)
                .insert(shell(DVec3::new(6.0, 1.0, long)));
        }
        let before = seen(&app, ship, glider);
        fly(&mut app, 200, 0.02);
        let after = seen(&app, ship, glider);
        let way = before.velocity.normalize();
        assert!(after.velocity.dot(way) < 0.5, "{}", after.velocity);
    }
    // ANCHOR_END: test_port

    // ANCHOR: test_wake
    #[test]
    fn a_push_wakes_a_ship_on_the_ground() {
        let (mut app, planet, ship) = standing(&closed());
        let state = seen(&app, ship, planet);
        let up = state.position.normalize();
        let east = up.any_orthonormal_vector();
        let start = StateVector {
            position: state.position + east * 10.0,
            velocity: state.velocity - east * 20.0,
        };
        let world = app.world_mut();
        let other = launch(world, "PB-02", planet, start).expect("a planet");
        equip(world, other, &closed());
        let Attitude(turning) = *world.get(ship).expect("a ship");
        world.entity_mut(other).insert(Attitude(turning));
        for ship in [ship, other] {
            world.entity_mut(ship).insert(shell(DVec3::splat(1.5)));
        }
        fly(&mut app, 100, 0.02);
        assert!(app.world().get::<Landed>(ship).is_none());
        let moved = seen(&app, ship, planet).position - state.position;
        assert!(moved.dot(east) < -0.5, "{moved}");
    }
    // ANCHOR_END: test_wake

    #[test]
    fn time_runs_normally_near_another_ship() {
        let (mut app, _, _) = boxes(DVec3::X * 300.0, DVec3::NEG_X);
        app.world_mut().resource_mut::<Clock>().set_warp(10.0, 0.0);
        fly(&mut app, 60, 0.1);
        assert_eq!(app.world().resource::<Clock>().warp(), 10.0);
        fly(&mut app, 300, 0.1);
        assert_eq!(app.world().resource::<Clock>().warp(), 1.0);
    }

    #[test]
    fn a_world_without_collisions_has_none() {
        let (mut app, _, ships) = boxes(DVec3::X * 10.0, DVec3::NEG_X * 4.0);
        app.world_mut().resource_mut::<Collisions>().enabled = false;
        fly(&mut app, 200, 0.02);
        let apart = seen(&app, ships[1], ships[0]);
        assert!(apart.position.x < -4.0, "{}", apart.position);
    }

    #[test]
    fn the_nearest_point_is_on_the_way() {
        // It comes from (1, 3) and ends at (1, -1).
        let [away, way] = [DVec3::new(1.0, -1.0, 0.0), DVec3::NEG_Y * 4.0];
        assert_eq!(nearest(away, way), 1.0);
        assert_eq!(nearest(away, DVec3::NEG_Y * 0.5), 1.25_f64.sqrt());
        assert_eq!(nearest(away, DVec3::ZERO), 2_f64.sqrt());
    }
}
