// harness: run data timeout=120
//! Chapter 6: capsules that come from the Moon and from a low orbit, their loads and
//! their heat, how far a glider comes, and the way of a Delta-glider from its orbit to
//! Florida.

use orbiter_core::aerodynamics::{AirControl, AirControls, Posture, Stream};
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::ships::delta_glider;
use volume_3::entry::{Passage, capsule, corridor, glider, hardest, heat, pass};
use volume_3::flight::{Failure, Flight, Start};
use volume_3::homecoming::{Forecast, Homecoming};
use volume_3::path::{self, density};

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("a capsule without lift comes from the Moon with 11 km/s");
    println!("  angle    load    distance   seconds");
    for degrees in [5.2, 5.3, 5.4, 5.6, 6.0, 6.5, 7.0, 7.5, 8.0] {
        let passage = pass(path::Flight::entry(11e3, degrees), capsule(0.0));
        let Passage { end, load, .. } = passage;
        println!(
            "  {degrees:>4}°{:>6.1} g{:>9.0} km{:>9.0}{}",
            load[0],
            end.distance / 1e3,
            end.time,
            if passage.is_out() {
                "  and out of the air"
            } else {
                ""
            }
        );
    }
    // ANCHOR: corridor
    for lift_over_drag in [0.0, 0.15, 0.3] {
        let [flat, steep] = corridor(11e3, lift_over_drag, 12.0);
        println!(
            "  lift/drag {lift_over_drag:>4}: from {flat:.1}° to {steep:.1}° with 12 g at most"
        );
    }
    // ANCHOR_END: corridor

    println!("\nthe same capsule comes from a low orbit with 7.8 km/s");
    println!(
        "  angle    load   formula   speed at this moment   km/s    heat    in all"
    );
    for degrees in [1.0, 2.0, 3.0, 5.0, 10.0, 20.0, 40.0] {
        let passage = pass(path::Flight::entry(7.8e3, degrees), capsule(0.0));
        row(degrees, &passage);
    }
    println!("a glider with its nose at 25 degrees");
    row(1.0, &pass(path::Flight::entry(7.8e3, 1.0), glider()));

    println!(
        "\nhow far a Delta-glider comes from 120 km with 7.4 km/s over the ground"
    );
    // ANCHOR: ranges
    let ship = delta_glider(false);
    let mut controls = AirControls::default();
    controls.set(AirControl::Elevator, 1.0);
    controls.set(AirControl::ElevatorTrim, 1.0);
    let forecast = Forecast {
        frame: &ship.airframe,
        mass: 24.4e3,
        controls,
        ground: 300.0,
    };
    for degrees in [0.0, 15.0, 30.0, 45.0, 60.0, 75.0] {
        let range =
            forecast.range([120e3, 0.0, 7.4e3, -200.0], f64::to_radians(degrees));
        println!("  {degrees:>2}° of bank{:>8.0} km", range / 1e3);
    }
    // ANCHOR_END: ranges

    println!(
        "\nwhat turns its nose up, at Mach 18 and 1 kPa, with the elevator all the way up"
    );
    let air = Stream {
        velocity: DVec3::Z * 6e3,
        density: 2e3 / 6e3f64.powi(2),
        mach: 18.0,
    };
    for degrees in (5..=50).step_by(5) {
        let angle = f64::from(degrees).to_radians();
        let load = ship.airframe.load(&Posture {
            stream: Stream {
                velocity: DVec3::new(0.0, -angle.sin(), angle.cos()) * 6e3,
                ..air
            },
            spin: DVec3::ZERO,
            controls,
            states: &[],
            stopping: DVec3::INFINITY,
            bulk: 0.0,
        });
        print!("  {degrees}°: {:+.1} kN m", load.torque.x / 1e3);
        if degrees % 25 == 0 {
            println!();
        }
    }

    println!("\nfrom an orbit at 370 km to the runway in Florida");
    let mut flight = above_the_equator(-60.0).begin(&orbiter)?;
    come_home(&mut flight, true);
    println!("\nother orbits");
    println!(
        "  starts at   turns   largest load    ½ϱv²   ends at     before the runway"
    );
    for longitude in [-180.0, -120.0, 120.0] {
        let mut flight = above_the_equator(longitude).begin(&orbiter)?;
        print!("  {longitude:>8}°");
        come_home(&mut flight, false);
    }
    if let Some(path) = std::env::args().nth(2) {
        // The hottest minutes, as a scenario for the simulator.
        let mut flight = above_the_equator(-60.0).begin(&orbiter)?;
        let mut home = Homecoming::new([-80.7, 28.6], 90e3);
        home.leave_orbit(&mut flight, 100.0);
        flight.fly(1000.0, |flight| home.wish(flight));
        std::fs::write(path, flight.save()?)?;
    }
    Ok(())
}

