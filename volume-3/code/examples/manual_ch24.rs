// harness: run tiles timeout=120
//! The landing of the User Manual, Chapter 24: a Delta-glider follows the checklist from a
//! low orbit around the Moon down to pad 1 of Brighton Beach, up again, and home to the
//! Earth. The figure of the landing reads the last table.

use std::f64::consts::PI;

use orbiter_core::attitude::Leveled;
use orbiter_core::autopilot::Direction;
use orbiter_core::constants::DAY;
use orbiter_core::elements::Orbit;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::radio::Channel;
use orbiter_core::vessel::{Device, Group};
use orbiter_sim::animations::Turn;
use volume_2::flight as pilot;
use volume_3::flight::{Failure, Flight, Start};
use volume_3::goal::Goal;

/// The mean radius of the Moon, in meters.
const RADIUS: f64 = 1.738e6;

/// The altitude of the orbit, in meters.
const HIGH: f64 = 120e3;

/// The altitude of the lowest point on the way down, in meters.
const LOW: f64 = 15e3;

/// The ship brakes when the beacon of the base is so far away, in meters.
const BRAKE: f64 = 84e3;

/// Both main engines, in newtons.
const THRUST: f64 = 320e3;

/// The speed at which the gas leaves all of the engines, in m/s.
const EXHAUST: f64 = 40e3;

/// The seconds of an hour.
const HOUR: f64 = 3600.0;

/// The burn that leads home, in m/s, and the longitude at which it happens, in degrees.
const HOMEWARD: (f64, f64) = (900.0, -90.0);

/// The altitude above the Earth at which the flight began and ends, in meters.
const PARKING: f64 = 265e3;

fn main() -> Result<(), Failure> {
    let folder = std::env::args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);
    // Half an orbit before the base, on the way to the west.
    let start = Start {
        date: 61_503.2,
        class: "DeltaGlider",
        body: "Moon",
        place: [180.0 - 33.4375, -41.125],
        altitude: HIGH,
        heading: 270.0,
        speed: 1628.0,
        climb: 0.0,
        attack: 0.0,
        notes: "PRPLEVEL 0:0.4473 1:1",
    };
    let mut flight = start.begin(&orbiter)?;
    let goal = Goal::find(flight.cockpit(), "Brighton Beach", 1)?;
    let mut log = Log::new(&flight, goal.pad);
    log.event(&flight, "burn");
    let before = flight.mass();
    lower_the_orbit(&mut flight);
    println!("         {}", bill(before, flight.mass()));
    descend(&mut flight, goal.pad, &mut log);
    println!("         {}", bill(before, flight.mass()));

    let landed = flight.mass();
    log.restart(&flight);
    climb(&mut flight, &mut log)?;
    println!("         {}", bill(landed, flight.mass()));
    go_home(&mut flight, &goal, &mut log)?;

    println!("\nthe landing");
    println!("    time    distance      height     speed      sinks       mass");
    log.lines.iter().for_each(|line| println!("{line}"));
    Ok(())
}

// The checklist.

/// The burn against the direction of flight.
fn lower_the_orbit(flight: &mut Flight) {
    steer(flight, |flight| {
        flight.point(Direction::Retrograde);
        flight.wait(60.0);
        flight.burn(0.25, |flight| {
            flight.orbit().periapsis_distance() < RADIUS + LOW
        });
        // Half an orbit, but for the last three minutes.
        let left = flight.orbit().time_to_periapsis(0.0) - 180.0;
        for _ in 0..(left / 10.0) as u32 {
            flight.wait(10.0);
        }
        flight.take_over();
    });
}

