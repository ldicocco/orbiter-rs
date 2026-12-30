//! Ships that carry other ships: a satellite in a payload bay, a box on a robot arm.
//!
//! Port of: Src/Orbiter/Vessel.cpp

use std::iter::successors;

use bevy::prelude::*;
use orbiter_core::composite::carried;
use orbiter_core::frames::Frame;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::scenario::Notes;
use orbiter_core::vessel;

use crate::animations::{AnimationStates, Shape};
use crate::cargo::{Stowed, stow, stow_again};
use crate::composites::{company_of, lead_of, place};
use crate::displays::Cockpit;
use crate::docking::{Connection, accelerate};
use crate::ground::Landed;
use crate::outfit::ShipNotes;
use crate::ships::Course;
use crate::turning::{Attitude, Standing};
use crate::vessels::{Attachment, PartOf, Parts};
use crate::{SimStep, StepPhase};

// ANCHOR: attached
/// A ship that another one carries. It goes where that one goes, and nothing else moves
/// it.
/// C++: `Vessel::attach`, `attach_rpos`, `attach_rrot`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[relationship(relationship_target = Load)]
pub struct AttachedTo {
    /// The point of the carrier.
    #[relationship]
    pub hold: Entity,
    /// The number of the own point. The first one is 0.
    pub hook: usize,
    /// The own axes in those of the hold.
    grip: Frame,
}

/// The ship that hangs at a point. C++: `AttachmentSpec::mate`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[relationship_target(relationship = AttachedTo)]
pub struct Load(Entity);

impl Cockpit<'_> {
    /// The points at which a ship can carry others.
    pub fn holds(self, ship: Entity) -> impl Iterator<Item = Entity> {
        self.points(ship, false)
    }

    /// The points at which others can take a ship.
    pub fn hooks(self, ship: Entity) -> impl Iterator<Item = Entity> {
        self.points(ship, true)
    }

    fn points(self, ship: Entity, to_parent: bool) -> impl Iterator<Item = Entity> {
        let parts = self.world.get::<Parts>(ship);
        parts
            .into_iter()
            .flat_map(Parts::iter)
            .filter(move |&part| {
                let point = self.world.get::<Attachment>(part);
                point.is_some_and(|point| point.0.to_parent == to_parent)
            })
    }

    /// The ship that hangs at a point.
    pub fn load_at(self, hold: Entity) -> Option<Entity> {
        self.world.get::<Load>(hold).map(|load| load.0)
    }

    /// The ship that carries a ship.
    pub fn carrier_of(self, ship: Entity) -> Option<Entity> {
        self.ship_of(self.world.get::<AttachedTo>(ship)?.hold)
    }
}
// ANCHOR_END: attached

// ANCHOR: carry
/// An attachment point where the animations of its ship have carried it.
fn point_now(world: &World, point: Entity) -> Option<vessel::Attachment> {
    let Attachment(at_rest) = world.get(point)?;
    let &PartOf(ship) = world.get(point)?;
    let shape = world.get::<Shape>(ship);
    let states = world.get::<AnimationStates>(ship);
    let changes = shape.zip(states).map(|(shape, states)| {
        // Most points sit on no moving part.
        at_rest.part?;
        Some(shape.animations.changes(&states.states()))
    });
    Some(at_rest.moved(&changes.flatten().unwrap_or_default()))
}

/// A ship, everything that it carries, and what that carries in turn, each with its
/// axes in those of the first ship.
pub(crate) fn with_loads(world: &World, carrier: Entity) -> Vec<(Entity, Frame)> {
    let mut found = vec![(carrier, Frame::default())];
    let mut next = 0;
    while let Some(&(ship, frame)) = found.get(next) {
        next += 1;
        let cockpit = Cockpit { world, ship };
        found.extend(cockpit.holds(ship).filter_map(|hold| {
            let load = cockpit.load_at(hold)?;
            let AttachedTo { grip, .. } = world.get(load)?;
            Some((load, frame * point_now(world, hold)?.frame() * *grip))
        }));
    }
    found
}

/// Puts everything that a ship carries into its place. C++: `Vessel::UpdatePassive`.
// DIVERGES: the original gives the load the velocity of its carrier, although a turning
// carrier swings it around.
pub(crate) fn carry(world: &mut World, carrier: Entity) {
    let ships = with_loads(world, carrier);
    let (Some(&center), Some(&Course(state)), Some(&Attitude(turning))) =
        (world.get(carrier), world.get(carrier), world.get(carrier))
    else {
        return;
    };
    place(world, &ships[1..], center, |frame| {
        carried((state, turning), frame)
    });
}

