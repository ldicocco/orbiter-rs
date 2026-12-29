//! Surface bases in the simulated world, the walls that a ship can hit, and the maps
//! and radio beacons of the ground around them.
//!
//! Port of: Src/Orbiter/Base.cpp, Src/Orbiter/Vessel.cpp, Src/Orbiter/Planet.cpp

use std::sync::Arc;

use bevy::prelude::*;
use orbiter_core::atlas::Atlas;
use orbiter_core::base::Base;
use orbiter_core::base::shapes::Land;
use orbiter_core::files::Installation;
use orbiter_core::frames::{Frame, Place};
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::hull::{Hull, Placed, pieces_of};
use orbiter_core::stations::Station;

use crate::air::Terrain;
use crate::celestials::Radius;
use crate::radio::Stations;

// ANCHOR: component
/// A base on the ground of a body.
#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct SurfaceBase {
    /// What its file says.
    pub base: Arc<Base>,
    /// The body.
    pub body: Entity,
}

/// The buildings of a base that a ship can hit. Most bases have none.
#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub(crate) struct Walls {
    /// The axes of the base in those of the body.
    pub(crate) frame: Frame,
    /// The buildings, in the axes of the base.
    pub(crate) hull: Placed,
    /// How far they reach from its center, in meters.
    pub(crate) reach: f64,
}
/// The maps of a body.
#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct Maps(pub Arc<Atlas>);
// ANCHOR_END: component

// ANCHOR: settle
/// Puts a base on a body. Returns `None` if there is no such body.
pub fn settle(
    world: &mut World,
    orbiter: &Installation,
    body: Entity,
    base: Arc<Base>,
) -> Option<Entity> {
    let &Radius(radius) = world.get(body)?;
    let relief = world.get::<Terrain>(body).map(|terrain| terrain.0.clone());
    let height =
        |place: Place| relief.as_ref().map_or(0.0, |relief| relief.height(place));
    let walls = base
        .objects
        .iter()
        .any(|object| object.is_solid())
        .then(|| {
            let land = Land::new(&base, radius, &height);
            let hull = hull(&base, orbiter, &land);
            Walls {
                frame: land.frame(),
                reach: hull.reach(),
                hull: Placed::new(&hull, None, DQuat::IDENTITY, DVec3::ZERO),
            }
        });
    broadcast(world, body, base.stations(radius));
    let mut entity =
        world.spawn((Name::new(base.name.clone()), SurfaceBase { base, body }));
    if let Some(walls) = walls {
        entity.insert(walls);
    }
    Some(entity.id())
}

/// Gives a body its maps, and switches on the beacons that are in them.
pub fn chart(world: &mut World, body: Entity, atlas: Arc<Atlas>) {
    let Some(&Radius(radius)) = world.get(body) else {
        return;
    };
    let beacons = atlas.beacons.iter();
    let beacons = beacons.map(|beacon| Station::new(beacon, radius));
    broadcast(world, body, beacons);
    world.entity_mut(body).insert(Maps(atlas));
}

/// Adds stations to those of a body.
fn broadcast(
    world: &mut World,
    body: Entity,
    stations: impl IntoIterator<Item = Station>,
) {
    let mut body = world.entity_mut(body);
    let mut all = body.entry::<Stations>().or_default();
    all.get_mut().0.extend(stations);
}

/// All solid objects of a base, each one without dents.
fn hull(base: &Base, orbiter: &Installation, land: &Land) -> Hull {
    let solid = base.objects.iter().filter(|object| object.is_solid());
    let models = solid.flat_map(|object| object.obstacles(orbiter, land));
    Hull {
        pieces: models
            .enumerate()
            .flat_map(|(number, model)| pieces_of(number, &model, default()))
            .collect(),
    }
}
// ANCHOR_END: settle

#[cfg(test)]
pub(crate) mod tests {
    use std::f64::consts::PI;

    use orbiter_core::config::Config;
    use orbiter_core::gravity::StateVector;
    use orbiter_core::radio::Channel;
    use orbiter_core::rigid::Turning;
    use orbiter_core::scenario::Notes;
    use orbiter_core::ships::delta_glider;

    use super::*;
    use crate::Clock;
    use crate::air::look_around;
    use crate::celestials::Rotation;
    use crate::displays::Cockpit;
    use crate::radio::{Receivers, Sender};
    use crate::ships::launch;
    use crate::ships::tests::world;
    use crate::turning::Attitude;
    use crate::vessels::equip;