/// From the lowest point to the pad.
fn descend(flight: &mut Flight, pad: Place, log: &mut Log) {
    let beacon = flight.stations(Channel::nearest(116.3))[0].place;
    let nose = |flight: &Flight, turn: f64| {
        level(flight.around().place.course_to(pad).bearing + turn, 0.0)
    };
    flight.fly_as(1000.0, |flight| {
        let here = DVec3::from(flight.around().place);
        let distance = (DVec3::from(beacon) - here).length();
        (distance > BRAKE).then(|| nose(flight, PI))
    });
    log.event(flight, "full thrust");
    flight.follow(pad, |flight, leg| {
        log.note(flight);
        let push = DVec3 {
            x: -leg.velocity.x / 10.0,
            y: sink(leg.way.height, leg.velocity.y),
            z: -THRUST / flight.mass(),
        };
        (leg.velocity.z > 100.0).then(|| (push, leg.bearing + push.x.atan2(push.z)))
    });
    log.event(flight, "engines off, turn");
    // The covers of the retro engines.
    flight.operate(Device::RetroDoors, Turn::Open);
    let mut nose = 0.0;
    let mut has_wheels = false;
    let mut told = false;
    flight.follow(pad, |flight, leg| {
        log.note(flight);
        // Above the pad the direction to it means nothing.
        if leg.way.distance > 100.0 {
            nose = leg.bearing;
        }
        if leg.way.height < 2e3 && !has_wheels {
            has_wheels = true;
            log.event(flight, "gear down");
            flight.operate(Device::Gear, Turn::Open);
        }
        if leg.way.distance < 20.0 && !told {
            told = true;
            log.event(flight, "above the pad");
        }
        let heading = flight.around().angles.heading;
        let is_forward = (heading - nose).cos() > 0.99;
        // The retro engines are weak: 1.5 m/s² is a comfortable part of them.
        let wanted = (3.0 * leg.way.distance).sqrt().min(leg.way.distance / 5.0);
        let forward = if is_forward {
            (wanted.min(100.0) - leg.velocity.z) / 2.0
        } else {
            0.0
        };
        let push = DVec3 {
            x: -leg.velocity.x / 5.0,
            y: sink(leg.way.height - 2.6, leg.velocity.y),
            z: forward,
        };
        (leg.way.height > 2.6).then_some((push, nose))
    });
    log.event(flight, "touchdown");
    while !flight.is_landed() {
        flight.wait(1.0, 0.1);
    }
    let miss = flight.around().place.course_to(pad).angle * pad.radius;
    println!("         {miss:.1} m from the middle of the pad");
}

/// How a pilot goes down: with 85 m/s, and from 1.3 kilometers on with a fifteenth of the
/// height. The answer is an acceleration.
fn sink(height: f64, climb: f64) -> f64 {
    let wanted = (height / 15.0).clamp(1.0, 85.0);
    (-wanted - climb) * 0.3
}

/// From the pad into an orbit.
fn climb(flight: &mut Flight, log: &mut Log) -> Result<(), Failure> {
    let course = f64::to_radians(90.0);
    let ground = flight.around().height();
    let first = flight.around().angles.heading;
    log.event(flight, "hover engines");
    flight.throttle(Group::Hover, 0.25);
    flight.fly_as(60.0, |flight| {
        (flight.around().height() < ground + 50.0).then(|| level(first, 0.0))
    });
    log.event(flight, "to 90°, gear up");
    flight.operate(Device::RetroDoors, Turn::Close);
    flight.operate(Device::Gear, Turn::Close);
    flight.throttle(Group::Hover, 0.15);
    flight.fly_as(60.0, |flight| {
        let left = (course - flight.around().angles.heading).cos();
        (left < 0.999).then(|| level(course, 0.0))
    });
    log.event(flight, "full thrust, 20°");
    flight.throttle(Group::Main, 1.0);
    flight.fly_as(200.0, |flight| {
        let around = flight.around();
        if around.angles.pitch > 0.2 {
            flight.throttle(Group::Hover, 0.0);
        }
        (around.height() < 3e3).then(|| level(course, 20.0))
    });
    log.event(flight, "nose to 5°");
    flight.fly_as(200.0, |flight| {
        let highest = flight.orbit().apoapsis_distance();
        let is_low = highest.is_none_or(|highest| highest < RADIUS + HIGH);
        is_low.then(|| level(course, 5.0))
    });
    flight.throttle(Group::Main, 0.0);
    log.event(flight, "engines off");
    let rest = flight.orbit().time_to_apoapsis(0.0).ok_or("an ellipse")?;
    steer(flight, |flight| {
        flight.point(Direction::Prograde);
        flight.wait(rest - 2.0);
        flight.burn(1.0, |flight| {
            let orbit = flight.orbit();
            orbit.periapsis_distance() > RADIUS + HIGH - 2e3
        });
    });
    log.event(flight, "in orbit");
    Ok(())
}

