//! Cargo that weighs something, and the clamps that take it.
//!
//! Port of: Src/Vessel/ShuttleA/ShuttleA.cpp

use bevy::prelude::*;
use orbiter_core::composite::{Composite, Member, Together};
use orbiter_core::frames::Frame;
use orbiter_core::glam::DVec3;
use orbiter_core::scenario::Notes;
use orbiter_core::vessel::Grapple;

use crate::attachments::{attach, carry, first_carrier, release, with_loads};
use crate::celestials::{Mass, Orbits};
use crate::composites::{company_of, lead_of, motions, start};
use crate::displays::Cockpit;
use crate::engines::weigh_all;
use crate::ground::Landed;
use crate::session::FlightResources;
use crate::turning::Rigid;
use crate::vessels::Hull;

// ANCHOR: cargo
/// The mass of everything that hangs on a ship, in kilograms, if the ship feels it.
/// C++: `ShuttleA::payload_mass`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Cargo(pub f64);

/// Whether the mass of cargo counts where it hangs. The original puts all of it into the
/// center of the ship.
// New: this is a choice of the pilot.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CargoInPlace(pub bool);

/// The same cargo with the places where it hangs, if these count.
#[derive(Component, Clone, Debug, PartialEq)]
pub(crate) struct Stowed(Vec<Member>);

impl Stowed {
    /// The ship and its cargo as one body, about its own center and its own axes. `ship`
    /// has the mass of both, but the inertia of the ship alone.
    pub(crate) fn with(&self, ship: Member) -> Member {
        let cargo: f64 = self.0.iter().map(|load| load.mass).sum();
        let empty = Member {
            mass: ship.mass - cargo,
            frame: Frame::default(),
            ..ship
        };
        let mut members = vec![empty];
        members.extend(&self.0);
        let whole = Composite::new(&members);
        let own = Frame {
            origin: whole.center,
            rotation: whole.principal,
        };
        Member {
            frame: ship.frame * own,
            mass: ship.mass,
            body: whole.body,
        }
    }
}
// ANCHOR_END: cargo

// ANCHOR: stow
/// Finds out what hangs on a ship.
pub(crate) fn stow(world: &mut World, carrier: Entity) {
    if !world
        .get::<Hull>(carrier)
        .is_some_and(|hull| hull.feels_loads)
    {
        return;
    }
    let member = |&(ship, frame): &(Entity, Frame)| {
        // What hangs on a load is in the list itself.
        let others = world.get::<Cargo>(ship).map_or(0.0, |cargo| cargo.0);
        Some(Member {
            frame,
            mass: world.get::<Mass>(ship)?.0 - others,
            body: world.get::<Rigid>(ship)?.0,
        })
    };
    let loads = with_loads(world, carrier);
    let members: Vec<_> = loads[1..].iter().filter_map(member).collect();
    let cargo = Cargo(members.iter().map(|load| load.mass).sum());
    let is_in_place = world.resource::<CargoInPlace>().0;
    let mut carrier = world.entity_mut(carrier);
    if members.is_empty() {
        carrier.remove::<(Cargo, Stowed)>();
    } else if is_in_place {
        carrier.insert((cargo, Stowed(members)));
    } else {
        carrier.insert(cargo).remove::<Stowed>();
    }
}

/// The same for a ship and for all that carry it, when something has come or gone.
/// C++: `ShuttleA::ComputePayloadMass`.
pub(crate) fn stow_again(world: &mut World, carrier: Entity) {
    let mut next = Some(carrier);
    while let Some(ship) = next {
        stow(world, ship);
        next = Cockpit { world, ship }.carrier_of(ship);
    }
    weigh_all(world);
}

/// Decides whether the places of cargo count, for all ships that carry something.
pub fn put_in_place(world: &mut World, is_in_place: bool) {
    world.insert_resource(CargoInPlace(is_in_place));
    let mut carriers = world.query_filtered::<Entity, With<Cargo>>();
    let carriers: Vec<_> = carriers.iter(world).collect();
    for carrier in carriers {
        stow(world, carrier);
    }
}
// ANCHOR_END: stow

