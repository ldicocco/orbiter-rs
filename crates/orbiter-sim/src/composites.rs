//! Docked ships that move as one body.
//!
//! Port of: Src/Orbiter/SuperVessel.cpp, Src/Orbiter/Psys.cpp
//!

use std::collections::VecDeque;
use std::iter::once;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use orbiter_core::composite::{Composite, Member, Moving, Together, carried};
use orbiter_core::docking::mated;
use orbiter_core::engine::mean_mass;
use orbiter_core::flight::Flight;
use orbiter_core::frames::Frame;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::rigid::{Craft, RigidBody, Turning};
use orbiter_core::surroundings::Formation;

use crate::attachments::AttachedTo;
use crate::cargo::Stowed;
use crate::celestials::{Mass, Orbits};
use crate::displays::Cockpit;
use crate::docking::DockedTo;
use crate::ground::Landed;
use crate::playback::Playing;
use crate::ships::{Course, Integration, Ship, Voyage};
use crate::turning::{Attitude, Push, Rigid, Standing, Tides, Turner};
use crate::vessels::{DockingPort, PartOf, Parts};
use crate::{SimStep, State, StepPhase};

// ANCHOR: company
/// A ship that does not move by itself, because it is connected to another one.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[relationship(relationship_target = Company)]
pub struct FliesWith {
    /// The ship whose axes are those of the composite.
    #[relationship]
    pub lead: Entity,
    /// The own axes in those of the lead.
    pub frame: Frame,
}

/// All ships that fly with this one. C++: `SuperVessel::vlist`, without the first ship.
#[derive(Component, Debug)]
#[relationship_target(relationship = FliesWith)]
pub struct Company(Vec<Entity>);

impl Company {
    /// The ships.
    pub fn iter(&self) -> impl Iterator<Item = Entity> {
        self.0.iter().copied()
    }
}

/// The ship that moves the composite to which a ship belongs. A ship alone leads itself.
pub fn lead_of(world: &World, ship: Entity) -> Entity {
    world.get::<FliesWith>(ship).map_or(ship, |ride| ride.lead)
}

/// A lead and its company.
pub fn company_of(world: &World, lead: Entity) -> Vec<Entity> {
    let company = world.get::<Company>(lead);
    let others = company
        .into_iter()
        .flat_map(|ships| ships.0.iter().copied());
    once(lead).chain(others).collect()
}
// ANCHOR_END: company

// ANCHOR: regroup
/// Finds all ships that are connected to a ship, one port after the other, and puts them
/// under one lead. C++: `SuperVessel::Add`, `Merge`, `TransferAllDocked`.
pub fn regroup(world: &mut World, ship: Entity) {
    if world.get_entity(ship).is_err() {
        return;
    }
    let mut found = vec![(ship, Frame::default())];
    let mut waiting = VecDeque::from(found.clone());
    while let Some((ship, frame)) = waiting.pop_front() {
        for (partner, to_partner) in partners(world, ship) {
            if found.iter().all(|(known, _)| *known != partner) {
                found.push((partner, frame * to_partner));
                waiting.push_back((partner, frame * to_partner));
            }
        }
    }
    for old in company_of(world, ship) {
        world.entity_mut(old).remove::<FliesWith>();
    }
    world.entity_mut(ship).remove::<FliesWith>();
    for (partner, frame) in found.into_iter().skip(1) {
        // Who was a lead until now is one of many from now on.
        for old in company_of(world, partner) {
            world.entity_mut(old).remove::<FliesWith>();
        }
        let ride = FliesWith { lead: ship, frame };
        world.entity_mut(partner).insert(ride);
    }
}

/// The ships at the ports of a ship, with their axes in those of the ship.
fn partners(world: &World, ship: Entity) -> Vec<(Entity, Frame)> {
    let parts = world.get::<Parts>(ship);
    let ports = parts.into_iter().flat_map(Parts::iter);
    ports
        .filter_map(|own| {
            let &DockedTo(other) = world.get(own)?;
            let &PartOf(partner) = world.get(other)?;
            let [own, other] = [own, other].map(|port| world.get::<DockingPort>(port));
            Some((partner, mated(&own?.0, &other?.0)))
        })
        .collect()
}
// ANCHOR_END: regroup

// ANCHOR: whole
/// The ships of a lead, with their axes in those of the lead.
pub(crate) fn frames(world: &World, lead: Entity) -> Vec<(Entity, Frame)> {
    let frame = |ship| world.get::<FliesWith>(ship).map(|ride| ride.frame);
    let ships = company_of(world, lead).into_iter();
    ships
        .map(|ship| (ship, frame(ship).unwrap_or_default()))
        .collect()
}

