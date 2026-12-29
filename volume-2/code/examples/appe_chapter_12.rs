// harness: run
//! Appendix E: answers to the exercises of Chapter 12.

use orbiter_core::bodies::find;
use orbiter_core::elements::Orbit;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::maneuvers::{Hohmann, steady_turn, sudden_turn};

// ANCHOR: weak
/// A ship with a weak engine near the Earth, which is a perfect sphere here.
struct Tug {
    state: StateVector,
    mu: f64,
}

impl Tug {
    /// One second, with this acceleration in the direction of flight.
    fn step(&mut self, acceleration: f64) {
        let StateVector { position, velocity } = &mut self.state;
        let pull = |position: DVec3| -self.mu * position / position.length().powi(3);
        let push = acceleration * velocity.normalize();
        *velocity += 0.5 * (pull(*position) + push);
        *position += *velocity;
        *velocity += 0.5 * (pull(*position) + push);
    }

    fn orbit(&self) -> Orbit {
        Orbit::from_state(self.state, self.mu)
    }

    /// Burns until the highest point is this far from the center. Returns the change of
    /// velocity.
    fn climb(&mut self, goal: f64) -> f64 {
        const ACCELERATION: f64 = 0.24;
        let mut time = 0.0;
        while self.orbit().apoapsis_distance() < Some(goal) {
            self.step(ACCELERATION);
            time += 1.0;
        }
        ACCELERATION * time
    }
}
// ANCHOR_END: weak

fn main() {
    let [earth, moon] = ["Earth", "Moon"].map(|name| find(name).expect("a body"));

    println!("Exercise 1");
    let from = earth.radius + 300e3;
    let flight = Hohmann::new(earth.mu(), from, earth.radius + 35_793e3);
    let [first, second] = flight.burns;
    println!(
        "{first:.0} + {second:.0} m/s, {:.2} hours",
        flight.time / 3600.0
    );

    println!("\nExercise 2");
    for (name, body, altitude) in [("Earth", earth, 400e3), ("Moon", moon, 100e3)] {
        let radius = body.radius + altitude;
        let speed = body.circular_speed(altitude);
        let state = StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::Z * (speed + 1.0),
        };
        let orbit = Orbit::from_state(state, body.mu());
        let moved = orbit.apoapsis_distance().unwrap() - radius;
        let rule = 4.0 * radius / speed;
        println!("{name}: {:.2} km, {:.2} km", moved / 1e3, rule / 1e3);
    }

    println!("\nExercise 3");
    let leave = 2_f64.sqrt() - 1.0;
    let angle = 2.0 * (leave / 2.0).asin();
    println!("{:.1} degrees", angle.to_degrees());
    for degrees in [1.0_f64, 28.0, 90.0] {
        let angle = degrees.to_radians();
        let speed = earth.circular_speed(400e3);
        let [sudden, steady] = [sudden_turn(speed, angle), steady_turn(speed, angle)];
        println!(
            "{degrees:>3}°: {sudden:>6.0} {steady:>6.0} m/s, {:.3}",
            steady / sudden
        );
    }

    println!("\nExercise 4");
    let [low, high] = [300e3, 3000e3].map(|altitude| earth.radius + altitude);
    let axis = (low + high) / 2.0;
    for radius in [low, high] {
        let speed = (earth.mu() * (2.0 / radius - 1.0 / axis)).sqrt();
        println!(
            "{:.0} m/s: {:.0} m/s",
            speed,
            sudden_turn(speed, 5_f64.to_radians())
        );
    }

    println!("\nExercise 5");
    let begin = || Tug {
        state: StateVector {
            position: DVec3::X * from,
            velocity: DVec3::Z * earth.circular_speed(300e3),
        },
        mu: earth.mu(),
    };
    let goal = earth.radius + 2000e3;
    println!(
        "sudden: {:.0} m/s",
        Hohmann::new(earth.mu(), from, goal).burns[0]
    );
    println!("one burn: {:.0} m/s", begin().climb(goal));
    // ANCHOR: parts
    let mut tug = begin();
    let mut cost = 0.0;
    for part in [0.25, 0.5, 0.75, 1.0] {
        cost += tug.climb(from + part * (goal - from));
        if part < 1.0 {
            // Around once more. The next burn begins as long before the lowest point as it
            // will go on behind it.
            let wait = tug.orbit().time_to_periapsis(0.0) - 220.0;
            for _ in 0..wait.max(0.0) as u32 {
                tug.step(0.0);
            }
        }
    }
    println!("four burns: {cost:.0} m/s");
    // ANCHOR_END: parts
}
