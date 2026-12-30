// harness: run data timeout=180
//! Appendix D: the numbers of the answers to Chapter 11.

use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::{Installation, TextFile};
use orbiter_script::{Script, ScriptPlugin, scripts};
use orbiter_sim::loading::Loaded;
use orbiter_sim::modules::Programs;
use orbiter_sim::pilot::Focus;
use orbiter_sim::{Clock, SimulationPlugin, advance, advance_frame, session};
use volume_3::flight::{Failure, Flight, Start};

/// A number with one digit behind the point, and no zero with a minus.
fn tenths(number: f64) -> f64 {
    (number * 10.0).round() / 10.0 + 0.0
}

/// The installation with the scripts of this volume.
fn files(orbiter: &Installation) -> Installation {
    let add_on = concat!(env!("CARGO_MANIFEST_DIR"), "/add-on");
    orbiter.clone().with_add_ons([add_on.into()])
}

/// A terminal that knows the scripts of the answers, and gets one line.
fn enter(world: &mut World, line: &str) -> Result<Entity, Failure> {
    let terminal = scripts::open(world, "terminal");
    let mut script = world.get_mut::<Script>(terminal).ok_or("a terminal")?;
    script.enter("run('answers')");
    script.enter(line);
    Ok(terminal)
}

/// A Delta-glider that stands still 1000 meters above the Moon, and a script that flies it.
fn hover(orbiter: &Installation, line: &str) -> Result<Flight, Failure> {
    let start = Start {
        body: "Moon",
        place: [0.0, 0.0],
        altitude: 1000.0,
        speed: 0.0,
        ..Start::default()
    };
    let mut flight = start.begin(orbiter)?;
    flight
        .app
        .add_plugins(ScriptPlugin::reading(files(orbiter)));
    enter(flight.app.world_mut(), line)?;
    Ok(flight)
}

/// One look in each frame, 60 frames per second, and a time warp.
fn warp(orbiter: &Installation) -> Result<(), Failure> {
    println!(
        "1. one meter up, and how far the ship is from its goal in the fourth minute"
    );
    for line in ["hover(1001, 0.25, 1)", "hover_with_care(1001, 0.25, 1)"] {
        println!("   {line}");
        for warp in [1.0, 10.0, 100.0, 1000.0] {
            let mut flight = hover(orbiter, line)?;
            let world = flight.app.world_mut();
            world.resource_mut::<Clock>().set_warp(warp, 0.0);
            let start = world.resource::<Clock>().now();
            let mut most = 0.0;
            loop {
                let world = flight.app.world_mut();
                advance_frame(world, 1.0 / 60.0);
                let time = world.resource::<Clock>().now() - start;
                if time > 240.0 {
                    break;
                } else if time > 180.0 {
                    most = f64::max(most, (flight.around().altitude - 1001.0).abs());
                }
            }
            let last = flight.app.world().resource::<Clock>().warp();
            println!("     warp {warp:>4}, at the end {last:>4}: {most:>9.3} m");
        }
    }
    Ok(())
}

// ANCHOR: limit
/// Whether a height with a spring and a damper comes to rest, with one look in every step.
fn comes_to_rest([spring, damper]: [f64; 2], step: f64) -> bool {
    let [mut height, mut speed] = [1.0_f64, 0.0];
    for _ in 0..10_000 {
        let acceleration = -spring * height - damper * speed;
        height += speed * step + 0.5 * acceleration * step * step;
        speed += acceleration * step;
    }
    height.abs() < 1.0
}

/// The longest step with which it does.
fn longest(gains: [f64; 2]) -> f64 {
    let [mut good, mut bad] = [0.01, 100.0];
    for _ in 0..40 {
        let middle = 0.5 * (good + bad);
        if comes_to_rest(gains, middle) {
            good = middle;
        } else {
            bad = middle;
        }
    }
    good
}
// ANCHOR_END: limit

fn limits() {
    println!("\n2. the longest step, by trying and by the two formulas");
    println!("   spring  damper    tried  2 kd / kp   2 / kd");
    for gains in [[0.25, 1.0], [1.0, 2.0], [1.0, 0.5], [0.25, 0.1], [0.1, 1.0]] {
        let [spring, damper] = gains;
        let tried = longest(gains);
        let formulas = [2.0 * damper / spring, 2.0 / damper];
        println!(
            "{spring:>9} {damper:>7} {tried:>8.2} {:>10.2} {:>8.2}",
            formulas[0], formulas[1]
        );
    }
}

fn far(orbiter: &Installation) -> Result<(), Failure> {
    println!("\n3. 1000 meters up on the Moon");
    println!("            hover(2000, 0.25, 1)         go(2000, 20, 1)");
    let mut flights = [
        hover(orbiter, "hover(2000, 0.25, 1)")?,
        hover(orbiter, "go(2000, 20, 1)")?,
    ];
    let mut highest = [0.0_f64; 2];
    for time in 0..=300 {
        let around = flights.each_ref().map(Flight::around);
        for (highest, around) in highest.iter_mut().zip(&around) {
            *highest = highest.max(around.altitude - 1000.0);
        }
        if time % 25 == 0 {
            let [one, two] = around.map(|it| {
                let [height, climb] = [it.altitude - 1000.0, it.velocity.y].map(tenths);
                format!("{height:>9.1} m {climb:>7.1} m/s")
            });
            println!("   {time:>4} s {one} {two}");
        }
        for flight in &mut flights {
            flight.wait(1.0, 0.05);
        }
    }
    println!("   highest: {:.1} m and {:.1} m", highest[0], highest[1]);
    Ok(())
}

