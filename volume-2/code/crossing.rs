//! The way from one planet to another, for Chapter 18: the search for a window, and the
//! corrections on the way.

use std::ops::Range;

use bevy::prelude::*;
use orbiter_core::constants::DAY;
use orbiter_core::forecast::aim;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::lambert::Passage;
use orbiter_core::maneuvers::Escape;
use orbiter_sim::celestials::Sky;
use orbiter_sim::predictions::Prediction;

use crate::voyage::Voyage;

// ANCHOR: route
/// A planet, and the circle around it where a flight begins or ends.
#[derive(Clone, Copy, Debug)]
pub struct Harbor {
    /// The planet.
    pub body: Entity,
    /// Its gravitational parameter, in m³/s².
    pub mu: f64,
    /// The radius of the circle, in meters.
    pub radius: f64,
}

/// Two planets around the Sun.
pub struct Route<'a> {
    /// Where all bodies are.
    pub sky: &'a Sky,
    /// The Sun.
    pub sun: Entity,
    /// Its gravitational parameter, in m³/s².
    pub mu: f64,
    /// Where the flight begins and where it ends.
    pub harbors: [Harbor; 2],
}

/// A flight that is possible, and its price.
#[derive(Clone, Copy, Debug)]
pub struct Offer {
    /// The dates of the start and of the arrival.
    pub dates: [f64; 2],
    /// The velocities relative to both planets, far away from them, in m/s.
    pub excess: [DVec3; 2],
    /// The burns, in m/s: from the circle at home, and into the circle at the goal.
    pub burns: [f64; 2],
}
// ANCHOR_END: route

impl<'a> Route<'a> {
    /// The way from a circle at home to a circle at the goal, with these altitudes in
    /// meters.
    pub fn new(voyage: &'a Voyage, altitudes: [f64; 2]) -> Option<Self> {
        let cockpit = voyage.flight.cockpit();
        let sun = voyage.flight.body("Sun")?;
        let harbor = |body, altitude: f64| {
            Some(Harbor {
                body,
                mu: cockpit.mu(body)?,
                radius: cockpit.radius(body)? + altitude,
            })
        };
        let [low, high] = altitudes;
        Some(Self {
            sky: cockpit.world.get_resource()?,
            sun,
            mu: cockpit.mu(sun)?,
            harbors: [harbor(voyage.home, low)?, harbor(voyage.goal, high)?],
        })
    }
}

// ANCHOR: offer
impl Route<'_> {
    /// The motion of both planets around the Sun at a date.
    pub fn planets(&self, date: f64) -> [StateVector; 2] {
        let states: Vec<_> = self.sky.at(date).collect();
        let state = |body| {
            let found = states.iter().find(|(other, _)| *other == body);
            StateVector::from(found.expect("a body of this sky").1)
        };
        self.harbors
            .map(|harbor| state(harbor.body) - state(self.sun))
    }

    /// The flight with these dates. The planets are points without attraction.
    pub fn offer(&self, starts: At, arrives: At) -> Option<Offer> {
        let [(start, [home, _]), (arrival, [_, goal])] = [starts, arrives];
        let places = [home.position, goal.position];
        // Everything flies around the Sun in the same sense.
        let normal = home.angular_momentum();
        let time = (arrival - start) * DAY;
        let passage = Passage::new(self.mu, places, time, normal)?;
        let excess = [
            passage.departure - home.velocity,
            passage.arrival - goal.velocity,
        ];
        let burns = [0, 1].map(|end| {
            let Harbor { mu, radius, .. } = self.harbors[end];
            Escape::new(mu, radius, excess[end].length()).burn
        });
        Some(Offer {
            dates: [start, arrival],
            excess,
            burns,
        })
    }
}

/// A date, and the motion of both planets then.
pub type At = (f64, [StateVector; 2]);
// ANCHOR_END: offer

