// harness: run data
//! Chapter 23: an eclipse, a transit and a meeting of planets, compared with what the
//! observatories say.

use std::error::Error;

use orbiter_core::almanac::Almanac;
use orbiter_core::constants::{DAY, SPEED_OF_LIGHT};
use orbiter_core::dates::{Date, tt_to_utc, utc_to_tt};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::sunlight::Ball;
use orbiter_core::system::{CelestialBody, System};

// ANCHOR: sky
/// How the sky of the Earth is computed.
#[derive(Clone, Copy, PartialEq)]
enum Light {
    /// Everything is seen where it is, as in the simulator.
    Instant,
    /// Everything is seen where it was when its light left.
    Travels,
}

struct Sky {
    system: System,
    almanac: Almanac,
}

impl Sky {
    fn index(&self, name: &str) -> usize {
        self.system.index(name).expect("a body of the solar system")
    }

    fn body(&self, name: &str) -> &CelestialBody {
        &self.system.bodies[self.index(name)]
    }

    /// A body at a date, seen from the center of the Earth.
    fn ball(&self, name: &str, date: f64, light: Light) -> Ball {
        let [body, earth] = [name, "Earth"].map(|name| self.index(name));
        let place = |body: usize, date| self.almanac.states_at(date)[body].position;
        let here = place(earth, date);
        let mut position = place(body, date) - here;
        if light == Light::Travels {
            // The second estimate is good enough: in the error of the first one, which is
            // below a second, nothing moves far.
            for _ in 0..2 {
                let way = position.length() / SPEED_OF_LIGHT;
                position = place(body, date - way / DAY) - here;
            }
        }
        Ball {
            position,
            radius: self.body(name).radius,
        }
    }

    /// The angle between two bodies, in radians.
    fn between(&self, a: &str, b: &str, date: f64, light: Light) -> f64 {
        let [a, b] = [a, b].map(|name| self.ball(name, date, light).position);
        a.cross(b).length().atan2(a.dot(b))
    }
}
// ANCHOR_END: sky

// ANCHOR: search
/// The date with the smallest value between two dates, if there is only one valley.
fn lowest(mut from: f64, mut to: f64, value: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..60 {
        let third = (to - from) / 3.0;
        if value(from + third) < value(to - third) {
            to -= third;
        } else {
            from += third;
        }
    }
    from.midpoint(to)
}

/// The date between two dates at which a value changes its sign.
fn change(mut from: f64, mut to: f64, value: impl Fn(f64) -> f64) -> f64 {
    let begin = value(from).is_sign_positive();
    for _ in 0..50 {
        let middle = from.midpoint(to);
        if value(middle).is_sign_positive() == begin {
            from = middle;
        } else {
            to = middle;
        }
    }
    from.midpoint(to)
}
// ANCHOR_END: search

// ANCHOR: shadow
/// The dark part of the Moon's shadow, where the Sun is covered entirely.
struct Shadow {
    /// Its middle on the ground.
    place: Place,
    /// Its width in meters, measured across.
    wide: f64,
    /// Its length on the ground, because it falls at an angle.
    long: f64,
}

/// The place where the line through the Sun and the Moon meets the ball of the Earth.
fn shadow(sky: &Sky, date: f64, light: Light) -> Option<Shadow> {
    let [sun, moon] = ["Sun", "Moon"].map(|name| sky.ball(name, date, light));
    let earth = sky.body("Earth");
    let away = (moon.position - sun.position).normalize();
    let middle = -moon.position.dot(away);
    let beside = (moon.position + away * middle).length_squared();
    if beside >= earth.radius.powi(2) {
        return None;
    }
    let way = middle - (earth.radius.powi(2) - beside).sqrt();
    let ground = moon.position + away * way;
    // The shadow gets narrower behind the Moon, because the Sun is larger.
    let narrower = (sun.radius - moon.radius) / sun.position.distance(moon.position);
    let wide = 2.0 * (moon.radius - way * narrower);
    Some(Shadow {
        place: (earth.spin.attitude_at(date).inverse() * ground).into(),
        wide,
        long: wide / -away.dot(ground.normalize()),
    })
}
// ANCHOR_END: shadow

/// The middle of the path from NASA's table (F. Espenak): the time, the latitude to the
/// north and the longitude to the west, in degrees and minutes.
const PATH: [(&str, [f64; 2], [f64; 2]); 8] = [
    ("2026-08-12T17:30", [73.0, 41.0], [27.0, 47.3]),
    ("2026-08-12T17:40", [68.0, 14.8], [26.0, 24.6]),
    ("2026-08-12T17:46", [65.0, 10.3], [25.0, 12.3]),
    ("2026-08-12T17:50", [63.0, 10.3], [24.0, 17.2]),
    ("2026-08-12T18:00", [58.0, 16.3], [21.0, 34.4]),
    ("2026-08-12T18:10", [53.0, 22.3], [18.0, 3.4]),
    ("2026-08-12T18:20", [48.0, 12.7], [13.0, 2.9]),
    ("2026-08-12T18:28", [43.0, 22.3], [6.0, 11.3]),
];

