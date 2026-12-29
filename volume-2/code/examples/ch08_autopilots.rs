// harness: run data
//! Chapter 8: a tumbling ship that stops, the four directions of an orbit, the fastest turn,
//! long steps, and a ship that stands still above the Moon.

use bevy::prelude::*;
use orbiter_core::autopilot::Direction;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::ships::shuttle_pb;
use orbiter_core::vessel::Group;
use orbiter_sim::autopilots::{Autopilot, Program};
use orbiter_sim::celestials::{Orbits, Radius};
use orbiter_sim::loading::Loaded;
use orbiter_sim::pilot::{Control, Focus, Pilot};
use orbiter_sim::turning::Attitude;
use orbiter_sim::vessels::{Parts, Tank, Throttle};
use orbiter_sim::{SimulationPlugin, State, advance};

type Failure = Box<dyn std::error::Error>;

/// The frames of a normal screen.
const FRAME: f64 = 1.0 / 60.0;

struct Flight {
    app: App,
    ship: Entity,
}

impl Flight {
    fn begin(orbiter: &Installation, file: TextFile) -> Result<Self, Failure> {
        let loaded = Loaded::from_file(orbiter, file)?;
        let start = loaded.scenario.date.ok_or("a date")?;
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start });
        loaded.spawn(app.world_mut(), start);
        let ship = app.world().resource::<Focus>().0.ok_or("a ship")?;
        Ok(Self { app, ship })
    }

    fn get<C: Component>(&self, entity: Entity) -> &C {
        self.app.world().get(entity).expect("a component")
    }

    fn autopilot(&mut self) -> Mut<'_, Autopilot> {
        let autopilot = self.app.world_mut().get_mut(self.ship);
        autopilot.expect("a ship with a pilot")
    }

    fn step(&mut self, step: f64) {
        advance(self.app.world_mut(), step);
    }

    /// The ship as seen from the body that it goes around.
    fn course(&self) -> StateVector {
        let center = self.get::<Orbits>(self.ship).0;
        let [ship, center] =
            [self.ship, center].map(|body| StateVector::from(*self.get::<State>(body)));
        ship - center
    }

    fn altitude(&self) -> f64 {
        let Radius(radius) = *self.get(self.get::<Orbits>(self.ship).0);
        self.course().position.length() - radius
    }

    /// The angle between the nose and a direction, in degrees.
    fn error(&self, direction: Direction) -> f64 {
        let nose = self.get::<Attitude>(self.ship).0.attitude * DVec3::Z;
        nose.angle_between(direction.of(self.course())).to_degrees()
    }

    /// The side of the ship that looks to the planet.
    fn side(&self) -> &'static str {
        let attitude = self.get::<Attitude>(self.ship).0.attitude;
        let down = attitude.inverse() * -self.course().position.normalize();
        let sides = [
            (DVec3::X, "right"),
            (-DVec3::X, "left"),
            (DVec3::Y, "top"),
            (-DVec3::Y, "belly"),
            (DVec3::Z, "nose"),
            (-DVec3::Z, "tail"),
        ];
        let near = sides.iter().max_by(|(a, _), (b, _)| {
            let [a, b] = [a, b].map(|side| side.dot(down));
            a.total_cmp(&b)
        });
        near.map_or("nothing", |(_, name)| name)
    }

    fn fuel(&self) -> f64 {
        let tanks = self.get::<Parts>(self.ship).iter();
        let tanks = tanks.filter_map(|part| self.app.world().get::<Tank>(part));
        tanks.map(|tank| tank.contents).sum()
    }
}

