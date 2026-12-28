// harness: run
//! The tables of Appendix B: what it costs to go somewhere, and what the ships can pay.
//!
//! All burns are sudden, all orbits lie in one plane, and every flight between two bodies
//! is made of conic sections.
//!
//! Run with: `cargo run -p volume-2 --example appb_delta_v`

use std::f64::consts::{PI, TAU};

use orbiter_core::bodies::{Body, find};
use orbiter_core::constants::DAY;

fn body(name: &str) -> &'static Body {
    find(name).expect("a body of the catalogue")
}

// ANCHOR: hohmann
/// A flight between two circular orbits along half an ellipse.
struct Hohmann {
    /// The changes of speed at the start and at the end, in m/s: positive is forward.
    burns: [f64; 2],
    /// The time from one burn to the other, in seconds.
    time: f64,
}

impl Hohmann {
    fn new(mu: f64, from: f64, to: f64) -> Self {
        let axis = (from + to) / 2.0;
        let circular = |radius: f64| (mu / radius).sqrt();
        let on_ellipse = |radius: f64| (mu * (2.0 / radius - 1.0 / axis)).sqrt();
        Self {
            burns: [
                on_ellipse(from) - circular(from),
                circular(to) - on_ellipse(to),
            ],
            time: PI * (axis.powi(3) / mu).sqrt(),
        }
    }
}
// ANCHOR_END: hohmann

// ANCHOR: leave
/// The burn that leaves a circular orbit so that `excess` m/s remain far away. The same
/// burn, turned around, catches a ship that arrives with this speed.
fn leave(body: &Body, altitude: f64, excess: f64) -> f64 {
    let circular = body.circular_speed(altitude);
    excess.hypot(circular * std::f64::consts::SQRT_2) - circular
}
// ANCHOR_END: leave

/// Raising an orbit around the Earth.
fn raising(earth: &Body, altitude: f64) {
    println!("     To       First     Second        Sum       Time");
    println!("     km         m/s        m/s        m/s      hours");
    let from = earth.radius + altitude;
    for kilometers in [
        500.0, 800.0, 1_000.0, 2_000.0, 10_000.0, 20_200.0, 35_793.0, 378_029.0,
    ] {
        let flight = Hohmann::new(earth.mu(), from, earth.radius + kilometers * 1e3);
        let [first, second] = flight.burns;
        println!(
            "{kilometers:>7.0} {first:>11.1} {second:>10.1} {:>10.1} {:>10.2}",
            first + second,
            flight.time / 3600.0,
        );
    }
}

/// Turning the plane of an orbit without changing its shape.
fn turning() {
    let orbits = [
        ("Earth", 400e3),
        ("Earth", 35_793e3),
        ("Moon", 100e3),
        ("Mars", 300e3),
    ]
    .map(|(name, altitude)| (body(name), altitude));

    print!("Degrees");
    for (body, altitude) in orbits {
        print!("{:>15}", format!("{} {:.0}", body.name, altitude / 1e3));
    }
    println!();
    for degrees in [0.5, 1.0, 2.0, 5.0, 10.0, 28.5, 51.6, 60.0, 90.0] {
        print!("{degrees:>7.1}");
        for (body, altitude) in orbits {
            let half: f64 = f64::to_radians(degrees) / 2.0;
            print!("{:>15.0}", 2.0 * body.circular_speed(altitude) * half.sin());
        }
        println!();
    }
}

