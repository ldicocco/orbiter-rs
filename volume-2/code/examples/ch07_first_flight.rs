// harness: run data
//! Chapter 7: the first flight, without a window. A program holds the keys: it looks
//! around, flies the four burns of 1000 m/s, and tries to visit the station.

use bevy::prelude::*;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::elements::Orbit;
use orbiter_core::engine::{burn_time, gain};
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::ships::shuttle_pb;
use orbiter_core::vessel::Group;
use orbiter_sim::celestials::{Mass, Orbits, Radius};
use orbiter_sim::loading::Loaded;
use orbiter_sim::pilot::{Control, Focus, Pilot, SmallThrusters};
use orbiter_sim::turning::Attitude;
use orbiter_sim::{SimulationPlugin, State, advance};

type Failure = Box<dyn std::error::Error>;

/// What a hand does, and for how many seconds.
type Hands = (Option<Control>, f64);

/// The world of the scenario, and the ship that we fly.
struct Flight {
    app: App,
    ship: Entity,
    earth: Entity,
}

impl Flight {
    // ANCHOR: begin
    /// Loads the scenario.
    fn begin(orbiter: &Installation) -> Result<Self, Failure> {
        let own = Installation::new(concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios"));
        let loaded = Loaded::from_file(orbiter, own.read("first-flight.scn")?)?;
        let start = loaded.scenario.date.ok_or("a date")?;
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start });
        loaded.spawn(app.world_mut(), start);
        let world = app.world();
        let ship = world.resource::<Focus>().0.ok_or("a ship")?;
        let earth = world.get::<Orbits>(ship).ok_or("an orbit")?.0;
        Ok(Self { app, ship, earth })
    }
    // ANCHOR_END: begin

    // ANCHOR: fly
    /// Holds one control after the other.
    fn fly(&mut self, program: &[Hands]) {
        /// The length of a step, in seconds.
        const STEP: f64 = 0.05;
        for &(control, seconds) in program {
            for _ in 0..(seconds / STEP).round() as u32 {
                let pilot = self.app.world_mut().get_mut::<Pilot>(self.ship);
                if let (Some(mut pilot), Some(control)) = (pilot, control) {
                    pilot.hold(control, 1.0);
                }
                advance(self.app.world_mut(), STEP);
            }
        }
    }
    // ANCHOR_END: fly

    /// Takes the hands off for some seconds, with longer steps.
    fn wait(&mut self, seconds: u32) {
        for _ in 0..seconds {
            advance(self.app.world_mut(), 1.0);
        }
    }

    /// A component of an entity that has it for sure.
    fn get<C: Component + Copy>(&self, entity: Entity) -> C {
        *self.app.world().get(entity).expect("a component")
    }

    /// How something moves, as seen from another thing.
    fn seen(&self, what: Entity, from: Entity) -> StateVector {
        let [what, from] =
            [what, from].map(|e| StateVector::from(self.get::<State>(e)));
        what - from
    }

    /// The pull of the Earth.
    fn mu(&self) -> f64 {
        GRAVITATIONAL_CONSTANT * self.get::<Mass>(self.earth).0
    }

    /// An orbit in words: the lowest and the highest altitude and the period.
    fn describe(&self, state: StateVector) -> String {
        let Radius(radius) = self.get(self.earth);
        let orbit = Orbit::from_state(state, self.mu());
        let altitude = |distance: f64| (distance - radius) / 1e3;
        format!(
            "{:>9.1}{:>9.1}{:>8.2}",
            altitude(orbit.periapsis_distance()),
            orbit.apoapsis_distance().map_or(f64::INFINITY, altitude),
            orbit.period().map_or(f64::INFINITY, |period| period / 60.0),
        )
    }

    // ANCHOR: directions
    /// Forward, up and right, as somebody sees them who flies around the Earth.
    fn directions(&self) -> [DVec3; 3] {
        let course = self.seen(self.ship, self.earth);
        let up = course.position.normalize();
        let right = up.cross(course.velocity).normalize();
        [right.cross(up), up, right]
    }

    /// How far the station is ahead, above and to the right, in meters.
    fn station(&mut self) -> [f64; 3] {
        let mut names = self.app.world_mut().query::<(Entity, &Name)>();
        let mut names = names.iter(self.app.world());
        let station = names.find(|(_, name)| name.as_str() == "Mir");
        let way = station.map(|(station, _)| self.seen(station, self.ship).position);
        let way = way.expect("a station in the scenario");
        // Adding zero turns -0 into 0.
        let tenths = |length: f64| (length * 10.0).round() / 10.0 + 0.0;
        self.directions()
            .map(|direction| tenths(way.dot(direction)))
    }
    // ANCHOR_END: directions

    /// The angle between the nose and the direction of flight, in degrees, upward.
    fn nose(&self) -> f64 {
        let Attitude(turning) = self.get(self.ship);
        let nose = turning.attitude * DVec3::Z;
        let [forward, up, _] = self.directions();
        nose.dot(up).atan2(nose.dot(forward)).to_degrees()
    }
}

