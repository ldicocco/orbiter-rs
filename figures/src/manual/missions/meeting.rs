//! Launch windows, plane changes and the way to a station, computed for the scenario
//! `Checklists/Mission 1 - DG to ISS`.

use std::f64::consts::{PI, TAU};

use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::glam::{DVec2, DVec3, Vec3Swizzles};
use orbiter_core::gravity::StateVector;

use super::drawing::digits;
use super::flight::{Moment, Shape, earth};
use crate::canvas::v;

/// The tilt of the Earth's axis and its angle at the epoch J2000, from `Earth.cfg`.
const OBLIQUITY: f64 = 0.409_092_802_3;
const ANGLE_AT_EPOCH: f64 = 4.889_487_54;

/// Longitude and latitude of the ship on runway 33, in degrees.
pub const RUNWAY: [f64; 2] = [-80.682_504, 28.596_804];

/// A state in the frame of the ecliptic, relative to the Earth, made right-handed.
#[derive(Clone, Copy, Debug)]
pub struct State {
    pub date: f64,
    pub position: DVec3,
    pub velocity: DVec3,
}

impl State {
    /// From the lines `RPOS` and `RVEL` of a scenario, whose y axis points north.
    pub const fn from_scenario(date: f64, r: [f64; 3], w: [f64; 3]) -> Self {
        Self {
            date,
            position: DVec3::new(r[0], r[2], r[1]),
            velocity: DVec3::new(w[0], w[2], w[1]),
        }
    }

    pub fn normal(&self) -> DVec3 {
        self.position.cross(self.velocity).normalize()
    }

    pub fn shape(&self) -> Shape {
        let up = self.position.normalize();
        let ahead = self.normal().cross(up);
        let position = v(self.position.length(), 0.0);
        let velocity = v(self.velocity.dot(up), self.velocity.dot(ahead));
        Shape::of(earth().mu(), position, velocity)
    }

    /// The angle between the plane of the orbit and the equator, in radians.
    pub fn inclination(&self) -> f64 {
        to_equator(self.normal()).z.acos()
    }

    /// The state at another date, on the same ellipse.
    pub fn at(&self, date: f64) -> Self {
        const STEP: f64 = 5.0;
        let seconds = (date - self.date) * DAY;
        let count = (seconds.abs() / STEP).ceil().max(1.0);
        let rate = |s: [f64; 6]| {
            let r = DVec3::new(s[0], s[1], s[2]);
            let a = -r * earth().mu() / r.length().powi(3);
            [s[3], s[4], s[5], a.x, a.y, a.z]
        };
        let (r, w) = (self.position, self.velocity);
        let end = (0..count as u32).fold([r.x, r.y, r.z, w.x, w.y, w.z], |state, _| {
            super::flight::runge_kutta(state, seconds / count, rate)
        });
        Self {
            date,
            position: DVec3::new(end[0], end[1], end[2]),
            velocity: DVec3::new(end[3], end[4], end[5]),
        }
    }

    /// Longitude and latitude of the point below, in degrees.
    pub fn ground(&self) -> [f64; 2] {
        let p = to_equator(self.position).normalize();
        let longitude =
            (p.y.atan2(p.x) - earth_angle(self.date) + PI).rem_euclid(TAU) - PI;
        [longitude.to_degrees(), p.z.asin().to_degrees()]
    }
}

/// The same in the axes of the simulator, where y points to the north.
impl From<State> for StateVector {
    fn from(state: State) -> Self {
        let [position, velocity] =
            [state.position, state.velocity].map(Vec3Swizzles::xzy);
        Self { position, velocity }
    }
}

