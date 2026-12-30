//! Changes that nobody makes in flight: the work of the scenario editor.
//!
//! Port of: Src/Plugin/ScnEditor/Editor.cpp
//! Not ported: the window itself, which belongs to the program; pages that a ship brings
//!   along

use std::error::Error;
use std::fmt;

use bevy::prelude::*;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::scenario::{self, Notes, Relative, Spot, Whereabouts};

use crate::State;
use crate::air::{Terrain, look_around};
use crate::attachments::{AttachedTo, carry};
use crate::celestials::{Mass, Orbits, Radius, Sky};
use crate::collisions::{Collisions, destroy};
use crate::composites::{company_of, lead_of, regroup, settle};
use crate::displays::Cockpit;
use crate::docking::{DockedTo, PARTING, dock, undock};
use crate::engines::{parts_with, weigh_all};
use crate::feet::stand_up;
use crate::ground::{Landed, land_at};
use crate::loading::{self, LoadError};
use crate::pilot::{Focus, Pilot};
use crate::playback::is_playing;
use crate::ships::{Course, Ship};
use crate::turning::{Attitude, Pointing, Standing, point};
use crate::vessels::Tank;

// ANCHOR: edit
/// A change to a ship. Those who are docked to it move with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edit {
    /// It flies near this body, with this state in the axes of the ecliptic.
    /// C++: `EditorTab_Elements::Apply`, `EditorTab_Statevec::Apply`.
    Fly(Entity, StateVector),
    /// It stands on this body, at a longitude and a latitude, and its nose has this
    /// heading, all in degrees. C++: `EditorTab_Landed::Apply`.
    Stand(Entity, [f64; 2], f64),
    /// It has this attitude in the axes of the ecliptic.
    /// C++: `EditorTab_Orientation::Apply`.
    Turn(DQuat),
    /// It turns so fast about its own axes, in radians per second.
    /// C++: `EditorTab_AngularVel::Apply`.
    Spin(DVec3),
    /// This tank, or all of them, are so full, from 0 to 1.
    /// C++: `EditorTab_Propellant::Apply`.
    Fill(Option<usize>, f64),
    /// One of its ports is docked to a port of another ship, and this ship goes there.
    /// C++: `EditorTab_Docking::Dock`.
    Dock(usize, Entity, usize),
    /// One of its ports opens. C++: `EditorTab_Docking::Undock`.
    Undock(usize),
}
// ANCHOR_END: edit

// ANCHOR: obstacle
/// Why something cannot be changed.
#[derive(Debug)]
#[non_exhaustive]
pub enum Obstacle {
    /// There is no such ship, body, tank or port.
    Nothing,
    /// The ship hangs on another one, which moves it.
    Carried(String),
    /// A ship on the ground stands as its wheels want it.
    OnGround,
    /// One of the ports is taken.
    Taken,
    /// The ships belong together already.
    Together,
    /// A new ship needs a name.
    Nameless,
    /// A recording moves the ship.
    Playing,
    /// Another ship has this name.
    Twins(String),
    /// Nobody could fly any more.
    LastShip,
    /// The ship cannot be made.
    Unknown(LoadError),
}

impl fmt::Display for Obstacle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nothing => f.write_str("there is no such thing"),
            Self::Carried(ship) => write!(f, "{ship} carries this ship"),
            Self::OnGround => f.write_str("the ship stands on the ground"),
            Self::Taken => f.write_str("another ship is at this port"),
            Self::Together => f.write_str("these ships belong together already"),
            Self::Playing => f.write_str("a recording moves this ship"),
            Self::Nameless => f.write_str("a ship needs a name"),
            Self::Twins(name) => write!(f, "there is a ship {name} already"),
            Self::LastShip => f.write_str("this is the last ship with a pilot"),
            Self::Unknown(error) => error.fmt(f),
        }
    }
}

impl Error for Obstacle {}
// ANCHOR_END: obstacle