/// Low orbits around many bodies.
fn low_orbits() {
    println!(
        "          Altitude   Speed   Period   1 m/s moves    Leave   Ground to orbit"
    );
    println!(
        "                km     m/s      min    far side km      m/s               m/s"
    );
    for (name, altitude) in [
        ("Mercury", 100e3),
        ("Venus", 300e3),
        ("Earth", 400e3),
        ("Moon", 100e3),
        ("Mars", 300e3),
        ("Io", 100e3),
        ("Europa", 100e3),
        ("Ganymede", 100e3),
        ("Callisto", 100e3),
        ("Titan", 1_000e3),
        ("Triton", 100e3),
    ] {
        let body = body(name);
        let speed = body.circular_speed(altitude);
        let radius = body.radius + altitude;
        // A start from the ground along half an ellipse, without air and rotation.
        let climb = Hohmann::new(body.mu(), body.radius, radius);
        let ground = body.circular_speed(0.0) + climb.burns.iter().sum::<f64>();
        println!(
            "{name:<10} {:>7.0} {speed:>7.0} {:>8.1} {:>13.2} {:>8.0} {ground:>17.0}",
            altitude / 1e3,
            body.circular_period(altitude) / 60.0,
            4.0 * radius / speed / 1e3,
            leave(body, altitude, 0.0),
        );
    }
}

// ANCHOR: moon
/// A flight to the Moon that leaves a circular orbit forward and arrives `days` later.
struct Lunar {
    /// The burn that leaves the Earth, in m/s.
    injection: f64,
    /// The speed relative to the Moon, before the Moon pulls, in m/s.
    excess: f64,
}

impl Lunar {
    fn new(earth: &Body, altitude: f64, moon: &Body, days: f64) -> Self {
        let distance = moon.orbit.expect("the Moon has an orbit").semi_major_axis;
        let radius = earth.radius + altitude;
        let fastest = earth.circular_speed(altitude) * std::f64::consts::SQRT_2;
        let slowest = (fastest.powi(2) * distance / (radius + distance)).sqrt();
        // Halving the interval: a higher speed always arrives earlier.
        let [mut low, mut high] = [slowest, fastest];
        for _ in 0..60 {
            let middle = f64::midpoint(low, high);
            if time_to(earth.mu(), radius, middle, distance) > days * DAY {
                low = middle;
            } else {
                high = middle;
            }
        }
        // Energy and angular momentum give the two components of the velocity there.
        let speed_squared =
            high.powi(2) - 2.0 * earth.mu() * (1.0 / radius - 1.0 / distance);
        let sideways = radius * high / distance;
        let outward = (speed_squared - sideways.powi(2)).max(0.0).sqrt();
        let moon_speed = ((earth.mu() + moon.mu()) / distance).sqrt();
        Self {
            injection: high - earth.circular_speed(altitude),
            excess: outward.hypot(sideways - moon_speed),
        }
    }
}

/// The time from the periapsis of an ellipse to the distance `to`, in seconds.
fn time_to(mu: f64, periapsis: f64, speed: f64, to: f64) -> f64 {
    let axis = 1.0 / (2.0 / periapsis - speed.powi(2) / mu);
    let e = 1.0 - periapsis / axis;
    let eccentric = ((1.0 - to / axis) / e).clamp(-1.0, 1.0).acos();
    (axis.powi(3) / mu).sqrt() * (eccentric - e * eccentric.sin())
}
// ANCHOR_END: moon

/// To the Moon, slowly and in a hurry.
fn to_the_moon(earth: &Body, moon: &Body) {
    let altitude = 400e3;
    println!(
        "   Days     Leave   Arrive with   Capture, any   Circle at 100 km      Sum"
    );
    println!(
        "              m/s           m/s            m/s                m/s      m/s"
    );
    for days in [4.98, 4.5, 4.0, 3.5, 3.0, 2.5] {
        let Lunar { injection, excess } = Lunar::new(earth, altitude, moon, days);
        let circle = leave(moon, 100e3, excess);
        println!(
            "{days:>7.2} {injection:>9.0} {excess:>13.0} {:>14.0} {circle:>18.0} {:>8.0}",
            circle - leave(moon, 100e3, 0.0),
            injection + circle,
        );
    }
}