/// Where a ship is and how it flies when it has flown some moment of a planar flight that
/// began at `site` on `launch` in the plane of `orbit`.
pub fn in_plane(orbit: &State, site: [f64; 2], launch: f64, now: &Moment) -> State {
    let normal = orbit.normal();
    let start = place(launch, site);
    let start = (start - normal * start.dot(normal)).normalize();
    let ahead = normal.cross(start);
    // Clockwise flight that begins on the y axis.
    let lift = |p: DVec2| start * p.y + ahead * p.x;
    State {
        date: launch + now.time / DAY,
        position: lift(now.position),
        velocity: lift(now.velocity),
    }
}

/// The two planes from which an Orbit MFD can measure angles.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    Ecliptic,
    Equator,
}

/// The numbers of the Orbit MFD.
pub struct Readout {
    pub shape: Shape,
    pub radius: f64,
    pub speed: f64,
    /// Inclination, longitude of the node, angle from the node to the ship, and true
    /// anomaly, in radians.
    pub inclination: f64,
    pub node: f64,
    pub argument: f64,
    pub anomaly: f64,
}

impl Readout {
    pub fn new(state: &State, frame: Frame) -> Self {
        let turn = |p: DVec3| match frame {
            Frame::Ecliptic => p,
            Frame::Equator => to_equator(p),
        };
        let (r, w) = (turn(state.position), turn(state.velocity));
        let normal = r.cross(w).normalize();
        let node = DVec3::new(-normal.y, normal.x, 0.0).normalize();
        let angle =
            |a: DVec3, b: DVec3| a.cross(b).dot(normal).atan2(a.dot(b)).rem_euclid(TAU);
        let mu = earth().mu();
        // The vector that points to the periapsis.
        let lowest = w.cross(r.cross(w)) / mu - r.normalize();
        Self {
            shape: state.shape(),
            radius: r.length(),
            speed: w.length(),
            inclination: normal.z.acos(),
            node: node.y.atan2(node.x).rem_euclid(TAU),
            argument: angle(node, r),
            anomaly: angle(lowest, r),
        }
    }

    pub fn mean_anomaly(&self) -> f64 {
        let e = self.shape.e;
        let half = ((1.0 - e) / (1.0 + e)).sqrt() * (self.anomaly / 2.0).tan();
        let eccentric = 2.0 * half.atan();
        (eccentric - e * eccentric.sin()).rem_euclid(TAU)
    }

    /// The times to the lowest and to the highest point, in seconds.
    pub fn times(&self) -> [f64; 2] {
        let left = |angle: f64| {
            (angle - self.mean_anomaly()).rem_euclid(TAU) / TAU
                * self.shape.period(earth().mu())
        };
        [left(TAU - 1e-9), left(PI)]
    }

    /// The column of the Orbit MFD: distances from the center of the Earth, or altitudes.
    pub fn lines(&self, altitudes: bool) -> Vec<String> {
        let (names, ground) = if altitudes {
            (["PeA", "ApA", "Alt"], earth().radius)
        } else {
            (["PeR", "ApR", "Rad"], 0.0)
        };
        let Shape { a, e } = self.shape;
        let [low, high] = self.times();
        let periapsis = self.argument - self.anomaly;
        let distances = [
            ("SMa", a),
            ("SMi", a * (1.0 - e * e).sqrt()),
            (names[0], self.shape.periapsis() - ground),
            (names[1], self.shape.apoapsis() - ground),
            (names[2], self.radius - ground),
        ];
        let times = [
            ("T  ", self.shape.period(earth().mu())),
            ("PeT", low),
            ("ApT", high),
            ("Vel", self.speed),
        ];
        let mean = self.mean_anomaly();
        let angles = [
            ("Inc", self.inclination),
            ("LAN", self.node),
            ("LPe", self.node + periapsis),
            ("AgP", periapsis),
            ("TrA", self.anomaly),
            ("TrL", self.node + self.argument),
            ("MnA", mean),
            ("MnL", self.node + periapsis + mean),
        ];
        let number = |(name, value): (&str, f64)| format!("{name}{}", digits(value, 4));
        distances
            .into_iter()
            .map(number)
            .chain([format!("Ecc {e:.4}")])
            .chain(times.into_iter().map(number))
            .chain(angles.into_iter().map(|(name, value)| {
                format!("{name} {:6.2}°", value.rem_euclid(TAU).to_degrees())
            }))
            .collect()
    }
}

