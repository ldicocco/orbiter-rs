// harness: run data timeout=120
//! Chapter 4: where the nose of a Delta-glider comes to rest, how it swings around this
//! angle, the slow waves of its path, what long steps do to it, and level turns.

use std::f64::consts::{PI, SQRT_2, TAU};

use orbiter_core::aerodynamics::{AirControl, AirControls, AirLoad, Posture, Stream};
use orbiter_core::atmosphere::US_STANDARD_1976;
use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::ships::delta_glider;
use orbiter_core::surroundings::Surroundings;
use orbiter_core::vessel::{Design, Group};
use volume_3::flight::{Failure, Flight, Start};
use volume_3::steering::Wish;

/// The Delta-glider with full tanks, in kilograms.
const MASS: f64 = 24_500.0;
const ALTITUDE: f64 = 5e3;

/// The air at 5 km, as it meets a ship at an angle of attack in radians.
fn stream(angle: f64, speed: f64) -> Stream {
    let air = US_STANDARD_1976.at(ALTITUDE);
    Stream {
        velocity: DVec3::new(0.0, -angle.sin(), angle.cos()) * speed,
        density: air.density,
        mach: speed / US_STANDARD_1976.speed_of_sound(ALTITUDE),
    }
}

/// What this air does to a glider that turns its nose with `spin`, in rad/s.
fn load(
    glider: &Design,
    stream: Stream,
    spin: f64,
    [elevator, trim]: [f64; 2],
) -> AirLoad {
    let mut controls = AirControls::default();
    controls.set(AirControl::Elevator, elevator);
    controls.set(AirControl::ElevatorTrim, trim);
    glider.airframe.load(&Posture {
        stream,
        spin: DVec3::X * spin,
        controls,
        states: &[],
        stopping: DVec3::INFINITY,
        bulk: 0.0,
    })
}

// ANCHOR: trimmed
/// The angle of attack in radians at which the air does not turn the ship.
fn trimmed(glider: &Design, controls: [f64; 2]) -> f64 {
    let torque = |angle| load(glider, stream(angle, 150.0), 0.0, controls).torque.x;
    let [mut low, mut high] = [-10f64, 20.0].map(f64::to_radians);
    // Below the right angle the nose is pushed up, and above it down.
    while high - low > 1e-9 {
        let middle = (low + high) / 2.0;
        if torque(middle) > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low + high) / 2.0
}
// ANCHOR_END: trimmed

/// The speed at which the lift at this angle carries the ship.
fn steady(glider: &Design, angle: f64, controls: [f64; 2]) -> f64 {
    let load = load(glider, stream(angle, 100.0), 0.0, controls);
    let across = DVec3::new(0.0, angle.cos(), angle.sin());
    100.0 * (MASS * STANDARD_GRAVITY / load.force.dot(across)).sqrt()
}

/// The moments at which a value goes through its highest points.
fn crests(values: &[(f64, f64)]) -> impl Iterator<Item = f64> {
    let threes = values.windows(3);
    threes
        .filter(|three| three[0].1 < three[1].1 && three[1].1 >= three[2].1)
        .map(|three| three[1].0)
}

// ANCHOR: once
/// The angle of attack after some seconds, if the torque is computed once per step.
fn once_per_step(glider: &Design, start: Trimmed, seconds: f64, step: f64) -> f64 {
    let inertia = glider.inertia.unwrap_or(DVec3::ONE).x * MASS;
    let mut angle = start.angle + PUSH;
    let mut spin = 0.0;
    for _ in 0..(seconds / step).round() as u32 {
        let stream = stream(angle, start.speed);
        let torque = load(glider, stream, spin, start.controls).torque.x;
        let acceleration = torque / inertia;
        angle += (spin + acceleration * step / 2.0) * step;
        spin += acceleration * step;
    }
    angle
}
// ANCHOR_END: once

/// The nose of the glider is pushed up by so much, in radians.
const PUSH: f64 = 5.0 * TAU / 360.0;

/// A steady glide.
#[derive(Clone, Copy)]
struct Trimmed {
    controls: [f64; 2],
    angle: f64,
    speed: f64,
}

