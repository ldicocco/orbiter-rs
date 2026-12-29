//! Jumps through time, which compute nothing on the way.
//!
//! Port of: Src/Orbiter/Psys.cpp, Src/Orbiter/Vessel.cpp
//! Not ported: the choice between several ways to move the ships (`PROP_ORBITAL_…`)

use bevy::prelude::*;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::elements::Orbit;
use orbiter_core::gravity::StateVector;

use crate::air::look_around;
use crate::celestials::{Mass, Orbits, Radius, Rotation, Sky};
use crate::collisions::Collisions;
use crate::ground::Landed;
use crate::ships::{Course, Ship};
use crate::{Clock, State};

// ANCHOR: jump
/// Moves the world to a date, forward or back.
///
/// The bodies are where their theories say. A ship moves along its ellipse, if this
/// ellipse does not touch the ground. If it does, or if the ship has landed, it stays
/// at the same place above the ground.
/// C++: `PlanetarySystem::Timejump`, with the choice that the original's scenario editor
/// suggests.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
pub fn jump_to(world: &mut World, date: f64) {
    let mut clock = world.resource_mut::<Clock>();
    let before = clock.date();
    let seconds = clock.jump_to(date);
    let sky = world.get_resource::<Sky>();
    let places: Vec<_> = sky.into_iter().flat_map(|sky| sky.at(date)).collect();
    for (body, state) in places {
        // `insert` also sets the state at the end of the step.
        if let Ok(mut body) = world.get_entity_mut(body) {
            body.insert(state);
        }
    }
    let mut ships = world
        .query_filtered::<(Entity, &Course, &Orbits, Option<&Landed>), With<Ship>>();
    let ships: Vec<_> = ships
        .iter(world)
        .map(|(ship, course, orbits, landed)| {
            (ship, *course, orbits.0, landed.cloned())
        })
        .collect();
    for (ship, course, center, landed) in ships {
        let body = world.entity(center);
        let parts = body.get_components::<(&State, &Mass, &Radius, &Rotation)>();
        let Ok((state, mass, radius, Rotation(spin))) = parts else {
            continue;
        };
        let mu = GRAVITATIONAL_CONSTANT * mass.0;
        let orbit = Orbit::from_state(course.0, mu);
        let course = if let Some(landed) = landed {
            Course(landed.state_at(spin, date))
        } else if orbit.periapsis_distance() > radius.0 {
            Course(orbit.state_at(seconds))
        } else {
            let turn = spin.attitude_at(date) * spin.attitude_at(before).inverse();
            Course(turn * course.0)
        };
        let state = State::from(StateVector::from(*state) + course.0);
        world.entity_mut(ship).insert((course, state));
    }
    world.resource_mut::<Collisions>().forget();
    look_around(world);
}
// ANCHOR_END: jump

#[cfg(test)]
mod tests {
    use orbiter_core::glam::DVec3;
    use orbiter_golden::assert_near;

    use super::*;
    use crate::advance;
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, seen, world};

    #[test]
    fn a_jump_leads_where_a_flight_does() {
        let (mut flown, [_, planet, moon]) = world();
        let (mut jumped, _) = world();
        let start = circle(MU, 3e7);
        let ships = [&mut flown, &mut jumped]
            .map(|app| launch(app.world_mut(), "GL-01", planet, start));
        let [Some(ship), Some(same_ship)] = ships else {
            panic!("no planet");
        };
        for _ in 0..3600 {
            advance(flown.world_mut(), 10.0);
        }
        let date = flown.world().resource::<Clock>().date();
        jump_to(jumped.world_mut(), date);
        let places =
            |app: &App, ship| [ship, moon].map(|it| seen(app, it, planet).position);
        let [[a, moon_a], [b, moon_b]] =
            [places(&flown, ship), places(&jumped, same_ship)];
        assert_near(moon_a, moon_b.into(), 1e-9);
        // The jump forgets the moon and the star.
        assert!((a - b).length() < 1e4, "{}", (a - b).length());
        // And the flight goes on.
        advance(jumped.world_mut(), 10.0);
        let next = seen(&jumped, same_ship, planet).position;
        assert!((next - b).length() < 1.1 * 10.0 * start.velocity.length());
    }

    #[test]
    fn a_jump_does_not_lead_through_a_planet() {
        let (mut app, [_, planet, _]) = world();
        let falling = StateVector {
            position: DVec3::X * 3e6,
            velocity: DVec3::Z * 100.0,
        };
        let ship = launch(app.world_mut(), "GL-01", planet, falling).expect("a planet");
        let date = app.world().resource::<Clock>().date();
        // The planet turns once per day, so half a day leads to the other side.
        let mut spin = app
            .world_mut()
            .get_mut::<Rotation>(planet)
            .expect("a planet");
        spin.0.period = 86_400.0;
        jump_to(app.world_mut(), date + 0.5);
        let there = seen(&app, ship, planet).position;
        assert!((there + falling.position).length() < 1.0, "{there}");
    }
}