const NOTHING: Option<Control> = None;
const UP: Option<Control> = Some(Control::Fire(Group::PitchUp));
const DOWN: Option<Control> = Some(Control::Fire(Group::PitchDown));
const BURN: Option<Control> = Some(Control::Fire(Group::Main));

// ANCHOR: experiments
/// A tap on a key, in seconds.
const TAP: f64 = 0.2;
/// The burn, in seconds.
const LONG: f64 = 41.25;

/// The four experiments: how to turn, and where the push goes, forward and up.
const EXPERIMENTS: [(&str, &[Hands], [f64; 2]); 4] = [
    ("forward", &[], [1.0, 0.0]),
    (
        "backward",
        &[(UP, TAP), (NOTHING, 18.45), (DOWN, TAP)],
        [-1.0, 0.0],
    ),
    (
        "outward",
        &[(UP, TAP), (NOTHING, 9.15), (DOWN, TAP)],
        [0.0, 1.0],
    ),
    (
        "inward",
        &[(DOWN, TAP), (NOTHING, 9.15), (UP, TAP)],
        [0.0, -1.0],
    ),
];
// ANCHOR_END: experiments

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    let mut flight = Flight::begin(&orbiter)?;
    println!("waiting      nose    Mir ahead   above   right");
    for minutes in [0, 10, 20, 30] {
        let [ahead, above, right] = flight.station();
        println!(
            "{minutes:>3} min {:>8.2}° {ahead:>10.1} m {above:>5.1} m {right:>5.1} m",
            flight.nose().abs()
        );
        flight.wait(600);
    }

    let pb = shuttle_pb();
    let main = pb.thrusters[14].engine;
    let full = pb.empty_mass + pb.tanks[0].capacity;
    let after = full - main.flow(1.0) * LONG;
    println!(
        "\n1000 m/s need {:.2} s, and {LONG} s make {:.1} m/s",
        burn_time(main.thrust, main.exhaust_speed, full, 1000.0),
        gain(main.exhaust_speed, full, after),
    );

    let speed = flight.seen(flight.ship, flight.earth).velocity.length();
    println!(
        "a push across {speed:.0} m/s makes {:.1} m/s, and by the short formula {:.1}",
        speed.hypot(1000.0) - speed,
        1000.0_f64.powi(2) / (2.0 * speed),
    );

    println!("\n                          flown                  in theory");
    println!("burn       nose     low     high  period      low     high  period");
    for (name, turn, [ahead, outward]) in EXPERIMENTS {
        // ANCHOR: experiment
        let mut flight = Flight::begin(&orbiter)?;
        // A push without any duration, in the middle of the burn.
        let before = flight.seen(flight.ship, flight.earth);
        let orbit = Orbit::from_state(before, flight.mu());
        let mut theory = orbit.state_at(30.0 + LONG / 2.0);
        let (forward, up) = (theory.velocity.normalize(), theory.position.normalize());
        theory.velocity += 1000.0 * (ahead * forward + outward * up);

        flight.fly(turn);
        let turning: f64 = turn.iter().map(|(_, seconds)| seconds).sum();
        flight.fly(&[(NOTHING, 30.0 - turning)]);
        let nose = flight.nose();
        flight.fly(&[(BURN, LONG)]);
        let flown = flight.seen(flight.ship, flight.earth);
        // ANCHOR_END: experiment
        println!(
            "{name:<9}{nose:>6.1}{}{}",
            flight.describe(flown),
            flight.describe(theory)
        );
    }

    println!("\na visit to the station: the small thrusters push forward for 5 s");
    let mut flight = Flight::begin(&orbiter)?;
    // ANCHOR: visit
    let ship = flight.ship;
    let mut hands = flight.app.world_mut().entity_mut(ship);
    hands.insert(SmallThrusters::Move);
    flight.fly(&[(Some(Control::Fire(Group::Forward)), 5.0)]);
    // ANCHOR_END: visit
    println!("time    Mir ahead   above   right");
    for time in (0..=250).step_by(50) {
        let [ahead, above, right] = flight.station();
        println!("{time:>3} s {ahead:>10.1} m {above:>5.1} m {right:>5.1} m");
        flight.wait(50);
    }
    Ok(())
}
