//! Two ships in one orbit that meet.

use bevy::prelude::Entity;
use orbiter_core::composite::Together;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_sim::celestials::{Mass, Orbits};
use orbiter_sim::turning::{Attitude, Rigid};

use crate::flight::{Failure, Flight};

/// A ship in a low orbit, and another one that comes to it.
pub struct Pair {
    /// The world of both.
    pub flight: Flight,
    /// The ships.
    pub ships: [Entity; 2],
}

/// What two ships have together, as seen from their common center.
pub struct Sums {
    /// Where the other ship is, as the first one sees it, in meters.
    pub away: DVec3,
    /// The velocity of the other ship, as the first one sees it, in m/s.
    pub velocity: DVec3,
    /// The spin of both, in rad/s.
    pub spins: [DVec3; 2],
    /// The energy of all motion, in joules.
    pub energy: f64,
}

impl Pair {
    /// Two classes of ships, the way from the first one to the second one, and how it
    /// changes. Both ships fly ahead, along z. Their backs look along y, out of the
    /// plane of the orbit.
    pub fn new(
        orbiter: &Installation,
        [class, other_class]: [&str; 2],
        away: DVec3,
        velocity: DVec3,
    ) -> Result<Self, Failure> {
        let line = |vector: DVec3| format!("{} {} {}", vector.x, vector.y, vector.z);
        let [place, speed] = [DVec3::X * 7e6, DVec3::Z * 7546.0];
        let flight = Flight::begin(
            orbiter,
            &format!(
                "BEGIN_ENVIRONMENT\nSystem Sol\nDate MJD 51544.5\nEND_ENVIRONMENT\n\
                 BEGIN_FOCUS\nShip Own\nEND_FOCUS\nBEGIN_SHIPS\n\
                 Own:{class}\nSTATUS Orbiting Earth\nRPOS {}\nRVEL {}\n\
                 AROT 0 0 0\nEND\n\
                 Other:{other_class}\nSTATUS Orbiting Earth\nRPOS {}\nRVEL {}\n\
                 AROT 0 0 0\nEND\nEND_SHIPS\n",
                line(place),
                line(speed),
                line(place + away),
                line(speed + velocity)
            ),
        )?;
        let cockpit = flight.cockpit();
        let other = cockpit
            .ships()
            .into_iter()
            .find(|&ship| ship != flight.ship);
        let ships = [flight.ship, other.ok_or("another ship")?];
        Ok(Self { flight, ships })
    }

    /// Adds up both ships as they are now.
    pub fn sums(&self) -> Sums {
        let world = self.flight.app.world();
        let cockpit = self.flight.cockpit();
        let center = world.get::<Orbits>(self.ships[0]).expect("a planet").0;
        let motions = self.ships.map(|ship| {
            let &Mass(mass) = world.get(ship).expect("a mass");
            let &Rigid(body) = world.get(ship).expect("a body");
            let &Attitude(turning) = world.get(ship).expect("an attitude");
            let state = cockpit.motion(ship, center).expect("a place");
            (mass, body, state, turning)
        });
        let common = Together::new(&motions).center.velocity;
        let energies = motions.iter().map(|(mass, body, state, turning)| {
            let turn = (body.inertia * turning.spin).dot(turning.spin);
            mass * ((state.velocity - common).length_squared() + turn) / 2.0
        });
        let [one, other] = [&motions[0], &motions[1]].map(|(.., state, _)| *state);
        let away = other - one;
        Sums {
            away: away.position,
            velocity: away.velocity,
            spins: [&motions[0], &motions[1]].map(|(.., turning)| turning.spin),
            energy: energies.sum(),
        }
    }
}
