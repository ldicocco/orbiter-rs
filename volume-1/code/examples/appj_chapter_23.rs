// harness: run data
//! Appendix J: numbers for the exercises of Chapter 23.

use std::error::Error;

use orbiter_core::almanac::Almanac;
use orbiter_core::constants::{ASTRONOMICAL_UNIT, DAY, SPEED_OF_LIGHT};
use orbiter_core::dates::{Date, tt_to_utc, utc_to_tt};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::sunlight::Ball;
use orbiter_core::system::System;

struct Sky {
    system: System,
    almanac: Almanac,
}

impl Sky {
    fn balls<const N: usize>(&self, names: [&str; N], date: f64) -> [Ball; N] {
        let states = self.almanac.states_at(date);
        names.map(|name| {
            let body = self.system.index(name).expect("a body of the solar system");
            Ball {
                position: states[body].position,
                radius: self.system.bodies[body].radius,
            }
        })
    }

    /// The axes of the Earth, to go from the sky to the ground and back.
    fn earth_from_ground(&self, date: f64) -> orbiter_core::glam::DQuat {
        let earth = self.system.index("Earth").expect("the Earth");
        self.system.bodies[earth].spin.attitude_at(date)
    }

    // ANCHOR: shadow
    /// Where the line through the Sun and the Moon meets the ground.
    fn shadow(&self, date: f64) -> Option<Place> {
        let [sun, moon, earth] = self.balls(["Sun", "Moon", "Earth"], date);
        let away = (moon.position - sun.position).normalize();
        let to_earth = earth.position - moon.position;
        let middle = to_earth.dot(away);
        let beside = (to_earth - away * middle).length_squared();
        let half = (earth.radius.powi(2) - beside).max(0.0).sqrt();
        let ground = away * (middle - half) - to_earth;
        let ground = self.earth_from_ground(date).inverse() * ground;
        (half > 0.0).then(|| ground.into())
    }
    // ANCHOR_END: shadow

    // ANCHOR: dark
    /// For how many seconds the Sun is covered entirely, at a place around a date. The valleys
    /// at the edge of the Moon make its radius a little smaller.
    fn seconds_of_darkness(&self, place: Place, date: f64, valleys: f64) -> f64 {
        const STEP: f64 = 0.1;
        let is_dark = |step: &i32| {
            let date = date + f64::from(*step) * STEP / DAY;
            let [sun, mut moon, earth] = self.balls(["Sun", "Moon", "Earth"], date);
            moon.radius -= valleys;
            let eye =
                earth.position + self.earth_from_ground(date) * DVec3::from(place);
            sun.covered_by(moon, eye) >= 1.0
        };
        // Ten minutes in tenths of a second.
        let steps = (-3000..3000).filter(is_dark).count();
        steps as f64 * STEP
    }
    // ANCHOR_END: dark

    /// The angle between Venus and the Sun, in radii of the Sun.
    fn venus_from_sun(&self, date: f64) -> f64 {
        let [sun, venus, earth] = self.balls(["Sun", "Venus", "Earth"], date);
        let [to_sun, to_venus] =
            [sun, venus].map(|ball| ball.position - earth.position);
        // On the far side of the Sun, Venus passes behind it.
        if to_venus.length() > to_sun.length() {
            return f64::INFINITY;
        }
        to_sun.angle_between(to_venus) / sun.angular_radius(earth.position)
    }
}