// ANCHOR: change
/// Changes a ship. If something is in the way, nothing happens.
pub fn edit(world: &mut World, ship: Entity, edit: Edit) -> Result<(), Obstacle> {
    if world.get::<Ship>(ship).is_none() {
        return Err(Obstacle::Nothing);
    }
    if is_playing(world, ship) {
        return Err(Obstacle::Playing);
    }
    let moves = matches!(
        edit,
        Edit::Fly(..)
            | Edit::Stand(..)
            | Edit::Turn(_)
            | Edit::Spin(_)
            | Edit::Dock(..)
    );
    let cockpit = Cockpit { world, ship };
    if let Some(carrier) = cockpit.carrier_of(ship).filter(|_| moves) {
        return Err(Obstacle::Carried(cockpit.name(carrier).to_owned()));
    }
    match edit {
        Edit::Fly(body, state) => fly(world, ship, body, state)?,
        Edit::Stand(body, place, heading) => stand(world, ship, body, place, heading)?,
        Edit::Turn(attitude) => {
            turn(world, ship, |old| {
                old.attitude = Some(attitude);
            })?;
        }
        Edit::Spin(spin) => turn(world, ship, |old| old.spin = spin)?,
        Edit::Fill(which, level) => fill(world, ship, which, level)?,
        Edit::Dock(own, other, port) => connect(world, ship, own, other, port)?,
        Edit::Undock(port) => {
            let port = Cockpit { world, ship }.ports(ship).nth(port);
            let port = port.ok_or(Obstacle::Nothing)?;
            if !undock(world, port, PARTING) {
                return Err(Obstacle::Nothing);
            }
        }
    }
    world.resource_mut::<Collisions>().forget();
    look_around(world);
    Ok(())
}

/// Puts everybody into place who belongs to a ship that has just been moved.
fn gather(world: &mut World, ship: Entity) {
    let lead = lead_of(world, ship);
    settle(world, ship);
    // The composite still has the lead that it had.
    if lead != ship {
        regroup(world, lead);
    }
    for ship in company_of(world, lead) {
        carry(world, ship);
    }
}

/// Lifts a ship from the ground, with everybody who is docked to it.
fn lift(world: &mut World, ship: Entity) {
    for ship in company_of(world, lead_of(world, ship)) {
        world.entity_mut(ship).remove::<(Landed, Standing)>();
    }
}

fn fly(
    world: &mut World,
    ship: Entity,
    body: Entity,
    state: StateVector,
) -> Result<(), Obstacle> {
    let center = world.get::<State>(body).copied();
    let center = StateVector::from(center.ok_or(Obstacle::Nothing)?);
    lift(world, ship);
    let place = (Orbits(body), Course(state), State::from(center + state));
    world.entity_mut(ship).insert(place);
    gather(world, ship);
    Ok(())
}
// ANCHOR_END: change

// ANCHOR: stand
fn stand(
    world: &mut World,
    ship: Entity,
    body: Entity,
    [longitude, latitude]: [f64; 2],
    heading: f64,
) -> Result<(), Obstacle> {
    let &Radius(radius) = world.get(body).ok_or(Obstacle::Nothing)?;
    let place = Place {
        longitude: longitude.to_radians(),
        latitude: latitude.to_radians(),
        radius,
    };
    let relief = world.get::<Terrain>(body);
    let height = relief.map_or(0.0, |Terrain(relief)| relief.height(place));
    let spot = Spot {
        position: Some([longitude, latitude]),
        heading: Some(heading),
        ..default()
    };
    lift(world, ship);
    let landed = Landed::new(spot, [longitude, latitude], radius + height);
    land_at(world, ship, body, landed).ok_or(Obstacle::Nothing)?;
    // As a scenario without `AROT` has it: level, and then on its wheels.
    point(world, ship, Pointing::default());
    stand_up(world, ship);
    gather(world, ship);
    Ok(())
}
// ANCHOR_END: stand