// ANCHOR: cheapest
impl Route<'_> {
    /// Both planets on some days, one after the other.
    pub fn days(&self, range: Range<f64>, step: f64) -> Vec<At> {
        let dates = (0..).map(|count| range.start + f64::from(count) * step);
        let dates = dates.take_while(|date| range.contains(date));
        dates.map(|date| (date, self.planets(date))).collect()
    }

    /// The offer with the lowest price among all that start within some days.
    pub fn cheapest(
        &self,
        starts: Range<f64>,
        price: impl Fn(&Offer) -> f64,
    ) -> Option<Offer> {
        const TIME: Range<f64> = 100.0..450.0;
        let arrivals = starts.start + TIME.start..starts.end + TIME.end;
        let [starts, arrivals] = [starts, arrivals].map(|days| self.days(days, 4.0));
        let pairs = starts.iter().flat_map(|start| {
            let arrivals = arrivals.iter();
            let in_time = arrivals.filter(|end| TIME.contains(&(end.0 - start.0)));
            in_time.map(move |end| (*start, *end))
        });
        let offers = pairs.filter_map(|(start, end)| self.offer(start, end));
        let mut best = offers.min_by(|a, b| price(a).total_cmp(&price(b)))?;

        // From there, go to a better neighbor as long as there is one, in shorter and
        // shorter steps. The valleys are narrow and lie across the map, so look two
        // steps around.
        let mut step = 2.0;
        while step > 0.01 {
            let [start, end] = best.dates;
            let sides = [-2.0, -1.0, 0.0, 1.0, 2.0].map(|steps| steps * step);
            let starts = sides.map(|days| self.at(start + days));
            let ends = sides.map(|days| self.at(end + days));
            let pairs = starts
                .iter()
                .flat_map(|a| ends.iter().map(move |b| (*a, *b)));
            let offers = pairs.filter_map(|(start, end)| self.offer(start, end));
            let near = offers.min_by(|a, b| price(a).total_cmp(&price(b)))?;
            if price(&near) < price(&best) {
                best = near;
            } else {
                step /= 2.0;
            }
        }
        Some(best)
    }

    fn at(&self, date: f64) -> At {
        (date, self.planets(date))
    }
}
// ANCHOR_END: cheapest

// ANCHOR: beside
impl Route<'_> {
    /// Where the ship has to be at the arrival, as seen from the Sun: not at the goal, but
    /// beside it. If the goal did not pull, the ship would pass at this distance. The pull
    /// bends its way down to the circle.
    pub fn beside(&self, offer: &Offer) -> DVec3 {
        let [_, goal] = self.planets(offer.dates[1]);
        let Harbor { mu, radius, .. } = self.harbors[1];
        let [_, excess] = offer.excess;
        // At the lowest point, the distance times the speed is the same as far away.
        let speed = excess.length().hypot((2.0 * mu / radius).sqrt());
        let distance = radius * speed / excess.length();
        // On this side the ship goes around the planet in the sense of all planets.
        goal.position + distance * DVec3::Y.cross(excess).normalize()
    }
}
// ANCHOR_END: beside

// ANCHOR: steer
/// The push that leads a ship to a place at a date, both as seen from the Sun. The pull of
/// its goal does not count here.
pub fn steer(voyage: &Voyage, sun: Entity, date: f64, place: DVec3) -> Option<DVec3> {
    let world = voyage.flight.app.world();
    let (motion, orbit) = voyage.around(sun);
    let time = (date - voyage.date()) * DAY;
    let normal = motion.angular_momentum();
    let mut target = place;
    for _ in 0..10 {
        let ends = [motion.position, target];
        let velocity = Passage::new(orbit.mu, ends, time, normal)?.departure;
        // This is right if only the Sun pulls. The forecast knows all the others.
        let start = (sun, StateVector { velocity, ..motion });
        let without = Some(voyage.goal);
        let mut ship = Prediction::new(world, start, voyage.date(), without)?;
        ship.go_to(world, date, 40.0);
        let miss = place - ship.seen_from(sun)?.position;
        if miss.length() < 1e3 {
            return Some(velocity - motion.velocity);
        }
        // If it passes on the left, the next trial aims farther to the right.
        target += miss;
    }
    None
}
// ANCHOR_END: steer

// ANCHOR: trim
/// The last push, from one side, so that the ship passes its goal in the distance `radius`
/// from the center. Now the pull of the goal counts.
pub fn trim(voyage: &Voyage, offer: &Offer, radius: f64) -> Option<DVec3> {
    let (motion, _) = voyage.around(voyage.goal);
    let side = DVec3::Y.cross(motion.velocity).normalize();
    let world = voyage.flight.app.world();
    let push = aim(0.0, 0.1, 100.0, |push| {
        let velocity = motion.velocity + push * side;
        let start = (voyage.goal, StateVector { velocity, ..motion });
        let ship = Prediction::new(world, start, voyage.date(), None);
        let end = offer.dates[1] + 5.0;
        let visit = ship.and_then(|mut ship| ship.visit(world, voyage.goal, end));
        visit.map_or(f64::NAN, |visit| visit.miss(radius, DVec3::Y))
    })?;
    Some(push * side)
}
// ANCHOR_END: trim

