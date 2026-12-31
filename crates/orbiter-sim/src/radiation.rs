//! Sunlight that pushes ships.
//!
//! Port of: Src/Orbiter/Vessel.cpp, Src/Orbiter/Psys.cpp

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use orbiter_core::glam::DVec3;
use orbiter_core::radiation::{momentum_flux, on_hull};
use orbiter_core::sunlight::Ball;

use crate::celestials::{Orbits, Radius, Sky};
use crate::feet::Footing;
use crate::ground::Landed;
use crate::modules::Moment;
use crate::session::FlightResources;
use crate::ships::Ship;
use crate::turning::{Attitude, Push};
use crate::vessels::Hull;
use crate::{SimStep, State, StepPhase};

// ANCHOR: components
/// Whether light pushes every ship. C++: `bRadiationPressure`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RadiationPressure(pub bool);

/// The push of the light on a square meter, in pascals, along the axes of the ship and in
/// the direction of the light. In the shadow of a planet it is zero.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Sunshine(pub DVec3);

/// A ship whose module computes for itself what the light does. It feels the light even
/// if other ships do not. C++: a class with its own `VESSEL3::clbkGetRadiationForce`.
// DIVERGES: in the original a solar sail is dead if the setting is off.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[require(Sunshine)]
pub struct Sail;
// ANCHOR_END: components

/// A ship, and what it knows about the light.
#[derive(QueryData)]
#[query_data(mutable)]
struct Lit {
    state: &'static State,
    attitude: &'static Attitude,
    light: &'static mut Sunshine,
    is_sail: Has<Sail>,
}

// ANCHOR: shine
/// Finds out how much light every ship gets. C++: `Vessel::IlluminationFactor`.
// DIVERGES: the original looks only at the nearest planet, and guesses the half shadow. It
// also takes the center of the solar system for that of the Sun.
fn shine(
    is_on: Res<RadiationPressure>,
    sky: Res<Sky>,
    bodies: Query<(&State, &Radius, Has<Orbits>), Without<Ship>>,
    mut ships: Query<Lit, With<Ship>>,
) {
    if !is_on.0 && ships.iter().all(|ship| !ship.is_sail) {
        return;
    }
    let ball = |(state, radius, has_parent): (&State, &Radius, bool)| {
        let ball = Ball {
            position: state.position,
            radius: radius.0,
        };
        (ball, has_parent)
    };
    let balls = bodies.iter_many(sky.entities()).flatten().map(ball);
    let (planets, stars): (Vec<_>, Vec<_>) =
        balls.partition(|(_, has_parent)| *has_parent);
    let Some(&(sun, _)) = stars.first() else {
        return;
    };
    for mut ship in &mut ships {
        let place = ship.state.position;
        let left: f64 = planets
            .iter()
            .map(|(planet, _)| 1.0 - sun.covered_by(*planet, place))
            .product();
        let flux = momentum_flux(place - sun.position) * left;
        ship.light
            .set_if_neq(Sunshine(ship.attitude.0.attitude.inverse() * flux));
    }
}
// ANCHOR_END: shine

// ANCHOR: press
/// A ship in space that does not know how light pushes it.
type Plain = (Without<Sail>, Without<Landed>);

/// Lets the light push all these ships, except those that touch the ground: a ship that
/// something pushes never comes to rest. C++: `Vessel::UpdateRadiationForces`.
// DIVERGES: in the original it also pushes ships that roll. There only engines keep a ship
// awake.
fn press(
    is_on: Res<RadiationPressure>,
    mut ships: Query<(&Sunshine, &Hull, Option<&Footing>, &mut Push), Plain>,
) {
    if is_on.0 {
        for (light, hull, footing, mut push) in &mut ships {
            if !footing.is_some_and(|footing| footing.touches) {
                push.force += on_hull(light.0, hull.size);
            }
        }
    }
}
// ANCHOR_END: press

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<RadiationPressure>().add_systems(
        SimStep,
        (
            shine
                .in_set(StepPhase::Forces)
                .before(Moment::Steer)
                .run_if(resource_exists::<Sky>),
            press.in_set(Moment::Push),
        ),
    );
}

#[cfg(test)]
mod tests {
    use orbiter_core::constants::ASTRONOMICAL_UNIT;
    use orbiter_core::gravity::StateVector;

    use super::*;
    use crate::advance;
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, world};
    use crate::vessels::equip;
    use orbiter_core::vessel::Design;

    // ANCHOR: test_shadow
    #[test]
    fn a_planet_takes_the_light_away() {
        let (mut app, [star, planet, _]) = world();
        let world = app.world_mut();
        let state = |body| *world.get::<State>(body).expect("a body");
        let away = state(planet).position - state(star).position;
        let away = away.normalize();
        let side = away.any_orthonormal_vector();
        let radius = 3e6;
        // Between star and planet, behind the planet, and beside it.
        let places = [-away, away, side].map(|way| StateVector {
            position: way * radius,
            velocity: DVec3::ZERO,
        });
        let ships = places.map(|place| {
            let ship = launch(world, "GL-01", planet, place).expect("a planet");
            equip(world, ship, &Design::default());
            ship
        });
        world.insert_resource(RadiationPressure(true));
        advance(world, 0.01);
        let light = ships.map(|ship| world.get::<Sunshine>(ship).expect("light").0);
        let distance = 1.5e11_f64;
        let usual = 4.56e-6 * (ASTRONOMICAL_UNIT / distance).powi(2);
        for (light, part) in light.into_iter().zip([1.0, 0.0, 1.0]) {
            let found = light.length() / usual;
            assert!((found - part).abs() < 1e-2, "{found}");
        }
        assert!(light[0].dot(away) > 0.0);
    }
    // ANCHOR_END: test_shadow

    #[test]
    fn without_the_setting_only_sails_feel_light() {
        let (mut app, [_, planet, _]) = world();
        let world = app.world_mut();
        let [hull, sail] = [false, true].map(|is_sail| {
            // Between the planet and its star.
            let StateVector { position, velocity } = circle(MU, 7e6);
            let start = StateVector {
                position: -position,
                velocity: -velocity,
            };
            let ship = launch(world, "GL-01", planet, start).expect("a planet");
            equip(world, ship, &Design::default());
            if is_sail {
                world.entity_mut(ship).insert(Sail);
            }
            ship
        });
        #[derive(Resource, Default)]
        struct Felt(Vec<(Entity, DVec3)>);
        let note = |ships: Query<(Entity, &Push)>, mut felt: ResMut<Felt>| {
            felt.0 = ships
                .iter()
                .map(|(ship, push)| (ship, push.force))
                .collect();
        };
        world.init_resource::<Felt>();
        app.add_systems(SimStep, note.in_set(StepPhase::Vessels));
        let mut felt = |is_on| {
            let world = app.world_mut();
            world.insert_resource(RadiationPressure(is_on));
            advance(world, 0.01);
            let felt = &world.resource::<Felt>().0;
            [hull, sail].map(|ship| {
                let found = felt.iter().find(|(other, _)| *other == ship);
                found.expect("a ship").1.length()
            })
        };
        assert_eq!(felt(false), [0.0, 0.0]);
        // A hull of ten meters: 150 m² that are half black and half a mirror.
        let [on_hull, on_sail] = felt(true);
        assert!(
            (on_hull / (150.0 * 4.54e-6) - 1.0).abs() < 1e-2,
            "{on_hull}"
        );
        assert_eq!(on_sail, 0.0);
        assert!(app.world().get::<Sunshine>(sail).expect("light").0 != DVec3::ZERO);
    }
}