/// The station in the scenario of Chapter 21.
pub const STATION: State = State::from_scenario(
    51_983.561_932_017_4,
    [4_915_269.75, 4_084_559.88, -2_105_227.01],
    [5_064.033, -5_764.583, 645.739],
);

/// The glider in the scenario `Delta-glider/DG Mk4 in orbit`.
pub const GLIDER: State = State::from_scenario(
    51_982.529_292_557_9,
    [3_626_158.96, 4_307_928.18, -3_325_004.36],
    [6_623.108, -3_432.497, 2_656.884],
);

/// The glider docked to Mir in `Checklists/Mission 3 - Deorbit`.
pub const DOCKED: State = State::from_scenario(
    51_983.881_758_116_9,
    [5_672_844.68, -214_637.42, -3_509_394.82],
    [4_071.607, 401.128, 6_558.375],
);

fn to_equator(p: DVec3) -> DVec3 {
    let (sin, cos) = OBLIQUITY.sin_cos();
    DVec3::new(p.x, p.y * cos - p.z * sin, p.y * sin + p.z * cos)
}

/// The angle of Greenwich to the vernal equinox, in radians.
fn earth_angle(date: f64) -> f64 {
    (ANGLE_AT_EPOCH + TAU * (date - MJD_J2000) * DAY / earth().rotation).rem_euclid(TAU)
}

/// The direction of a place on the ground, along the axes of the ecliptic.
pub fn place(date: f64, [longitude, latitude]: [f64; 2]) -> DVec3 {
    let (sin_b, cos_b) = latitude.to_radians().sin_cos();
    let (sin_l, cos_l) = (earth_angle(date) + longitude.to_radians()).sin_cos();
    let (sin, cos) = OBLIQUITY.sin_cos();
    let p = DVec3::new(cos_b * cos_l, cos_b * sin_l, sin_b);
    DVec3::new(p.x, p.y * cos + p.z * sin, -p.y * sin + p.z * cos)
}

