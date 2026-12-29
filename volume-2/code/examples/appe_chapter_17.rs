// harness: run data
//! The numbers for the answers to the exercises of Chapter 17.

use orbiter_core::bodies::{Body, find};
use orbiter_core::constants::DAY;
use orbiter_core::elements::Orbit;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::{StateVector, pull};
use volume_2::flight::Failure;
use volume_2::voyage::{Plan, TO_THE_MOON, Voyage};

/// Exercise 2: what a second changes at the Moon.
fn one_second(voyage: &Voyage, plan: Plan) {
    let late = Plan {
        wait: plan.wait + 1.0,
        ..plan
    };
    let [now, later] = [plan, late].map(|plan| voyage.fly(plan)[0]);
    let mu = now.orbit.mu;
    // Far from the Moon only this speed is left, and with it the ship would pass at this
    // distance if the Moon did not pull.
    for visit in [now, later] {
        let far = (-mu / visit.orbit.elements.semi_major_axis).sqrt();
        let aside = visit.momentum.length() / far / 1e3;
        let lowest = visit.orbit.periapsis_distance() / 1e3;
        println!("{far:.0} m/s, {aside:.0} km aside, {lowest:.0} km at the lowest");
    }
}

/// Exercise 3: behind the Moon instead of ahead of it.
fn behind(voyage: &mut Voyage) -> Result<(), Failure> {
    for is_ahead in [true, false] {
        voyage.is_ahead = is_ahead;
        let plan = voyage.search(voyage.two_pieces(3.0)).ok_or("no way")?;
        let [visit, home] = voyage.fly(plan);
        let speed = voyage.capture(&visit.orbit);
        let nearest = home.orbit.periapsis_distance() / 1e3;
        let side = if is_ahead { "ahead" } else { "behind" };
        println!(
            "{side:<6} start after {:.1} s, brake {speed:.0} m/s; later {nearest:.0} km from the Earth",
            plan.wait,
        );
    }
    voyage.is_ahead = true;
    Ok(())
}

// ANCHOR: step
/// One step of the classic method for a ship that falls toward the Earth. `is_late` is the
/// original's order of the lines.
fn step(ship: StateVector, mu: f64, step: f64, is_late: bool) -> StateVector {
    let fall = |place: DVec3| pull(-place, mu);
    let StateVector { position, velocity } = ship;
    let half = step / 2.0;
    let a0 = fall(position);
    let v1 = velocity + a0 * half;
    let a1 = fall(position + velocity * half);
    let v2 = velocity + a1 * half;
    let a2 = fall(position + v1 * half);
    let v3 = velocity + a2 * step;
    let next = position + (velocity + 2.0 * (v1 + v2) + v3) * step / 6.0;
    let base = if is_late { next } else { position };
    let a3 = fall(base + v2 * step);
    StateVector {
        position: next,
        velocity: velocity + (a0 + 2.0 * (a1 + a2) + a3) * step / 6.0,
    }
}
// ANCHOR_END: step

/// Exercise 4: the way out with both orders of the lines, without the Moon.
fn order(earth: &Body) {
    let radius = earth.radius + 265e3;
    let start = StateVector {
        position: DVec3::X * radius,
        velocity: DVec3::Z * (earth.circular_speed(265e3) + 3_140.6),
    };
    let orbit = Orbit::from_state(start, earth.mu());
    println!("m/s per step  steps  error, km  in the original's order, km");
    for change in [10.0, 5.0, 2.5] {
        let fly = |is_late: bool| {
            let (mut ship, mut time, mut steps) = (start, 0.0, 0);
            while time < 2.8 * DAY {
                let pull = earth.mu() / ship.position.length_squared();
                let length = (change / pull).min(2.8 * DAY - time);
                ship = step(ship, earth.mu(), length, is_late);
                time += length;
                steps += 1;
            }
            let error = ship.position - orbit.state_at(time).position;
            (steps, error.length() / 1e3)
        };
        let [(steps, good), (_, late)] = [false, true].map(fly);
        println!("{change:>12} {steps:>6} {good:>10.4} {late:>28.0}");
    }
}

// ANCHOR: circles
/// Exercise 5: where a circle around the Moon is cheapest.
fn circles(moon: &Body) {
    // The speed far away from the Moon, from exercise 2.
    let far = 1_112_f64;
    println!("altitude, km  burn, m/s");
    let best = 2.0 * moon.mu() / far.powi(2) - moon.radius;
    for altitude in [100e3, 1_000e3, 3_000e3, best, 12_000e3] {
        let circle = moon.circular_speed(altitude);
        let burn = far.hypot(circle * std::f64::consts::SQRT_2) - circle;
        println!("{:>12.0} {burn:>10.0}", altitude / 1e3);
    }
}
// ANCHOR_END: circles

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let mut voyage =
        Voyage::begin(&Installation::new(folder), TO_THE_MOON, ["Earth", "Moon"])?;
    let plan = voyage.search(voyage.two_pieces(3.0)).ok_or("no way")?;
    let arrival = voyage.fly(plan)[0].date;
    let [now, then] = [voyage.date(), arrival].map(|date| {
        let state = voyage.goal_at(date);
        (state.velocity.length() / state.position.length() * DAY).to_degrees()
    });
    println!("the Moon: {now:.2}° per day now, {then:.2}° at the arrival");
    println!();
    one_second(&voyage, plan);
    println!();
    behind(&mut voyage)?;
    println!();
    let [earth, moon] = ["Earth", "Moon"].map(|name| find(name).expect("a body"));
    order(earth);
    println!();
    circles(moon);
    Ok(())
}
