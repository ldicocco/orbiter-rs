//! Ships that stand on the ground, and turn with it.
//!
//! Port of: Src/Orbiter/Vessel.cpp
//!
//! Wheels and springs are the business of [`feet`](crate::feet).

use bevy::prelude::*;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::scenario::Spot;
use orbiter_core::system::Spin;

use crate::celestials::{Orbits, Rotation};
use crate::ships::{Course, Gravity, Ship, launch};
use crate::{Clock, NextState, SimStep, State, StepPhase};

// ANCHOR: landed
/// A ship that stands on the body that it [`Orbits`]. C++: `FLIGHTSTATUS_LANDED`.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(Ship)]
pub struct Landed {
    /// The place, as a scenario describes it.
    pub spot: Spot,
    /// The place of its center in the axes of the body, which turn with it.
    pub(crate) place: DVec3,
    /// The distance of the ground from the center of the body.
    pub(crate) ground: f64,
}

impl Landed {
    /// A ship that stands at a longitude and a latitude, in degrees, where the ground has
    /// this distance from the center of the body.
    pub fn new(spot: Spot, [longitude, latitude]: [f64; 2], radius: f64) -> Self {
        let place = Place {
            longitude: longitude.to_radians(),
            latitude: latitude.to_radians(),
            radius: radius + spot.altitude.unwrap_or(0.0),
        };
        Self {
            place: place.into(),
            ground: radius,
            spot,
        }
    }

    /// A ship that comes down at a date, with a state as seen from the body.
    pub fn touching(ship: StateVector, spin: &Spin, radius: f64, date: f64) -> Self {
        let to_ground = spin.attitude_at(date).inverse();
        let place = Place::from(to_ground * ship.position);
        let speed = to_ground * ship.velocity - spin.velocity_of_ground(place.into());
        let speed = place.horizon().direction_from_parent(speed);
        let position = [place.longitude, place.latitude].map(f64::to_degrees);
        let spot = Spot {
            position: Some(position),
            // The nose stays where the ship was flying. East is x, and north is z.
            heading: Some(speed.x.atan2(speed.z).to_degrees().rem_euclid(360.0)),
            ..default()
        };
        Self::new(spot, position, radius)
    }

    /// The state at a date, as seen from the center of the body.
    pub fn state_at(&self, spin: &Spin, date: f64) -> StateVector {
        let attitude = spin.attitude_at(date);
        StateVector {
            position: attitude * self.place,
            velocity: attitude * spin.velocity_of_ground(self.place),
        }
    }
}
// ANCHOR_END: landed

impl Landed {
    /// A ship at a place that is fixed to the axes of the body, on the ground or above
    /// it.
    // New: a ship can hang on another one that stands.
    pub(crate) fn held(place: DVec3, ground: f64) -> Self {
        let above = Place::from(place);
        let position = [above.longitude, above.latitude].map(f64::to_degrees);
        let spot = Spot {
            position: Some(position),
            altitude: Some(above.radius - ground),
            ..default()
        };
        // Built from the angles and not from `place`, it is the same to the last bit
        // after it has been saved and loaded.
        Self::new(spot, position, ground)
    }

    /// The place of another ship that is so far away from this one, in the axes of the
    /// body.
    pub(crate) fn beside(&self, away: DVec3) -> Self {
        Self::held(self.place + away, self.ground)
    }
}

// ANCHOR: land
/// Puts a new ship onto the ground of a body. Returns `None` if there is no such body.
pub fn land(
    world: &mut World,
    name: impl Into<Name>,
    body: Entity,
    landed: Landed,
) -> Option<Entity> {
    let date = world.resource::<Clock>().date();
    let state = landed.state_at(&world.get::<Rotation>(body)?.0, date);
    let ship = launch(world, name, body, state)?;
    world.entity_mut(ship).insert(landed);
    Some(ship)
}

/// Puts a ship that exists already onto the ground of a body.
pub(crate) fn land_at(
    world: &mut World,
    ship: Entity,
    body: Entity,
    landed: Landed,
) -> Option<()> {
    let date = world.resource::<Clock>().date();
    let course = landed.state_at(&world.get::<Rotation>(body)?.0, date);
    let state = State::from(StateVector::from(*world.get::<State>(body)?) + course);
    let place = (Orbits(body), Course(course), state, landed);
    world.entity_mut(ship).insert(place);
    Some(())
}
// ANCHOR_END: land

// ANCHOR: stand
/// Turns all ships on the ground to the end of the step.
fn stand(
    clock: Res<Clock>,
    gravity: Res<Gravity>,
    bodies: Query<&Rotation>,
    mut ships: Query<(&Landed, &Orbits, &mut Course, &mut NextState), With<Ship>>,
) {
    for (landed, orbits, mut course, mut next) in &mut ships {
        let Some(center) = gravity.next_state(orbits.0) else {
            continue;
        };
        if let Ok(Rotation(spin)) = bodies.get(orbits.0) {
            course.0 = landed.state_at(spin, clock.next_date());
            next.0 = (center + course.0).into();
        }
    }
}
// ANCHOR_END: stand

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(SimStep, stand.in_set(StepPhase::Vessels));
}

#[cfg(test)]
mod tests {
    use orbiter_core::constants::MJD_J2000;
    use orbiter_golden::assert_near;

    use super::*;
    use crate::advance;
    use crate::ships::tests::{seen, world};

    /// A planet that turns in an hour, and a ship above it.
    fn fall(height: f64) -> (App, Entity, Entity) {
        let (mut app, [_, planet, _]) = world();
        let mut spin = app.world_mut().get_mut::<Rotation>(planet).expect("a body");
        spin.0.period = 3600.0;
        spin.0.obliquity = 0.4;
        let start = StateVector {
            position: DVec3::new(1e6 + height, 0.0, 0.0),
            velocity: DVec3::ZERO,
        };
        let ship = launch(app.world_mut(), "GL-01", planet, start).expect("a planet");
        (app, planet, ship)
    }

    // ANCHOR: test_down
    #[test]
    fn what_falls_down_stays_there() {
        // The first world is watched in small steps, the second one in a single long one.
        for (step, count) in [(1.0, 1200), (1200.0, 1)] {
            let (mut app, planet, ship) = fall(50e3);
            for _ in 0..count {
                advance(app.world_mut(), step);
            }
            let landed = app.world().get::<Landed>(ship).expect("on the ground");
            assert_eq!(landed.spot.base, None);
            let place = landed.place;
            // It has the speed of the ground, which turns a third of a circle in this
            // time.
            let state = seen(&app, ship, planet);
            assert!((state.position.length() - 1e6).abs() < 1e-3);
            let equator = std::f64::consts::TAU * 1e6 / 3600.0;
            assert!(state.velocity.length() < 1.000_001 * equator);
            let spin = app.world().get::<Rotation>(planet).expect("a body").0;
            let date = app.world().resource::<Clock>().date();
            assert_near(
                state.position,
                (spin.attitude_at(date) * place).into(),
                1e-9,
            );
            // The formula for a free fall from 50 to 0 kilometers gives 16.503 seconds.
            // At this moment the place was under the ship.
            let then = MJD_J2000 + 16.503 / 86_400.0;
            assert_near(spin.attitude_at(then) * place, [1e6, 0.0, 0.0], 1e-5);
        }
    }
    // ANCHOR_END: test_down
}
