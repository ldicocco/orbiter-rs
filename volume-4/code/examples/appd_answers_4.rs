// harness: run data timeout=60
//! Answers to the exercises of Volume 4, Chapter 4.

use orbiter_core::ball::Layout;
use orbiter_core::files::Installation;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::parachute::sinking_speed;
use orbiter_core::ships::shuttle_a::{container, shuttle_a};
use orbiter_core::system::System;
use orbiter_sim::autopilots::{Autopilot, Program};
use orbiter_sim::cargo::{put_in_place, switch_clamp};
use orbiter_sim::engines::put_lever;
use orbiter_sim::pilot::Lever;
use volume_3::flight::{Failure, Flight};

/// The gravity of the Earth and of the Moon, in m/s².
const EARTH: f64 = 9.82;
const MOON: f64 = 1.62;
/// Both hover engines in a vacuum, and both pods, in newtons.
const HOVER: f64 = 1_489_950.0;
const PODS: f64 = 770e3;

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let ship = shuttle_a();
    let load = container();
    println!("1. six containers on the hover engines alone");
    let engine = ship.thrusters[2].engine;
    let force = 2.0 * engine.force(1.0, 101.3e3).length();
    let small = ship.tanks[1].capacity;
    let fuel = force / EARTH - ship.empty_mass - 6.0 * load.empty_mass - small;
    println!(
        "   {:.0} kN carry {:.1} t, and {:.1} t of it may be fuel",
        force / 1e3,
        force / EARTH / 1e3,
        fuel / 1e3
    );
    let burn = HOVER / engine.exhaust_speed;
    println!("   it burns {burn:.1} kg/s: {:.0} s", fuel / burn);

    println!("\n2. hovering and pushing with the pods above the Moon");
    let mass = 87_200.0;
    let angle = 180.0 - (mass * MOON / PODS).asin().to_degrees();
    let ahead = -PODS * angle.to_radians().cos() / mass;
    println!("   at {angle:.1}° they carry the ship, and push it with {ahead:.2} m/s²");

    println!("\n3. a container on its large parachute");
    let area = 0.025 * 2500.0;
    let system = System::read(&orbiter, "Sol")?;
    for (name, gravity) in [("Earth", EARTH), ("Mars", 3.73)] {
        let body = &system.bodies[system.index(name).ok_or("a planet")?];
        let air = body.atmosphere().ok_or("air")?.on_the_ground();
        let density = air.density;
        let speed = sinking_speed(load.empty_mass, gravity, density, area);
        println!("   {name:<5} {density:.4} kg/m³ {speed:>5.0} m/s");
    }
    let wanted = 2.0 * load.empty_mass * EARTH / (1.225 * 5.0 * 5.0);
    let radius = (wanted / 1.5 / std::f64::consts::PI).sqrt();
    println!(
        "   for 5 m/s: {wanted:.0} m², a circle {:.0} m wide",
        2.0 * radius
    );
    let canopies = 1.5 * 2.0 * std::f64::consts::PI * 12.5_f64.powi(2);
    let speed = sinking_speed(load.empty_mass, EARTH, 1.225, canopies);
    println!("   two canopies of 25 m: {canopies:.0} m² and {speed:.1} m/s");

    println!("\n4. ways to load a ship with full tanks");
    // ANCHOR: load
    let hook = load.attachments[0].place;
    // Where a container is, to the right and ahead.
    let places = ship.attachments.iter().map(|hold| {
        let aside = hold.place.x - hook.x * hold.place.x.signum();
        DVec2::new(aside, hold.place.z - hook.z)
    });
    let places: Vec<_> = places.collect();
    let center = |loaded: u32| {
        let held = places.iter().enumerate();
        let held = held.filter(|(hold, _)| loaded & (1 << hold) != 0);
        let moment: DVec2 = held.map(|(_, place)| load.empty_mass * *place).sum();
        moment / (mass + load.empty_mass * f64::from(loaded.count_ones()))
    };
    // What the small thrusters can hold: two of them on arms of 6 and of 15 meters.
    let most = 9000.0 * DVec2::new(6.011, 15.0);
    let ways = 0..1 << places.len();
    let is_level = |way: &u32| (HOVER * center(*way)).abs().cmple(most).all();
    let is_straight = |way: &u32| HOVER * center(*way).x.abs() <= most.x;
    let level = ways.clone().filter(is_level).count();
    let straight = ways.clone().filter(is_straight).count();
    // ANCHOR_END: load
    println!(
        "   {level} of {} with both hover levers together",
        ways.len()
    );
    println!("   {straight} with one lever for each");
    let aside = ways.map(|way| center(way).x.abs()).fold(0.0, f64::max);
    println!(
        "   at most {aside:.2} m to a side: {:.0} kN·m, and the pods have {:.0}",
        HOVER * aside / 1e3,
        PODS / 2.0 * 6.972 / 1e3
    );

    println!("\n5. the nose turns to the side by 1°");
    println!("   pitch    yaw, upright    yaw, lying");
    // ANCHOR: zenith
    for degrees in [0.0_f64, 60.0, 85.0, 89.0] {
        let (up, ahead) = degrees.to_radians().sin_cos();
        let (aside, rest) = 1_f64.to_radians().sin_cos();
        let nose = DVec3::new(aside, rest * up, rest * ahead);
        let [upright, lying] = [Layout::Upright, Layout::Lying]
            .map(|layout| layout.toward(nose).yaw.to_degrees());
        println!("   {degrees:>4}°{upright:>15.1}°{lying:>13.1}°");
    }
    // ANCHOR_END: zenith

    println!("\n6. HLEVEL without air, and after a second a container falls");
    let scenario = orbiter.read("Scenarios/Shuttle-A/Shuttle-A Drop.scn")?.text;
    println!("             in the center        in its place");
    println!("   seconds       nose    bank       nose    bank");
    let mut flights = Vec::new();
    for is_in_place in [false, true] {
        let mut flight =
            Flight::begin_in(&orbiter, &scenario, |system| system.without_air())?;
        let ship = flight.ship;
        // ANCHOR: release
        let world = flight.app.world_mut();
        put_in_place(world, is_in_place);
        put_lever(world, ship, Lever::Pods, None, 0.0);
        if is_in_place {
            put_lever(world, ship, Lever::Hover, Some(0), 0.748);
        }
        if let Some(mut autopilot) = world.get_mut::<Autopilot>(ship) {
            autopilot.start(Program::HoldLevel);
        }
        flight.wait(1.0, 0.02);
        switch_clamp(flight.app.world_mut(), ship, 0);
        // ANCHOR_END: release
        flights.push(flight);
    }
    for second in 1..=6 {
        print!("   {second:>7}");
        for flight in &mut flights {
            let angles = flight.around().angles;
            let [nose, bank] = [angles.pitch, angles.bank].map(f64::to_degrees);
            print!("{nose:>11.1}°{bank:>7.1}°");
            flight.wait(1.0, 0.02);
        }
        println!();
    }
    Ok(())
}
