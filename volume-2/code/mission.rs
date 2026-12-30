//! Chapter 19: the whole way from a low orbit to a port of the station, flown by a program.

use std::f64::consts::{PI, TAU};
use std::fmt;

use orbiter_core::autopilot::Direction;
use orbiter_core::docking::Capture;
use orbiter_core::engine::gain;
use orbiter_core::files::Installation;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::maneuvers::Hohmann;
use orbiter_core::rendezvous::{Relative, orbit_axes};
use orbiter_core::units::Distance;
use orbiter_sim::docking::{DockingRules, Guide};

use crate::flight::{Failure, Flight};
use crate::pilots::{align, approach, dock, next_node, plan, push, rate, relative};

/// The scenario of the mission.
pub const FROM_LOW_ORBIT: &str = include_str!("scenarios/from-low-orbit.scn");

/// The exhaust of the Delta-glider's engines, in m/s.
const EXHAUST: f64 = 40e3;

/// The seconds in which the ship turns its nose to another direction.
const TURN: f64 = 60.0;

// ANCHOR: event
/// Something that has happened, and what the instruments say then.
#[derive(Clone, Debug)]
pub struct Event {
    /// What it was.
    pub what: &'static str,
    /// The seconds since the beginning.
    pub time: f64,
    /// The ship as the station sees it.
    pub ship: Relative,
    /// The angle between the planes of the two orbits, in radians.
    pub tilt: f64,
    /// What the fuel until then was worth, in m/s.
    pub spent: f64,
}
// ANCHOR_END: event

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let minutes = (self.time / 60.0).round();
        let Relative { position, velocity } = self.ship;
        write!(
            f,
            "{:>2.0}:{:02.0}  {:<14} {:>8} {:>8} {:>7.3}° {:>8.2} {:>7.1}",
            (minutes / 60.0).floor(),
            minutes % 60.0,
            self.what,
            Distance(position.x).to_string(),
            Distance(position.y).to_string(),
            self.tilt.to_degrees(),
            velocity.length(),
            self.spent,
        )
    }
}

/// An arrow that keeps its direction in space, as the station's axes see it after they have
/// turned by an angle.
fn later(arrow: DVec3, angle: f64) -> DVec3 {
    let turned = DVec2::from_angle(angle).rotate(arrow.truncate());
    turned.extend(arrow.z)
}

/// The flight, and what has happened so far.
pub struct Mission {
    /// The ship and the station.
    pub flight: Flight,
    /// What has happened.
    pub log: Vec<Event>,
    /// A mistake: how much too high the first burn to another height aims, in meters.
    pub mistake: f64,
    /// The seconds on the clock at the beginning.
    start: f64,
    /// The mass at the beginning, in kilograms.
    full: f64,
}

impl Mission {
    /// Loads the scenario. The port accepts only good pilots.
    pub fn begin(orbiter: &Installation) -> Result<Self, Failure> {
        let mut flight = Flight::begin(orbiter, FROM_LOW_ORBIT)?;
        let world = flight.app.world_mut();
        world.insert_resource(DockingRules(Capture::Strict));
        Ok(Self {
            start: flight.cockpit().clock().now(),
            full: flight.mass(),
            flight,
            log: Vec::new(),
            mistake: 0.0,
        })
    }

    /// Writes an event into the log.
    fn note(&mut self, what: &'static str) {
        let flight = &self.flight;
        self.log.push(Event {
            what,
            time: flight.cockpit().clock().now() - self.start,
            ship: relative(flight),
            tilt: plan(flight).tilt,
            spent: gain(EXHAUST, self.full, flight.mass()),
        });
    }

    // ANCHOR: fly
    /// Flies the whole way: one condition after the other.
    pub fn fly(&mut self) -> Result<(), Failure> {
        self.note("start");
        self.same_plane()?;
        self.same_time()?;
        self.same_plane()?;
        self.same_velocity();
        self.same_axis()
    }
    // ANCHOR_END: fly

