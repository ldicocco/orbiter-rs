// harness: run data timeout=120
//! Chapter 3: a wing and its numbers, the slowest speed on four worlds, the forces on a
//! whole Delta-glider, and a glide over the Atlantic Ocean.

use orbiter_core::aerodynamics::{AirControl, AirControls, Posture, Stream};
use orbiter_core::atmosphere::{MARS_2006, US_STANDARD_1976, VENUS_2006};
use orbiter_core::bodies::find;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::ships::delta_glider as whole_ship;
use orbiter_core::vessel::Device;
use orbiter_sim::air::Wings;
use orbiter_sim::animations::{Turn, operate};
use volume_3::flight::{Failure, Start};
use volume_3::simple::SimpleAir;
use volume_3::wing::{delta_glider, slowest};

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("the wing of the Delta-glider at Mach 0.3");
    println!("  angle     lift     drag   lift/drag   moment");
    for degrees in [
        -10.0, -2.0, 0.0, 3.0, 6.0, 10.0, 15.0, 20.0, 25.0, 40.0, 60.0,
    ] {
        let wing = delta_glider(f64::to_radians(degrees), 0.3);
        // Adding zero turns -0 into 0.
        println!(
            "  {degrees:>4}°{:>9.3}{:>9.3}{:>12.1}{:>9.4}",
            wing.lift + 0.0,
            wing.drag,
            wing.lift / wing.drag + 0.0,
            (wing.moment * 1e4).round() / 1e4 + 0.0
        );
    }

    println!("\nslowest flight of 15 tonnes");
    let titan = SimpleAir::of("Titan").ok_or("Titan has air")?;
    for (name, air) in [
        ("Earth", US_STANDARD_1976.at(0.0)),
        ("Mars", MARS_2006.at(0.0)),
        ("Venus", VENUS_2006.at(0.0)),
        ("Titan", titan.at(0.0)),
    ] {
        let gravity = find(name).ok_or("a known body")?.surface_gravity();
        let speed = slowest(15e3 * gravity, air.density);
        println!(
            "  {name:<6}{speed:>7.1} m/s ={:>5.0} km/h, in air of {:.3} kg/m³",
            speed * 3.6,
            air.density
        );
    }

    println!("\na whole Delta-glider at 200 m/s, 5 km high");
    println!("              lift, kN   drag, kN   torque, kN m");
    // ANCHOR: whole
    let glider = whole_ship(false);
    let air = US_STANDARD_1976.at(5e3);
    let mut states = vec![0.0; glider.animations.list.len()];
    let mut print = |name, degrees: f64, [gear, elevator]: [f64; 2]| {
        let (sine, cosine) = degrees.to_radians().sin_cos();
        // The landing gear is the first animation of the ship.
        states[0] = gear;
        let mut controls = AirControls::default();
        controls.set(AirControl::Elevator, elevator);
        let load = glider.airframe.load(&Posture {
            stream: Stream {
                velocity: DVec3::new(0.0, -sine, cosine) * 200.0,
                density: air.density,
                mach: 200.0 / US_STANDARD_1976.speed_of_sound(5e3),
            },
            spin: DVec3::ZERO,
            controls,
            states: &states,
            stopping: DVec3::INFINITY,
            bulk: 0.0,
        });
        let along = DVec3::new(0.0, -sine, cosine);
        let across = DVec3::new(0.0, cosine, sine);
        println!(
            "  {name:<11}{:>9.1}{:>11.1}{:>15.1}",
            load.force.dot(across) / 1e3,
            -load.force.dot(along) / 1e3,
            load.torque.x / 1e3,
        );
    };
    print("0 degrees", 0.0, [0.0; 2]);
    print("6 degrees", 6.0, [0.0; 2]);
    print("gear down", 6.0, [1.0, 0.0]);
    print("elevator up", 6.0, [0.0, 1.0]);
    // ANCHOR_END: whole

    println!("\na flight from 5 km, after 30 s without engines");
    // ANCHOR: glide
    let start = Start {
        attack: 6.0,
        ..Start::default()
    };
    for (name, has_wings, gear) in [
        ("with wings", true, false),
        ("gear down", true, true),
        ("without", false, false),
    ] {
        let mut flight = start.begin(&orbiter)?;
        flight.steer(AirControl::ElevatorTrim, 1.0);
        if !has_wings {
            let mut ship = flight.app.world_mut().entity_mut(flight.ship);
            ship.insert(Wings::default());
        }
        if gear {
            let world = flight.app.world_mut();
            operate(world, flight.ship, Device::Gear, Turn::Open);
        }
        let begin = flight.around();
        flight.wait(30.0, 0.1);
        let end = flight.around();
        // ANCHOR_END: glide
        let radius = begin.place.radius - begin.altitude;
        let way = begin.place.course_to(end.place).angle * radius;
        println!(
            "  {name:<11}{:>7.0} m down, {way:>6.0} m ahead, {:>4.0} m/s",
            begin.altitude - end.altitude,
            end.speed(),
        );
    }
    Ok(())
}
