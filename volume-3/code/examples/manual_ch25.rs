// harness: run tiles timeout=120
//! The flight of the User Manual, Chapter 25: a Delta-glider follows the checklist from
//! the station Mir to runway 33 in Florida. The figures of the chapter read the last two
//! tables.

use std::f64::consts::{PI, TAU};

use orbiter_core::aerodynamics::AirControl;
use orbiter_core::attitude::Leveled;
use orbiter_core::autopilot::Direction;
use orbiter_core::constants::{DAY, STANDARD_GRAVITY};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DQuat;
use orbiter_core::radio::Channel;
use orbiter_core::stations::{Fix, Kind};
use orbiter_core::vessel::{Device, Group};
use orbiter_sim::animations::Turn;
use orbiter_sim::docking::undock_first;
use orbiter_sim::feet::Brakes;
use orbiter_sim::pilot::Wheel;
use volume_2::flight as pilot;
use volume_3::approach::{Bend, Side, Spot, Way};
use volume_3::flight::{Failure, Flight};
use volume_3::homecoming::Homecoming;

/// The seconds from the start of the scenario until the pilot turns the ship. The burn
/// follows a minute later.
const WAIT: f64 = 3600.0;

/// The lowest point of the orbit after the burn, as an altitude in meters.
const LOWEST: f64 = 40e3;

/// The mean radius of the Earth, in meters.
const RADIUS: f64 = 6.37101e6;

/// The base Cape Canaveral, as the Map MFD shows its distance.
const CAPE: [f64; 2] = [-80.65165, 28.58438];

/// The radius of the last curve, in meters. [`Way`] uses the same.
const CURVE: f64 = 5.5e3;

/// The slope of the instrument landing system.
const SLOPE: f64 = 4.0;

/// The height of the ship's middle when its wheels touch the ground, in meters.
const WHEELS: f64 = 2.7;

fn main() -> Result<(), Failure> {
    let folder = std::env::args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);
    let scenario = orbiter.read("Scenarios/Checklists/Mission 3 - Deorbit.scn")?;
    let mut flight = Flight::begin(&orbiter, &scenario.text)?;
    println!(
        "a Delta-glider of {:.0} kg leaves the station",
        flight.mass()
    );
    let ship = flight.ship;
    undock_first(flight.app.world_mut(), ship);
    flight.wait(WAIT, 5.0);

    let mut home = Homecoming::new(CAPE, 150e3);
    home.bank = 66f64.to_radians();
    let mut log = Log {
        start: date(&flight),
        told: 0,
        moments: Vec::new(),
    };
    let choices = choices(&flight, &home);
    leave_orbit(&mut flight, &mut log);
    enter(&mut flight, &mut home, &mut log);
    let runways = flight.stations(Channel::nearest(134.2));
    let runway = runways.iter().find_map(|station| match station.kind {
        Kind::Runway { course, .. } if course.to_degrees().round() == 330.0 => {
            Some(Runway {
                beginning: station.place,
                course,
            })
        }
        _ => None,
    });
    land(&mut flight, runway.ok_or("runway 33")?, &mut log);

    println!("\nother burns at the same place, and how far they lead");
    println!("lowest point        burn   to 750 m/s");
    for line in &choices {
        println!("{line}");
    }
    println!("\nthe whole flight");
    println!(
        "    time    altitude   longitude  latitude     speed        up      to go  attack   bank    load"
    );
    log.print();
    Ok(())
}

/// How far the ship would come after a burn at this place, for many lowest points.
fn choices(flight: &Flight, home: &Homecoming) -> Vec<String> {
    let (motion, mu) = flight.motion();
    let [here, speed] =
        [motion.position, motion.velocity].map(|vector| vector.length());
    let lowest = (-300..=60).step_by(20).map(f64::from);
    lowest
        .map(|altitude| {
            let low = RADIUS + altitude * 1e3;
            let slower = speed - (2.0 * mu * low / (here * (here + low))).sqrt();
            let range = home.range_after(flight, slower) / 1e3;
            format!("{altitude:>9.0} km{slower:>8.1} m/s{range:>10.0} km")
        })
        .collect()
}

