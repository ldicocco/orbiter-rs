//! The way to the Moon of Chapter 24: a ship between the Earth and a Moon that moves on a
//! circle, all in one plane.

use orbiter_core::constants::DAY;
use orbiter_core::glam::DVec2;

use super::flight::{earth, glider, moon, moon_distance, runge_kutta};
use crate::canvas::{steps, unit};

/// The altitude of the parking orbit: that of the recorded flight.
pub const PARKING: f64 = 265e3;

/// One moment of the flight, with the Earth at the origin. The Moon turns
/// counterclockwise, like the ship.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub time: f64,
    pub ship: DVec2,
    pub velocity: DVec2,
    pub moon: DVec2,
}

impl Point {
    /// The altitude above the surface of the Moon.
    pub fn above_moon(&self) -> f64 {
        (self.ship - self.moon).length() - moon().radius
    }

    pub fn moon_velocity(&self) -> DVec2 {
        self.moon.perp() * moon_rate()
    }
}

fn moon_rate() -> f64 {
    ((earth().mu() + moon().mu()) / moon_distance().powi(3)).sqrt()
}

/// Flies without engines until `stop` says so, for at most `days`.
pub fn coast(from: Point, days: f64, stop: impl Fn(&Point) -> bool) -> Vec<Point> {
    let phase = from.moon.to_angle() - moon_rate() * from.time;
    let moon_at = |time: f64| unit(phase + moon_rate() * time) * moon_distance();
    let mut path = vec![from];
    let mut now = from;
    while now.time < from.time + days * DAY && !stop(&now) {
        // Short steps near the Earth and the Moon, long ones between them.
        let near = now.ship.length().min((now.ship - now.moon).length() * 2.0);
        let step = (near / 6.6e6).powf(1.5).clamp(0.5, 60.0) * 5.0;
        let rate = |[x, y, vx, vy, time]: [f64; 5]| {
            let (r, m) = (DVec2::new(x, y), moon_at(time));
            let pull = |d: DVec2, mu: f64| -d * mu / d.length().powi(3);
            let a =
                pull(r, earth().mu()) + pull(r - m, moon().mu()) + pull(m, moon().mu());
            [vx, vy, a.x, a.y, 1.0]
        };
        let state = [
            now.ship.x,
            now.ship.y,
            now.velocity.x,
            now.velocity.y,
            now.time,
        ];
        let [x, y, vx, vy, time] = runge_kutta(state, step, rate);
        now = Point {
            time,
            ship: DVec2::new(x, y),
            velocity: DVec2::new(vx, vy),
            moon: moon_at(time),
        };
        path.push(now);
    }
    path
}

/// The beginning of the coast after a burn of `delta_v` in a circular orbit of this
/// altitude, at the angle 0, when the Moon is ahead by `lead`.
pub fn injection(altitude: f64, delta_v: f64, lead: f64) -> Point {
    let r = earth().radius + altitude;
    Point {
        time: 0.0,
        ship: DVec2::new(r, 0.0),
        velocity: DVec2::new(0.0, earth().circular_speed(altitude) + delta_v),
        moon: unit(lead) * moon_distance(),
    }
}

/// The place closest to the Moon on a path.
pub fn closest(path: &[Point]) -> &Point {
    path.iter()
        .min_by(|a, b| a.above_moon().total_cmp(&b.above_moon()))
        .expect("the path has points")
}

/// The way from the Earth to the Moon and, without a burn there, back to the point closest
/// to the Earth.
pub fn round_trip(from: Point) -> Vec<Point> {
    coast(from, 12.0, |p| {
        p.time > 4.5 * DAY && p.ship.dot(p.velocity) > 0.0 && p.ship.length() < 2e8
    })
}

/// The lead of the Moon with which the ship passes at the altitude `perilune` in front of
/// it, that is, on the way that leads back to the Earth.
pub fn aim(altitude: f64, delta_v: f64, perilune: f64) -> f64 {
    let wanted = perilune + moon().radius;
    // By how much the ship is too far from the Moon, counted along the Moon's way.
    let miss = |lead: f64| {
        let path = coast(injection(altitude, delta_v, lead), 6.0, |p| {
            p.time > DAY && (p.ship - p.moon).dot(p.velocity - p.moon_velocity()) > 0.0
        });
        let end = path.last().expect("the path has points");
        let side = (end.ship - end.moon).perp_dot(end.velocity - end.moon_velocity());
        (end.above_moon() + moon().radius) * -side.signum() - wanted
    };
    // The ship is far ahead of the Moon if the Moon's lead is small.
    let samples: Vec<f64> = steps(1.9, 2.4, 100).collect();
    samples
        .windows(2)
        .find(|pair| (0.0..1e8).contains(&miss(pair[0])) && miss(pair[1]) <= 0.0)
        .map_or(f64::NAN, |pair| root([pair[0], pair[1]], miss))
}

/// The burn after which the Moon alone turns the ship around, so that it comes back to the
/// Earth's air without another burn.
pub fn free_return(altitude: f64, perilune: f64) -> f64 {
    root([3_135.0, 3_150.0], |delta_v| {
        let path = round_trip(injection(
            altitude,
            delta_v,
            aim(altitude, delta_v, perilune),
        ));
        let end = path.last().expect("the path has points");
        // Negative if the ship comes back around the wrong side of the Earth.
        let height = end.ship.length() * end.ship.perp_dot(end.velocity).signum();
        height - earth().radius - 50e3
    })
}

