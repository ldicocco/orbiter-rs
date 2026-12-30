//! Flights that are computed in advance, through the world as it will be.
//!
//! Port of: Src/Orbiter/MfdTransfer.cpp, Src/Orbiter/Psys.cpp
//!
//! `Psys.cpp` has the attraction of all bodies except one (`GaccAt`).

use bevy::prelude::*;
use orbiter_core::almanac::Curves;
use orbiter_core::flight::Field;
use orbiter_core::forecast::{Forecast, Visit};
use orbiter_core::gravity::StateVector;

use crate::celestials::{Radius, Sky};
use crate::ships::attractor;

// ANCHOR: prediction
/// A ship that nobody flies: where it will be, among the real bodies.
#[derive(Clone, Debug)]
pub struct Prediction {
    /// Everything that pulls, in the order in which the forecast has it.
    bodies: Vec<Entity>,
    /// The curves on which they move. The flight has others, for another time.
    curves: Curves,
    forecast: Forecast,
}

impl Prediction {
    /// Begins at a date with a motion as seen from a body. A body `without` which the world
    /// is to be computed does not pull: a flight that begins in the middle of the Earth
    /// would not get far.
    pub fn new(
        world: &World,
        (center, motion): (Entity, StateVector),
        date: f64,
        without: Option<Entity>,
    ) -> Option<Self> {
        let sky = world.get_resource::<Sky>()?;
        let mut curves = sky.curves();
        let states: Vec<_> = sky.on(&mut curves, date).collect();
        let (_, origin) = states.iter().find(|(body, _)| *body == center)?;
        let ship = StateVector::from(*origin) + motion;
        let pulling = states.iter().filter(|(body, _)| Some(*body) != without);
        let (bodies, attractors) = pulling
            .filter_map(|&(body, state)| {
                Some((body, attractor(world, body, state.into())?))
            })
            .unzip();
        let field = Field {
            date,
            step: 0.0,
            bodies: attractors,
        };
        let forecast = Forecast::new(ship, field)?;
        Some(Self {
            bodies,
            curves,
            forecast,
        })
    }

    /// The date that the prediction has reached.
    pub fn date(&self) -> f64 {
        self.forecast.date()
    }

    /// The motion of the ship then, as seen from a body.
    pub fn seen_from(&self, body: Entity) -> Option<StateVector> {
        Some(self.forecast.seen_from(self.index(body)?))
    }

    /// Goes on for so long that the velocity changes by about `change` m/s.
    pub fn go_on(&mut self, world: &World, change: f64) {
        let sky = states(world, &mut self.curves, &self.bodies);
        self.forecast.go_on(change, sky);
    }

    /// Goes on until a date, in steps that change the velocity by `change` m/s or less.
    pub fn go_to(&mut self, world: &World, end: f64, change: f64) {
        let sky = states(world, &mut self.curves, &self.bodies);
        self.forecast.go_to(end, change, sky);
    }

    /// Goes on until the ship has passed a body, or until the date `end`.
    pub fn visit(&mut self, world: &World, body: Entity, end: f64) -> Option<Visit> {
        let index = self.index(body)?;
        let Radius(radius) = world.get(body)?;
        let sky = states(world, &mut self.curves, &self.bodies);
        Some(self.forecast.visit((index, *radius), end, sky))
    }

    fn index(&self, body: Entity) -> Option<usize> {
        self.bodies.iter().position(|other| *other == body)
    }
}

/// Where these bodies are at a date.
fn states(
    world: &World,
    curves: &mut Curves,
    bodies: &[Entity],
) -> impl FnMut(f64) -> Vec<StateVector> {
    let sky = world.resource::<Sky>();
    |date| {
        let states = sky.on(curves, date);
        let states = states.filter(|(body, _)| bodies.contains(body));
        states.map(|(_, state)| state.into()).collect()
    }
}
// ANCHOR_END: prediction

#[cfg(test)]
mod tests {
    use orbiter_core::constants::DAY;
    use orbiter_core::glam::DVec3;

    use super::*;
    use crate::advance;
    use crate::displays::Cockpit;
    use crate::ships::tests::{MU, circle, world};
    use crate::ships::{Course, launch};

    // ANCHOR: test_same
    #[test]
    fn a_ship_flies_where_the_prediction_has_been() {
        let (mut app, [_, planet, moon]) = world();
        let mut motion = circle(MU, 7e6);
        motion.velocity *= 1.41;
        let ship = launch(app.world_mut(), "Ship", planet, motion).unwrap();
        let start = app.world().resource::<crate::Clock>().date();

        let world = app.world();
        let mut prediction =
            Prediction::new(world, (planet, motion), start, None).unwrap();
        while prediction.date() < start + 2.0 {
            prediction.go_on(world, 10.0);
        }
        let seconds = (prediction.date() - start) * DAY;
        let steps = (seconds / 10.0).ceil();
        for _ in 0..steps as u32 {
            advance(app.world_mut(), seconds / steps);
        }

        let world = app.world();
        let cockpit = Cockpit { world, ship };
        for body in [planet, moon] {
            let expected = prediction.seen_from(body).unwrap().position;
            let error = cockpit.motion(ship, body).unwrap().position - expected;
            assert!(error.length() < 50.0, "{}", error.length());
            assert!(expected.length() > 1e8);
        }
        assert!(world.get::<Course>(ship).is_some());
    }
    // ANCHOR_END: test_same

    #[test]
    fn a_body_can_be_left_out() {
        let (app, [star, planet, _]) = world();
        let world = app.world();
        let date = world.resource::<crate::Clock>().date();
        // In the middle of the planet, and a little faster than it.
        let mut motion = Prediction::new(
            world,
            (planet, StateVector::default()),
            date,
            Some(planet),
        );
        assert!(motion.as_ref().unwrap().seen_from(planet).is_none());
        let motion = motion.as_mut().unwrap();
        for _ in 0..50 {
            motion.go_on(world, 10.0);
        }
        let place = motion.seen_from(star).unwrap().position;
        assert!((place.length() / 1.5e11 - 1.0).abs() < 1e-2, "{place}");
        assert_ne!(place, DVec3::ZERO);
    }
}