/// Lets all loads follow, when everybody else has moved.
pub(crate) fn follow(world: &mut World, holds: &mut QueryState<&PartOf, With<Load>>) {
    let carriers = holds.iter(world).map(|part| part.0);
    // Those that hang on another ship themselves come with that one.
    let mut carriers: Vec<_> = carriers
        .filter(|&ship| world.get::<AttachedTo>(ship).is_none())
        .collect();
    carriers.sort_unstable();
    carriers.dedup();
    for carrier in carriers {
        carry(world, carrier);
        if world.get::<Stowed>(carrier).is_some() {
            // An arm may have moved something.
            stow(world, carrier);
        }
    }
}
// ANCHOR_END: carry

// ANCHOR: reach
impl Cockpit<'_> {
    /// Where an attachment point is in the global frame.
    pub(crate) fn point_in_space(self, point: Entity) -> Option<DVec3> {
        let ship = self.ship_of(point)?;
        let Attitude(turning) = self.world.get(ship)?;
        let place = point_now(self.world, point)?.place;
        Some(self.place(ship)? + turning.attitude * place)
    }

    /// The points of other ships that fit to a hold of this one and are nearer than
    /// `reach`, in meters. The nearest one comes first. C++: `Atlantis::ToggleGrapple`.
    // DIVERGES: the original takes the first point that is near enough.
    pub fn hooks_near(self, hold: Entity, reach: f64) -> Vec<Entity> {
        let own = self.world.get::<Attachment>(hold);
        let Some((Attachment(own), hand)) = own.zip(self.point_in_space(hold)) else {
            return Vec::new();
        };
        let ships = self.ships().into_iter().filter(|&ship| ship != self.ship);
        let mut near: Vec<_> = ships
            .flat_map(|ship| self.hooks(ship))
            .filter(|&hook| {
                let point = self.world.get::<Attachment>(hook);
                point.is_some_and(|point| own.fits(&point.0))
            })
            .filter_map(|hook| Some((hook, self.point_in_space(hook)?.distance(hand))))
            .filter(|(_, away)| *away < reach)
            .collect();
        near.sort_by(|(_, one), (_, other)| one.total_cmp(other));
        near.into_iter().map(|(hook, _)| hook).collect()
    }
}
// ANCHOR_END: reach

// ANCHOR: axes
impl Cockpit<'_> {
    /// To where an attachment point looks, and its upper side, in the global frame.
    pub fn axes_in_space(self, point: Entity) -> Option<[DVec3; 2]> {
        let Attitude(turning) = self.world.get(self.ship_of(point)?)?;
        let point = point_now(self.world, point)?;
        Some([point.direction, point.up].map(|axis| turning.attitude * axis))
    }
}
// ANCHOR_END: axes

// ANCHOR: attach
/// Hangs a ship with its `hook` on the `hold` of another one, wherever it was before.
/// Returns whether that was possible. C++: `Vessel::AttachChild`.
pub fn attach(world: &mut World, hold: Entity, hook: Entity) -> bool {
    let ships = [hold, hook].map(|point| world.get::<PartOf>(point).map(|part| part.0));
    let [Some(carrier), Some(load)] = ships else {
        return false;
    };
    let attitudes = [carrier, load].map(|ship| world.get::<Attitude>(ship));
    let [Some(Attitude(own)), Some(Attitude(other))] = attitudes else {
        return false;
    };
    let attitude = own.attitude.inverse() * other.attitude;
    hang(world, hold, hook, Some(attitude)).is_some()
}

/// The same for a load that has this attitude in the axes of the carrier, if the hold
/// cares about it.
// DIVERGES: the original does not look at any of these conditions.
fn hang(
    world: &mut World,
    hold: Entity,
    hook: Entity,
    attitude: Option<DQuat>,
) -> Option<()> {
    let cockpit = |ship| Cockpit { world, ship };
    let carrier = world.get::<PartOf>(hold)?.0;
    let load = world.get::<PartOf>(hook)?.0;
    let [own, other] = [point_now(world, hold)?, point_now(world, hook)?];
    let is_docked = lead_of(world, load) != load || company_of(world, load).len() > 1;
    let carries_us = carriers(world, carrier).any(|ship| ship == load);
    let is_taken = cockpit(carrier).load_at(hold).is_some();
    if own.to_parent || !other.to_parent || is_docked || carries_us || is_taken {
        return None;
    }
    let grip = own.grip(&other, attitude);
    let hook = cockpit(load).hooks(load).position(|point| point == hook)?;
    let mut load = world.entity_mut(load);
    load.remove::<(Landed, Standing)>()
        .insert(AttachedTo { hold, hook, grip });
    carry(world, carrier);
    stow_again(world, carrier);
    Some(())
}