fn row(degrees: f64, passage: &Passage) {
    println!(
        "  {degrees:>4}°{:>6.1} g{:>8.1} g{:>18.0} %{:>12.1}{:>6.0} kW{:>6.0} MJ",
        passage.load[0],
        hardest(7.8e3, degrees, 7.1e3),
        passage.load[1] / 78.0,
        passage.load[1] / 1e3,
        passage.heat / 1e3,
        passage.total / 1e6
    );
}

// ANCHOR: start
/// In an orbit like that of the space station, on the way to the northeast.
fn above_the_equator(longitude: f64) -> Start {
    Start {
        place: [longitude, 0.0],
        heading: 35.6,
        altitude: 370e3,
        speed: 7390.0,
        notes: "TRIM 1",
        ..Start::default()
    }
}
// ANCHOR_END: start

/// Leaves the orbit and flies to a place 90 kilometers before the runway.
fn come_home(flight: &mut Flight, tell: bool) {
    // ANCHOR: home
    let mut home = Homecoming::new([-80.7, 28.6], 90e3);
    home.leave_orbit(flight, 100.0);
    // ANCHOR_END: home
    if tell {
        let around = flight.around();
        let [distance, _] = home.bearing(around.place);
        println!(
            "  in the air {:.0} km before the goal, with {:.0} m/s and {:.1}° downward",
            distance / 1e3,
            around.speed(),
            (-around.velocity.y / around.speed()).asin().to_degrees()
        );
        println!(
            "  time   altitude      speed     load   attack   bank   on average   to go"
        );
    }
    let [mut ticks, mut most, mut pressure, mut hottest, mut sum] = [0.0f64; 5];
    flight.fly(6000.0, |flight| {
        let wish = home.wish(flight);
        let around = flight.around();
        let load = flight.load_of_air(flight.rudders()).force.length();
        let load = load / flight.mass() / path::GRAVITY;
        let heat = heat(density(around.altitude), around.speed(), 1.0);
        most = most.max(load);
        pressure = pressure.max(around.stream.dynamic_pressure());
        hottest = hottest.max(heat);
        sum += heat * 0.1;
        if tell && (ticks % 1800.0 == 0.0 || wish.is_none()) {
            println!(
                "{:>4.0} s{:>8.1} km{:>7.0} m/s{load:>7.2} g{:>7.0}°{:>+6.0}°{:>11.0}°{:>8.0} km",
                ticks / 10.0,
                around.altitude / 1e3,
                around.speed(),
                around.stream.angle_of_attack().to_degrees(),
                -around.angles.bank.to_degrees(),
                home.bank.to_degrees(),
                home.bearing(around.place)[0] / 1e3
            );
        }
        ticks += 1.0;
        wish
    });
    let [distance, _] = home.bearing(flight.around().place);
    if tell {
        println!(
            "  {} turns, {most:.1} g and {:.0} kPa at most",
            home.turns,
            pressure / 1e3
        );
        println!(
            "  heat at the nose: {:.0} kW/m² at most, {:.0} MJ/m² in all",
            hottest / 1e3,
            sum / 1e6
        );
    } else {
        println!(
            "{:>8}{most:>13.1} g{:>5.0} kPa{:>7.1} km{:>13.0} km",
            home.turns,
            pressure / 1e3,
            flight.around().altitude / 1e3,
            distance / 1e3
        );
    }
}