// The checklist.

/// The burn against the direction of flight, and the way down to the air.
fn leave_orbit(flight: &mut Flight, log: &mut Log) {
    let ship = flight.ship;
    let mut other = pilot::Flight {
        app: std::mem::take(&mut flight.app),
        ship,
        station: ship,
    };
    other.point(Direction::Retrograde);
    other.wait(60.0);
    flight.app = std::mem::take(&mut other.app);
    log.start = date(flight);
    log.event(flight, "burn");
    let [mass, speed] = [flight.mass(), flight.velocity().length()];
    other.app = std::mem::take(&mut flight.app);
    let [_, seconds] = other.burn(0.25, |flight| {
        flight.orbit().periapsis_distance() < RADIUS + LOWEST
    });
    other.take_over();
    flight.app = other.app;
    println!(
        "         {:.1} m/s in {seconds:.1} s with a quarter of the thrust, {:.0} kg of fuel",
        speed - flight.velocity().length(),
        mass - flight.mass()
    );
    while flight.around().altitude > 130e3 {
        log.note(flight, 60.0);
        flight.wait(10.0, 1.0);
    }
}

/// Through the upper air, until the ship is slower than 750 m/s.
fn enter(flight: &mut Flight, home: &mut Homecoming, log: &mut Log) {
    /// The distances at which the pilot compares with the list, in kilometers.
    const LIST: [f64; 10] = [
        8_000.0, 6_000.0, 5_000.0, 4_000.0, 3_000.0, 2_000.0, 1_500.0, 1_000.0, 500.0,
        300.0,
    ];
    let mut list = LIST.iter().peekable();
    flight.steer(AirControl::ElevatorTrim, 1.0);
    let [mut most, mut place] = [0.0f64; 2];
    let mut in_the_air = false;
    let [mut is_leaning, mut is_flat] = [false; 2];
    flight.fly(6000.0, |flight| {
        log.note(flight, 10.0);
        let around = flight.around();
        if !in_the_air && around.altitude < 120e3 {
            in_the_air = true;
            log.event(flight, "120 km: the air begins");
        }
        let wish = home.wish(flight);
        if !is_leaning && wish.is_some_and(|wish| wish.bank.abs() > 60.0) {
            is_leaning = true;
            log.event(flight, "bank to the left");
        }
        if !is_flat && wish.is_some_and(|wish| wish.attack < 40.0) {
            is_flat = true;
            log.event(flight, "nose down to 11°");
        }
        let left = to_go(around.place) / 1e3;
        if list.next_if(|next| left < **next).is_some() {
            log.event(flight, "");
        }
        let load = load(flight);
        if load > most {
            [most, place] = [load, left];
        }
        wish
    });
    log.event(flight, "750 m/s: glide");
    println!(
        "         {} turns, {most:.1} g at most, {place:.0} km to go",
        home.turns
    );
}

/// A runway, seen from its beginning.
#[derive(Clone, Copy, Debug)]
struct Runway {
    beginning: Place,
    course: f64,
}

impl Runway {
    fn spot(self, flight: &Flight) -> Spot {
        let fix = Fix::new(flight.around().place, self.beginning);
        Spot::new(fix, self.course)
    }

    /// The direction of flight, compared with the runway.
    fn heading(self, flight: &Flight) -> f64 {
        let velocity = flight.around().velocity;
        wrapped(velocity.x.atan2(velocity.z) - self.course)
    }
}

