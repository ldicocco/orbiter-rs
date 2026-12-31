//! Jumps through time, which compute nothing on the way.
//!
//! Port of: Src/Orbiter/Psys.cpp, Src/Orbiter/Vessel.cpp

use bevy::prelude::*;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::elements::Orbit;
use orbiter_core::gravity::StateVector;
use orbiter_core::rigid::Turning;

use crate::air::look_around;
use crate::attachments::{AttachedTo, carry, with_loads};
use crate::celestials::{Mass, Orbits, Radius, Rotation, places_at};
use crate::collisions::{Collisions, destroy};
use crate::composites::{FliesWith, company_of, frames, place, whole};
use crate::ground::Landed;
use crate::recorder::note_jump;
use crate::ships::{Course, Ship};
use crate::turning::{Attitude, Pointing, Standing, point};
use crate::{Clock, State, noises};

// ANCHOR: moves
/// How a flying ship comes to another date.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Way {
    /// Along its orbit. C++: `PROP_ORBITAL_ELEMENTS`.
    #[default]
    Orbit,
    /// Not at all: from its body and the stars it looks as before.
    /// C++: `PROP_ORBITAL_FIXEDSTATE`.
    Space,
    /// With the ground, so that it stays above the same place.
    /// C++: `PROP_ORBITAL_FIXEDSURF`.
    Ground,
    /// It disappears. C++: `PROP_SORBITAL_DESTROY`.
    Vanish,
}

/// The ways of all flying ships. Those on the ground always stay where they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moves {
    /// For ships in orbit.
    pub orbiting: Way,
    /// For ships whose orbit leads through the ground.
    pub falling: Way,
}

/// What the original's scenario editor suggests. C++: `EditorTab_Date::Apply`.
impl Default for Moves {
    fn default() -> Self {
        Self {
            orbiting: Way::Orbit,
            falling: Way::Ground,
        }
    }
}
// ANCHOR_END: moves

// ANCHOR: jump
/// Moves the world to a date, forward or back.
///
/// The bodies are where their theories say. A ship moves along its ellipse, if this
/// ellipse does not touch the ground. If it does, or if the ship has landed, it stays
/// at the same place above the ground.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
pub fn jump_to(world: &mut World, date: f64) {
    jump(world, date, Moves::default());
}

/// The same, with a choice of what happens to the ships that fly.
/// C++: `PlanetarySystem::Timejump`.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
pub fn jump(world: &mut World, date: f64, moves: Moves) {
    note_jump(world, date);
    noises::forget(world);
    let mut clock = world.resource_mut::<Clock>();
    let leap = Leap {
        dates: [clock.date(), date],
        seconds: clock.jump_to(date),
        moves,
    };
    for (body, state) in places_at(world, date) {
        // `insert` also sets the state at the end of the step.
        if let Ok(mut body) = world.get_entity_mut(body) {
            body.insert(state);
        }
    }
    // Ships that belong together stay together.
    let mut leads = world.query_filtered::<Entity, Lead>();
    let leads: Vec<_> = leads.iter(world).collect();
    for lead in leads {
        let company = company_of(world, lead);
        if leap.travel(world, lead).is_none() {
            let everybody = company.iter().flat_map(|ship| with_loads(world, *ship));
            for (ship, _) in everybody.collect::<Vec<_>>() {
                destroy(world, ship);
            }
            continue;
        }
        for ship in company {
            carry(world, ship);
        }
    }
    world.resource_mut::<Collisions>().forget();
    look_around(world);
}
// ANCHOR_END: jump

/// A ship that moves itself, and perhaps others with it.
type Lead = (With<Ship>, Without<FliesWith>, Without<AttachedTo>);

// ANCHOR: travel
/// The way from one date to another.
struct Leap {
    /// The old one and the new one.
    dates: [f64; 2],
    /// The time between them.
    seconds: f64,
    moves: Moves,
}

impl Leap {
    /// Moves a ship and everybody who is docked to it, as one body. Returns `None` if
    /// they shall disappear. C++: `Vessel::Timejump`.
    // DIVERGES: the original asks for the orbit of the first ship. Here it is that of the
    // common center, on which they really fly.
    fn travel(&self, world: &mut World, lead: Entity) -> Option<()> {
        let Some(&center) = world.get::<Orbits>(lead) else {
            return Some(());
        };
        let body = world.entity(center.0);
        let parts = body.get_components::<(&Mass, &Radius, &Rotation)>();
        let Ok((&Mass(mass), &Radius(radius), &Rotation(spin))) = parts else {
            return Some(());
        };
        let ships = frames(world, lead);
        if world.get::<Landed>(lead).is_some() {
            for (ship, _) in ships {
                self.stand(world, ship);
            }
            return Some(());
        }
        let whole = (ships.len() > 1).then(|| whole(world, &ships));
        let &Course(state) = world.get(lead)?;
        let attitude = world.get::<Attitude>(lead).copied();
        let first = (state, attitude.map_or_else(default, |turning| turning.0));
        let (state, turning) = match &whole {
            Some(whole) => whole.from_first(first),
            None => first,
        };
        let orbit = Orbit::from_state(state, GRAVITATIONAL_CONSTANT * mass);
        let way = if orbit.periapsis_distance() > radius {
            self.moves.orbiting
        } else {
            self.moves.falling
        };
        let motion = match way {
            Way::Orbit => (orbit.state_at(self.seconds), turning),
            Way::Space => (state, turning),
            Way::Ground => {
                let [before, after] = self.dates.map(|date| spin.attitude_at(date));
                let turn = after * before.inverse();
                let turning = Turning {
                    attitude: turn * turning.attitude,
                    ..turning
                };
                (turn * state, turning)
            }
            Way::Vanish => return None,
        };
        if let Some(whole) = whole {
            place(world, &ships, center, |frame| whole.ship(motion, frame));
            return Some(());
        }
        let (state, turned) = motion;
        let body = StateVector::from(*world.get::<State>(center.0)?);
        let mut ship = world.entity_mut(lead);
        ship.insert((Course(state), State::from(body + state)));
        if attitude.is_some() {
            ship.insert(Attitude(turned));
        }
        Some(())
    }

