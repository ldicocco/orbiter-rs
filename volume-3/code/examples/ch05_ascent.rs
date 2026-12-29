// harness: run data timeout=120
//! Chapter 5: a rocket climbs to an orbit and pays its bill, with a small and with a
//! large push to the side, and a Delta-glider does the same with wings.

use orbiter_core::atmosphere::US_STANDARD_1976;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use volume_3::climb::Climb;
use volume_3::flight::{Failure, Flight, Start};
use volume_3::rocket::{self, Rocket};

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    launch()?;
    pushes()?;
    println!("\na Delta-glider climbs to 200 km, 28.6° of inclination");
    println!("  time   altitude      speed    nose   angle of attack   ½ϱv²");
    let first = glide(&orbiter, [28.6, 40.0], true)?;
    println!("its bill, in m/s over the ground");
    first.print();
    println!("\nother paths of the glider");
    println!("  steepest     engines   gravity   air   nozzles   steering   fuel left");
    for steepest in [10.0, 20.0, 30.0, 40.0, 50.0, 60.0] {
        let arrived = glide(&orbiter, [28.6, steepest], false)?;
        let bill = arrived.bill;
        println!(
            "  {steepest:>7}°{:>12.0}{:>10.0}{:>6.0}{:>10.0}{:>11.0}{:>9.0} kg",
            bill.engines,
            bill.gravity,
            bill.drag,
            bill.nozzles,
            bill.steering,
            arrived.fuel
        );
    }
    println!("\nwhere to go for an inclination, from 28.6° north");
    println!("  wanted   heading   engines   inclination of the orbit");
    for inclination in [28.6, 40.0, 51.6, 70.0, 90.0] {
        let arrived = glide(&orbiter, [inclination, 40.0], false)?;
        println!(
            "  {inclination:>5}°{:>9.1}°{:>6.0} m/s{:>14.2}°",
            arrived.heading, arrived.bill.engines, arrived.inclination
        );
    }
    if let Some(path) = std::env::args().nth(2) {
        std::fs::write(path, on_the_way(&orbiter)?)?;
    }
    Ok(())
}

/// A glider in the middle of its climb, as a scenario for the simulator.
fn on_the_way(orbiter: &Installation) -> Result<String, Failure> {
    let climb = Climb {
        altitude: 200e3,
        inclination: 28.6,
        steepest: 40.0,
    };
    let mut flight = TAKE_OFF.begin(orbiter)?;
    climb.fly_for(150.0, &mut flight, |_, _| ());
    flight.save()
}

// ANCHOR: launch
/// The rocket on its way.
fn launch() -> Result<(), Failure> {
    let climb: Vec<rocket::Climb> = Rocket::default().launch(0.1).collect();
    let find =
        |wanted: &dyn Fn(&rocket::Climb) -> bool| climb.iter().find(|now| wanted(now));
    let staging = find(&|now| now.second_stage).ok_or("a second stage")?;
    let pressures = climb.iter().map(rocket::Climb::dynamic_pressure);
    let most = pressures.fold(0.0, f64::max);
    let hardest = find(&|now| now.dynamic_pressure() == most).ok_or("a moment")?;
    let end = climb.last().ok_or("an end")?;
    // ANCHOR_END: launch
    println!("a rocket with two stages");
    println!("  time   altitude      speed   above the horizon     mass");
    let mut moments: Vec<_> = climb.iter().step_by(600).collect();
    moments.extend([staging, end]);
    moments.sort_by(|a, b| a.time.total_cmp(&b.time));
    for now in moments {
        let angle = now.velocity.y.atan2(now.velocity.x).to_degrees();
        println!(
            "{:>4.0} s{:>8.1} km{:>7.0} m/s{:>19.1}°{:>7.1} t",
            now.time,
            now.altitude / 1e3,
            now.velocity.length(),
            if now.time == 0.0 { 90.0 } else { angle },
            now.mass / 1e3
        );
    }
    println!(
        "½ϱv² is largest after {:.0} s: {:.1} kPa at {:.1} km and Mach {:.2}",
        hardest.time,
        most / 1e3,
        hardest.altitude / 1e3,
        hardest.velocity.length() / US_STANDARD_1976.speed_of_sound(hardest.altitude)
    );
    println!("the bill, in m/s");
    let speed = end.velocity.length();
    let losses = [end.gravity_loss, end.drag_loss, end.steering_loss];
    let sum = speed + losses.iter().sum::<f64>();
    for (name, part) in ["speed", "gravity", "air", "steering"]
        .into_iter()
        .zip([speed].into_iter().chain(losses))
    {
        println!("  {name:<10}{part:>6.0}");
    }
    let given = Rocket::default().stages.map(|stage| stage.exhaust);
    let [first, second] = Rocket::default().stages;
    let engines = given[0] * (first.mass / (first.mass - first.propellant)).ln()
        + given[1] * (second.mass / end.mass).ln();
    println!("  sum       {sum:>6.0}   engines {engines:.0}");
    Ok(())
}

