// harness: run
//! Chapter 16: when the trail of a ship is visible, how many puffs it needs, and which
//! ships glow when they come home.

use orbiter_core::atmosphere::US_STANDARD_1976;
use orbiter_core::exhaust::{Plasma, Plume, Puffs, Trail, friction};
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::ships::{delta_glider, shuttle_pb};
use volume_3::entry::{capsule, glider};
use volume_3::path::{Flight, density};

fn main() {
    let ship = delta_glider(false);
    // ANCHOR: jets
    let [trail, fire] = [false, true].map(|glows| {
        let mut jets = ship.jets.iter().map(|jet| jet.puffs);
        jets.find(|puffs| puffs.glows == glows)
            .expect("the main engine has both")
    });
    // ANCHOR_END: jets

    println!("the opacity of new puffs behind a Delta-glider");
    println!("                          trail with             fire with");
    println!("  altitude    density   full   half   10 %     full   10 % thrust");
    for kilometers in [0, 5, 10, 20, 30, 40, 50, 60, 70, 80] {
        let density = density(f64::from(kilometers) * 1e3);
        let opacity = |puffs: Puffs, level| puffs.opacity(level, density);
        println!(
            "  {kilometers:>5} km {density:>10.2e}{:>7.2}{:>7.2}{:>7.2}{:>9.2}{:>7.2}",
            opacity(trail, 1.0),
            opacity(trail, 0.5),
            opacity(trail, 0.1),
            opacity(fire, 1.0),
            opacity(fire, 0.1)
        );
    }

    println!("\na puff that leaves the glider at 200 m/s");
    println!("   age    speed   behind the ship   diameter   opacity of the trail");
    // ANCHOR: life
    let [ship_speed, first] = [200.0, trail.opacity(1.0, density(0.0))];
    let velocity = DVec3::X * (ship_speed - trail.speed);
    for age in [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0] {
        let speed = velocity.x * (-trail.slowdown * age).exp();
        let behind = ship_speed * age - trail.drift(velocity, age).x;
        println!(
            "  {age:>3.1} s{speed:>5.0} m/s{behind:>14.0} m{:>11.0} m{:>15.2}",
            trail.diameter(age),
            first * trail.fade(age)
        );
    }
    // ANCHOR_END: life

    println!("\nhow many puffs a trail needs");
    println!("              original                 here");
    println!(
        "     speed    a puff every     every   per second   alive   opacity of one"
    );
    for speed in [0.0, 100.0, 200.0, 400.0, 800.0, 1600.0] {
        // ANCHOR: many
        let dense = Trail::new(&trail, speed);
        let every = speed.max(trail.speed) / trail.rate;
        println!(
            "  {speed:>4.0} m/s{every:>13.0} m{:>10.1} m{:>10.0}{:>11.0}{:>12.2}",
            dense.spacing,
            dense.rate,
            dense.rate * trail.life,
            dense.share(first, trail.size)
        );
        // ANCHOR_END: many
    }
    for (name, ship) in [
        ("Delta-glider", delta_glider(false)),
        ("ShuttlePB", shuttle_pb()),
    ] {
        let jets = ship.jets.iter().map(|jet| jet.puffs);
        let alive: f64 = jets
            .clone()
            .map(|puffs| Trail::new(&puffs, 200.0).rate * puffs.life)
            .sum();
        println!(
            "  {name}: {} jets, {alive:.0} puffs with all engines at 200 m/s",
            jets.count()
        );
    }

    println!("\na flame in the air");
    println!("  altitude     pressure   half angle   knots");
    for kilometers in [0, 10, 20, 30, 40, 50, 80] {
        let pressure = US_STANDARD_1976.at(f64::from(kilometers) * 1e3).pressure;
        let plume = Plume::at(pressure);
        println!(
            "  {kilometers:>5} km{pressure:>10.0} Pa{:>11.0}°{:>9.2}",
            plume.widening.atan().to_degrees(),
            plume.knots
        );
    }

    println!("\nthe power of the air");
    println!(
        "                                 most        at               glow   seconds"
    );
    println!(
        "                                MW/m²   altitude    speed   0 to 1   glow  original"
    );
    // ANCHOR: power
    let plasma = Plasma::default();
    let row = |name: &str, path: &[Flight]| {
        const STEP: f64 = 0.1;
        let power = |now: &Flight| friction(density(now.altitude), now.speed);
        let glow = |now: &Flight| plasma.strength(density(now.altitude), now.speed);
        let seconds = |is_so: &dyn Fn(&Flight) -> bool| {
            path.iter().filter(|now| is_so(now)).count() as f64 * STEP
        };
        let Some(most) = path.iter().max_by(|a, b| power(a).total_cmp(&power(b)))
        else {
            return;
        };
        let strongest = path.iter().map(glow).fold(0.0, f64::max);
        println!(
            "  {name:<30}{:>6.1}{:>8.0} km{:>6.0} m/s{strongest:>9.2}{:>7.0}{:>10.0}",
            power(most) / 1e6,
            most.altitude / 1e3,
            most.speed,
            seconds(&|now| glow(now) > 0.0),
            seconds(&|now| power(now) > plasma.limit)
        );
    };
    // ANCHOR_END: power
    let fly = |start: Flight, push: &dyn Fn(&Flight) -> DVec2| -> Vec<Flight> {
        let path = start.fly(0.1, push);
        path.take_while(|now| (10e3..=120.001e3).contains(&now.altitude))
            .collect()
    };
    let [low, moon] = [7.8e3, 11e3];
    row(
        "a glider from a low orbit",
        &fly(Flight::entry(low, 1.0), &glider()),
    );
    for degrees in [1.0, 3.0] {
        row(
            &format!("a capsule from there, {degrees}°"),
            &fly(Flight::entry(low, degrees), &capsule(0.0)),
        );
    }
    row(
        "a capsule from the Moon, 5.6°",
        &fly(Flight::entry(moon, 5.6), &capsule(0.0)),
    );
    for (name, altitude, speed) in [
        ("an airliner", 11e3, 250.0),
        ("a jet at Mach 2", 18e3, 590.0),
        ("a jet at Mach 2 near the sea", 0.0, 680.0),
    ] {
        let now = Flight {
            altitude,
            speed,
            ..Flight::entry(speed, 0.0)
        };
        row(name, &[now]);
    }

    println!("\nair that is stopped");
    for speed in [250.0f64, 680.0, 2000.0, 4000.0, 7800.0, 11_000.0] {
        // ANCHOR: stopped
        // All of its motion becomes heat, and nothing else happens to it.
        let warmer = speed * speed / 2.0 / 1005.0;
        // ANCHOR_END: stopped
        println!("  {speed:>6.0} m/s{warmer:>8.0} K warmer");
    }
}
