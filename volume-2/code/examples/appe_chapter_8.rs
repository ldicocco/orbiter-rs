// harness: run
//! Appendix E: the numbers in the answers to the exercises of Chapter 8.

use orbiter_core::autopilot::{Direction, Steering};
use orbiter_core::bodies::find;
use orbiter_core::frames::turn;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::rigid::{RigidBody, Turning};
use orbiter_core::ships::{delta_glider, shuttle_pb};
use orbiter_core::vessel::{Design, Group};

type Failure = Box<dyn std::error::Error>;

/// The torque of a group, in N·m.
fn torque(design: &Design, group: Group) -> f64 {
    let members = design.groups.iter().find(|(other, _)| *other == group);
    let numbers = members.map_or(&[][..], |(_, numbers)| numbers);
    let torques = numbers.iter().map(|&number| {
        let engine = design.thrusters[number].engine;
        engine.torque(engine.force(1.0, 0.0))
    });
    torques.sum::<DVec3>().length()
}

/// A ship as an autopilot sees it, and its body.
fn steering(design: &Design, step: f64) -> (Steering, RigidBody, f64) {
    let fuel: f64 = design.tanks.iter().map(|tank| tank.capacity).sum();
    let mass = design.empty_mass + fuel;
    let strongest = DVec3::new(
        torque(design, Group::PitchUp),
        torque(design, Group::YawLeft),
        torque(design, Group::BankRight),
    );
    let ship = Steering {
        inertia: design.body().inertia * mass,
        plus: strongest,
        minus: strongest,
        step,
    };
    (ship, design.body(), mass)
}

// ANCHOR: ahead
/// Holds the nose prograde, and knows that the direction turns.
fn prograde_with_foresight(ship: &Steering, course: StateVector, spin: DVec3) -> DVec3 {
    let turning =
        course.position.cross(course.velocity) / course.position.length_squared();
    // The program works against the spin that is too much.
    ship.toward(Direction::Prograde, course, spin + turning)
}
// ANCHOR_END: ahead

/// The angle between nose and path after ten minutes in the orbit of Chapter 7, in degrees.
fn error(law: impl Fn(&Steering, StateVector, DVec3) -> DVec3) -> Result<f64, Failure> {
    let earth = find("Earth").ok_or("a planet")?;
    let radius = earth.radius + 2e6;
    let speed = earth.circular_speed(2e6);
    let (ship, body, mass) = steering(&shuttle_pb(), 1.0 / 60.0);
    // Nose forward along z, the top to the north, and the Earth on the left.
    let mut now = Turning {
        attitude: DQuat::IDENTITY,
        spin: DVec3::ZERO,
    };
    let mut angle = 0.0_f64;
    let course = |angle: f64| StateVector {
        position: DVec3::new(angle.cos(), 0.0, angle.sin()) * radius,
        velocity: DVec3::new(-angle.sin(), 0.0, angle.cos()) * speed,
    };
    for _ in 0..36_000 {
        let along = now.attitude.inverse();
        let StateVector { position, velocity } = course(angle);
        let seen = StateVector {
            position: along * position,
            velocity: along * velocity,
        };
        let torque = law(&ship, seen, now.spin) * ship.plus / mass;
        now.spin += body.angular_acceleration(torque, now.spin) * ship.step;
        now.attitude = (now.attitude * turn(now.spin * ship.step)).normalize();
        angle += speed / radius * ship.step;
    }
    let nose = now.attitude * DVec3::Z;
    Ok(nose.angle_between(course(angle).velocity).to_degrees())
}

fn main() -> Result<(), Failure> {
    println!("Exercise 1");
    for (name, design) in [
        ("ShuttlePB", shuttle_pb()),
        ("Delta-glider", delta_glider(false)),
    ] {
        let (ship, ..) = steering(&design, 1.0);
        let strongest = (ship.plus / ship.inertia).map(f64::to_degrees);
        println!(
            "  {name:<13}{:>5.1}{:>5.1}{:>5.1} degrees per second in a second",
            strongest.x, strongest.y, strongest.z
        );
    }

    println!("Exercise 2");
    let earth = find("Earth").ok_or("a planet")?;
    for altitude in [400e3, 2000e3] {
        let turning = earth.circular_speed(altitude) / (earth.radius + altitude);
        let turning = turning.to_degrees();
        println!(
            "  {:.0} km: {turning:.4} degrees per second, {:.3} degrees behind",
            altitude / 1e3,
            turning / 0.25
        );
    }

    println!("Exercise 3");
    let theirs =
        error(|ship, course, spin| ship.toward(Direction::Prograde, course, spin))?;
    let ours = error(prograde_with_foresight)?;
    println!("  {theirs:.3} degrees behind, and with foresight {ours:.3}");

    println!("Exercise 5");
    let moon = find("Moon").ok_or("a moon")?;
    let gravity = moon.mu() / moon.radius.powi(2);
    let flow = 1250.0 * gravity / 5e4 * 60.0;
    let hours = 5e4 / gravity * (1250.0_f64 / 500.0).ln() / 3600.0;
    println!("  {gravity:.3} m/s², {flow:.2} kg in the first minute, {hours:.1} hours");
    Ok(())
}