fn degrees([degrees, minutes]: [f64; 2]) -> f64 {
    (degrees + minutes / 60.0).to_radians()
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let sky = Sky { system, almanac };
    let [ground] = sky.balls(["Earth"], 0.0).map(|earth| earth.radius);
    let place = |north, east| Place {
        longitude: degrees(east),
        latitude: degrees(north),
        radius: ground,
    };

    println!("1. The shadow on 2 August 2027");
    println!("    UT     north      east   km from NASA's path");
    let path = [
        ("09:30", [32.0, 14.4], [19.0, 41.0]),
        ("10:00", [26.0, 53.3], [31.0, 0.8]),
        ("10:06", [25.0, 38.3], [32.0, 58.8]),
        ("10:10", [24.0, 46.5], [34.0, 15.4]),
    ];
    for (time, north, east) in path {
        let date = utc_to_tt(format!("2027-08-02T{time}").parse::<Date>()?.mjd());
        let shadow = sky.shadow(date).ok_or("no shadow")?;
        let error = DVec3::from(shadow).distance(place(north, east).into()) / 1e3;
        println!(
            " {time} {:>9.2} {:>9.2} {error:>8.0}",
            shadow.latitude.to_degrees(),
            shadow.longitude.to_degrees()
        );
    }

    println!("\n2. The seconds of darkness");
    let [moon] = sky.balls(["Moon"], 0.0).map(|moon| moon.radius);
    // NASA's Moon for total eclipses, as a part of the radius of the Earth's equator.
    let valleys = moon - 0.272_281 * 6_378_137.0;
    println!("  the Moon without the light of its valleys: {valleys:.0} m less");
    println!("                      published   here   with valleys");
    for (name, date, published, place) in [
        (
            "2026, near Iceland",
            "2026-08-12T17:46",
            138.2,
            place([65.0, 10.3], [-25.0, -12.3]),
        ),
        (
            "2027, near Luxor",
            "2027-08-02T10:00",
            383.2,
            place([26.0, 53.3], [31.0, 0.8]),
        ),
    ] {
        let date = utc_to_tt(date.parse::<Date>()?.mjd());
        let [ball, rough] =
            [0.0, valleys].map(|depth| sky.seconds_of_darkness(place, date, depth));
        println!("{name:<20} {published:>10.1} {ball:>6.1} {rough:>14.1}");
    }

    println!("\n3. The light of Jupiter in 2026");
    // ANCHOR: light
    let start = Date::new(2026, 1, 1).mjd();
    let ways = (0..365).map(|day| {
        let date = utc_to_tt(start + f64::from(day));
        let [jupiter, earth] = sky.balls(["Jupiter", "Earth"], date);
        (jupiter.position.distance(earth.position), date)
    });
    let ways: Vec<_> = ways.collect();
    let nearest = ways.iter().copied().min_by(|a, b| a.0.total_cmp(&b.0));
    let farthest = ways.iter().copied().max_by(|a, b| a.0.total_cmp(&b.0));
    for (name, way) in [("nearest", nearest), ("farthest", farthest)] {
        let (way, date) = way.ok_or("an empty year")?;
        let Date { month, day, .. } = Date::from_mjd(tt_to_utc(date));
        println!(
            "  {name:<9} 2026-{month:02}-{day:02}  {:.2} AU  {:.1} minutes",
            way / ASTRONOMICAL_UNIT,
            way / SPEED_OF_LIGHT / 60.0
        );
    }
    println!(
        "  across the orbit of the Earth {:.1} minutes",
        2.0 * ASTRONOMICAL_UNIT / SPEED_OF_LIGHT / 60.0
    );
    // ANCHOR_END: light

    println!("\n4. Venus before the Sun, 2000 to 2130");
    // ANCHOR: transits
    let [from, to] = [2000, 2130].map(|year| Date::new(year, 1, 1).mjd());
    let mut day = from;
    while day < to {
        day += 1.0;
        // Venus passes by with 1.6 degrees per day, so a transit is within 4 radii.
        if sky.venus_from_sun(day) > 4.0 {
            continue;
        }
        let minutes = (-1440..1440).map(|minute| day + f64::from(minute) / 1440.0);
        let (distance, date) = minutes
            .map(|date| (sky.venus_from_sun(date), date))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .ok_or("no minutes")?;
        if distance < 1.0 {
            println!("  {} UT  {distance:.2}", Date::from_mjd(tt_to_utc(date)));
        }
        // The next one is not before the next year.
        day += 300.0;
    }
    // ANCHOR_END: transits
    Ok(())
}