/// The dates after `from` at which a place is in the plane of an orbit, within a day.
pub fn windows(orbit: &State, site: [f64; 2], from: f64) -> Vec<f64> {
    const STEPS: u32 = 1440;
    let distance = |date: f64| place(date, site).dot(orbit.normal());
    (0..STEPS)
        .map(|i| from + f64::from(i) / f64::from(STEPS))
        .filter(|&date| distance(date) * distance(date + 1.0 / f64::from(STEPS)) <= 0.0)
        .map(|date| {
            // Halve the minute until it is short enough.
            let (mut low, mut high) = (date, date + 1.0 / f64::from(STEPS));
            for _ in 0..30 {
                let middle = f64::midpoint(low, high);
                if distance(low) * distance(middle) <= 0.0 {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            low
        })
        .collect()
}

/// The compass heading of the orbit above a place in its plane, first among the stars and
/// then over the turning ground, in degrees. `speed` is that of the ship at cut-off.
#[cfg(test)]
pub fn headings(orbit: &State, site: [f64; 2], date: f64, speed: f64) -> [f64; 2] {
    let up = place(date, site);
    let north = place(date, [site[0], site[1] + 90.0]);
    let east = north.cross(up);
    let ahead = orbit.normal().cross(up).normalize();
    let ground = earth().radius * TAU / earth().rotation * site[1].to_radians().cos();
    let compass = |w: DVec3| {
        w.dot(east)
            .atan2(w.dot(north))
            .to_degrees()
            .rem_euclid(360.0)
    };
    [compass(ahead), compass(ahead * speed - east * ground)]
}

/// A path relative to a station in a circular orbit: the exact difference of two orbits,
/// in kilometers. x points ahead along the orbit, y up. `offset` and `velocity` (in m and
/// m/s) are the ship's at the beginning.
pub fn relative_path(
    radius: f64,
    offset: DVec2,
    velocity: DVec2,
    seconds: f64,
) -> Vec<DVec2> {
    const STEP: f64 = 5.0;
    let mu = earth().mu();
    let turn = (mu / radius.powi(3)).sqrt();
    // The station flies toward +x and is at the top of its orbit at the beginning.
    let position = v(offset.x, radius + offset.y);
    let speed = velocity + v(turn * position.y, -turn * position.x);
    let rate = |[x, y, vx, vy]: [f64; 4]| {
        let a = -v(x, y) * mu / v(x, y).length().powi(3);
        [vx, vy, a.x, a.y]
    };
    let mut state = [position.x, position.y, speed.x, speed.y];
    (0..=(seconds / STEP) as u32)
        .map(|i| {
            let angle = turn * STEP * f64::from(i);
            let up = v(angle.sin(), angle.cos());
            let ship = v(state[0], state[1]) - up * radius;
            state = super::flight::runge_kutta(state, STEP, rate);
            v(ship.dot(-up.perp()), ship.dot(up)) / 1e3
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::flight::{ascent, quoted};
    use super::*;

    #[test]
    fn the_passes_of_chapter_25() {
        const STEP: f64 = 20.0;
        let distance = |time: f64| {
            let mir = DOCKED.at(DOCKED.date + time / DAY);
            let angle = mir.position.normalize().dot(place(mir.date, RUNWAY)).acos();
            angle * earth().radius / 1e3
        };
        let far: Vec<_> = (0..1_000).map(|i| distance(f64::from(i) * STEP)).collect();
        let passes: Vec<_> = far
            .windows(3)
            .zip(1..)
            .filter(|(w, _)| w[1] < w[0] && w[1] <= w[2] && w[1] < 1_000.0)
            .map(|(w, i)| (f64::from(i) * STEP, w[1]))
            .collect();
        let text = [
            (1_380.0, 627.0),
            (7_140.0, 235.0),
            (12_880.0, 258.0),
            (18_620.0, 716.0),
        ];
        assert_eq!(passes.len(), text.len(), "{passes:?}");
        for ((time, distance), (at, away)) in passes.into_iter().zip(text) {
            quoted("pass", time, at, STEP);
            quoted("distance of the runway", distance, away, 2.0);
        }
    }

    #[test]
    fn the_windows_of_chapter_21() {
        let found = windows(&STATION, RUNWAY, STATION.date);
        let headings: Vec<_> = found
            .iter()
            .map(|&date| headings(&STATION, RUNWAY, date, 7_910.0)[1])
            .collect();
        quoted(
            "first window",
            (found[0] - STATION.date) * DAY,
            6_308.0,
            5.0,
        );
        quoted("heading southeast", headings[0], 137.0, 0.5);
        quoted("heading northeast", headings[1], 43.0, 0.5);
    }

    #[test]
    fn the_station_is_ahead_after_the_launch_of_chapter_21() {
        let launch = windows(&STATION, RUNWAY, STATION.date)[0];
        let flight = ascent(STATION.inclination(), 6.731e6);
        let top = flight.event("insertion");
        // The ship flies in the station's plane from the place of the launch.
        let normal = STATION.normal();
        let start = place(launch, RUNWAY);
        let start = (start - normal * start.dot(normal)).normalize();
        let flown = top.position.x.atan2(top.position.y).rem_euclid(TAU);
        let ship = start * flown.cos() + normal.cross(start) * flown.sin();
        let station = STATION.at(launch + top.time / DAY).position.normalize();
        let ahead = ship.cross(station).dot(normal).atan2(ship.dot(station));
        quoted("degrees ahead", ahead.to_degrees(), 80.5, 1.0);
    }
}
