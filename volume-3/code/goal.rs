//! A landing pad on the Moon and the plans that lead to it, for Chapter 17: when the Sun
//! rises there, when the way to the Moon is open, and the orbit that leads over the pad.

use std::f64::consts::{PI, TAU};

use bevy::prelude::*;
use orbiter_core::constants::DAY;
use orbiter_core::forecast::Visit;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DMat2, DQuat, DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_sim::air::Terrain;
use orbiter_sim::bases::SurfaceBase;
use orbiter_sim::celestials::{Rotation, Sky};
use orbiter_sim::displays::Cockpit;
use volume_2::flight as pilot;
use volume_2::voyage::Voyage;

use crate::flight::{Failure, Flight};

/// The altitude of the orbit around the Moon, in meters.
pub const LUNAR: f64 = 100e3;

/// The days from the start to the Moon, for the first plan.
const DAYS: f64 = 2.95;

// ANCHOR: goal
/// A landing pad on the Moon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goal {
    /// The Earth.
    pub earth: Entity,
    /// The Moon.
    pub moon: Entity,
    /// The pad, on the axes of the Moon.
    pub pad: Place,
}

impl Goal {
    /// Looks for a pad of a base in the world of a ship.
    pub fn find(cockpit: Cockpit, base: &str, number: usize) -> Result<Self, Failure> {
        let Cockpit { world, .. } = cockpit;
        let [earth, moon] =
            ["Earth", "Moon"].map(|name| body(cockpit, name).ok_or(name));
        let [earth, moon] = [earth?, moon?];
        let radius = cockpit.radius(moon).ok_or("a radius")?;
        let mut bases = world.iter_entities().filter_map(|thing| {
            let place = thing.get::<SurfaceBase>()?;
            (place.body == moon && place.base.name == base).then_some(&place.base)
        });
        let base = bases.next().ok_or("the base")?;
        let [longitude, latitude] = base.berth(number, radius).map(f64::to_radians);
        let globe = Place {
            longitude,
            latitude,
            radius,
        };
        let relief = world.get::<Terrain>(moon);
        let height = relief.map_or(0.0, |Terrain(relief)| relief.height(globe));
        let pad = Place {
            radius: radius + height,
            ..globe
        };
        Ok(Self { earth, moon, pad })
    }

    /// The direction from the center of the Moon to the pad at a date.
    pub fn direction(&self, world: &World, date: f64) -> DVec3 {
        (axes(world, self.moon, date) * DVec3::from(self.pad)).normalize()
    }

    /// The Moon at a date, as seen from the Earth.
    pub fn moon_at(&self, world: &World, date: f64) -> StateVector {
        state(world, self.moon, date) - state(world, self.earth, date)
    }

    /// How high the Sun stands above the pad, in degrees.
    pub fn sun(&self, world: &World, date: f64) -> f64 {
        // The Sun is almost at the origin.
        let sun = -state(world, self.moon, date).position.normalize();
        sun.dot(self.direction(world, date)).asin().to_degrees()
    }

    /// The first date on which the Sun has climbed to a height, in degrees.
    pub fn morning(&self, world: &World, after: f64, height: f64) -> Option<f64> {
        crossings(after, 30.0, 0.5, |date| self.sun(world, date) - height)
            .find(|&date| self.sun(world, date + 1.0) > height)
    }
}
// ANCHOR_END: goal

/// The axes of a body at a date, in those of the solar system.
fn axes(world: &World, body: Entity, date: f64) -> DQuat {
    let Rotation(spin) = world.get(body).expect("a body");
    spin.attitude_at(date)
}

/// The state of a body at a date.
fn state(world: &World, body: Entity, date: f64) -> StateVector {
    let mut states = world.resource::<Sky>().at(date);
    let found = states.find(|(other, _)| *other == body);
    found.expect("a body").1.into()
}

/// The dates in a span of days at which a function goes through zero. Both numbers are in
/// days, and between two zeros there must be a step.
fn crossings(
    first: f64,
    days: f64,
    step: f64,
    height: impl Fn(f64) -> f64,
) -> impl Iterator<Item = f64> {
    let steps = (days / step).ceil() as u32;
    (0..steps).filter_map(move |number| {
        let start = first + f64::from(number) * step;
        let is_above = height(start) > 0.0;
        if (height(start + step) > 0.0) == is_above {
            return None;
        }
        let ends = (0..30).fold([start, start + step], |[low, high], _| {
            let middle = (low + high) / 2.0;
            if (height(middle) > 0.0) == is_above {
                [middle, high]
            } else {
                [low, middle]
            }
        });
        Some(ends[1])
    })
}

/// The body with this name.
pub fn body(cockpit: Cockpit, name: &str) -> Option<Entity> {
    let mut bodies = cockpit.bodies().into_iter();
    bodies.find(|body| cockpit.name(*body) == name)
}