// ANCHOR: catch
/// Hangs a load on a ship. If its place counts, both have the momentum afterwards that
/// they had together. If not, the load gets the velocity of the ship, as in the original.
pub(crate) fn catch(world: &mut World, hold: Entity, hook: Entity) -> bool {
    let cockpit = |ship| Cockpit { world, ship };
    let ship_of = |point| cockpit(point).ship_of(point);
    let (Some(carrier), Some(load)) = (ship_of(hold), ship_of(hook)) else {
        return false;
    };
    let lead = lead_of(world, first_carrier(world, carrier));
    let is_in_place = world.resource::<CargoInPlace>().0;
    let flies = is_in_place && world.get::<Landed>(lead).is_none();
    let together = world.get::<Orbits>(lead).copied().filter(|_| flies);
    let together = together.map(|center| {
        let mut ships = company_of(world, lead);
        ships.push(load);
        (center, Together::new(&motions(world, &ships, center.0)))
    });
    if !attach(world, hold, hook) {
        return false;
    }
    if let Some((center, sum)) = together {
        start(world, lead, center, &sum);
        carry(world, lead);
    }
    true
}
// ANCHOR_END: catch

// ANCHOR: clamps
/// The clamps of a ship, and their safety.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Clamps {
    /// How near and how straight a load must be.
    pub grapple: Grapple,
    /// Whether they move at all. C++: `ShuttleA::cargo_arm_status`.
    pub is_armed: bool,
}

impl From<Grapple> for Clamps {
    fn from(grapple: Grapple) -> Self {
        Self {
            grapple,
            is_armed: false,
        }
    }
}

/// Lets the load at a hold go, or takes the nearest one that fits. Returns whether
/// something has happened. C++: `ShuttleA::ToggleGrapple`.
pub fn switch_clamp(world: &mut World, ship: Entity, number: usize) -> bool {
    let cockpit = Cockpit { world, ship };
    let hold = cockpit.holds(ship).nth(number);
    let (Some(hold), Some(clamps)) = (hold, world.get::<Clamps>(ship)) else {
        return false;
    };
    if !clamps.is_armed {
        return false;
    }
    if let Some(load) = cockpit.load_at(hold) {
        return release(world, load, 0.0);
    }
    let Grapple { reach, alignment } = clamps.grapple;
    let Some([ahead, up]) = cockpit.axes_in_space(hold) else {
        return false;
    };
    let is_straight = |hook: &Entity| {
        let axes = cockpit.axes_in_space(*hook);
        axes.is_some_and(|[direction, other]: [DVec3; 2]| {
            direction.dot(ahead) < -alignment && other.dot(up) > alignment
        })
    };
    let hook = cockpit
        .hooks_near(hold, reach)
        .into_iter()
        .find(is_straight);
    hook.is_some_and(|hook| catch(world, hold, hook))
}
// ANCHOR_END: clamps

impl Clamps {
    /// Reads `PAYLOAD MASS 120000.0 1`. The mass is that of the loads, wherever the line
    /// comes from.
    // DIVERGES: the original believes the line.
    pub(crate) fn are_armed(notes: &Notes) -> bool {
        let line = notes.get("PAYLOAD");
        let last = line.and_then(|line| line.split_whitespace().nth(2));
        last.is_some_and(|last| last != "0")
    }

    /// Writes the line.
    pub(crate) fn write(world: &World, ship: Entity, notes: &mut Notes) {
        if let Some(clamps) = world.get::<Self>(ship) {
            let mass = world.get::<Cargo>(ship).map_or(0.0, |cargo| cargo.0);
            let armed = u8::from(clamps.is_armed);
            notes.set("PAYLOAD", format_args!("MASS {mass:.1} {armed}"));
        }
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<CargoInPlace>();
}

#[cfg(test)]
mod tests {
    use orbiter_core::rigid::Turning;
    use orbiter_core::ships::shuttle_a::{container, shuttle_a};
    use orbiter_core::vessel::Group;
    use orbiter_golden::assert_close;

    use super::*;
    use crate::advance;
    use crate::collisions::destroy;
    use crate::orders::{Order, obey};
    use crate::pilot::{Control, Pilot};
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, seen, world};
    use crate::turning::Attitude;
    use crate::vessels::equip;