/// The glide to a gate 16 km before the runway, the slope of the instruments, and the
/// last meters.
fn land(flight: &mut Flight, runway: Runway, log: &mut Log) {
    glide(flight, runway, log);
    log.event(flight, "on the axis");
    flight.operate(Device::Gear, Turn::Open);
    let level = descend(flight, runway, log);
    println!("         {:.0} % of thrust on the slope", 100.0 * level);
    flight.fly_as(60.0, |flight| {
        log.note(flight, 5.0);
        let around = flight.around();
        let height = around.height() - WHEELS;
        (height > 0.0).then(|| {
            flight.throttle(Group::Main, 0.0);
            let up = -(0.5 + 0.2 * height).min(8.0) - around.velocity.y;
            let right = to_axis(flight, runway);
            flight.along_the_path(flight.wish_for(Bend { right, up }))
        })
    });
    log.event(flight, "on the ground");
    let touch = runway.spot(flight);
    flight.operate(Device::AirBrake, Turn::Open);
    let along = DQuat::from(Leveled {
        heading: runway.course,
        pitch: 0.0,
        bank: 0.0,
    });
    flight.fly_as(200.0, |flight| {
        log.note(flight, 5.0);
        let speed = flight.around().speed();
        let world = flight.app.world_mut();
        if let Some(mut brakes) = world.get_mut::<Brakes>(flight.ship) {
            brakes.hold(Wheel::Left, 1.0);
            brakes.hold(Wheel::Right, 1.0);
        }
        (speed > 0.5).then_some(along)
    });
    log.event(flight, "stands");
    println!(
        "         touches {:.0} m behind the beginning of the runway and rolls {:.0} m",
        -touch.ahead,
        touch.ahead - runway.spot(flight).ahead
    );
}

/// 22 m down for 100 m ahead, first straight and then in a curve to the left.
fn glide(flight: &mut Flight, runway: Runway, log: &mut Log) {
    let mut ticks = 0u32;
    flight.fly_as(3000.0, |flight| {
        log.note(flight, 5.0);
        if ticks > 0 && ticks.is_multiple_of(600) {
            log.event(flight, "");
        }
        ticks += 1;
        let around = flight.around();
        let spot = runway.spot(flight);
        let way = Spot {
            ahead: spot.ahead - 2e3,
            ..spot
        };
        let way = Way::new(way, Side::Left);
        let heading = runway.heading(flight);
        if way.straight < CURVE && way.turn < 0.1 && heading.abs() < 0.3 {
            return None;
        }
        let ahead = around.velocity.x.hypot(around.velocity.z);
        let is_in_curve = way.straight < 2.0 * ahead;
        let round = if is_in_curve { ahead / CURVE } else { 0.0 };
        let height = 1.2e3 + 0.22 * (way.straight + CURVE * way.turn);
        let error = 0.05 * (height - around.height());
        let climb = (error - 0.22 * ahead).clamp(-0.5 * ahead, 0.0);
        // The air at the wings tells whether the ship is too fast for its height.
        let pressure = around.stream.dynamic_pressure();
        brake(flight, pressure / 12e3 - 1.0);
        let thrust = ((10e3 - pressure) / 5e3).clamp(0.0, 0.3);
        flight.throttle(Group::Main, thrust);
        let wish = flight.wish_for(Bend {
            right: ahead * (0.2 * wrapped(way.heading - heading) - round),
            up: (0.3 * (climb - around.velocity.y)).clamp(-4.0, 8.0),
        });
        Some(flight.along_the_path(wish))
    });
}

/// Down the slope with 120 m/s, to a height of 30 meters. Returns the thrust.
fn descend(flight: &mut Flight, runway: Runway, log: &mut Log) -> f64 {
    const SPEED: f64 = 120.0;
    let slope = SLOPE.to_radians().tan();
    let mut level = 0.0;
    let mut list = [8e3, 4e3, 2e3].iter().peekable();
    flight.fly_as(600.0, |flight| {
        log.note(flight, 5.0);
        let around = flight.around();
        let ahead = runway.spot(flight).ahead;
        if list.next_if(|next| ahead < **next).is_some() {
            log.event(flight, "");
        }
        brake(flight, -1.0);
        let slow = SPEED - around.speed();
        level += 0.001 * slow;
        flight.throttle(Group::Main, (level + 0.05 * slow).clamp(0.0, 1.0));
        let error = 0.3 * (slope * ahead - around.height());
        let speed = around.velocity.x.hypot(around.velocity.z);
        let up = 0.8 * (error.clamp(-20.0, 20.0) - slope * speed - around.velocity.y);
        let right = to_axis(flight, runway);
        let wish = flight.wish_for(Bend { right, up });
        (around.height() > 30.0).then(|| flight.along_the_path(wish))
    });
    log.event(flight, "30 m: raise the nose");
    level
}

