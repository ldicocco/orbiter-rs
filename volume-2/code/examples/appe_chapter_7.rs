// harness: run
//! Appendix E: the numbers in the answers to the exercises of Chapter 7.

use orbiter_core::bodies::find;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::engine::{burn_time, gain, propellant};
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::vessel::Design;

type Failure = Box<dyn std::error::Error>;

fn main() -> Result<(), Failure> {
    let earth = find("Earth").ok_or("a planet")?;
    let mu = earth.mu();
    let radius = earth.radius + 2e6;
    let speed = earth.circular_speed(2e6);
    let burn = |change: f64| {
        let time = burn_time(3e4, 5e4, 1250.0, change);
        let part = propellant(5e4, 1250.0, change) / 750.0;
        format!(
            "{change:.0} m/s, {time:.0} s, {:.1} % of the tank",
            part * 100.0
        )
    };

    println!("Exercise 1");
    println!("  circular speed {speed:.1} m/s");
    println!("  to escape: {}", burn(speed * (2_f64.sqrt() - 1.0)));

    println!("Exercise 2");
    let lowest = earth.radius + 100e3;
    let axis = (radius + lowest) / 2.0;
    let slower = (mu * (2.0 / radius - 1.0 / axis)).sqrt();
    println!("  to sink to 100 km: {}", burn(speed - slower));

    println!("Exercise 4");
    // ANCHOR: visit
    let circle = Orbit::new(
        Elements {
            semi_major_axis: radius,
            ..Elements::default()
        },
        mu,
    );
    let start = circle.state_at(0.0);
    let directions = |state: orbiter_core::gravity::StateVector| {
        let up = state.position.normalize();
        [state.velocity.normalize(), up]
    };
    // How far ahead of the ship and above it a station is that was 200 m ahead.
    let miss = |push: [f64; 2], time: f64| {
        let [forward, up] = directions(start);
        let mut ship = start;
        ship.velocity += push[0] * forward + push[1] * up;
        let ship = Orbit::from_state(ship, mu).state_at(time);
        let ahead: f64 = 200.0 / (radius * circle.mean_motion);
        let station = circle.state_at(time + ahead);
        let way: DVec3 = station.position - ship.position;
        directions(ship).map(|direction| way.dot(direction))
    };
    for push in [[0.8, 0.0], [0.8, -0.17]] {
        let [ahead, above] = miss(push, 250.0);
        println!("  {push:?} m/s: {ahead:.1} m ahead, {above:.1} m above");
    }
    // ANCHOR_END: visit

    println!("Exercise 5");
    // ANCHOR: tug
    let own = Installation::new(env!("CARGO_MANIFEST_DIR"));
    let tug = Design::read(&own, "Tug")?;
    let full = tug.empty_mass + tug.tanks[0].capacity;
    println!(
        "  {} engines in {} groups, {:.1} km/s, {:.1} m/s² at the start",
        tug.thrusters.len(),
        tug.groups.len(),
        gain(tug.thrusters[0].engine.exhaust_speed, full, tug.empty_mass) / 1e3,
        tug.thrusters[0].engine.thrust / full,
    );
    // ANCHOR_END: tug
    Ok(())
}