/// The burn that leads back to the Earth, and what it is good for.
fn go_home(flight: &mut Flight, goal: &Goal, log: &mut Log) -> Result<(), Failure> {
    let (speed, longitude) = HOMEWARD;
    let before = flight.mass();
    steer(flight, |flight| {
        flight.point(Direction::Prograde);
        flight.wait(600.0);
    });
    let turned = |flight: &Flight| {
        let here = flight.around().place.longitude.to_degrees();
        (here - longitude + 180.0).rem_euclid(360.0) - 180.0
    };
    while !(-1.4..0.0).contains(&turned(flight)) {
        flight.wait(10.0, 10.0);
    }
    log.event(flight, "homeward");
    steer(flight, |flight| {
        flight.burn(1.0, |flight| gain(before, flight.mass()) > speed);
    });
    log.event(flight, "engines off");
    println!("         {}", bill(before, flight.mass()));

    // Sixteen hours later the Earth's pull is the stronger one again.
    flight.wait(4.0 * HOUR, 20.0);
    flight.wait(12.0 * HOUR, 60.0);
    let approach = |flight: &Flight| Approach::of(flight, goal).ok_or("the Earth");
    let now = approach(flight)?;
    now.print("16 h later");
    let change = now.correction(PARKING);
    println!(
        "         {:+.1} km with 1 m/s across the flight, so {:.1} m/s",
        (now.lowest(now.across()) - now.lowest(DVec3::ZERO)) / 1e3,
        change.length()
    );
    steer(flight, |flight| flight.push(change));
    approach(flight)?.print("corrected");
    // The Sun and the Moon still pull. Two more looks at PeA.
    for (hours, name) in [(24.0, "a day before"), (4.0, "4 h before")] {
        let rest = approach(flight)?.orbit(DVec3::ZERO).time_to_periapsis(0.0);
        flight.wait(rest - hours * HOUR, 60.0);
        approach(flight)?.print(name);
        let change = approach(flight)?.correction(PARKING);
        println!("         {:.1} m/s", change.length());
        steer(flight, |flight| flight.push(change));
    }

    let before = flight.mass();
    let half = gain_time(before, 3130.0) / 2.0;
    let rest = approach(flight)?.orbit(DVec3::ZERO).time_to_periapsis(0.0);
    steer(flight, |flight| {
        flight.point(Direction::Retrograde);
        for _ in 0..((rest - half) / 10.0) as u32 {
            flight.wait(10.0);
        }
    });
    approach(flight)?.print("before the burn");
    let seconds = steer(flight, |flight| {
        flight.point(Direction::Retrograde);
        let [_, seconds] = flight.burn(1.0, |flight| {
            let highest = flight.orbit().apoapsis_distance();
            highest.is_some_and(|highest| highest < 6.371e6 + PARKING + 5e3)
        });
        seconds
    });
    approach(flight)?.print("around the Earth");
    println!(
        "         {} in {seconds:.0} s, {:.0} kg are left",
        bill(before, flight.mass()),
        flight.mass()
    );
    let velocity = flight.velocity();
    let east = velocity.x / velocity.x.hypot(velocity.z);
    let inclination = (east * flight.around().place.latitude.cos()).acos();
    println!("         {:.0}° to the equator", inclination.to_degrees());
    Ok(())
}

/// The way to the Earth, as the Orbit MFD shows it.
struct Approach {
    motion: StateVector,
    mu: f64,
    radius: f64,
}

impl Approach {
    fn of(flight: &Flight, goal: &Goal) -> Option<Self> {
        let cockpit = flight.cockpit();
        Some(Self {
            motion: cockpit.motion(flight.ship, goal.earth)?,
            mu: cockpit.mu(goal.earth)?,
            radius: cockpit.radius(goal.earth)?,
        })
    }

    /// The orbit after a change of the velocity.
    fn orbit(&self, change: DVec3) -> Orbit {
        let velocity = self.motion.velocity + change;
        let motion = StateVector {
            velocity,
            ..self.motion
        };
        Orbit::from_state(motion, self.mu)
    }

    /// The lowest altitude after a change of the velocity.
    fn lowest(&self, change: DVec3) -> f64 {
        self.orbit(change).periapsis_distance() - self.radius
    }

    /// The direction across the flight that raises the lowest point.
    fn across(&self) -> DVec3 {
        let up = self.motion.position.normalize();
        self.motion.velocity.reject_from(up).normalize()
    }