/// A glider in the simulator, a little too fast or with its nose too high.
fn begin(
    orbiter: &Installation,
    glide: Trimmed,
    [faster, higher]: [f64; 2],
) -> Result<Flight, Failure> {
    let start = Start {
        speed: glide.speed * faster,
        attack: (glide.angle + higher).to_degrees(),
        notes: "TRIM 1",
        ..Start::default()
    };
    start.begin(orbiter)
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let glider = delta_glider(false);

    println!("where the nose comes to rest, and the speed at 5 km with full tanks");
    println!("  elevator   trim    angle     speed   lift/drag");
    for controls in [
        [-0.1, 0.0],
        [0.0, 0.0],
        [0.0, 0.5],
        [0.0, 1.0],
        [0.25, 1.0],
        [0.5, 1.0],
        [0.75, 1.0],
        [1.0, 1.0],
    ] {
        let angle = trimmed(&glider, controls);
        let speed = steady(&glider, angle, controls);
        let load = load(&glider, stream(angle, speed), 0.0, controls);
        let along = DVec3::new(0.0, -angle.sin(), angle.cos());
        let across = DVec3::new(0.0, angle.cos(), angle.sin());
        println!(
            "  {:>8}{:>7}{:>8.2}°{speed:>6.0} m/s{:>12.1}",
            controls[0],
            controls[1],
            angle.to_degrees(),
            load.force.dot(across) / -load.force.dot(along)
        );
    }

    let controls = [0.0, 1.0];
    let angle = trimmed(&glider, controls);
    let speed = steady(&glider, angle, controls);
    let glide = Trimmed {
        controls,
        angle,
        speed,
    };
    println!("\nthe nose, 5 degrees too high at the start");
    let mut flight = begin(&orbiter, glide, [1.0, PUSH])?;
    let mut angles = Vec::new();
    for tick in 1..=600 {
        flight.wait(0.01, 0.01);
        let attack = flight.around().stream.angle_of_attack().to_degrees();
        angles.push((f64::from(tick) * 0.01, attack));
        if tick % 50 == 0 {
            print!("  {:.1} s {attack:>5.2}°", f64::from(tick) * 0.01);
        }
        if tick % 200 == 0 {
            println!();
        }
    }
    let first = crests(&angles).next().ok_or("a swing")?;
    println!("  back at its highest point after {first:.2} s");
    // ANCHOR: spring
    let torque = |angle| load(&glider, stream(angle, speed), 0.0, controls).torque.x;
    let stiffness = (torque(angle - 0.01) - torque(angle + 0.01)) / 0.02;
    let inertia = glider.inertia.ok_or("an inertia")?.x * MASS;
    let period = TAU / (stiffness / inertia).sqrt();
    // ANCHOR_END: spring
    println!("  as a spring without friction: {period:.2} s");

    println!("\nthe path, 35 % too fast at the start");
    let mut flight = begin(&orbiter, glide, [1.35, 0.0])?;
    let mut path = Vec::new();
    for second in 1..=180 {
        flight.wait(1.0, 0.1);
        let around = flight.around();
        path.push((f64::from(second), around.velocity.y));
        if second % 15 == 0 {
            println!(
                "  {second:>3} s{:>7.0} m{:>5.0} m/s, {:>+6.1} m/s upward",
                around.altitude,
                around.speed(),
                around.velocity.y
            );
        }
    }
    let [one, other] = [0, 1].map(|index| crests(&path).nth(index));
    let period = other.ok_or("two waves")? - one.ok_or("a wave")?;
    println!("  {period:.0} s from the fastest climb to the next");
    println!(
        "  Lanchester: {:.0} s for {speed:.0} m/s",
        SQRT_2 * PI * speed / STANDARD_GRAVITY
    );

    println!("\nthe angle of the swinging nose with long steps: errors in degrees");
    println!("          once per step          in pieces");
    println!("  step   after 4 s     20 s   after 4 s     20 s");
    let simulated = |seconds, step| -> Result<f64, Failure> {
        let mut flight = begin(&orbiter, glide, [1.0, PUSH])?;
        flight.wait(seconds, step);
        Ok(flight.around().stream.angle_of_attack())
    };
    let times = [4.0, 20.0];
    let exact = times.map(|time| once_per_step(&glider, glide, time, 1e-4));
    let ours = [simulated(times[0], 0.01)?, simulated(times[1], 0.01)?];
    for step in [0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0] {
        print!("  {step:>4}");
        for (time, exact) in times.into_iter().zip(exact) {
            let error = once_per_step(&glider, glide, time, step) - exact;
            print!("{:>10.3}", error.to_degrees().abs());
        }
        print!("  ");
        for (time, exact) in times.into_iter().zip(ours) {
            let error = simulated(time, step)? - exact;
            print!("{:>10.3}", error.to_degrees().abs());
        }
        println!();
    }

    println!("\nturns at 5 km with 180 m/s, flown by a program");
    println!(
        "  bank      speed   angle of attack   degrees per second   formula    radius"
    );
    for bank in [15.0, 30.0, 45.0, 60.0] {
        turn(&orbiter, &glider, bank)?;
    }
    Ok(())
}

// ANCHOR: turn
/// A level turn with a bank in degrees.
fn turn(orbiter: &Installation, glider: &Design, bank: f64) -> Result<(), Failure> {
    let start = Start {
        speed: 180.0,
        attack: 3.0,
        ..Start::default()
    };
    let mut flight = start.begin(orbiter)?;
    let wing = &glider.airframe.airfoils[0];
    let level = |flight: &Flight| {
        let around = flight.around();
        let pressure = around.stream.dynamic_pressure();
        // The lift carries the ship and stops every climb.
        let up = STANDARD_GRAVITY - 0.3 * around.velocity.y;
        let lift = flight.mass() * up / f64::to_radians(bank).cos();
        let needed = lift / (pressure * wing.area);
        let angles = (0..200).map(|tenth| f64::from(tenth) / 10.0);
        let mut enough = angles.filter(|degrees| {
            wing.profile
                .at(degrees.to_radians(), around.stream.mach)
                .lift
                > needed
        });
        Some(Wish {
            attack: enough.next().unwrap_or(20.0),
            bank,
        })
    };
    // More lift costs more drag, and that needs more thrust.
    let part = 0.1 + 0.06 * f64::to_radians(bank).cos().powi(-2);
    flight.throttle(Group::Main, part);
    flight.fly(20.0, level);
    let before = flight.around();
    flight.fly(10.0, level);
    let after = flight.around();
    let course =
        |around: &Surroundings| around.velocity.x.atan2(around.velocity.z).to_degrees();
    let turned = (course(&before) - course(&after)).rem_euclid(360.0) / 10.0;
    // ANCHOR_END: turn
    let speed = (before.speed() + after.speed()) / 2.0;
    let rate = STANDARD_GRAVITY * f64::to_radians(bank).tan() / speed;
    println!(
        "  {bank:>3}°{speed:>7.0} m/s{:>17.1}°{turned:>21.2}{:>10.2}{:>8.0} m",
        after.stream.angle_of_attack().to_degrees(),
        rate.to_degrees(),
        speed / turned.to_radians(),
    );
    Ok(())
}