/// A ship, the one that carries it, and so on.
fn carriers(world: &World, ship: Entity) -> impl Iterator<Item = Entity> {
    successors(Some(ship), move |&ship| {
        Cockpit { world, ship }.carrier_of(ship)
    })
}

/// The ship at the end of this chain, which nobody carries.
pub(crate) fn first_carrier(world: &World, ship: Entity) -> Entity {
    carriers(world, ship).last().unwrap_or(ship)
}
// ANCHOR_END: attach

// ANCHOR: release
/// Lets go of a load and pushes it away from the hold, with a speed in m/s. The carrier
/// does not feel the push. Returns whether there was something to let go.
/// C++: `Vessel::DetachChild`, `DetachFromParent`.
pub fn release(world: &mut World, load: Entity, speed: f64) -> bool {
    let Some(&AttachedTo { hold, .. }) = world.get(load) else {
        return false;
    };
    let carrier = Cockpit { world, ship: load }.carrier_of(load);
    let turning = carrier.and_then(|ship| world.get::<Attitude>(ship).copied());
    let away = turning
        .zip(point_now(world, hold))
        .map_or(default(), |(Attitude(turning), hold)| {
            turning.attitude * hold.direction
        });
    world.entity_mut(load).remove::<AttachedTo>();
    // It has the velocity of its place already.
    accelerate(world, &[load], away * speed);
    if let Some(carrier) = carrier {
        stow_again(world, carrier);
    }
    true
}
// ANCHOR_END: release

// ANCHOR: notes
impl AttachedTo {
    /// Reads `ATTACHED 0:1,STS-101`: the own point, that of the carrier, and its name.
    pub(crate) fn read(notes: &Notes) -> Option<Connection> {
        Connection::new(notes.get("ATTACHED")?)
    }

    /// Writes into the notes on what a ship hangs. C++: `Vessel::WriteDefault`.
    pub(crate) fn write(world: &World, ship: Entity, notes: &mut Notes) {
        let cockpit = Cockpit { world, ship };
        let connection = world.get::<Self>(ship).and_then(|held| {
            let carrier = cockpit.carrier_of(ship)?;
            Some(Connection {
                own: held.hook,
                other: cockpit.holds(carrier).position(|hold| hold == held.hold)?,
                ship: cockpit.name(carrier).to_owned(),
            })
        });
        // If the port does not know the class of the carrier, the line of the file stays.
        if let Some(connection) = connection {
            notes.set("ATTACHED", connection);
        }
    }

    /// Hangs a ship of a new world on the one that its scenario names.
    pub(crate) fn restore(
        world: &mut World,
        ship: Entity,
        connection: &Connection,
        find: &dyn Fn(&str) -> Option<Entity>,
    ) {
        let cockpit = Cockpit { world, ship };
        let hook = cockpit.hooks(ship).nth(connection.own);
        let hold = find(&connection.ship)
            .and_then(|carrier| cockpit.holds(carrier).nth(connection.other));
        if let (Some(hold), Some(hook)) = (hold, hook) {
            hang(world, hold, hook, None);
        }
    }
}