    /// The push that brings the lowest point to an altitude.
    fn correction(&self, altitude: f64) -> DVec3 {
        let [mut low, mut high] = [-60.0, 60.0];
        for _ in 0..40 {
            let middle = f64::midpoint(low, high);
            if self.lowest(self.across() * middle) < altitude {
                low = middle;
            } else {
                high = middle;
            }
        }
        self.across() * low
    }

    fn print(&self, event: &str) {
        let orbit = self.orbit(DVec3::ZERO);
        println!(
            "{event:<17}{:>9.0} km from the Earth{:>8.0} m/s, PeA {:>6.0} km, {:.2} days to go",
            self.motion.position.length() / 1e3,
            self.motion.velocity.length(),
            self.lowest(DVec3::ZERO) / 1e3,
            orbit.time_to_periapsis(0.0) / DAY,
        );
    }
}

/// How long the main engines need for a change of velocity, in seconds.
fn gain_time(mass: f64, change: f64) -> f64 {
    mass * (1.0 - (-change / EXHAUST).exp()) * EXHAUST / THRUST
}

/// Lets the pilot of Volume 2 do something, who knows the autopilot.
fn steer<T>(flight: &mut Flight, order: impl FnOnce(&mut pilot::Flight) -> T) -> T {
    let ship = flight.ship;
    let mut other = pilot::Flight {
        app: std::mem::take(&mut flight.app),
        ship,
        station: ship,
    };
    let answer = order(&mut other);
    other.take_over();
    flight.app = other.app;
    answer
}

/// A ship without bank: the heading in radians, the nose above the horizon in degrees.
fn level(heading: f64, pitch: f64) -> DQuat {
    DQuat::from(Leveled {
        heading,
        pitch: pitch.to_radians(),
        bank: 0.0,
    })
}

/// The change of velocity that some fuel is worth, in m/s.
fn gain(before: f64, after: f64) -> f64 {
    EXHAUST * (before / after).ln()
}

/// What has been burned.
fn bill(before: f64, after: f64) -> String {
    format!(
        "{:.0} m/s and {:.0} kg of fuel until here",
        gain(before, after),
        before - after
    )
}

/// What happens, and when.
struct Log {
    start: f64,
    pad: Place,
    last: f64,
    lines: Vec<String>,
}

impl Log {
    fn new(flight: &Flight, pad: Place) -> Self {
        println!("a Delta-glider of {:.0} kg", flight.mass());
        println!("   time      height    to the pad       over the ground");
        Self {
            start: date(flight),
            pad,
            last: f64::NEG_INFINITY,
            lines: Vec::new(),
        }
    }

    fn restart(&mut self, flight: &Flight) {
        self.start = date(flight);
    }

    fn time(&self, flight: &Flight) -> f64 {
        (date(flight) - self.start) * DAY
    }

    /// The way that is left, and the height above the pad, in meters.
    fn way(&self, flight: &Flight) -> [f64; 2] {
        let place = flight.around().place;
        [
            place.course_to(self.pad).angle * self.pad.radius,
            place.radius - self.pad.radius,
        ]
    }

    /// Prints a moment as the pilot sees it.
    fn event(&self, flight: &Flight, event: &str) {
        let time = self.time(flight).round();
        let [distance, height] = self.way(flight);
        let around = flight.around();
        println!(
            "{:>4.0}:{:02.0}{:>9.2} km{:>11.1} km{:>7.0} m/s{:>+6.0} m/s  {event}",
            (time / 60.0).floor(),
            time % 60.0,
            height / 1e3,
            distance / 1e3,
            around.velocity.with_y(0.0).length(),
            around.velocity.y,
        );
    }

    /// Keeps a moment of the landing every five seconds.
    fn note(&mut self, flight: &Flight) {
        let time = self.time(flight);
        if time - self.last < 4.95 {
            return;
        }
        self.last = time;
        let [distance, height] = self.way(flight);
        let around = flight.around();
        self.lines.push(format!(
            "{time:>6.0} s{:>9.3} km{:>9.3} km{:>6.0} m/s{:>7.1} m/s{:>8.0} kg",
            distance / 1e3,
            height / 1e3,
            around.velocity.with_y(0.0).length(),
            -around.velocity.y,
            flight.mass(),
        ));
    }
}

fn date(flight: &Flight) -> f64 {
    flight.cockpit().clock().date()
}