    /// A Shuttle-A far away from its planet, and containers beside it. The first ones
    /// already hang on these holds.
    fn freight<const N: usize>(holds: [usize; N]) -> (App, Entity, [Entity; N]) {
        let (mut app, [_, planet, _]) = world();
        let world = app.world_mut();
        let start = circle(MU, 1e9);
        let mut add = |name: String, design| {
            let ship = launch(world, name, planet, start).expect("a planet");
            equip(world, ship, &design);
            ship
        };
        let ship = add("SH-01".to_owned(), shuttle_a());
        let boxes = holds.map(|number| add(format!("Box {number}"), container()));
        for (number, load) in holds.into_iter().zip(boxes) {
            let cockpit = |ship| Cockpit { world, ship };
            let hold = cockpit(ship).holds(ship).nth(number).expect("a hold");
            // Those on the left hang with their other end.
            let hook = cockpit(load).hooks(load).nth(number / 3).expect("a hook");
            assert!(attach(world, hold, hook));
        }
        (app, ship, boxes)
    }

    /// The spin of a ship after some seconds with a group of engines.
    fn fire(app: &mut App, ship: Entity, group: Group, seconds: usize) -> DVec3 {
        for _ in 0..seconds * 10 {
            let mut pilot = app.world_mut().get_mut::<Pilot>(ship).expect("a pilot");
            pilot.hold(Control::Fire(group), 1.0);
            advance(app.world_mut(), 0.1);
        }
        let Attitude(turning) = app.world().get(ship).expect("an attitude");
        turning.spin
    }

    fn mass(app: &App, ship: Entity) -> f64 {
        app.world().get::<Mass>(ship).expect("a mass").0
    }

    // ANCHOR: test_mass
    #[test]
    fn a_ship_feels_the_mass_of_its_cargo() {
        let (mut app, ship, boxes) = freight([0, 3, 4]);
        assert_eq!(mass(&app, ship), 87_200.0 + 3.0 * 20_000.0);
        let before = seen(&app, ship, boxes[0]).velocity;
        assert!(release(app.world_mut(), boxes[0], 0.0));
        assert_eq!(mass(&app, ship), 87_200.0 + 2.0 * 20_000.0);
        // It is on one side only, but the original does not care.
        let spin = fire(&mut app, ship, Group::Main, 1);
        assert_eq!(spin, DVec3::ZERO);
        let gain = seen(&app, ship, boxes[0]).velocity - before;
        // The engine burns 64.5 kg on the way.
        assert_close(gain.length(), 2_128_720.0 / 127_167.7, 1e-6);
    }
    // ANCHOR_END: test_mass

    #[test]
    fn a_load_that_is_destroyed_weighs_nothing() {
        for is_in_place in [false, true] {
            let (mut app, ship, [load, _]) = freight([0, 3]);
            put_in_place(app.world_mut(), is_in_place);
            destroy(app.world_mut(), load);
            assert_eq!(mass(&app, ship), 87_200.0 + 20_000.0);
            let stowed = app.world().get(ship);
            let places = stowed.map(|Stowed(loads)| loads.len());
            assert_eq!(places, is_in_place.then_some(1));
        }
    }

    // ANCHOR: test_place
    #[test]
    fn cargo_on_one_side_turns_the_ship() {
        let (mut app, ship, _) = freight([3]);
        put_in_place(app.world_mut(), true);
        let spin = fire(&mut app, ship, Group::Main, 1);
        // The load is on the left, and stays behind there: the nose goes to the left.
        // The center is 0.388 m beside the ship, which gives 826 kN·m.
        assert!(spin.x.abs() < 1e-3 && spin.z.abs() < 2e-2, "{spin}");
        assert!((0.08..0.11).contains(&spin.y), "{spin}");

        put_in_place(app.world_mut(), false);
        let again = fire(&mut app, ship, Group::Main, 1);
        assert!(again.distance(spin) < 0.02, "{again}");
    }
    // ANCHOR_END: test_place