/// Where a function that falls through zero does so.
fn root([mut low, mut high]: [f64; 2], f: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..30 {
        let middle = f64::midpoint(low, high);
        if f(middle) > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    f64::midpoint(low, high)
}

/// One moment of the landing on the Moon.
#[derive(Clone, Copy, Debug)]
pub struct Descent {
    pub time: f64,
    /// The way still to fly over the ground, in meters.
    pub distance: f64,
    pub altitude: f64,
    /// Over the ground, and downward, in m/s.
    pub speed: f64,
    pub sink: f64,
    pub mass: f64,
}

/// The landing of Chapter 24: from the lowest point of an orbit at `altitude`, the main
/// engines brake while the hover engines carry the ship.
pub fn landing(altitude: f64, speed: f64, mass: f64) -> Vec<Descent> {
    const STEP: f64 = 0.1;
    let radius = moon().radius;
    let flow = |force: f64| force / glider::EXHAUST * STEP;
    let mut now = Descent {
        time: 0.0,
        distance: 0.0,
        altitude,
        speed,
        sink: 0.0,
        mass,
    };
    let mut path = vec![now];
    while now.altitude > 0.0 && now.time < 1_000.0 {
        // Full thrust down to 100 m/s, then gently to a stop above the pad.
        let brake = if now.speed > 100.0 {
            glider::THRUST
        } else {
            (now.speed / 20.0).min(2.0) * now.mass
        };
        // How fast to go down: ever more slowly, with a last meter per second.
        let wanted = (now.altitude / 15.0).clamp(1.0, 85.0);
        let r = radius + now.altitude;
        let weight = moon().mu() / (r * r) - now.speed * now.speed / r;
        let carry =
            ((now.sink - wanted) * 0.3 + weight).clamp(0.0, glider::HOVER / now.mass);
        now.sink += (weight - carry) * STEP;
        now.speed = (now.speed - brake / now.mass * STEP).max(0.0);
        now.altitude -= now.sink * STEP;
        now.distance -= now.speed * STEP * radius / r;
        now.mass -= flow(brake) + flow(carry * now.mass);
        now.time += STEP;
        path.push(now);
    }
    let end = now.distance;
    path.iter_mut().for_each(|point| point.distance -= end);
    path
}

#[cfg(test)]
mod tests {
    use super::super::flight::{Shape, quoted};
    use super::*;

    const PERILUNE: f64 = 120e3;

    #[test]
    fn the_flight_of_chapter_24() {
        let lead = aim(PARKING, 3_130.0, PERILUNE);
        quoted("lead of the Moon", lead.to_degrees(), 129.0, 0.1);
        let path = round_trip(injection(PARKING, 3_130.0, lead));
        let near = closest(&path);
        quoted("perilune", near.above_moon() / 1e3, 120.0, 1.0);
        quoted("arrival", near.time / 3_600.0, 78.8, 0.1);
        let speed = (near.velocity - near.moon_velocity()).length();
        quoted("speed at the Moon", speed, 2_488.0, 1.0);
        quoted(
            "capture",
            speed - moon().circular_speed(PERILUNE),
            863.0,
            1.0,
        );
    }

    #[test]
    fn the_free_return() {
        let burn = free_return(PARKING, PERILUNE);
        quoted("burn", burn, 3_143.6, 0.1);
        let path = round_trip(injection(PARKING, burn, aim(PARKING, burn, PERILUNE)));
        let end = path.last().expect("the path has points");
        quoted("back after days", end.time / 86_400.0, 5.73, 0.02);
    }

    #[test]
    fn the_landing() {
        let mu = moon().mu();
        let radius = moon().radius;
        let low = Shape::between(radius + 15e3, radius + PERILUNE);
        let brake = moon().circular_speed(PERILUNE) - low.speed(mu, radius + PERILUNE);
        quoted("out of the orbit", brake, 23.8, 0.1);
        quoted("half an orbit", low.period(mu) / 120.0, 57.0, 0.6);
        let speed = low.speed(mu, radius + 15e3);
        quoted("speed at 15 km", speed, 1_697.0, 1.0);
        let path = landing(15e3, speed, 17_370.0);
        let end = path.last().expect("the landing has moments");
        quoted("touchdown", end.time, 276.0, 1.0);
        assert!(end.sink < 1.5, "touches down with {} m/s", end.sink);
        let after = &path[850];
        quoted("where it begins", path[0].distance / 1e3, 79.0, 0.2);
        quoted("speed after 85 s", after.speed, 100.0, 2.0);
        quoted("altitude after 85 s", after.altitude / 1e3, 12.4, 0.1);
    }

    #[test]
    fn the_start_from_the_moon() {
        let mu = moon().mu();
        let radius = moon().radius;
        let up = Shape::between(radius, radius + PERILUNE);
        let ideal = up.speed(mu, radius) + moon().circular_speed(PERILUNE)
            - up.speed(mu, radius + PERILUNE);
        quoted("without losses", ideal, 1_734.0, 1.0);
    }
}