    /// An airfield, and a glider some kilometers south of it at a height of 700 meters.
    /// It flies to the north with 150 m/s. Returns the base and the ship.
    pub(crate) fn airfield(south: f64) -> (App, Entity, Entity) {
        let (mut app, [_, planet, _]) = world();
        let world = app.world_mut();
        let base = Base::read(
            "Name = Field\nLocation = 30 40\nBEGIN_OBJECTLIST\n\
             LPAD1\nPOS 0 0 500\nNAV 130.0\nEND\n\
             RUNWAY\nEND1 0 0 0\nEND2 -3000 0 0\nILS1 134.2\nILS2 134.2\nEND\n\
             END_OBJECTLIST\n\
             BEGIN_NAVBEACON\nVOR FLD 30 40 112.70 500\nEND_NAVBEACON\n",
        );
        let base = Arc::new(base.expect("a base"));
        let nowhere = Installation::new("nowhere");
        let field = settle(world, &nowhere, planet, base).expect("a planet");

        let Radius(radius) = *world.get(planet).expect("a planet");
        let Rotation(spin) = *world.get(planet).expect("a planet");
        let attitude = spin.attitude_at(world.resource::<Clock>().date());
        let place = Place {
            longitude: 30_f64.to_radians(),
            latitude: 40_f64.to_radians() - 1e3 * south / radius,
            radius: radius + 700.0,
        };
        let horizon = place.horizon();
        let over_ground = horizon.rotation * DVec3::new(0.0, 0.0, 150.0);
        let velocity = over_ground + spin.velocity_of_ground(horizon.origin);
        let state = StateVector {
            position: attitude * horizon.origin,
            velocity: attitude * velocity,
        };
        let ship = launch(world, "GL-01", planet, state).expect("a planet");
        equip(world, ship, &delta_glider(false));
        world.entity_mut(ship).insert(Attitude(Turning {
            attitude: attitude * horizon.rotation,
            spin: DVec3::ZERO,
        }));
        look_around(world);
        (app, field, ship)
    }

    /// The lines of a block in a scenario.
    pub(crate) fn notes(text: &str) -> Notes {
        let text = format!("BEGIN_MFD Left\n{text}\nEND_MFD\n");
        let config = Config::parse(&text);
        let lines = config.list("MFD").expect("a block").iter();
        lines.map(|line| line.entry()).collect()
    }

    /// Tunes the first receivers to these frequencies.
    pub(crate) fn tune(world: &mut World, ship: Entity, frequencies: &[f64]) {
        let mut receivers = world.get_mut::<Receivers>(ship).expect("radios");
        for (receiver, frequency) in receivers.0.iter_mut().zip(frequencies) {
            *receiver = Channel::nearest(*frequency);
        }
    }

    // ANCHOR: test_hear
    #[test]
    fn a_receiver_hears_the_strongest_station() {
        // From the south, the beginning of the runway to the north is closer than its
        // end.
        for (south, name, course) in [
            (9.0, "ILS Rwy 00 Field", 0.0),
            (-9.0, "ILS Rwy 18 Field", PI),
        ] {
            let (mut app, _, ship) = airfield(south);
            let cockpit = Cockpit {
                world: app.world_mut(),
                ship,
            };
            let signal = cockpit.signal(Channel::nearest(134.2)).expect("a runway");
            assert_eq!(signal.sender.name(cockpit), name);
            let station = signal.sender.station(cockpit).expect("on the ground");
            let fix = cockpit.fix(station.place).expect("near the ground");
            assert!((fix.bearing - course).cos() > 0.999_999);
            assert!(fix.deviation(course).abs() < 1e-3);
        }
        // 40 kilometers away only the beacon is left.
        let (app, _, ship) = airfield(40.0);
        let world = app.world();
        let cockpit = Cockpit { world, ship };
        assert_eq!(cockpit.signal(Channel::nearest(134.2)), None);
        let beacon = cockpit.signal(Channel::nearest(112.7)).expect("a beacon");
        assert!(matches!(beacon.sender, Sender::Station { .. }));
        assert_eq!(beacon.sender.name(cockpit), "VOR FLD");
    }
    // ANCHOR_END: test_hear
}