fn turn(
    world: &mut World,
    ship: Entity,
    change: impl FnOnce(&mut Pointing),
) -> Result<(), Obstacle> {
    if world.get::<Landed>(ship).is_some() {
        return Err(Obstacle::OnGround);
    }
    let &Attitude(old) = world.get(ship).ok_or(Obstacle::Nothing)?;
    let mut pointing = Pointing {
        attitude: Some(old.attitude),
        spin: old.spin,
    };
    change(&mut pointing);
    point(world, ship, pointing);
    gather(world, ship);
    Ok(())
}

fn fill(
    world: &mut World,
    ship: Entity,
    which: Option<usize>,
    level: f64,
) -> Result<(), Obstacle> {
    let tanks = parts_with::<Tank>(world, ship).into_iter().enumerate();
    let tanks = tanks.filter(|(number, _)| which.is_none_or(|which| which == *number));
    let tanks: Vec<_> = tanks.map(|(_, tank)| tank).collect();
    if tanks.is_empty() {
        return Err(Obstacle::Nothing);
    }
    for tank in tanks {
        if let Some(mut tank) = world.get_mut::<Tank>(tank) {
            tank.contents = tank.capacity * level.clamp(0.0, 1.0);
        }
    }
    weigh_all(world);
    Ok(())
}

// ANCHOR: connect
/// Docks a ship to another one. The other one does not move, whatever they weigh.
fn connect(
    world: &mut World,
    ship: Entity,
    own: usize,
    other: Entity,
    port: usize,
) -> Result<(), Obstacle> {
    let find = |ship, number| {
        let port = Cockpit { world, ship }.ports(ship).nth(number);
        port.ok_or(Obstacle::Nothing)
    };
    let ports = [find(ship, own)?, find(other, port)?];
    if ports.map(|port| world.get::<DockedTo>(port).is_some()) != [false; 2] {
        return Err(Obstacle::Taken);
    }
    if lead_of(world, ship) == lead_of(world, other) {
        return Err(Obstacle::Together);
    }
    let motion = world
        .entity(other)
        .get_components::<(&Orbits, &Course, &Attitude)>();
    let (&center, &course, &attitude) = motion.map_err(|_| Obstacle::Nothing)?;
    // First they fly side by side. Otherwise the target would take over a part of the
    // momentum.
    fly(world, ship, center.0, course.0)?;
    dock(world, ports[0], ports[1]);
    world.entity_mut(other).insert((center, course, attitude));
    gather(world, other);
    Ok(())
}
// ANCHOR_END: connect

// ANCHOR: create
/// Makes a new ship, in a circle over the equator of the body around which the pilot
/// flies. C++: `ScnEditor::CreateVessel`.
// DIVERGES: the original always begins at the Earth.
pub fn create(world: &mut World, name: &str, class: &str) -> Result<Entity, Obstacle> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Obstacle::Nameless);
    }
    let mut ships = world.query_filtered::<&Name, With<Ship>>();
    let is_same = |other: &Name| other.eq_ignore_ascii_case(name);
    if ships.iter(world).any(is_same) {
        return Err(Obstacle::Twins(name.to_owned()));
    }
    let focus = world.resource::<Focus>().0;
    let center = focus.and_then(|ship| world.get::<Orbits>(ship));
    let sky = world.get_resource::<Sky>();
    let body = center.map(|center| center.0);
    let body = body.or_else(|| sky?.entities().first().copied());
    let parts = body.and_then(|body| {
        let body = world.entity(body);
        body.get_components::<(&Name, &Radius, &Mass)>().ok()
    });
    let (body, radius, mass) = parts.ok_or(Obstacle::Nothing)?;
    let radius = 1.1 * radius.0;
    let speed = (GRAVITATIONAL_CONSTANT * mass.0 / radius).sqrt();
    let state = StateVector {
        position: DVec3::X * radius,
        velocity: DVec3::Z * speed,
    };
    let ship = scenario::Ship {
        name: name.to_owned(),
        class: class.to_owned(),
        place: Whereabouts::Orbiting {
            body: body.to_string(),
            relative: Some(Relative::State(state)),
        },
        partners: Vec::new(),
        notes: Notes::default(),
    };
    loading::add(world, ship).map_err(Obstacle::Unknown)
}