impl Goal {
    /// The way to the Moon, for the program of Volume 2.
    pub fn voyage(&self, Flight { app, ship }: Flight) -> Voyage {
        Voyage {
            flight: pilot::Flight {
                app,
                ship,
                station: ship,
            },
            home: self.earth,
            goal: self.moon,
            altitude: LUNAR,
            is_ahead: true,
        }
    }

    // ANCHOR: windows
    /// The axis around which a ship flies, as the turning Earth saw it at the start.
    pub fn plane(&self, flight: &Flight, start: f64) -> DVec3 {
        let (motion, _) = flight.motion();
        let axes = axes(flight.app.world(), self.earth, start);
        axes.inverse() * motion.angular_momentum().normalize()
    }

    /// The dates within a day at which a flight with this plane has to start, so that the
    /// Moon will be in its plane when the ship arrives.
    pub fn windows(
        &self,
        world: &World,
        plane: DVec3,
        first: f64,
    ) -> impl Iterator<Item = f64> {
        crossings(first, 1.0, 1.0 / 48.0, move |start| {
            let moon = self.moon_at(world, start + DAYS).position;
            (axes(world, self.earth, start) * plane).dot(moon)
        })
    }
    // ANCHOR_END: windows

    // ANCHOR: landing
    /// The orbit around the Moon that leads over the pad.
    pub fn landing(&self, voyage: &Voyage, visit: &Visit) -> Landing {
        let orbit = &visit.orbit;
        let radius = voyage.radius(self.moon) + voyage.altitude;
        let rate = (orbit.mu / radius.powi(3)).sqrt();
        // Three points make a plane: the center of the Moon, the pad, and a place from
        // which the ship comes.
        let from = orbit
            .state_at(orbit.time_to_periapsis(0.0) - DAY / 2.0)
            .position;
        let lowest = orbit.state_at_true_anomaly(0.0).position;
        let mut date = visit.date;
        let mut normal = visit.momentum.normalize();
        // The pad turns with the Moon while the ship is on its way to it.
        for _ in 0..5 {
            let pad = self.direction(voyage.flight.app.world(), date);
            let plane = from.cross(pad).normalize();
            normal = plane * plane.dot(visit.momentum).signum();
            let way = normal.dot(lowest.cross(pad)).atan2(lowest.dot(pad));
            // The descent needs more than half a turn.
            let way = way.rem_euclid(TAU);
            let way = if way < 1.3 * PI { way + TAU } else { way };
            date = visit.date + way / rate / DAY;
        }
        Landing { date, normal }
    }
    // ANCHOR_END: landing

    // ANCHOR: aim
    /// The push that leads to this orbit, forward and aside.
    pub fn aim(&self, voyage: &Voyage) -> Option<(DVec3, Landing)> {
        const NUDGE: f64 = 0.1;
        let (motion, _) = voyage.around(self.earth);
        let forward = motion.velocity.normalize();
        let aside = motion.angular_momentum().normalize();
        let radius = voyage.radius(self.moon) + voyage.altitude;
        let push = |DVec2 { x, y }: DVec2| x * forward + y * aside;
        let miss = |change: DVec2| {
            let velocity = motion.velocity + push(change);
            let start = StateVector { velocity, ..motion };
            let [visit, _] = voyage.predict(start, voyage.date());
            let landing = self.landing(voyage, &visit);
            let now = visit.momentum / visit.orbit.speed(radius);
            (now - radius * landing.normal, landing)
        };
        let mut change = DVec2::ZERO;
        for _ in 0..10 {
            let (now, landing) = miss(change);
            if now.length() < 200.0 {
                return Some((push(change), landing));
            }
            // How far a small push in each direction moves the pass.
            let [a, b] = [DVec2::X, DVec2::Y]
                .map(|axis| (miss(change + NUDGE * axis).0 - now) / NUDGE);
            let slopes =
                DMat2::from_cols_array(&[a.dot(a), a.dot(b), a.dot(b), b.dot(b)]);
            change -= slopes.inverse() * DVec2::new(a.dot(now), b.dot(now));
        }
        None
    }
    // ANCHOR_END: aim
}

// ANCHOR: offset
/// How far beside the center of a body a ship would pass if the body did not pull, as an
/// arrow along the axis around which it flies. Unlike the altitude, this changes evenly
/// with every push.
pub fn offset(visit: &Visit) -> DVec3 {
    visit.momentum / visit.orbit.speed(f64::INFINITY)
}
// ANCHOR_END: offset

/// Where and when the ship comes over its pad.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    /// The date.
    pub date: f64,
    /// The axis around which it flies then.
    pub normal: DVec3,
}