/// A ship as a part of a composite, with everything that it carries.
fn member(world: &World, ship: Entity, frame: Frame) -> Option<Member> {
    let ship = world.entity(ship);
    let member = Member {
        frame,
        mass: ship.get::<Mass>()?.0,
        body: ship.get::<Rigid>()?.0,
    };
    Some(loaded(member, ship.get()))
}

/// The same with cargo whose place counts.
fn loaded(ship: Member, cargo: Option<&Stowed>) -> Member {
    cargo.map_or(ship, |cargo| cargo.with(ship))
}

/// Ships as one body, with those of them that have a mass.
pub(crate) fn whole(world: &World, ships: &[(Entity, Frame)]) -> Composite {
    let members = ships
        .iter()
        .filter_map(|&(ship, frame)| member(world, ship, frame));
    Composite::new(&members.collect::<Vec<_>>())
}

/// How a group of ships moves, as seen from a body.
pub(crate) fn motions(
    world: &World,
    ships: &[Entity],
    center: Entity,
) -> Vec<(f64, RigidBody, StateVector, Turning)> {
    let motion = |&ship: &Entity| {
        let course = world.get::<Course>(ship);
        let own = world.get::<Orbits>(ship).map(|orbits| orbits.0);
        let state = match course.filter(|_| own == Some(center)) {
            Some(course) => course.0,
            None => Cockpit { world, ship }.motion(ship, center)?,
        };
        let &Attitude(turning) = world.get(ship)?;
        let Member { frame, mass, body } = member(world, ship, Frame::default())?;
        let (state, turning) = carried((state, turning), &frame);
        Some((mass, body, state, turning))
    };
    ships.iter().filter_map(motion).collect()
}
// ANCHOR_END: whole

// ANCHOR: start
/// Lets a lead and its company fly on with the momentum that they had together. The lead
/// keeps its attitude. C++: the constructor of `SuperVessel`, `Add` and `Merge`.
// DIVERGES: a composite that gets one ship more, or another composite, keeps its
// velocity in the original, and the momentum of the newcomer disappears.
pub(crate) fn start(world: &mut World, lead: Entity, center: Orbits, sum: &Together) {
    let Some(&Attitude(Turning { attitude, .. })) = world.get(lead) else {
        return;
    };
    let ships = frames(world, lead);
    let whole = whole(world, &ships);
    let motion = (sum.center, whole.turning(attitude, sum.momentum));
    place(world, &ships, center, |frame| whole.ship(motion, frame));
}

/// Puts all ships that are connected with this one into their places beside it.
/// C++: `PlanetarySystem::InitState` with `Vessel::InitSupervessel`.
pub(crate) fn settle(world: &mut World, lead: Entity) {
    regroup(world, lead);
    let ships = frames(world, lead);
    let Some(&center) = world.get::<Orbits>(lead) else {
        return;
    };
    let motion = motions(world, &[lead], center.0);
    let Some(&(_, _, state, turning)) = motion.first() else {
        return;
    };
    let whole = whole(world, &ships);
    let motion = whole.from_first((state, turning));
    place(world, &ships, center, |frame| whole.ship(motion, frame));
    // If one of them stands on the ground, the others do as well.
    stand_beside(world, lead, &ships[1..]);
}

/// Lets everybody stand who is docked to a lead that stands on the ground.
pub(crate) fn stand_with(world: &mut World, lead: Entity) {
    let ships = frames(world, lead);
    stand_beside(world, lead, &ships[1..]);
}

/// Lets ships stand on the ground with their axes in those of one that stands there
/// already.
pub(crate) fn stand_beside(world: &mut World, host: Entity, ships: &[(Entity, Frame)]) {
    let Some(landed) = world.get::<Landed>(host).cloned() else {
        return;
    };
    let level = landed.level();
    let standing = world.get::<Standing>(host).map_or(level, |lean| lean.0);
    for &(ship, frame) in ships {
        let place = landed.beside(standing * frame.origin);
        let standing = Standing(standing * frame.rotation);
        world.entity_mut(ship).insert((place, standing));
    }
}