// ANCHOR: ways
/// In how many ways `k` stars can take some of `n` letters.
fn ways(n: u64, k: u64) -> u64 {
    // Every star takes some of them, and the others stay for the next one.
    match k {
        0 => 1,
        _ => (0..=n).map(|taken| ways(n - taken, k - 1)).sum(),
    }
}

/// The same with a formula: n + k over k.
fn over(n: u64, k: u64) -> u64 {
    (1..=k).fold(1, |product, i| product * (n + i) / i)
}
// ANCHOR_END: ways

fn hole(world: &mut World) -> Result<(), Failure> {
    println!("\n4. in how many ways Lua can try it");
    println!("     n   k  from the first letter   from everywhere");
    for (n, k) in [(5, 2), (10, 3), (20, 5), (30, 10)] {
        if n <= 20 {
            assert_eq!(ways(n, k), over(n, k));
        }
        println!("   {n:>3} {k:>3} {:>22} {:>17}", over(n, k), over(n, k + 1));
    }
    let find = "print(string.find(('a'):rep(24), ('a*'):rep(7) .. 'b'))";
    let count = format!("for i = 1, {} do end print('done')", over(24, 8));
    for line in [find, &count] {
        let terminal = scripts::open(world, "terminal");
        let mut script = world.get_mut::<Script>(terminal).ok_or("a terminal")?;
        script.enter(line);
        advance(world, 1.0);
        let script = world.get::<Script>(terminal).ok_or("a terminal")?;
        for line in &script.lines {
            println!("   {}", line.text);
        }
    }
    println!("   the first line has tried {} ways", over(24, 8));
    Ok(())
}

/// Two Quadcopters on the runway of the Kennedy Space Center.
const PAIR: &str = "\
BEGIN_ENVIRONMENT
  System Sol
  Date MJD 60597.7639460075
END_ENVIRONMENT
BEGIN_FOCUS
  Ship QC-01
END_FOCUS
BEGIN_SHIPS
QC-01:Quadcopter
  STATUS Landed Earth
  POS -80.6825940 28.5969240
  HEADING 330.01
  PRPLEVEL 0:1 1:1
END
QC-02:Quadcopter
  STATUS Landed Earth
  POS -80.6826500 28.5968200
  HEADING 330.01
  PRPLEVEL 0:1 1:1
END
END_SHIPS
";

fn pair(orbiter: &Installation) -> Result<(), Failure> {
    println!("\n5. two Quadcopters, seen from the first one");
    println!("           height        speed      ahead   to the right");
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    app.add_plugins(ScriptPlugin::reading(files(orbiter)));
    let orbiter = app.world().resource::<Programs>().install(orbiter.clone());
    let file = TextFile {
        path: "pair".into(),
        text: PAIR.to_owned(),
    };
    session::begin(
        app.world_mut(),
        Loaded::from_file(&orbiter, file)?,
        MJD_J2000,
    );
    let ship = app.world().resource::<Focus>().0.ok_or("a ship")?;
    enter(app.world_mut(), "fly_beside('QC-01', 'QC-02', 330, 5, 5)")?;
    let mut flight = Flight { app, ship };
    let names = ["QC-01", "QC-02"].map(|name| {
        let mut ships = flight.app.world_mut().query::<(Entity, &Name)>();
        let mut ships = ships.iter(flight.app.world());
        ships
            .find(|(_, own)| own.as_str() == name)
            .map(|(ship, _)| ship)
    });
    let [Some(one), Some(other)] = names else {
        return Err("two ships".into());
    };
    let (sin, cos) = 330_f64.to_radians().sin_cos();
    for time in (0..=60).step_by(5) {
        let [first, second] = [one, other].map(|ship| {
            flight.ship = ship;
            flight.around()
        });
        let radius = first.place.radius;
        let north = (second.place.latitude - first.place.latitude) * radius;
        let east = (second.place.longitude - first.place.longitude)
            * first.place.latitude.cos()
            * radius;
        println!(
            "   {time:>3} s {:>5.1} {:>5.1} m {:>5.1} m/s {:>7.1} m {:>7.1} m",
            first.altitude,
            second.altitude,
            first.velocity.length(),
            tenths(north * cos + east * sin),
            tenths(east * cos - north * sin),
        );
        for _ in 0..150 {
            advance_frame(flight.app.world_mut(), 1.0 / 30.0);
        }
    }
    Ok(())
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    warp(&orbiter)?;
    limits();
    far(&orbiter)?;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    app.add_plugins(ScriptPlugin::default());
    hole(app.world_mut())?;
    pair(&orbiter)
}