/// The scenario of Chapter 7.
fn first_flight() -> Result<TextFile, Failure> {
    let own = Installation::new(concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios"));
    Ok(own.read("first-flight.scn")?)
}

// ANCHOR: moon
/// A ShuttlePB that falls to the Moon from 120 meters, and two programs that are on.
const MOON: &str = "\
BEGIN_ENVIRONMENT
  Date MJD 61516.5
END_ENVIRONMENT
BEGIN_SHIPS
PB-01:ShuttlePB
  STATUS Orbiting Moon
  RPOS 1738120 0 0
  RVEL -10 0 0
  AROT 0 0 90
  NAVMODE 2 7
  HOLDALT 100
END
END_SHIPS";
// ANCHOR_END: moon

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("kill rotation, in degrees per second");
    let mut flight = Flight::begin(&orbiter, first_flight()?)?;
    let ship = flight.ship;
    // ANCHOR: tumble
    let tumbling = DVec3::new(30.0, -8.0, 18.0).map(f64::to_radians);
    if let Some(mut attitude) = flight.app.world_mut().get_mut::<Attitude>(ship) {
        attitude.0.spin = tumbling;
    }
    flight.autopilot().start(Program::KillRotation);
    // ANCHOR_END: tumble
    println!("time, s  nose up  nose left  right wing down  fuel, g");
    let full = flight.fuel();
    let mut frames = 0;
    loop {
        if frames % 30 == 0 && frames <= 120 {
            let spin = flight.get::<Attitude>(ship).0.spin;
            let [x, y, z] = spin.map(f64::to_degrees).to_array();
            println!(
                "{:>7.1}{x:>9.3}{y:>11.3}{z:>17.3}{:>9.1}",
                f64::from(frames) * FRAME,
                (full - flight.fuel()) * 1e3
            );
        }
        if !flight.autopilot().is_on(Program::KillRotation) {
            break;
        }
        flight.step(FRAME);
        frames += 1;
    }
    println!("the program ends after {:.1} s", f64::from(frames) * FRAME);

    println!("\nfrom a flight with the nose forward");
    println!("direction   within 1°  error after 10 min  to the Earth  fuel, g");
    for direction in [
        Direction::Prograde,
        Direction::Retrograde,
        Direction::Normal,
        Direction::Antinormal,
    ] {
        let mut flight = Flight::begin(&orbiter, first_flight()?)?;
        let full = flight.fuel();
        flight.autopilot().start(Program::Toward(direction));
        let mut arrival = None;
        for frame in 0..3600 {
            if flight.error(direction) > 1.0 {
                arrival = None;
            } else {
                arrival = arrival.or(Some(f64::from(frame) * FRAME));
            }
            flight.step(FRAME);
        }
        for _ in 0..540 {
            flight.step(1.0);
        }
        println!(
            "{:<11}{:>7.1} s{:>18.3}°{:>14}{:>9.1}",
            Program::Toward(direction).to_string(),
            arrival.unwrap_or(f64::INFINITY),
            flight.error(direction),
            flight.side(),
            (full - flight.fuel()) * 1e3,
        );
    }

    println!("\nas fast as possible: nose up by 90 degrees");
    let mut flight = Flight::begin(&orbiter, first_flight()?)?;
    let full = flight.fuel();
    // ANCHOR: fastest
    let pb = shuttle_pb();
    let strongest = 2400.0 / (1250.0 * pb.body().inertia.x);
    let half = (90_f64.to_radians() / strongest).sqrt();
    for group in [Group::PitchUp, Group::PitchDown] {
        for _ in 0..(half / FRAME).round() as u32 {
            if let Some(mut pilot) = flight.app.world_mut().get_mut::<Pilot>(ship) {
                pilot.hold(Control::Fire(group), 1.0);
            }
            flight.step(FRAME);
        }
    }
    // ANCHOR_END: fastest
    println!(
        "  {:.1} s, {:.1} g, the nose is {:.1}° from the old direction",
        2.0 * half,
        (full - flight.fuel()) * 1e3,
        flight.error(Direction::Prograde),
    );

    println!("\nretrograde with a time warp, 20 minutes");
    for step in [1.0, 4.0, 20.0, 60.0] {
        let mut flight = Flight::begin(&orbiter, first_flight()?)?;
        flight
            .autopilot()
            .start(Program::Toward(Direction::Retrograde));
        for _ in 0..(1200.0 / step) as u32 {
            flight.step(step);
        }
        println!(
            "  steps of {step:>2} s: {:>6.2}° wrong",
            flight.error(Direction::Retrograde)
        );
    }

    println!("\nabove the Moon");
    println!("time, s  altitude, m  climb, m/s  lever");
    let file = TextFile {
        path: "moon".into(),
        text: MOON.to_owned(),
    };
    let mut flight = Flight::begin(&orbiter, file)?;
    let hover = pb.thrusters.len() - 1;
    for frame in 0..=3000 {
        if [0, 60, 120, 240, 480, 900, 1800, 3000].contains(&frame) {
            let course = flight.course();
            let engines = flight.get::<Parts>(flight.ship).iter();
            let levers: Vec<_> = engines
                .filter_map(|part| flight.app.world().get::<Throttle>(part))
                .map(|throttle| throttle.lever)
                .collect();
            println!(
                "{:>7.0}{:>13.2}{:>12.2}{:>7.3}",
                f64::from(frame) * FRAME,
                flight.altitude(),
                course.velocity.dot(course.position.normalize()),
                levers[hover],
            );
        }
        flight.step(FRAME);
    }
    Ok(())
}