/// Gives every ship its new motion, as seen from a body.
pub(crate) fn place(
    world: &mut World,
    ships: &[(Entity, Frame)],
    center: Orbits,
    motion: impl Fn(&Frame) -> Moving,
) {
    let Some(&body) = world.get::<State>(center.0) else {
        return;
    };
    for (ship, frame) in ships {
        let (state, turning) = motion(frame);
        world.entity_mut(*ship).insert((
            center,
            Course(state),
            State::from(StateVector::from(body) + state),
            Attitude(turning),
        ));
    }
}
// ANCHOR_END: start

// ANCHOR: fly
/// A ship that moves others with it: some are docked to it, or some hang on it and their
/// place counts.
type Lead = (
    With<Ship>,
    Or<(With<Company>, With<Stowed>)>,
    Without<Landed>,
    Without<FliesWith>,
    Without<AttachedTo>,
    Without<Playing>,
);

/// Moves the ships of every lead as one body. C++: `SuperVessel::Update`.
pub(crate) fn fly_together(
    integration: Res<Integration>,
    tides: Res<Tides>,
    mut voyage: Voyage,
    leads: Query<(Entity, Option<&Company>), Lead>,
    rides: Query<&FliesWith>,
    mut ships: Query<Turner, With<Ship>>,
    mut commands: Commands,
) {
    for (lead, company) in &leads {
        let others = company.into_iter().flat_map(Company::iter);
        let others = others.filter_map(|ship| {
            let ride = rides.get(ship).ok()?;
            Some((ship, ride.frame))
        });
        let frames: Vec<_> = once((lead, Frame::default())).chain(others).collect();
        let members = frames.iter().filter_map(|&(ship, frame)| {
            let ship = ships.get(ship).ok()?;
            let member = ship.member(frame);
            Some((member, (*ship.push, loaded(member, ship.stowed))))
        });
        let (members, more): (Vec<_>, Vec<_>) = members.unzip();
        let (pushes, loaded): (Vec<_>, Vec<_>) = more.into_iter().unzip();
        // ANCHOR: forces
        let whole = Composite::new(&loaded);
        let push =
            members
                .iter()
                .zip(pushes)
                .fold(Push::default(), |sum, (member, push)| {
                    let Frame { origin, rotation } = member.frame;
                    let force = rotation * push.force;
                    // The lever goes from the common center to the center of this ship.
                    let lever = origin - whole.center;
                    Push {
                        force: sum.force + force,
                        torque: sum.torque
                            + rotation * push.torque
                            + force.cross(lever),
                        burned: sum.burned + push.burned,
                    }
                });
        // ANCHOR_END: forces

        let Ok(first) = ships.get_mut(lead) else {
            continue;
        };
        let Some(flight) = voyage.flight_of(&first.traveler) else {
            continue;
        };
        let (state, turning) = whole.from_first((flight.state, first.attitude.0));
        let flight = Flight { state, ..flight };

        // ANCHOR: axes
        // The equations of the turn are easy only about the principal axes.
        let mass = mean_mass(whole.mass, push.burned);
        let field = voyage.field();
        let exposed = frames
            .iter()
            .zip(&members)
            .filter_map(|(&(ship, _), member)| {
                let ship = ships.get(ship).ok()?;
                Some((member, ship))
            });
        let exposed: Vec<_> = exposed.collect();
        let passage = voyage.passage(&flight, push.force.length() / mass);
        let outside = exposed.iter().filter_map(|(member, ship)| {
            Some((
                **member,
                passage.as_ref()?.outside(&ship.winged, &ship.shod, member),
            ))
        });
        let formation = Formation {
            whole,
            ships: outside.collect(),
        };
        let axes = whole.principal;
        let along = axes.inverse();
        let craft = Craft {
            body: whole.body,
            push: along * push.force / mass,
            torque: along * push.torque / mass,
            tides: tides.0,
            load: (!formation.is_empty()).then_some(&formation),
        };
        let turning = Turning {
            attitude: turning.attitude * axes,
            spin: along * turning.spin,
        };
        let (flight, turning) =
            flight.after_with(turning, &craft, field, integration.0);
        let flight = flight.from_strongest(field);
        let turning = Turning {
            attitude: turning.attitude * along,
            spin: axes * turning.spin,
        };
        // ANCHOR_END: axes
        if let Some(contact) = voyage.buried(&flight) {
            // They have hit the ground too hard for any spring, and stay where they are.
            let ground = contact.spin.attitude_at(contact.date).inverse();
            for (ship, frame) in frames {
                let (state, turning) = whole.ship((contact.state, turning), &frame);
                let landed = Landed::held(ground * state.position, contact.radius);
                let standing = Standing(ground * turning.attitude);
                if let Ok(mut traveler) = ships.get_mut(ship) {
                    voyage.stop(&mut traveler.traveler, &contact, landed);
                    commands.entity(ship).insert(standing);
                }
            }
            continue;
        }
        for (ship, frame) in frames {
            if let Ok(mut ship) = ships.get_mut(ship) {
                let (state, turning) = whole.ship((flight.state, turning), &frame);
                ship.next.0 = turning;
                voyage.end(&mut ship.traveler, Flight { state, ..flight });
            }
        }
    }
}
// ANCHOR_END: fly