/// From the Earth to the planets along half an ellipse around the Sun.
fn to_the_planets(earth: &Body, sun: &Body) {
    println!(
        "           Leave   Arrive   Capture     Circle     Time   Lead angle   Window every"
    );
    println!(
        "             m/s      m/s       m/s        m/s     days      degrees           days"
    );
    let home = earth.orbit.expect("the Earth has an orbit").semi_major_axis;
    for (name, altitude) in [
        ("Mercury", 100e3),
        ("Venus", 300e3),
        ("Mars", 300e3),
        ("Jupiter", 5_000e3),
        ("Saturn", 5_000e3),
        ("Uranus", 5_000e3),
        ("Neptune", 5_000e3),
    ] {
        let planet = body(name);
        let there = planet.orbit.expect("a planet has an orbit").semi_major_axis;
        let flight = Hohmann::new(sun.mu(), home, there);
        let [departure, arrival] = flight.burns.map(f64::abs);
        let rate = |radius: f64| (sun.mu() / radius.powi(3)).sqrt();
        // Where the planet must be at the start, seen from the Sun, ahead of the Earth.
        let lead = (PI - rate(there) * flight.time + PI).rem_euclid(TAU) - PI;
        let window = TAU / (rate(home) - rate(there)).abs();
        let circle = leave(planet, altitude, arrival);
        println!(
            "{name:<8} {:>7.0} {arrival:>8.0} {:>9.0} {circle:>10.0} {:>8.0} {:>12.1} {:>14.0}",
            leave(earth, 400e3, departure),
            circle - leave(planet, altitude, 0.0),
            flight.time / DAY,
            lead.to_degrees(),
            window / DAY,
        );
    }
}

// ANCHOR: ships
/// What counts for the rocket equation, from the sources of the original's ships.
struct Ship {
    name: &'static str,
    /// The mass without propellant, in kilograms.
    empty: f64,
    /// The propellant of the main engines, in kilograms.
    propellant: f64,
    /// The exhaust speed in vacuum, in m/s.
    exhaust: f64,
    /// The thrust of all main engines, in newtons.
    thrust: f64,
}

impl Ship {
    fn delta_v(&self) -> f64 {
        self.exhaust * (1.0 + self.propellant / self.empty).ln()
    }
}
// ANCHOR_END: ships

#[rustfmt::skip]
const SHIPS: [Ship; 5] = [
    Ship { name: "ShuttlePB", empty: 500.0, propellant: 750.0, exhaust: 5e4, thrust: 3e4 },
    // The tank of the second kind of propellant is full, and so are the RCS tanks below.
    Ship { name: "Delta-glider", empty: 11_600.0, propellant: 12_900.0, exhaust: 4e4, thrust: 3.2e5 },
    Ship { name: "Delta-glider S", empty: 16_100.0, propellant: 10_400.0, exhaust: 4e4, thrust: 3.2e5 },
    Ship { name: "Shuttle-A", empty: 15_700.0, propellant: 71_500.0, exhaust: 3e4, thrust: 2_128_720.0 },
    Ship { name: "Atlantis, OMS", empty: 77_564.3, propellant: 13_446.852, exhaust: 316.0 * 9.80665, thrust: 53_400.0 },
];

/// What the ships of the original have to spend.
fn ships() {
    println!(
        "                Empty  Propellant  Exhaust   Delta-v   Acceleration   100 m/s take"
    );
    println!(
        "                    t           t     km/s      km/s   full   empty         s     kg"
    );
    for ship in &SHIPS {
        let full = ship.empty + ship.propellant;
        let burnt = full * -(-100.0 / ship.exhaust).exp_m1();
        println!(
            "{:<15} {:>5.1} {:>11.2} {:>8.2} {:>9.2} {:>6.1} {:>7.1} {:>9.1} {burnt:>6.1}",
            ship.name,
            ship.empty / 1e3,
            ship.propellant / 1e3,
            ship.exhaust / 1e3,
            ship.delta_v() / 1e3,
            ship.thrust / full,
            ship.thrust / ship.empty,
            burnt * ship.exhaust / ship.thrust,
        );
    }
}

fn main() {
    let [sun, earth, moon] = ["Sun", "Earth", "Moon"].map(body);
    raising(earth, 400e3);
    println!();
    turning();
    println!();
    low_orbits();
    println!();
    to_the_moon(earth, moon);
    println!();
    to_the_planets(earth, sun);
    println!();
    ships();
}