/// The bend to the axis of the runway.
fn to_axis(flight: &Flight, runway: Runway) -> f64 {
    let velocity = flight.around().velocity;
    let ahead = velocity.x.hypot(velocity.z);
    let wanted = -(runway.spot(flight).aside / (10.0 * ahead)).atan();
    ahead * 0.4 * (wanted - runway.heading(flight))
}

/// Opens the air brakes by one step if the ship is too fast, or closes them.
fn brake(flight: &mut Flight, excess: f64) {
    let now = flight.air_brakes();
    let wanted = 0.5 + 3.0 * excess;
    // 0, 0.5 and 1 are the places where they rest.
    if (2.0 * now).fract() != 0.0 {
    } else if wanted > now + 0.3 {
        flight.operate(Device::AirBrake, Turn::Open);
    } else if wanted < now - 0.3 {
        flight.operate(Device::AirBrake, Turn::Close);
    }
}

fn date(flight: &Flight) -> f64 {
    flight.cockpit().clock().date()
}

/// The distance to the Cape over the ground, in meters.
fn to_go(place: Place) -> f64 {
    let [longitude, latitude] = CAPE.map(f64::to_radians);
    let cape = Place {
        longitude,
        latitude,
        radius: RADIUS,
    };
    Fix::new(place, cape).distance
}

/// What the air does to the ship, in units of its weight.
fn load(flight: &Flight) -> f64 {
    let load = flight.load_of_air(flight.rudders()).force.length();
    load / flight.mass() / STANDARD_GRAVITY
}

/// An angle between −π and π.
fn wrapped(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// The log book. The first table is printed at once, the second at the end.
struct Log {
    start: f64,
    told: u32,
    moments: Vec<(f64, String)>,
}

impl Log {
    fn time(&self, flight: &Flight) -> f64 {
        (date(flight) - self.start) * DAY
    }

    /// Keeps a moment, but not more than one in some seconds.
    fn note(&mut self, flight: &Flight, pause: f64) {
        let time = self.time(flight);
        let last = self.moments.last();
        if last.is_none_or(|(last, _)| time - last > pause - 0.05) {
            self.moments.push((time, line(time, flight)));
        }
    }

    /// Prints a moment as the pilot sees it.
    fn event(&mut self, flight: &Flight, event: &str) {
        if self.told == 0 {
            println!(
                "   time   altitude     speed        up      to go  attack   bank    load"
            );
        }
        self.told += 1;
        let time = self.time(flight).round();
        let around = flight.around();
        println!(
            "{:>4.0}:{:02.0}{:>8.1} km{:>6.0} m/s{:>6.0} m/s{:>8.0} km{:>7.0}°{:>+6.0}°{:>6.1} g  {event}",
            (time / 60.0).floor(),
            time % 60.0,
            around.altitude / 1e3,
            around.speed(),
            around.velocity.y,
            to_go(around.place) / 1e3,
            around.stream.angle_of_attack().to_degrees(),
            -around.angles.bank.to_degrees(),
            load(flight),
        );
    }

    fn print(&self) {
        self.moments.iter().for_each(|(_, line)| println!("{line}"));
    }
}

/// A line of the second table.
fn line(time: f64, flight: &Flight) -> String {
    let around = flight.around();
    let [longitude, latitude] =
        [around.place.longitude, around.place.latitude].map(f64::to_degrees);
    format!(
        "{time:>6.0} s{:>9.3} km{longitude:>+11.4}°{latitude:>+9.4}°{:>6.0} m/s{:>6.0} m/s{:>8.1} km{:>7.1}°{:>+6.0}°{:>6.2} g",
        around.altitude / 1e3,
        around.speed(),
        around.velocity.y,
        to_go(around.place) / 1e3,
        around.stream.angle_of_attack().to_degrees(),
        -around.angles.bank.to_degrees(),
        load(flight),
    )
}