// ANCHOR: bodies
/// Knows how hard a ship is to turn with everything that is connected to it.
#[derive(SystemParam)]
pub(crate) struct Bodies<'w, 's> {
    rides: Query<'w, 's, &'static FliesWith>,
    companies: Query<'w, 's, &'static Company>,
    ships: Query<'w, 's, (&'static Mass, &'static Rigid, Option<&'static Stowed>)>,
}

impl Bodies<'_, '_> {
    /// The inertia about the axes of a ship, in kg·m². C++: `SuperVessel::GetPMI`.
    pub(crate) fn inertia(&self, ship: Entity) -> DVec3 {
        let ride = self.rides.get(ship);
        let (lead, frame) =
            ride.map_or((ship, Frame::default()), |ride| (ride.lead, ride.frame));
        let company = self.companies.get(lead).into_iter();
        let others = company
            .flat_map(|ships| ships.0.iter())
            .filter_map(|&ship| {
                let ride = self.rides.get(ship).ok()?;
                Some((ship, ride.frame))
            });
        let members = once((lead, Frame::default())).chain(others);
        let members = members.filter_map(|(ship, frame)| {
            let (&Mass(mass), &Rigid(body), cargo) = self.ships.get(ship).ok()?;
            Some(loaded(Member { frame, mass, body }, cargo))
        });
        let whole = Composite::new(&members.collect::<Vec<_>>());
        whole.inertia_for(&frame) * whole.mass
    }
}
// ANCHOR_END: bodies

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(SimStep, fly_together.in_set(StepPhase::Composites));
}

#[cfg(test)]
pub(crate) mod tests {
    use orbiter_core::autopilot::Direction;
    use orbiter_core::ships::{delta_glider, shuttle_pb};
    use orbiter_core::vessel::Group;