/// Takes a ship out of the world, but not the last one that somebody can fly.
/// C++: `EditorTab_Vessel::DeleteVessel`.
pub fn remove(world: &mut World, ship: Entity) -> Result<(), Obstacle> {
    let mut pilots = world.query_filtered::<Entity, With<Pilot>>();
    if pilots.iter(world).all(|pilot| pilot == ship) {
        return Err(Obstacle::LastShip);
    }
    if world.get::<Ship>(ship).is_none() {
        return Err(Obstacle::Nothing);
    }
    // Whatever it carries flies on where it is.
    let cockpit = Cockpit { world, ship };
    let holds = cockpit.holds(ship);
    let loads: Vec<_> = holds.filter_map(|hold| cockpit.load_at(hold)).collect();
    for load in loads {
        world.entity_mut(load).remove::<AttachedTo>();
    }
    destroy(world, ship);
    Ok(())
}
// ANCHOR_END: create

#[cfg(test)]
mod tests {
    use orbiter_core::rigid::Turning;
    use orbiter_core::ships::{delta_glider, shuttle_pb};
    use orbiter_golden::assert_near;

    use super::*;
    use crate::advance;
    use crate::composites::tests::pair;
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, seen};
    use crate::vessels::equip;

    /// The distance of two ships that fly around the same body. A [`State`] in the global
    /// frame is only good to some hundredths of a millimeter.
    fn distance(app: &App, ships: [Entity; 2]) -> f64 {
        let place = |ship| app.world().get::<Course>(ship).expect("a ship").0.position;
        place(ships[0]).distance(place(ships[1]))
    }

    #[test]
    fn docked_ships_move_together() {
        let (mut app, planet, ships) = pair(DVec3::ZERO);
        let before = distance(&app, ships);
        let state = circle(MU, 2e7);
        // The second one is not the lead, and still it is the one that goes there.
        edit(app.world_mut(), ships[1], Edit::Fly(planet, state)).expect("a free ship");
        assert_near(
            seen(&app, ships[1], planet).position,
            state.position.into(),
            1e-12,
        );
        assert!((distance(&app, ships) - before).abs() < 1e-6);
        assert_eq!(lead_of(app.world(), ships[1]), ships[0]);
        for _ in 0..100 {
            advance(app.world_mut(), 1.0);
        }
        assert!((distance(&app, ships) - before).abs() < 1e-6);
    }

    #[test]
    fn a_ship_turns_with_its_partner() {
        let (mut app, _, ships) = pair(DVec3::ZERO);
        let attitude = DQuat::from_rotation_x(0.7);
        let world = app.world_mut();
        edit(world, ships[1], Edit::Turn(attitude)).expect("a free ship");
        edit(world, ships[1], Edit::Spin(DVec3::Y * 0.01)).expect("a free ship");
        let turning = |ship| world.get::<Attitude>(ship).expect("a ship").0;
        let [Turning { spin, .. }, own] = ships.map(turning);
        assert!(own.attitude.angle_between(attitude) < 1e-9);
        assert!(own.spin.distance(DVec3::Y * 0.01) < 1e-12);
        assert!((spin.length() - 0.01).abs() < 1e-12);
    }

    #[test]
    fn a_ship_comes_to_a_port_from_far_away() {
        let (mut app, planet, ships) = pair(DVec3::ZERO);
        let world = app.world_mut();
        let shuttle =
            launch(world, "PB-02", planet, circle(MU, 4e7)).expect("a planet");
        equip(world, shuttle, &shuttle_pb());
        let station =
            launch(world, "GL-02", planet, circle(MU, 3e7)).expect("a planet");
        equip(world, station, &delta_glider(false));
        point(world, station, Pointing::default());
        point(world, shuttle, Pointing::default());
        let before = seen(&app, station, planet);
        let world = app.world_mut();
        edit(world, shuttle, Edit::Dock(0, station, 0)).expect("two free ports");
        assert_eq!(lead_of(world, shuttle), lead_of(world, station));
        assert_near(
            seen(&app, station, planet).position,
            before.position.into(),
            1e-12,
        );
        assert_near(
            seen(&app, station, planet).velocity,
            before.velocity.into(),
            1e-12,
        );
        assert!(distance(&app, [shuttle, station]) < 20.0);

        let world = app.world_mut();
        let again = edit(world, shuttle, Edit::Dock(0, ships[0], 0));
        assert!(matches!(again, Err(Obstacle::Taken)));
        edit(world, shuttle, Edit::Undock(0)).expect("a docked ship");
        assert_ne!(lead_of(world, shuttle), lead_of(world, station));
    }

    #[test]
    fn tanks_can_be_filled() {
        let (mut app, _, [glider, _]) = pair(DVec3::ZERO);
        let world = app.world_mut();
        let full = world.get::<Mass>(glider).expect("a mass").0;
        edit(world, glider, Edit::Fill(None, 0.0)).expect("some tanks");
        let empty = world.get::<Mass>(glider).expect("a mass").0;
        let tanks = parts_with::<Tank>(world, glider);
        let capacity = |tank: &Entity| world.get::<Tank>(*tank).unwrap().capacity;
        let sum: f64 = tanks.iter().map(capacity).sum();
        assert!((full - empty - sum).abs() < 1e-6);
        let nothing = edit(world, glider, Edit::Fill(Some(99), 1.0));
        assert!(matches!(nothing, Err(Obstacle::Nothing)));
    }

    #[test]
    fn a_ship_lands_with_its_partner_and_starts_again() {
        let (mut app, planet, ships) = pair(DVec3::ZERO);
        let before = distance(&app, ships);
        let world = app.world_mut();
        let stand = Edit::Stand(planet, [10.0, 20.0], 90.0);
        edit(world, ships[0], stand).expect("a free ship");
        assert!(
            ships
                .iter()
                .all(|ship| world.get::<Landed>(*ship).is_some())
        );
        let turn = edit(world, ships[0], Edit::Spin(DVec3::X));
        assert!(matches!(turn, Err(Obstacle::OnGround)));
        assert!((distance(&app, ships) - before).abs() < 1e-6);
        advance(app.world_mut(), 1.0);
        let radius = app.world().get::<Radius>(planet).expect("a planet").0;
        let height = seen(&app, ships[0], planet).position.length() - radius;
        // Nobody has let the wheels down: it lies on its belly.
        assert!((0.5..1.5).contains(&height), "{height}");

        let state = circle(MU, 2e7);
        let world = app.world_mut();
        edit(world, ships[0], Edit::Fly(planet, state)).expect("a free ship");
        assert!(
            ships
                .iter()
                .all(|ship| world.get::<Landed>(*ship).is_none())
        );
    }

    #[test]
    fn one_ship_always_stays() {
        let (mut app, _, ships) = pair(DVec3::ZERO);
        let world = app.world_mut();
        world.insert_resource(Focus(Some(ships[1])));
        remove(world, ships[1]).expect("a second ship");
        assert_eq!(world.resource::<Focus>().0, Some(ships[0]));
        assert!(matches!(remove(world, ships[0]), Err(Obstacle::LastShip)));
    }

    #[test]
    fn two_ships_do_not_have_the_same_name() {
        let (mut app, ..) = pair(DVec3::ZERO);
        let twins = create(app.world_mut(), " gl-01 ", "ShuttlePB");
        assert!(matches!(twins, Err(Obstacle::Twins(_))));
        let nameless = create(app.world_mut(), " ", "ShuttlePB");
        assert!(matches!(nameless, Err(Obstacle::Nameless)));
    }
}