/// Compares the way of the shadow with NASA's.
fn follow_shadow(sky: &Sky) -> Result<(), Box<dyn Error>> {
    println!("The shadow of the Moon on 12 August 2026");
    println!("  time   latitude  longitude   wide   long    from NASA's path, in km");
    println!("    UT      north       west     km     km   as shown   light travels");
    for (text, north, west) in PATH {
        let date = utc_to_tt(text.parse::<Date>()?.mjd());
        let angle =
            |[degrees, minutes]: [f64; 2]| (degrees + minutes / 60.0).to_radians();
        let published = Place {
            longitude: -angle(west),
            latitude: angle(north),
            radius: sky.body("Earth").radius,
        };
        let [shown, better] = [Light::Instant, Light::Travels]
            .map(|light| shadow(sky, date, light).ok_or("no shadow"));
        let (shown, better) = (shown?, better?);
        let error = |place| DVec3::from(place).distance(published.into()) / 1e3;
        println!(
            "{:>6} {:>10.2} {:>10.2} {:>6.0} {:>6.0} {:>10.0} {:>15.0}",
            &text[11..],
            shown.place.latitude.to_degrees(),
            -shown.place.longitude.to_degrees(),
            shown.wide / 1e3,
            shown.long / 1e3,
            error(shown.place),
            error(better.place)
        );
    }
    Ok(())
}

/// The time of day in UTC.
fn time(date: f64) -> String {
    let date = Date::from_mjd(tt_to_utc(date) + 0.5 / DAY);
    format!("{:02}:{:02}:{:02}", date.hour, date.minute, date.second)
}

/// When the middle of the shadow is closest to the center of the Earth.
fn eclipse(sky: &Sky, light: Light) -> [String; 1] {
    let date = Date::new(2026, 8, 12).mjd();
    let distance = |date| {
        let [sun, moon] = ["Sun", "Moon"].map(|name| sky.ball(name, date, light));
        let axis = (moon.position - sun.position).normalize();
        moon.position.cross(axis).length()
    };
    [time(lowest(date + 0.6, date + 0.9, distance))]
}

// ANCHOR: transit
/// The five moments of the transit of Venus, and its smallest distance from the middle
/// of the Sun.
fn transit(sky: &Sky, light: Light) -> [String; 6] {
    let date = Date::new(2012, 6, 6).mjd();
    let (from, to) = (date - 0.2, date + 0.3);
    let apart = |date| sky.between("Sun", "Venus", date, light);
    let middle = lowest(from, to, apart);
    // Positive as long as Venus is farther out than the sum, or the difference, of the
    // radii.
    let radius = |name, date| sky.ball(name, date, light).angular_radius(DVec3::ZERO);
    let outside = |date| apart(date) - radius("Sun", date) - radius("Venus", date);
    let inside = |date| apart(date) - radius("Sun", date) + radius("Venus", date);
    [
        time(change(from, middle, outside)),
        time(change(from, middle, inside)),
        time(middle),
        time(change(middle, to, inside)),
        time(change(middle, to, outside)),
        format!("{:.0}\"", apart(middle).to_degrees() * 3600.0),
    ]
}
// ANCHOR_END: transit

/// When Jupiter and Saturn were closest, and how close.
fn conjunction(sky: &Sky, light: Light) -> [String; 2] {
    let date = Date::new(2020, 12, 21).mjd();
    let apart = |date| sky.between("Jupiter", "Saturn", date, light);
    let closest = lowest(date - 3.0, date + 4.0, apart);
    let date = Date::from_mjd(tt_to_utc(closest));
    [
        format!("day {} {:02}:{:02}", date.day, date.hour, date.minute),
        format!("{:.1}'", apart(closest).to_degrees() * 60.0),
    ]
}

/// Prints what is published, what the simulator shows, and what it would show if light
/// needed time.
fn compare<const N: usize>(
    sky: &Sky,
    title: &str,
    rows: [(&str, &str); N],
    event: impl Fn(&Sky, Light) -> [String; N],
) {
    println!("\n{title:<30} published      as shown   light travels");
    let [shown, better] =
        [Light::Instant, Light::Travels].map(|light| event(sky, light));
    for (((name, published), shown), better) in rows.into_iter().zip(shown).zip(better)
    {
        println!("{name:<26} {published:>13} {shown:>13} {better:>15}");
    }
}

/// The solar system, if the Sun were a ball of ten centimeters.
fn model(sky: &Sky) {
    let scale = 0.05 / sky.body("Sun").radius;
    let states = sky
        .almanac
        .states_at(utc_to_tt(Date::new(2026, 12, 29).mjd()));
    let place = |name| states[sky.index(name)].position;
    println!("\nA model with a Sun of 10 cm     size, mm   distance, m");
    for name in ["Mercury", "Earth", "Jupiter", "Neptune"] {
        let size = 2.0 * sky.body(name).radius * scale * 1e3;
        let distance = place(name).distance(place("Sun")) * scale;
        println!("{name:<30} {size:>9.1} {distance:>13.0}");
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let sky = Sky { system, almanac };

    follow_shadow(&sky)?;
    compare(
        &sky,
        "The same eclipse",
        [("greatest", "17:45:51")],
        eclipse,
    );
    compare(
        &sky,
        "Venus, 5 and 6 June 2012",
        [
            ("touches the Sun", "22:09:38"),
            ("is entirely before it", "22:27:34"),
            ("is closest to its middle", "01:29:36"),
            ("reaches the edge", "04:31:39"),
            ("is gone", "04:49:35"),
            ("smallest distance", "554\""),
        ],
        transit,
    );
    compare(
        &sky,
        "Jupiter and Saturn, 2020",
        [
            ("closest in December", "day 21 18:20"),
            ("distance", "6.1'"),
        ],
        conjunction,
    );
    model(&sky);
    Ok(())
}