    use super::*;
    use crate::advance;
    use crate::autopilots::{Autopilot, Program};
    use crate::docking::{dock, undock_first};
    use crate::pilot::{Control, Pilot};
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, seen, world};
    use crate::vessels::equip;

    /// A Delta-glider with a ShuttlePB on its nose, in a low orbit, and the spin of both.
    pub(crate) fn pair(spin: DVec3) -> (App, Entity, [Entity; 2]) {
        let (mut app, [_, planet, _]) = world();
        let world = app.world_mut();
        let ships = [("GL-01", delta_glider(false)), ("PB-01", shuttle_pb())];
        let ships = ships.map(|(name, design)| {
            let ship = launch(world, name, planet, circle(MU, 7e6)).expect("a planet");
            equip(world, ship, &design);
            ship
        });
        let ports = ships.map(|ship| Cockpit { world, ship }.ports(ship).next());
        let [Some(own), Some(other)] = ports else {
            panic!("both ships have a port");
        };
        dock(world, own, other);
        world.entity_mut(ships[0]).insert(Attitude(Turning {
            spin,
            ..Turning::default()
        }));
        settle(world, ships[0]);
        (app, planet, ships)
    }

    fn sum(app: &App, ships: &[Entity], center: Entity) -> Together {
        Together::new(&motions(app.world(), ships, center))
    }

    // ANCHOR: test_free
    #[test]
    fn a_composite_tumbles_and_keeps_its_momentum() {
        let (mut app, planet, ships) = pair(DVec3::new(0.05, 0.1, 0.02));
        let before = sum(&app, &ships, planet).momentum;
        let frame = |app: &App| {
            let [glider, shuttle] = ships.map(|ship| app.world().get::<Attitude>(ship));
            let turned = glider.unwrap().0.attitude.inverse();
            let place = seen(app, ships[1], ships[0]).position;
            (turned * place, turned * shuttle.unwrap().0.attitude)
        };
        let start = frame(&app);
        for _ in 0..3000 {
            advance(app.world_mut(), 0.1);
        }
        let after = sum(&app, &ships, planet).momentum;
        let error = after.distance(before) / before.length();
        assert!(error < 1e-6, "{error}");
        // Five minutes later the ships are still at the same place on each other.
        let end = frame(&app);
        assert!(start.0.distance(end.0) < 1e-3, "{} {}", start.0, end.0);
        assert!((start.1 - end.1).length() < 1e-12);
    }
    // ANCHOR_END: test_free

    // ANCHOR: test_engine
    #[test]
    fn one_engine_moves_both_ships_and_turns_them() {
        let (mut app, planet, ships) = pair(DVec3::ZERO);
        let world = app.world_mut();
        let alone = launch(world, "GL-02", planet, circle(MU, 7e6)).expect("a planet");
        let whole = whole(world, &frames(world, ships[0]));
        let before = sum(&app, &ships, planet).center.velocity;
        // A tenth of a second.
        for _ in 0..10 {
            let mut pilot = app.world_mut().get_mut::<Pilot>(ships[1]);
            let pilot = pilot.as_mut().expect("a pilot");
            pilot.hold(Control::Fire(Group::Main), 1.0);
            advance(app.world_mut(), 0.01);
        }
        // The orbit bends the path of all three ships, and only the engine makes a
        // difference.
        let free = seen(&app, alone, planet).velocity;
        let start = circle(MU, 7e6).velocity;
        let after = sum(&app, &ships, planet).center.velocity;
        let change = (after - before) - (free - start);
        let expected = 3e4 * 0.1 / whole.mass;
        assert!((change.length() / expected - 1.0).abs() < 1e-3, "{change}");
        // The engine of the ShuttlePB pushes ten meters before the center of the pair.
        let spin = app.world().get::<Attitude>(ships[0]).unwrap().0.spin;
        assert!(spin.x.abs() > 0.05, "{spin}");
        assert!(spin.y.abs() < 1e-9 && spin.z.abs() < 1e-9, "{spin}");
    }
    // ANCHOR_END: test_engine

    #[test]
    fn autopilots_know_what_they_turn() {
        let (mut app, _, ships) = pair(DVec3::new(0.02, 0.01, -0.02));
        let start = |app: &mut App, program| {
            let mut ship = app.world_mut().get_mut::<Autopilot>(ships[0]).unwrap();
            ship.toggle(program);
        };
        let spin = |app: &App| app.world().get::<Attitude>(ships[1]).unwrap().0.spin;
        start(&mut app, Program::KillRotation);
        for _ in 0..3000 {
            advance(app.world_mut(), 0.02);
        }
        assert!(spin(&app).length() < 1e-5, "{}", spin(&app));
        start(&mut app, Program::Toward(Direction::Prograde));
        for _ in 0..6000 {
            advance(app.world_mut(), 0.05);
        }
        let nose = app.world().get::<Attitude>(ships[0]).unwrap().0.attitude * DVec3::Z;
        let course = app.world().get::<Course>(ships[0]).unwrap().0.velocity;
        assert!(nose.angle_between(course) < 0.02);
    }

    #[test]
    fn a_chain_breaks_into_two_parts() {
        let (mut app, planet, [glider, shuttle]) = pair(DVec3::Y * 0.01);
        let world = app.world_mut();
        // A tug with two ports takes the place of the ShuttlePB.
        assert!(undock_first(world, shuttle));
        world.despawn(shuttle);
        let mut design = shuttle_pb();
        design.ports.push(orbiter_core::vessel::Port {
            place: DVec3::new(0.0, -1.0, 0.0),
            direction: DVec3::NEG_Y,
            up: DVec3::Z,
            channel: None,
        });
        let [tug, last] = ["TUG", "PB-02"].map(|name| {
            let ship = launch(world, name, planet, circle(MU, 7e6)).expect("a planet");
            equip(world, ship, &design);
            ship
        });
        let port = |world: &World, ship, number| {
            Cockpit { world, ship }.ports(ship).nth(number).unwrap()
        };
        let [own, other] = [port(world, glider, 0), port(world, tug, 0)];
        dock(world, own, other);
        let [own, other] = [port(world, tug, 1), port(world, last, 0)];
        dock(world, own, other);
        assert_eq!(company_of(world, glider), [glider, tug, last]);
        // The first port of the tug holds the glider, and that of the last ship the tug.
        assert!(undock_first(world, last));
        assert_eq!(lead_of(world, last), last);
        assert_eq!(company_of(world, lead_of(world, glider)).len(), 2);
        assert_eq!(lead_of(world, tug), lead_of(world, glider));
        advance(app.world_mut(), 1.0);
    }
}