    // ANCHOR: plane
    /// Turns the plane of the orbit until it is that of the station.
    fn same_plane(&mut self) -> Result<(), Failure> {
        /// What is good enough, in degrees.
        const GOOD: f64 = 0.1;
        let mut tries = 0..3;
        while plan(&self.flight).tilt.to_degrees() > GOOD {
            tries.next().ok_or("the plane does not become the same")?;
            let (side, burn) = next_node(&self.flight).ok_or("a node")?;
            if burn.start() < TURN {
                // Too late for this one.
                self.flight.wait(2.0 * TURN);
            } else {
                align(&mut self.flight, (side, burn));
                self.note("plane turned");
            }
        }
        Ok(())
    }
    // ANCHOR_END: plane

    // ANCHOR: time
    /// Waits in the low orbit, and climbs so that the ship arrives below and behind the
    /// station.
    fn same_time(&mut self) -> Result<(), Failure> {
        const BELOW: f64 = 10e3;
        const BEHIND: f64 = 100e3;
        loop {
            let (ship, mu) = self.flight.motion(self.flight.ship);
            let (station, _) = self.flight.motion(self.flight.station);
            let radius = station.position.length();
            let climb = Hohmann::new(mu, ship.position.length(), radius - BELOW);
            // On the way up, the ship goes half around, and the station not quite.
            let station_rate = rate(&self.flight);
            let gain = PI - station_rate * climb.time;
            let behind = -relative(&self.flight).position.x / radius;
            let rest = behind - BEHIND / radius - gain;
            let rest = rest / (self.flight.orbit().mean_motion - station_rate) - TURN;
            if rest < 0.0 {
                return Err("the station is too near".into());
            }
            // What the orbit is like at the moment is not exactly what it is on average. So
            // the program looks again after half of the time.
            if rest < 10.0 {
                self.flight.wait(rest);
                break;
            }
            self.flight.wait(rest / 2.0);
        }
        self.note("waited");
        let mut tries = 0..3;
        loop {
            self.go_to_height(-BELOW);
            // Too low is less bad than too high: a ship above the station falls behind.
            let below = -relative(&self.flight).position.y;
            if (0.4 * BELOW..2.0 * BELOW).contains(&below) {
                return Ok(());
            }
            tries.next().ok_or("the height does not become right")?;
        }
    }
    // ANCHOR_END: time

    // ANCHOR: height
    /// Flies to a circle above or below the station, with two burns.
    fn go_to_height(&mut self, up: f64) {
        let flight = &mut self.flight;
        let (station, _) = flight.motion(flight.station);
        let goal = station.position.length() + up;
        let height = |flight: &Flight| flight.motion(flight.ship).0.position.length();
        // The sign makes one rule of two: climb until it is enough, or go down.
        let (direction, sign) = if goal > height(flight) {
            (Direction::Prograde, 1.0)
        } else {
            (Direction::Retrograde, -1.0)
        };
        flight.point(direction);
        flight.wait(TURN);
        let aim = goal + std::mem::take(&mut self.mistake);
        // The height on the other side of the Earth.
        let axis = |flight: &Flight| flight.orbit().elements.semi_major_axis;
        flight.burn(1.0, |flight| {
            sign * (2.0 * axis(flight) - height(flight) - aim) > 0.0
        });
        self.note("first burn");

        let flight = &mut self.flight;
        flight.wait(PI / flight.orbit().mean_motion);
        // On a circle, the difference of the speeds belongs to the difference of the
        // heights.
        flight.burn(1.0, |flight| {
            let Relative { position, velocity } = relative(flight);
            let circle = -1.5 * rate(flight) * position.y;
            sign * (velocity.x - circle) > 0.0
        });
        self.note("second burn");
    }
    // ANCHOR_END: height

    // ANCHOR: velocity
    /// Rises to the orbit of the station, one kilometer behind it, and stops there.
    fn same_velocity(&mut self) {
        const BEHIND: DVec3 = DVec3::new(-1e3, 0.0, 0.0);
        let flight = &mut self.flight;
        flight.point(Direction::Prograde);
        let Relative { position, .. } = relative(flight);
        let speed = 1.5 * rate(flight) * -position.y;
        // During half a revolution, the ship gains 3π/4 times the difference of the
        // heights.
        let rise = 0.75 * PI * -position.y;
        flight.wait((BEHIND.x - rise - position.x) / speed);
        self.note("waited");
        // Not quite half a revolution: exactly there, no push can move the ship sideways.
        self.come_to(BEHIND, 0.9 * PI / rate(&self.flight));
        self.note("stopped");
    }