/// Whoever hangs nowhere any more has no line that says so.
fn forget(removed: On<Remove<AttachedTo>>, mut ships: Query<&mut ShipNotes>) {
    if let Ok(mut notes) = ships.get_mut(removed.entity) {
        notes.forget("ATTACHED");
    }
}
// ANCHOR_END: notes

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(SimStep, follow.after(StepPhase::Publish))
        .add_observer(forget);
}

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_PI_2;

    use orbiter_core::animation::{Animation, Motion, MovingPart, Word};
    use orbiter_core::rigid::Turning;
    use orbiter_core::ships::shuttle_pb;
    use orbiter_core::vessel::{Design, Group};

    use super::*;
    use crate::advance;
    use crate::celestials::{Orbits, Radius};
    use crate::docking::dock;
    use crate::ground::land;
    use crate::pilot::{Control, Pilot};
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, seen, world};
    use crate::vessels::equip;

    fn point(to_parent: bool, place: DVec3, direction: DVec3) -> vessel::Attachment {
        vessel::Attachment {
            to_parent,
            place,
            direction,
            up: DVec3::Z,
            name: "X".to_owned(),
            is_loose: false,
            part: None,
        }
    }

    /// A ship with a hold on its back, and one on an arm that turns from the front to
    /// the top.
    fn carrier() -> Design {
        let mut design = shuttle_pb();
        let arm = design.animations.list.len();
        design.animations.list.push(Animation {
            drawn: 0.0,
            start: 0.0,
            word: Some(Word::Speed("ARM".into())),
        });
        design.animations.parts.push(MovingPart {
            animation: arm,
            during: [0.0, 1.0],
            mesh: 0,
            groups: Vec::new(),
            motion: Motion::Turn {
                hinge: DVec3::ZERO,
                axis: DVec3::NEG_X,
                angle: FRAC_PI_2,
            },
            parent: None,
        });
        let hand = vessel::Attachment {
            up: DVec3::Y,
            is_loose: true,
            part: Some(design.animations.parts.len() - 1),
            ..point(false, DVec3::Z * 4.0, DVec3::Z)
        };
        design.attachments = vec![point(false, DVec3::Y * 2.0, DVec3::Y), hand];
        design
    }

    /// A box with a hook below and a hold on top.
    fn load() -> Design {
        Design {
            attachments: vec![
                point(true, DVec3::NEG_Y, DVec3::NEG_Y),
                point(false, DVec3::Y, DVec3::Y),
            ],
            ..Design::default()
        }
    }

    /// A carrier with this spin, and boxes beside it, all with the same velocity.
    fn fleet<const N: usize>(spin: DVec3) -> (App, Entity, [Entity; N]) {
        let (mut app, [_, planet, _]) = world();
        let world = app.world_mut();
        let mut add = |name: &str, design: &Design, away: f64| {
            let mut state = circle(MU, 7e6);
            state.position += DVec3::X * away;
            let ship = launch(world, name.to_owned(), planet, state).expect("a planet");
            equip(world, ship, design);
            ship
        };
        let ship = add("PB-01", &carrier(), 0.0);
        let boxes = std::array::from_fn(|number| {
            add(
                &format!("Box {number}"),
                &load(),
                20.0 * (number + 1) as f64,
            )
        });
        let turning = Turning {
            spin,
            ..Turning::default()
        };
        app.world_mut().entity_mut(ship).insert(Attitude(turning));
        (app, ship, boxes)
    }

    fn hold(app: &App, ship: Entity, number: usize) -> Entity {
        let world = app.world();
        let mut holds = Cockpit { world, ship }.holds(ship);
        holds.nth(number).expect("a hold")
    }

    fn hook(app: &App, ship: Entity) -> Entity {
        let world = app.world();
        let mut hooks = Cockpit { world, ship }.hooks(ship);
        hooks.next().expect("a hook")
    }

    /// Hangs a box on a hold of a ship.
    fn hang_on(app: &mut App, ship: Entity, number: usize, load: Entity) -> bool {
        let [hold, hook] = [hold(app, ship, number), hook(app, load)];
        attach(app.world_mut(), hold, hook)
    }

    /// Where a ship is and how fast it moves, along the axes of another one. Both look
    /// from their planet: from the Sun, a micrometer would be too small to see.
    fn from_ship(app: &App, thing: Entity, ship: Entity) -> [DVec3; 2] {
        let Attitude(turning) = app.world().get(ship).expect("an attitude");
        let courses = [thing, ship].map(|ship| app.world().get::<Course>(ship));
        let [Some(thing), Some(ship)] = courses else {
            panic!("two ships");
        };
        let state = thing.0 - ship.0;
        [state.position, state.velocity]
            .map(|vector| turning.attitude.inverse() * vector)
    }

    // ANCHOR: test_follow
    #[test]
    fn a_load_goes_where_its_carrier_goes() {
        let spin = DVec3::new(0.0, 0.0, 0.1);
        let (mut app, ship, [load]) = fleet(spin);
        assert!(hang_on(&mut app, ship, 0, load));
        // Both burn their engines, and only those of the carrier count.
        for it in [ship, load] {
            let mut pilot = app.world_mut().get_mut::<Pilot>(it).expect("a pilot");
            pilot.hold(Control::Fire(Group::Main), 1.0);
        }
        for _ in 0..200 {
            advance(app.world_mut(), 0.1);
            // The hook is one meter below the center of the box.
            let [place, velocity] = from_ship(&app, load, ship);
            assert!(place.distance(DVec3::Y * 3.0) < 1e-6, "{place}");
            // In this left-handed world, `place × spin` is the speed of a place.
            let swing = (DVec3::Y * 3.0).cross(spin);
            assert!(velocity.distance(swing) < 1e-6, "{velocity}");
        }
    }
    // ANCHOR_END: test_follow

    // ANCHOR: test_release
    #[test]
    fn a_load_that_is_let_go_flies_along_a_straight_line() {
        let (mut app, ship, [load]) = fleet(DVec3::Z * 0.1);
        assert!(hang_on(&mut app, ship, 0, load));
        advance(app.world_mut(), 0.1);
        let before = seen(&app, load, ship);
        let Attitude(turning) = *app.world().get(ship).expect("an attitude");
        assert!(release(app.world_mut(), load, 0.5));
        assert!(!release(app.world_mut(), load, 0.5));
        let after = seen(&app, load, ship);
        assert_eq!(after.position, before.position);
        let push = after.velocity - before.velocity;
        assert!(push.distance(turning.attitude * DVec3::Y * 0.5) < 1e-6);
        for _ in 0..50 {
            advance(app.world_mut(), 0.1);
        }
        let straight = after.position + after.velocity * 5.0;
        let place = seen(&app, load, ship).position;
        assert!(place.distance(straight) < 1e-3, "{place} {straight}");
        // It keeps the spin that it had on the ship.
        let Attitude(turning) = app.world().get(load).expect("an attitude");
        assert!((turning.spin.length() - 0.1).abs() < 1e-9);
    }
    // ANCHOR_END: test_release

    // ANCHOR: test_arm
    #[test]
    fn an_arm_carries_its_load_along() {
        let (mut app, ship, [load]) = fleet(DVec3::ZERO);
        // The box points somewhere, and the hand takes it as it is.
        let turning = Turning {
            attitude: DQuat::from_rotation_y(0.3),
            ..Turning::default()
        };
        app.world_mut().entity_mut(load).insert(Attitude(turning));
        // The hook is not where the hand is, but the mark is the right one.
        let near = |reach: f64| {
            let world = app.world();
            Cockpit { world, ship }.hooks_near(hold(&app, ship, 1), reach)
        };
        assert_eq!((near(19.0), near(22.0)), (vec![], vec![hook(&app, load)]));
        assert!(hang_on(&mut app, ship, 1, load));
        let attitude = |app: &App| {
            let attitudes = [ship, load].map(|ship| app.world().get::<Attitude>(ship));
            let [Some(own), Some(other)] = attitudes else {
                panic!("two attitudes");
            };
            own.0.attitude.inverse() * other.0.attitude
        };
        let hooked = attitude(&app);
        assert!((hooked - turning.attitude).length() < 1e-12);

        let mut states = app.world_mut().get_mut::<AnimationStates>(ship);
        let arm = states.as_mut().and_then(|states| states.0.last_mut());
        arm.expect("an arm").speed = 0.1;
        for _ in 0..110 {
            advance(app.world_mut(), 0.1);
        }
        // The hand is above the ship now, and the box turned with it.
        let up = DQuat::from_rotation_x(-FRAC_PI_2);
        let expected = up * hooked;
        // q and -q are the same turn, so the comparison is a turn as well.
        let error = expected.inverse() * attitude(&app);
        assert!(error.xyz().length() < 1e-9);
        let [place, _] = from_ship(&app, load, ship);
        let center = DVec3::Y * 4.0 + expected * DVec3::Y;
        assert!(place.distance(center) < 1e-6, "{place} {center}");
    }
    // ANCHOR_END: test_arm

    #[test]
    fn a_load_can_carry_another_one() {
        let (mut app, ship, boxes) = fleet(DVec3::X * 0.05);
        let [first, second, third] = boxes;
        // The upper one first: it moves when the lower one is taken.
        assert!(hang_on(&mut app, first, 0, second));
        assert!(hang_on(&mut app, ship, 0, first));
        assert!(!hang_on(&mut app, ship, 0, third), "somebody is there");
        assert!(!hang_on(&mut app, second, 0, first), "a circle");
        assert!(!hang_on(&mut app, third, 0, third), "a circle");
        for _ in 0..20 {
            advance(app.world_mut(), 0.1);
        }
        let [place, _] = from_ship(&app, second, ship);
        assert!(place.distance(DVec3::Y * 5.0) < 1e-6, "{place}");
        // The lower one takes the upper one along.
        assert!(release(app.world_mut(), first, 1.0));
        for _ in 0..20 {
            advance(app.world_mut(), 0.1);
        }
        let [place, _] = from_ship(&app, second, first);
        assert!(place.distance(DVec3::Y * 2.0) < 1e-6, "{place}");
        assert!(seen(&app, first, ship).position.length() > 4.0);
        // From one hand into the other.
        assert!(hang_on(&mut app, third, 0, second));
        let world = app.world();
        let cockpit = Cockpit { world, ship };
        assert_eq!(cockpit.carrier_of(second), Some(third));
        assert_eq!(cockpit.load_at(hold(&app, first, 0)), None);
    }

    // ANCHOR: test_notes
    #[test]
    fn a_scenario_says_who_carries_whom() {
        let (mut app, ship, [load]) = fleet(DVec3::Z * 0.1);
        let world = app.world_mut();
        world.entity_mut(load).insert(ShipNotes::default());
        let find = |name: &str| (name == "PB-01").then_some(ship);
        let mut notes = Notes::default();
        notes.set("ATTACHED", "0:0,PB-01");
        let connection = AttachedTo::read(&notes).expect("a connection");
        AttachedTo::restore(world, load, &connection, &find);
        let [place, _] = from_ship(&app, load, ship);
        assert!(place.distance(DVec3::Y * 3.0) < 1e-8, "{place}");

        // Into the hand, and then away.
        assert!(hang_on(&mut app, ship, 1, load));
        let world = app.world_mut();
        AttachedTo::write(world, load, &mut notes);
        assert_eq!(notes.get("ATTACHED"), Some("0:1,PB-01"));
        let lines = ShipNotes::new(world, load, notes);
        world.entity_mut(load).insert(lines);
        assert!(release(world, load, 0.0));
        world.flush();
        let notes = world.get::<ShipNotes>(load).expect("notes");
        assert_eq!(notes.now(world, load).get("ATTACHED"), None);
    }
    // ANCHOR_END: test_notes

    #[test]
    fn docked_ships_are_not_carried() {
        let (mut app, ship, [load]) = fleet(DVec3::ZERO);
        let port = shuttle_pb().ports[0];
        let world = app.world_mut();
        let spawn = |world: &mut World, ship| {
            let port = crate::vessels::DockingPort(port);
            world.spawn((PartOf(ship), port)).id()
        };
        let ports = [ship, load].map(|ship| spawn(world, ship));
        dock(world, ports[0], ports[1]);
        assert!(!hang_on(&mut app, ship, 0, load));
    }

    // ANCHOR: test_fall
    #[test]
    fn a_load_that_is_let_go_on_the_ground_falls() {
        let (mut app, ship, [load]) = fleet(DVec3::ZERO);
        let planet = app.world().get::<Orbits>(ship);
        let planet = planet.expect("a planet").0;
        // With this radius, things fall as fast as at home.
        let radius = 6.371e6;
        app.world_mut().entity_mut(planet).insert(Radius(radius));
        let landed = Landed::new(default(), [10.0, 20.0], radius);
        let host = land(app.world_mut(), "PB-02", planet, landed).expect("a planet");
        equip(app.world_mut(), host, &carrier());
        crate::turning::point(app.world_mut(), host, default());
        crate::feet::stand_up(app.world_mut(), host);
        assert!(hang_on(&mut app, host, 0, load));
        for _ in 0..3 {
            advance(app.world_mut(), 100.0);
        }
        let [place, _] = from_ship(&app, load, host);
        assert!(place.distance(DVec3::Y * 3.0) < 1e-6, "{place}");
        assert!(release(app.world_mut(), load, 0.0));
        for _ in 0..2000 {
            advance(app.world_mut(), 0.01);
        }
        // Its legs are half a meter longer than those of the ship, whose springs also give
        // way by 0.2 m.
        let [place, _] = from_ship(&app, load, host);
        assert!(place.distance(DVec3::Y * 0.7) < 0.1, "{place}");
        assert!(app.world().get::<Landed>(load).is_some());
    }
    // ANCHOR_END: test_fall
}