#[cfg(test)]
mod tests {
    use orbiter_core::dates::Date;
    use orbiter_core::files::Installation;

    use super::*;
    use crate::voyage::TO_MARS;

    // ANCHOR: test_nasa
    /// From NASA's "Interplanetary Mission Design Handbook: Earth-to-Mars Mission
    /// Opportunities 2026 to 2045" (NASA/TM-2010-216764): start, arrival, the square of the
    /// speed that remains behind the Earth in km²/s², and the speed before Mars in km/s.
    const TABLE: [([i32; 3], [i32; 3], f64, f64); 27] = [
        ([2026, 11, 14], [2027, 8, 9], 11.11, 2.915),
        ([2026, 10, 31], [2027, 8, 19], 9.144, 2.729),
        ([2026, 11, 6], [2027, 9, 8], 9.646, 2.565),
        ([2028, 12, 10], [2029, 7, 20], 9.048, 4.892),
        ([2028, 12, 2], [2029, 10, 16], 8.928, 3.261),
        ([2029, 1, 17], [2029, 9, 2], 24.12, 3.593),
        ([2028, 11, 20], [2029, 9, 18], 9.315, 2.966),
        ([2031, 1, 28], [2031, 8, 6], 9.00, 5.541),
        ([2031, 2, 23], [2032, 1, 9], 8.237, 5.53),
        ([2031, 3, 1], [2031, 9, 27], 17.89, 3.777),
        ([2030, 12, 13], [2031, 9, 25], 12.48, 3.445),
        ([2033, 4, 6], [2033, 10, 1], 8.412, 3.956),
        ([2033, 4, 28], [2034, 1, 27], 7.781, 4.377),
        ([2033, 4, 20], [2033, 11, 6], 9.266, 3.311),
        ([2033, 1, 26], [2033, 10, 17], 17.78, 3.831),
        ([2041, 10, 31], [2042, 6, 20], 14.86, 4.016),
        ([2041, 10, 19], [2042, 8, 31], 9.818, 2.49),
        ([2041, 11, 12], [2042, 8, 31], 15.84, 2.489),
        ([2041, 10, 21], [2042, 9, 4], 9.819, 2.483),
        ([2043, 11, 23], [2044, 7, 20], 9.032, 4.263),
        ([2043, 11, 15], [2044, 9, 16], 8.969, 2.793),
        ([2043, 12, 31], [2044, 8, 29], 22.88, 3.386),
        ([2043, 11, 13], [2044, 9, 14], 9.006, 2.793),
        ([2046, 1, 8], [2046, 7, 27], 9.061, 5.512),
        ([2046, 1, 22], [2046, 12, 18], 8.587, 5.119),
        ([2046, 2, 11], [2046, 9, 17], 20.71, 3.767),
        ([2045, 12, 3], [2046, 9, 21], 10.84, 3.256),
    ];

    #[test]
    #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
    fn the_flights_of_nasas_handbook_cost_the_same() {
        let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
        let orbiter = Installation::new(data);
        let voyage = Voyage::begin(&orbiter, TO_MARS, ["Earth", "Mars"]).unwrap();
        let route = Route::new(&voyage, [400e3, 300e3]).unwrap();
        let cockpit = voyage.flight.cockpit();
        let moon = voyage.flight.body("Moon").unwrap();
        let pair = [voyage.home, moon].map(|body| (body, cockpit.mu(body).unwrap()));
        // For NASA the flight begins at the common center of mass of the Earth and the
        // Moon. The Earth goes around it with 12 m/s.
        let center = |date: f64| {
            let states: Vec<_> = route.sky.at(date).collect();
            let state = |body| {
                let mut states = states.iter();
                StateVector::from(states.find(|(other, _)| *other == body).unwrap().1)
            };
            let sum: f64 = pair.iter().map(|(_, mu)| mu).sum();
            let [earth, moon] = pair.map(|(body, mu)| state(body) * (mu / sum));
            earth + moon - state(route.sun)
        };
        for (start, arrival, energy, speed) in TABLE {
            let [start, arrival] = [start, arrival]
                .map(|[year, month, day]| Date::new(year, month, day).mjd());
            let [_, mars] = route.planets(start);
            let start = (start, [center(start), mars]);
            let offer = route.offer(start, route.at(arrival)).unwrap();
            let [leave, arrive] = offer.excess.map(|excess| excess.length() / 1e3);
            assert!((leave.powi(2) - energy).abs() < 0.025, "{leave} {energy}");
            assert!((arrive - speed).abs() < 0.003, "{arrive} {speed}");
        }
    }
    // ANCHOR_END: test_nasa
}