// ANCHOR: pushes
/// The same rocket, pushed to the side a little less or a little more.
fn pushes() -> Result<(), Failure> {
    println!("\nhow far the rocket leans over after the start");
    println!("   push   at the staging   gravity   air   largest ½ϱv²   end");
    for push in [1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0] {
        let rocket = Rocket {
            push,
            ..Rocket::default()
        };
        print!("  {push:>4.1}°");
        outcome(&rocket)?;
    }
    println!("the same with 2°, and less thrust while the air is hard");
    for limit in [30.0, 27.0, 24.0, 21.0] {
        let rocket = Rocket {
            hardest: limit * 1e3,
            ..Rocket::default()
        };
        print!("  {limit} kPa");
        outcome(&rocket)?;
    }
    Ok(())
}
// ANCHOR_END: pushes

fn outcome(rocket: &Rocket) -> Result<(), Failure> {
    let climb: Vec<_> = rocket.launch(0.1).collect();
    let staging = climb.iter().find(|now| now.second_stage);
    let staging = staging.ok_or("a second stage")?;
    let end = climb.last().ok_or("an end")?;
    let pressures = climb.iter().map(rocket::Climb::dynamic_pressure);
    print!(
        "{:>7.1} km{:>5.0}°{:>9.0}{:>7.0}{:>11.1} kPa",
        staging.altitude / 1e3,
        staging.velocity.y.atan2(staging.velocity.x).to_degrees(),
        end.gravity_loss,
        end.drag_loss,
        pressures.fold(0.0, f64::max) / 1e3
    );
    let [_, second] = rocket.stages;
    let left = end.mass - (second.mass - second.propellant);
    let missing = end.circular_speed() - end.velocity.x;
    if end.altitude < 10e3 {
        println!("   in the sea after {:.0} s", end.time);
    } else if left < 50.0 {
        println!("   empty, {missing:.0} m/s too slow");
    } else {
        println!("   in orbit, {left:.0} kg left");
    }
    Ok(())
}

/// How a glider arrived.
struct Arrived {
    bill: volume_3::climb::Bill,
    speed: f64,
    heading: f64,
    inclination: f64,
    fuel: f64,
}

impl Arrived {
    fn print(&self) {
        let bill = self.bill;
        for (name, part) in [
            ("engines", bill.engines),
            ("gravity", -bill.gravity),
            ("air", -bill.drag),
            ("nozzles", -bill.nozzles),
            ("steering", -bill.steering),
            ("left", bill.rest()),
            ("gained", self.speed),
        ] {
            println!("  {name:<10}{part:>6.0}");
        }
        println!("the small thrusters used {:.0} m/s", bill.thrusters);
    }
}

// ANCHOR: glide
/// Just above the runway, in the light of an afternoon.
const TAKE_OFF: Start = Start {
    date: 51_544.8,
    class: "DeltaGlider",
    body: "Earth",
    place: [-80.7, 28.6],
    altitude: 100.0,
    heading: 90.0,
    speed: 150.0,
    climb: 5.0,
    attack: 6.0,
    notes: "",
};

/// A Delta-glider that has just left its runway climbs to 200 kilometers.
fn glide(
    orbiter: &Installation,
    [inclination, steepest]: [f64; 2],
    tell: bool,
) -> Result<Arrived, Failure> {
    let climb = Climb {
        altitude: 200e3,
        inclination,
        steepest,
    };
    let mut start = TAKE_OFF;
    // The ground moves toward the east with 409 m/s.
    let missing = climb.missing(28.6f64.to_radians(), 7784.0, DVec3::X * 409.0);
    start.heading = missing.x.atan2(missing.y).to_degrees();
    let mut flight = start.begin(orbiter)?;
    let empty = flight.mass() - 12_900.0;
    let report = |time: f64, flight: &Flight| {
        if tell && time % 60.0 < 0.05 {
            row(time, flight);
        }
    };
    let bill = climb.fly(&mut flight, report);
    // ANCHOR_END: glide
    let orbit = flight.orbit();
    if tell {
        let radius = 6371.01e3;
        println!(
            "in orbit: {:.0} x {:.0} km",
            (orbit.periapsis_distance() - radius) / 1e3,
            (orbit.apoapsis_distance().ok_or("an ellipse")? - radius) / 1e3
        );
    }
    let velocity = flight.velocity();
    let latitude = flight.around().place.latitude;
    let east = velocity.x / velocity.x.hypot(velocity.z);
    Ok(Arrived {
        bill,
        speed: flight.around().speed() - start.speed,
        heading: start.heading,
        inclination: (latitude.cos() * east).acos().to_degrees(),
        fuel: flight.mass() - empty,
    })
}

fn row(time: f64, flight: &Flight) {
    let around = flight.around();
    println!(
        "{time:>4.0} s{:>8.1} km{:>7.0} m/s{:>7.1}°{:>17.1}°{:>8.1} kPa",
        around.altitude / 1e3,
        around.speed(),
        around.angles.pitch.to_degrees(),
        around.stream.angle_of_attack().to_degrees(),
        around.stream.dynamic_pressure() / 1e3
    );
}