    /// Flies to a place near the station and stops there.
    fn come_to(&mut self, goal: DVec3, seconds: f64) {
        approach(&mut self.flight, goal, seconds);
        let velocity = relative(&self.flight).velocity;
        push(&mut self.flight, -velocity);
    }
    // ANCHOR_END: velocity

    // ANCHOR: axis
    /// Waits until the port looks at the ship, flies there, and docks.
    fn same_axis(&mut self) -> Result<(), Failure> {
        /// The seconds for the way to the port.
        const WAY: f64 = 600.0;
        /// Where this way ends, in meters before the port.
        const BEFORE: f64 = 300.0;
        let rate = rate(&self.flight);
        let [_, axis] = self.port()?;
        // The angle until the port looks back along the orbit.
        let angle = (PI - axis.y.atan2(axis.x) - rate * WAY).rem_euclid(TAU);
        let rounds = (angle / (rate * WAY)).ceil();
        // It is hard to stand still. Every ten minutes the program goes back to its place.
        for _ in 0..rounds as u32 {
            let place = DVec3::new(-1e3, 0.0, 0.0);
            self.come_to(place, angle / rate / rounds);
        }
        self.note("the port looks");

        let [place, axis] = self.port()?;
        let goal = later(place + BEFORE * axis, rate * WAY);
        self.come_to(goal, WAY);
        self.note("at the port");
        // Two pilots at the same controls would work against each other.
        self.flight.take_over();
        dock(&mut self.flight, |_, _| ())?;
        self.note("docked");
        Ok(())
    }

    /// Where the port with the radio beam is, and to where it looks, both in the axes
    /// of the station.
    fn port(&self) -> Result<[DVec3; 2], Failure> {
        let flight = &self.flight;
        let cockpit = flight.cockpit();
        let goal = Guide::Receiver(0).goal(cockpit, None);
        let port = goal.and_then(|goal| goal.port).ok_or("a radio beam")?;
        let port = cockpit.port_from_here(port).ok_or("a port")?;
        let [ship, station] =
            [flight.ship, flight.station].map(|it| flight.motion(it).0);
        let place = port.origin + ship.position - station.position;
        let to_axes = orbit_axes(station).transpose();
        Ok([to_axes * place, to_axes * (port.rotation * DVec3::Z)])
    }
    // ANCHOR_END: axis
}

#[cfg(test)]
mod tests {
    use super::*;

    fn orbiter() -> Installation {
        Installation::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data"))
    }

    // ANCHOR: test
    #[test]
    #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
    fn the_program_docks_from_other_places_and_after_a_mistake() {
        for (minutes, mistake) in [(0.0, 0.0), (25.0, 0.0), (50.0, 0.0), (0.0, 20e3)] {
            let mut mission = Mission::begin(&orbiter()).unwrap();
            // Until the program takes over, the ship flies on: to another place, and to
            // other nodes.
            mission.flight.wait(60.0 * minutes);
            mission.mistake = mistake;
            mission.fly().unwrap();
            let end = mission.log.last().unwrap();
            assert_eq!(end.what, "docked");
            assert!(end.spent < 260.0, "{end}");
            assert!(end.time < 12.0 * 3600.0, "{end}");
        }
    }
    // ANCHOR_END: test

    // ANCHOR: test_demo
    #[test]
    #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
    fn the_pilot_docks_in_a_scenario_of_the_original() {
        let demo = orbiter()
            .read("Scenarios/Demo/DG ISS Approach.scn")
            .unwrap();
        let mut flight = Flight::begin(&orbiter(), &demo.text).unwrap();
        dock(&mut flight, |_, _| ()).unwrap();
        let own = flight.cockpit().ports(flight.ship).next().unwrap();
        assert!(flight.cockpit().docked_to(own).is_some());
    }
    // ANCHOR_END: test_demo
}