    // ANCHOR: test_catch
    #[test]
    fn clamps_take_what_is_near_and_straight() {
        let (mut app, ship, [load]) = freight([1]);
        put_in_place(app.world_mut(), true);
        let world = app.world_mut();
        let loads = |world: &World| {
            let cockpit = Cockpit { world, ship };
            let holds = cockpit.holds(ship);
            holds
                .filter(|&hold| cockpit.load_at(hold).is_some())
                .count()
        };
        // The safety is on.
        obey(world, ship, Order::Clamp(1));
        assert_eq!(loads(world), 1);
        obey(world, ship, Order::Arm);
        obey(world, ship, Order::Clamp(1));
        assert_eq!((loads(world), world.get::<Cargo>(ship)), (0, None));

        // The box moves a little and turns a little. It is still near enough, and
        // afterwards both have what they had together.
        let mut attitude = *world.get::<Attitude>(load).expect("an attitude");
        attitude.0 = Turning {
            attitude: orbiter_core::glam::DQuat::from_rotation_y(0.1),
            spin: DVec3::new(0.0, 0.02, 0.0),
        };
        world.entity_mut(load).insert(attitude);
        crate::docking::accelerate(world, &[load], DVec3::X * 0.3);
        let center = world.get::<Orbits>(ship).expect("a planet").0;
        let sum = |world: &World, ships: &[Entity]| {
            Together::new(&motions(world, ships, center))
        };
        let before = sum(world, &[ship, load]);
        obey(world, ship, Order::Clamp(1));
        assert_eq!(loads(world), 1);
        let after = sum(world, &[ship]);
        let [old, new] = [before, after].map(|sum| sum.center.velocity);
        assert!(old.distance(new) < 1e-9, "{old} {new}");
        assert!(before.momentum.distance(after.momentum) < 1e-3);
        assert_close(after.mass, before.mass, 1e-14);

        // Too far, and too much turned.
        for (away, turn) in [(0.7, 0.0), (0.0, 0.6)] {
            let world = app.world_mut();
            obey(world, ship, Order::Clamp(1));
            let mut course = *world.get::<crate::ships::Course>(load).expect("a way");
            course.0.position.y += away;
            let mut attitude = *world.get::<Attitude>(load).expect("an attitude");
            attitude.0.attitude *= orbiter_core::glam::DQuat::from_rotation_z(turn);
            let mut state = *world.get::<crate::State>(load).expect("a state");
            state.position.y += away;
            world.entity_mut(load).insert((course, attitude, state));
            obey(world, ship, Order::Clamp(1));
            assert_eq!(loads(world), 0, "{away} {turn}");
            // Back to its place.
            attitude.0.attitude *= orbiter_core::glam::DQuat::from_rotation_z(-turn);
            course.0.position.y -= away;
            state.position.y -= away;
            world.entity_mut(load).insert((course, attitude, state));
            obey(world, ship, Order::Clamp(1));
            assert_eq!(loads(world), 1, "{away} {turn}");
        }
    }
    // ANCHOR_END: test_catch

    // ANCHOR: test_hover
    /// The scenario `Shuttle-A Drop` has containers at all six holds, and hangs on its
    /// hover engines. With honest cargo nobody could fly it.
    #[test]
    fn a_full_ship_falls_over_if_cargo_counts_where_it_is() {
        let spin = |is_in_place| {
            let (mut app, ship, _) = freight([0, 1, 2, 3, 4, 5]);
            put_in_place(app.world_mut(), is_in_place);
            fire(&mut app, ship, Group::Hover, 1).x.to_degrees()
        };
        assert_eq!(spin(false), 0.0);
        // The common center is 1.757 m behind the middle of the two engines: 2.62 MN·m turn
        // the nose up, against an inertia of 11 670 t·m².
        assert_close(spin(true), (2.617f64 / 11.67).to_degrees(), 2e-3);
    }
    // ANCHOR_END: test_hover

    #[test]
    fn a_scenario_says_whether_the_clamps_are_armed() {
        let (mut app, ship, _) = freight([0, 1]);
        obey(app.world_mut(), ship, Order::Arm);
        let mut notes = Notes::default();
        assert!(!Clamps::are_armed(&notes));
        Clamps::write(app.world(), ship, &mut notes);
        assert_eq!(notes.get("PAYLOAD"), Some("MASS 40000.0 1"));
        assert!(Clamps::are_armed(&notes));
    }
}