    /// Turns a ship on the ground with its planet.
    fn stand(&self, world: &mut World, ship: Entity) {
        let standing = world.get::<Landed>(ship).and_then(|landed| {
            let body = world.entity(world.get::<Orbits>(ship)?.0);
            let course = landed.state_at(&body.get::<Rotation>()?.0, self.dates[1]);
            let state = State::from(StateVector::from(*body.get::<State>()?) + course);
            Some((Course(course), state))
        });
        let Some(standing) = standing else { return };
        world.entity_mut(ship).insert(standing);
        let attitude = world.get::<Standing>(ship).map(|standing| standing.0);
        point(
            world,
            ship,
            Pointing {
                attitude,
                ..default()
            },
        );
    }
}
// ANCHOR_END: travel

#[cfg(test)]
mod tests {
    use orbiter_core::glam::{DQuat, DVec3};
    use orbiter_golden::assert_near;

    use super::*;
    use crate::advance;
    use crate::composites::tests::pair;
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

    /// A ship that looks to the side, at the first place of a new world.
    fn looking(state: StateVector) -> (App, Entity, Entity) {
        let (mut app, [_, planet, _]) = world();
        let ship = launch(app.world_mut(), "GL-01", planet, state).expect("a planet");
        let spin = &mut app
            .world_mut()
            .get_mut::<Rotation>(planet)
            .expect("a planet")
            .0;
        spin.period = 86_400.0;
        let attitude = Pointing {
            attitude: Some(DQuat::from_rotation_y(0.3)),
            spin: DVec3::Z * 0.01,
        };
        point(app.world_mut(), ship, attitude);
        (app, planet, ship)
    }

    fn jumped(state: StateVector, moves: Moves) -> Option<(StateVector, Turning)> {
        let (mut app, planet, ship) = looking(state);
        let date = app.world().resource::<Clock>().date();
        jump(app.world_mut(), date + 0.25, moves);
        let turning = app.world().get::<Attitude>(ship)?.0;
        Some((seen(&app, ship, planet), turning))
    }

    #[test]
    fn a_ship_in_orbit_has_three_ways() {
        let start = circle(MU, 3e7);
        let period = std::f64::consts::TAU * (3e7_f64.powi(3) / MU).sqrt();
        let way = |orbiting| {
            let moves = Moves {
                orbiting,
                ..default()
            };
            jumped(start, moves).expect("a ship")
        };
        let angle = |state: StateVector| state.position.angle_between(start.position);

        let (state, turning) = way(Way::Orbit);
        let round = (0.25 * 86_400.0 / period).fract() * 360.0;
        let round = round.min(360.0 - round);
        assert!((angle(state).to_degrees() - round).abs() < 1e-6);
        // Along its orbit a ship looks at the same stars as before.
        assert_eq!(turning.attitude, DQuat::from_rotation_y(0.3));

        let (state, _) = way(Way::Space);
        assert_near(state.position, start.position.into(), 1e-12);

        let (state, turning) = way(Way::Ground);
        assert!((angle(state).to_degrees() - 90.0).abs() < 1e-6);
        // Its nose has turned with the ground.
        let nose = turning.attitude * DVec3::Z;
        let old = DQuat::from_rotation_y(0.3) * DVec3::Z;
        assert!((nose.angle_between(old).to_degrees() - 90.0).abs() < 1e-6);
        assert_eq!(turning.spin, DVec3::Z * 0.01);
    }

    #[test]
    fn a_falling_ship_can_disappear() {
        let falling = StateVector {
            position: DVec3::X * 3e6,
            velocity: DVec3::Z * 100.0,
        };
        let vanish = Moves {
            falling: Way::Vanish,
            ..default()
        };
        assert!(jumped(falling, vanish).is_none());
        // A ship in orbit stays.
        assert!(jumped(circle(MU, 3e7), vanish).is_some());
    }

    #[test]
    fn docked_ships_stay_together() {
        let (mut app, _, ships) = pair(DVec3::ZERO);
        let distance = |app: &App| {
            let [one, other] = ships
                .map(|ship| app.world().get::<State>(ship).expect("a ship").position);
            one.distance(other)
        };
        let before = distance(&app);
        let date = app.world().resource::<Clock>().date();
        jump(app.world_mut(), date + 0.3, Moves::default());
        assert!((distance(&app) - before).abs() < 1e-3);
    }
}
