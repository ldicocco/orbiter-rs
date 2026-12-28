//! Chapters 3 to 6 and Appendix A: moving through the air.

use std::f64::consts::{E, FRAC_PI_2, PI, SQRT_2};
use std::sync::LazyLock;

use orbiter_core::glam::DVec2;

use super::atmosphere::US_STANDARD_1976;
use super::motion::{Flight, GRAVITY, RADIUS, density, gravity};
use super::wing::{AREA, CHORD, delta_glider, wave_drag};
use crate::canvas::{Anchor, Canvas, Color, Text, rectangle, steps, unit, v};
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, ship_side};

const LEFT: fn(Color) -> (Anchor, Color) = |color| (Anchor::Left, color);
const RIGHT: fn(Color) -> (Anchor, Color) = |color| (Anchor::Right, color);

pub fn forces() -> Canvas {
    let mut c = Canvas::points(480.0, 270.0);
    let at = v(235.0, 122.0);
    let [path, attack] = [0.0f64, 14f64.to_radians()];
    let nose = path + attack;
    for y in [66.0, 92.0, 122.0, 152.0, 178.0] {
        c.arrow(v(456.0, y), v(400.0, y), Color::Planet);
    }
    c.note(v(456.0, 200.0), "air", Anchor::Right, Color::Planet);
    ship_side(&mut c, at, nose, 170.0, Color::Faint);
    c.dashed(at, at + unit(path) * 150.0, Color::Neutral);
    c.dashed(at, at + unit(nose) * 150.0, Color::Neutral);
    c.arc(at, 120.0, [path, nose], Color::Neutral);
    c.label(
        at + unit(nose / 2.0) * 133.0,
        "α",
        Anchor::Center,
        Color::Neutral,
    );
    c.arrow(at, at + v(0.0, 112.0), Color::Orbit);
    c.label(
        at + v(10.0, 108.0),
        "lift 𝐿 = 𝑐_{𝐿} 𝑞_{∞} 𝑆",
        Anchor::Left,
        Color::Orbit,
    );
    c.arrow(at, at - v(118.0, 0.0), Color::Motion);
    c.label(
        at + v(-174.0, 0.0),
        "drag 𝐷 = 𝑐_{𝐷} 𝑞_{∞} 𝑆",
        Anchor::Center,
        Color::Motion,
    );
    c.arrow(at, at - v(0.0, 92.0), Color::Frame);
    c.label(at + v(10.0, -86.0), "weight 𝑚𝑔", Anchor::Left, Color::Frame);
    c.dot(at, Color::Neutral);
    c.note(
        at + unit(nose) * 158.0 + v(0.0, 4.0),
        "nose",
        Anchor::Left,
        Color::Neutral,
    );
    c
}

pub fn coefficients() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("angle of attack α, in degrees", [-40.0, 80.0], 20.0),
        Axis::linear("coefficient", [-0.6, 1.2], 0.2),
    );
    let at = |degrees: f64| delta_glider(degrees.to_radians(), 0.0);
    plot.dashed([(-40.0, 0.0), (80.0, 0.0)], Color::Neutral);
    plot.function(|angle| at(angle).lift, Color::Orbit);
    plot.function(|angle| at(angle).drag, Color::Motion);
    plot.function(|angle| 10.0 * at(angle).moment, Color::Frame);
    plot.label([40.0, 0.46], v(4.0, 8.0), "lift 𝑐_{𝐿}", LEFT(Color::Orbit));
    plot.label(
        [58.0, 0.315],
        v(0.0, -14.0),
        "drag 𝑐_{𝐷}",
        LEFT(Color::Motion),
    );
    plot.label(
        [30.0, -0.1],
        v(4.0, -10.0),
        "moment, ten times 𝑐_{𝑀}",
        LEFT(Color::Frame),
    );
    plot.dot(20.0, 1.0, Color::Orbit);
    plot.label([20.0, 1.0], v(9.0, 4.0), "stall", LEFT(Color::Orbit));
    plot.finish()
}

pub fn polar() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("drag coefficient 𝑐_{𝐷}", [0.0, 0.4], 0.1),
        Axis::linear("lift coefficient 𝑐_{𝐿}", [0.0, 1.1], 0.2),
    );
    let cases = [
        (0.3, Color::Orbit),
        (1.05, Color::Motion),
        (1.5, Color::Frame),
    ];
    for (row, (mach, color)) in (0..).map(f64::from).zip(cases) {
        let at = |degrees: f64| delta_glider(degrees.to_radians(), mach);
        plot.curve(
            steps(-2.0, 20.0, 220)
                .map(at)
                .map(|wing| (wing.drag, wing.lift)),
            color,
        );
        let best = steps(0.0, 20.0, 400)
            .map(at)
            .max_by(|a, b| (a.lift / a.drag).total_cmp(&(b.lift / b.drag)));
        if let Some(best) = best {
            // The tangent from the origin has the steepest slope.
            let slope = best.lift / best.drag;
            plot.dashed([(0.0, 0.0), (1.05 / slope, 1.05)], color);
            plot.dot(best.drag, best.lift, color);
            let text = format!("Mach {mach}: 𝐿/𝐷 = {slope:.1} at best");
            plot.label([0.21, 0.35 - 0.1 * row], DVec2::ZERO, &text, LEFT(color));
        }
    }
    plot.finish()
}

pub fn wave() -> Canvas {
    let mut plot = Plot::sized(
        Axis::linear("Mach number", [0.0, 6.0], 1.0),
        Axis::linear("wave drag, added to 𝑐_{𝐷}", [0.0, 0.05], 0.01),
        v(560.0, 250.0),
    );
    plot.function(wave_drag, Color::Motion);
    plot.dashed([(1.0, 0.0), (1.0, 0.05)], Color::Neutral);
    plot.label(
        [1.0, 0.047],
        v(8.0, 0.0),
        "the speed of sound",
        LEFT(Color::Neutral),
    );
    plot.label(
        [2.6, 0.0075],
        v(0.0, 24.0),
        "falls like 1/√(𝑀² − 1)",
        LEFT(Color::Motion),
    );
    plot.finish()
}

pub fn surfaces() -> Canvas {
    let mut c = Canvas::new(v(-10.6, -11.0), v(26.4, 21.6), 18.0);
    // The outline from above, nose up, right half first.
    let half = [
        (0.0, 10.4),
        (0.9, 8.0),
        (1.6, 4.0),
        (2.2, 1.0),
        (8.6, -5.6),
        (8.8, -6.6),
        (2.4, -6.6),
        (2.0, -8.4),
        (0.0, -8.4),
    ];
    let left = half.iter().rev().map(|(x, y)| v(-x, *y));
    let outline = half.iter().map(|(x, y)| v(*x, *y)).chain(left);
    c.fill(outline, Color::Faint, 0.6);
    for side in [-1.0, 1.0] {
        let flap =
            |low: DVec2, high: DVec2| rectangle(low, high).map(|p| v(p.x * side, p.y));
        c.fill(flap(v(5.6, -7.6), v(8.6, -6.7)), Color::Motion, 0.8);
        c.fill(flap(v(2.5, -7.6), v(5.4, -6.7)), Color::Orbit, 0.8);
        c.fill(flap(v(2.4, -4.4), v(3.2, -2.4)), Color::Neutral, 0.5);
    }
    c.fill(
        [v(-0.18, -8.9), v(0.18, -8.9), v(0.12, -4.6), v(-0.12, -4.6)],
        Color::Frame,
        0.8,
    );
    c.dashed(v(0.0, -10.4), v(0.0, 10.4), Color::Neutral);
    c.dashed(v(-10.2, 0.0), v(10.2, 0.0), Color::Neutral);
    c.dot(DVec2::ZERO, Color::Neutral);
    let texts = [
        (v(8.9, -7.2), v(9.8, -8.3), "ailerons: roll", Color::Motion),
        (v(5.0, -7.7), v(5.8, -9.6), "elevator: pitch", Color::Orbit),
        (v(0.2, -8.9), v(1.2, -10.4), "rudder: yaw", Color::Frame),
        (v(3.3, -3.0), v(9.2, -2.4), "airbrakes", Color::Neutral),
    ];
    for (from, to, text, color) in texts {
        c.stroke([from, to], color, 0.8, "");
        c.label(to + v(0.2, 0.0), text, Anchor::Left, color);
    }
    c.label(v(0.4, 0.8), "center of mass", Anchor::Left, Color::Neutral);
    c.note(v(9.0, 0.7), "pitch axis", Anchor::Left, Color::Neutral);
    c.note(v(0.4, 9.9), "  roll axis", Anchor::Left, Color::Neutral);
    c
}

/// The pitching moment of the whole glider about its center of mass, as a coefficient. The
/// wing pulls 0.3 meters and the elevator 7.2 meters behind the center.
fn moment(angle: f64, elevator: f64) -> f64 {
    let wing = delta_glider(angle, 0.0);
    let [wing_arm, elevator_arm] = [0.3, 7.2];
    let elevator_lift = -elevator * 1.4 * 1.7 / AREA;
    wing.moment - (wing.lift * wing_arm + elevator_lift * elevator_arm) / CHORD
}

pub fn trim() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("angle of attack α, in degrees", [-10.0, 25.0], 5.0),
        Axis::linear("moment about the center of mass", [-0.08, 0.06], 0.02),
    );
    plot.dashed([(-10.0, 0.0), (25.0, 0.0)], Color::Neutral);
    let cases = [
        (0.0, Color::Orbit, "elevator neutral", -28.0),
        (0.5, Color::Motion, "half up", -14.0),
        (1.0, Color::Frame, "fully up", -14.0),
    ];
    for (elevator, color, text, lower) in cases {
        let at = |degrees: f64| moment(degrees.to_radians(), elevator);
        plot.function(at, color);
        plot.label([-9.5, at(-9.5)], v(0.0, lower), text, LEFT(color));
        let zero = steps(-10.0, 25.0, 3500).find(|degrees| at(*degrees) < 0.0);
        if let Some(degrees) = zero {
            plot.dot(degrees, 0.0, color);
            let text = format!("{degrees:.0}°").replace('-', "−");
            plot.label([degrees, 0.0], v(5.0, 10.0), &text, LEFT(color));
        }
    }
    plot.label(
        [-9.5, -0.066],
        DVec2::ZERO,
        "above zero the nose rises, below it sinks",
        LEFT(Color::Neutral),
    );
    plot.finish()
}

pub fn phugoid() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("distance, in km", [0.0, 25.0], 5.0),
        Axis::linear("altitude, in km", [0.0, 6.0], 1.0),
    );
    let mass = 13_000.0;
    let wing = delta_glider(6f64.to_radians(), 0.0);
    let push =
        |now: &Flight| v(-wing.drag, wing.lift) * now.dynamic_pressure() * AREA / mass;
    let glide = (wing.drag / wing.lift).atan();
    let altitude = 5_000.0;
    let steady = (2.0 * mass * GRAVITY * glide.cos()
        / (density(altitude) * wing.lift * AREA))
        .sqrt();
    let glides = [(1.0, -glide, Color::Frame), (1.35, 0.0, Color::Orbit)];
    for (faster, angle, color) in glides {
        let start = Flight {
            time: 0.0,
            altitude,
            distance: 0.0,
            speed: steady * faster,
            angle,
        };
        let path: Vec<_> = start
            .fly(0.1, push)
            .take_while(|now| now.altitude > 0.0 && now.distance < 25_000.0)
            .collect();
        let points = path
            .iter()
            .map(|now| (now.distance / 1e3, now.altitude / 1e3));
        if faster > 1.0 {
            plot.curve(points, color);
            let crests = path.windows(2).filter_map(|pair| match pair {
                [a, b] if a.angle > 0.0 && b.angle <= 0.0 => Some(*b),
                _ => None,
            });
            for crest in crests.take(4) {
                let place = [crest.distance / 1e3, crest.altitude / 1e3];
                plot.dot(place[0], place[1], color);
                let text = format!("{:.0} s, {:.0} m/s", crest.time, crest.speed);
                plot.label(place, v(0.0, 14.0), &text, LEFT(color));
            }
        } else {
            plot.dashed(points, color);
        }
    }
    let period = SQRT_2 * PI * steady / GRAVITY;
    let text = format!("steady glide at {steady:.0} m/s; 𝑇 = √2 π 𝑣/𝑔 = {period:.0} s");
    plot.label([0.6, 0.5], DVec2::ZERO, &text, LEFT(Color::Frame));
    plot.finish()
}

/// A rocket with two stages on its way to an orbit at 200 kilometers.
#[derive(Clone, Copy, Debug)]
struct Climb {
    time: f64,
    altitude: f64,
    distance: f64,
    /// Along the ground and upward.
    velocity: DVec2,
    mass: f64,
    second_stage: bool,
    /// What gravity, the air and steering have cost, in meters per second.
    gravity_loss: f64,
    drag_loss: f64,
    steering_loss: f64,
}

/// Mass, propellant, thrust and specific impulse of the stages.
const FIRST: [f64; 4] = [300e3, 200e3, 4.0e6, 300.0];
const SECOND: [f64; 4] = [85e3, 72e3, 700e3, 345.0];
const TARGET: f64 = 200e3;

impl Climb {
    fn stage(&self) -> [f64; 4] {
        if self.second_stage { SECOND } else { FIRST }
    }

    fn circular_speed(&self) -> f64 {
        (gravity(self.altitude) * (RADIUS + self.altitude)).sqrt()
    }

    /// The direction in which the engine pushes.
    fn direction(&self) -> DVec2 {
        if !self.second_stage {
            return match self.time {
                t if t < 12.0 => DVec2::Y,
                // Lean over a little, then let gravity bend the path.
                t if t < 24.0 => unit(FRAC_PI_2 - 2f64.to_radians()),
                _ => self.velocity.normalize(),
            };
        }
        // Reach the altitude with no vertical speed when the orbital speed is reached.
        let push = SECOND[2] / self.mass;
        let left = ((self.circular_speed() - self.velocity.x) / push / 1.2).max(25.0);
        let climb = 6.0 * (TARGET - self.altitude) / (left * left)
            - 4.0 * self.velocity.y / left;
        let radius = RADIUS + self.altitude;
        let up = climb + gravity(self.altitude) - self.velocity.x.powi(2) / radius;
        let sine = (up / push).clamp(-0.4, 0.7);
        v((1.0 - sine * sine).sqrt(), sine)
    }

    fn step(self, step: f64) -> Self {
        let [_, _, thrust, impulse] = self.stage();
        let radius = RADIUS + self.altitude;
        let speed = self.velocity.length();
        let along = self.velocity.normalize_or(DVec2::Y);
        let push = self.direction() * thrust / self.mass;
        // A drag coefficient of 0.4 and a diameter of 4 meters.
        let drag =
            0.5 * density(self.altitude) * speed * speed * 0.4 * 12.6 / self.mass;
        let weight = gravity(self.altitude);
        let DVec2 { x, y } = self.velocity;
        let curve = v(-x * y / radius, x * x / radius);
        let rate = push - along * drag - DVec2::Y * weight + curve;
        Self {
            time: self.time + step,
            altitude: self.altitude + y * step,
            distance: self.distance + x * RADIUS / radius * step,
            velocity: self.velocity + rate * step,
            mass: self.mass - thrust / (impulse * GRAVITY) * step,
            gravity_loss: self.gravity_loss + weight * along.y * step,
            drag_loss: self.drag_loss + drag * step,
            steering_loss: self.steering_loss
                + (push.length() - push.dot(along)) * step,
            ..self
        }
    }
}

/// The whole climb, ten steps per second.
static CLIMB: LazyLock<Vec<Climb>> = LazyLock::new(|| {
    let start = Climb {
        time: 0.0,
        altitude: 0.0,
        distance: 0.0,
        velocity: v(0.0, 0.0),
        mass: FIRST[0],
        second_stage: false,
        gravity_loss: 0.0,
        drag_loss: 0.0,
        steering_loss: 0.0,
    };
    std::iter::successors(Some(start), |now| {
        let next = now.step(0.1);
        let empty = !now.second_stage && next.mass <= FIRST[0] - FIRST[1];
        let next = Climb {
            mass: if empty { SECOND[0] } else { next.mass },
            second_stage: now.second_stage || empty,
            ..next
        };
        let going = next.velocity.x < next.circular_speed();
        (going && next.mass > SECOND[0] - SECOND[1]).then_some(next)
    })
    .collect()
});

pub fn ascent() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("distance over the ground, in km", [0.0, 2000.0], 500.0),
        Axis::linear("altitude, in km", [0.0, 250.0], 50.0),
    );
    let place = |now: &Climb| (now.distance / 1e3, now.altitude / 1e3);
    let (first, second): (Vec<_>, Vec<_>) =
        CLIMB.iter().partition(|now| !now.second_stage);
    plot.curve(first.iter().copied().map(place), Color::Motion);
    plot.curve(second.iter().copied().map(place), Color::Orbit);
    let mark = |plot: &mut Plot, now: &Climb, offset: DVec2, text: &str, color| {
        let (x, y) = place(now);
        plot.dot(x, y, color);
        let text = format!(
            "{text}{:.0} s: {:.1} km/s",
            now.time,
            now.velocity.length() / 1e3
        );
        plot.label([x, y], offset, &text, LEFT(color));
    };
    if let Some(now) = first.last() {
        mark(&mut plot, now, v(12.0, -4.0), "staging, ", Color::Motion);
    }
    let times = [(240.0, v(4.0, -14.0)), (360.0, v(4.0, -14.0))];
    for (time, offset) in times {
        if let Some(now) = second.iter().find(|now| now.time >= time) {
            mark(&mut plot, now, offset, "", Color::Orbit);
        }
    }
    if let Some(now) = second.last() {
        let (x, y) = place(now);
        plot.dot(x, y, Color::Orbit);
        let text = format!(
            "{:.0} s: in orbit with {:.2} km/s",
            now.time,
            now.velocity.length() / 1e3
        );
        plot.label([x, y], v(-4.0, 16.0), &text, RIGHT(Color::Orbit));
    }
    plot.finish()
}

pub fn losses() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time, in s", [0.0, 500.0], 100.0),
        Axis::linear("speed, in km/s", [0.0, 10.0], 2.0),
    );
    let layers = [
        ("speed of the ship", Color::Orbit),
        ("lost to gravity", Color::Motion),
        ("lost to steering", Color::Frame),
        ("lost to the air", Color::Other),
    ];
    let sums = |now: &Climb| {
        let mut sum = 0.0;
        [
            now.velocity.length(),
            now.gravity_loss,
            now.steering_loss,
            now.drag_loss,
        ]
        .map(|part| {
            sum += part;
            sum / 1e3
        })
    };
    let path: Vec<_> = CLIMB.iter().step_by(20).chain(CLIMB.last()).collect();
    for (i, (name, color)) in layers.into_iter().enumerate() {
        let under = |now: &Climb| if i == 0 { 0.0 } else { sums(now)[i - 1] };
        let top = path.iter().map(|now| (now.time, sums(now)[i]));
        let bottom = path.iter().rev().map(|now| (now.time, under(now)));
        let corners: Vec<_> = top.chain(bottom).map(|(x, y)| plot.at(x, y)).collect();
        plot.canvas().fill(corners, color, 0.35);
        if let Some(end) = CLIMB.last() {
            let gain = sums(end)[i] - under(end);
            let text = format!("{name}: {gain:.2}");
            let at = [20.0, 6.4 + 0.75 * i as f64];
            plot.label(at, DVec2::ZERO, &text, LEFT(color));
        }
    }
    plot.finish()
}

pub fn max_q() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time, in s", [0.0, 150.0], 30.0),
        Axis::linear("dynamic pressure, in kPa", [0.0, 35.0], 5.0),
    );
    let pressure =
        |now: &Climb| 0.5 * density(now.altitude) * now.velocity.length_squared() / 1e3;
    let path = || CLIMB.iter().map(|now| (now.time, pressure(now)));
    plot.curve(path(), Color::Orbit);
    let most = CLIMB
        .iter()
        .max_by(|a, b| pressure(a).total_cmp(&pressure(b)));
    if let Some(now) = most {
        let at = [now.time, pressure(now)];
        plot.dot(at[0], at[1], Color::Motion);
        let text = format!(
            "max q: {:.0} s, {:.0} km, {:.0} m/s",
            now.time,
            now.altitude / 1e3,
            now.velocity.length()
        );
        plot.label(at, v(10.0, 9.0), &text, LEFT(Color::Motion));
    }
    let sound = CLIMB.iter().find(|now| {
        now.velocity.length() > US_STANDARD_1976.speed_of_sound(now.altitude)
    });
    if let Some(now) = sound {
        plot.dashed([(now.time, 0.0), (now.time, 35.0)], Color::Neutral);
        let at = [now.time, 3.0];
        plot.label(at, v(-6.0, 0.0), "Mach 1", RIGHT(Color::Neutral));
    }
    plot.finish()
}

pub fn azimuth() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("inclination of the orbit, in degrees", [0.0, 180.0], 30.0),
        Axis::linear("launch azimuth, in degrees", [-90.0, 90.0], 30.0),
    );
    let sites = [
        ("Kourou, 5.2° N", 5.24, Color::Frame),
        ("Cape Canaveral, 28.6° N", 28.58, Color::Orbit),
        ("Baikonur, 46.0° N", 45.96, Color::Motion),
    ];
    for (i, (name, latitude, color)) in sites.into_iter().enumerate() {
        let points = steps(latitude, 180.0 - latitude, 400).map(|inclination| {
            let sine =
                f64::to_radians(inclination).cos() / f64::to_radians(latitude).cos();
            (inclination, sine.clamp(-1.0, 1.0).asin().to_degrees())
        });
        plot.curve(points, color);
        let at = [100.0, 84.0 - 9.0 * i as f64];
        plot.label(at, DVec2::ZERO, name, LEFT(color));
    }
    plot.label(
        [4.0, -50.0],
        DVec2::ZERO,
        "90° is east",
        LEFT(Color::Neutral),
    );
    plot.label(
        [4.0, -64.0],
        DVec2::ZERO,
        "0° is north",
        LEFT(Color::Neutral),
    );
    plot.label(
        [4.0, -78.0],
        DVec2::ZERO,
        "−90° is west",
        LEFT(Color::Neutral),
    );
    plot.finish()
}

/// A capsule with a mass of 350 kilograms per square meter of drag area and some lift.
fn capsule(lift_over_drag: f64) -> impl Fn(&Flight) -> DVec2 {
    move |now| v(-1.0, lift_over_drag) * now.dynamic_pressure() / 350.0
}

pub fn corridor() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("distance over the ground, in km", [0.0, 4000.0], 1000.0),
        Axis::linear("altitude, in km", [0.0, 125.0], 25.0),
    );
    let cases = [
        (5.2, Color::Frame, [800.0, 95.0], "leaves the air again"),
        (5.7, Color::Orbit, [2080.0, 30.0], "comes down"),
        (7.5, Color::Motion, [2080.0, 14.0], "comes down hard"),
    ];
    for (degrees, color, place, text) in cases {
        let path: Vec<_> = Flight::entry(11_000.0, degrees)
            .fly(0.25, capsule(0.0))
            .take_while(|now| {
                (0.0..=120_001.0).contains(&now.altitude) && now.distance < 4.0e6
            })
            .collect();
        plot.curve(
            path.iter()
                .map(|now| (now.distance / 1e3, now.altitude / 1e3)),
            color,
        );
        let load = |now: &Flight| capsule(0.0)(now).length() / GRAVITY;
        let most = path.iter().map(load).fold(0.0, f64::max);
        let text = format!("{degrees:.1}° {text}: {most:.0} 𝑔");
        plot.label(place, DVec2::ZERO, &text, LEFT(color));
    }
    plot.finish()
}

pub fn deceleration() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("deceleration, in units of 𝑔", [0.0, 40.0], 10.0),
        Axis::linear("altitude, in km", [0.0, 100.0], 20.0),
    );
    let speed = 7_800.0;
    let cases = [
        (2.0, Color::Frame),
        (5.0, Color::Orbit),
        (10.0, Color::Motion),
    ];
    for (degrees, color) in cases {
        let load = |now: &Flight| capsule(0.0)(now).length() / GRAVITY;
        let path: Vec<_> = Flight::entry(speed, degrees)
            .fly(0.1, capsule(0.0))
            .take_while(|now| now.altitude > 0.0)
            .collect();
        plot.curve(
            path.iter().map(|now| (load(now), now.altitude / 1e3)),
            color,
        );
        if let Some(most) = path.iter().max_by(|a, b| load(a).total_cmp(&load(b))) {
            let at = [load(most), most.altitude / 1e3];
            plot.dot(at[0], at[1], color);
            let text = format!("{degrees:.0}°: {:.1}", at[0]);
            plot.label(at, v(7.0, 0.0), &text, LEFT(color));
        }
        // Allen and Eggers: straight path, exponential air.
        let peak =
            speed * speed * degrees.to_radians().sin() / (2.0 * E * 7_100.0) / GRAVITY;
        plot.dashed([(peak, 0.0), (peak, 12.0)], color);
        plot.label([peak, 3.0], v(4.0, 0.0), "formula", LEFT(color));
    }
    plot.finish()
}

/// A capsule without lift on its way down from a low orbit, two points per second.
pub(super) fn falling_capsule() -> Vec<Flight> {
    Flight::entry(7_800.0, 2.5)
        .fly(0.5, capsule(0.0))
        .take_while(|now| now.altitude > 20_000.0)
        .collect()
}

/// A glider that holds its nose high and leans just enough not to climb.
pub(super) fn gliding_entry() -> Vec<Flight> {
    let wing = delta_glider(25f64.to_radians(), 20.0);
    let push = |now: &Flight| {
        let force = now.dynamic_pressure() * AREA / 12_000.0;
        let climb = now.speed * now.angle.sin();
        let needed = gravity(now.altitude)
            - now.speed.powi(2) / (RADIUS + now.altitude)
            - (climb + 40.0) * 0.03;
        let lift = force * wing.lift;
        v(-force * wing.drag, needed.clamp(-lift, lift))
    };
    Flight::entry(7_800.0, 1.0)
        .fly(0.5, push)
        .take_while(|now| now.altitude > 20_000.0 && now.time < 2400.0)
        .collect()
}

pub fn heating() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time since the edge of the air, in s", [0.0, 2400.0], 400.0),
        Axis::linear("heating at the nose, in kW/m²", [0.0, 1000.0], 200.0),
    );
    // Sutton and Graves for the air of the Earth, with the radius of the nose.
    let heat = |now: &Flight, nose: f64| {
        1.7415e-4 * (density(now.altitude) / nose).sqrt() * now.speed.powi(3) / 1e3
    };
    let cases = [
        (
            falling_capsule(),
            3.0,
            Color::Motion,
            "a capsule without lift",
            v(10.0, 0.0),
        ),
        (gliding_entry(), 1.0, Color::Orbit, "a glider", v(0.0, 14.0)),
    ];
    for (path, nose, color, name, offset) in cases {
        plot.curve(path.iter().map(|now| (now.time, heat(now, nose))), color);
        let total: f64 = path.iter().map(|now| heat(now, nose) * 0.5).sum();
        let most = path
            .iter()
            .max_by(|a, b| heat(a, nose).total_cmp(&heat(b, nose)));
        if let Some(most) = most {
            let text = format!("{name}: {:.0} MJ/m² in all", total / 1e3);
            let at = [most.time, heat(most, nose)];
            plot.dot(at[0], at[1], color);
            plot.label(at, offset, &text, LEFT(color));
        }
    }
    plot.finish()
}

pub fn bank() -> Canvas {
    let mut c = Canvas::points(440.0, 230.0);
    let lift = 120.0;
    let glider = |c: &mut Canvas, at: DVec2, bank: f64| {
        let (right, up) = (unit(-bank), unit(FRAC_PI_2 - bank));
        let place = |x: f64, y: f64| at + right * x + up * y;
        c.fill(
            [
                place(-58.0, -4.0),
                place(-12.0, -9.0),
                place(12.0, -9.0),
                place(58.0, -4.0),
                place(12.0, 1.0),
                place(8.0, 10.0),
                place(-8.0, 10.0),
                place(-12.0, 1.0),
            ],
            Color::Neutral,
            0.5,
        );
        c.arrow(at, at + up * lift, Color::Orbit);
        at + up * lift
    };
    let level = v(100.0, 70.0);
    let tip = glider(&mut c, level, 0.0);
    c.label(tip + v(8.0, -4.0), "𝐿", Anchor::Left, Color::Orbit);
    let at = v(290.0, 70.0);
    let bank = 55f64.to_radians();
    let tip = glider(&mut c, at, bank);
    c.label(tip + v(8.0, 6.0), "𝐿", Anchor::Left, Color::Orbit);
    let [up, side] = [v(at.x, tip.y), v(tip.x, at.y)];
    c.dashed(tip, up, Color::Neutral);
    c.dashed(tip, side, Color::Neutral);
    c.arrow(at, up, Color::Frame);
    c.label(up + v(-6.0, 6.0), "𝐿 cos φ", Anchor::Right, Color::Frame);
    c.arrow(at, side, Color::Motion);
    c.label(
        side + v(4.0, -14.0),
        "𝐿 sin φ",
        Anchor::Center,
        Color::Motion,
    );
    c.arc(at, 42.0, [FRAC_PI_2 - bank, FRAC_PI_2], Color::Neutral);
    c.label(
        at + unit(FRAC_PI_2 - bank / 2.0) * 54.0,
        "φ",
        Anchor::Center,
        Color::Neutral,
    );
    heading(&mut c, v(100.0, 16.0), "wings level");
    heading(&mut c, v(300.0, 16.0), "banked");
    c
}

pub fn regimes() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("speed, in m/s", [1, 4]),
        Axis::linear("altitude, in km", [0.0, 100.0], 20.0),
    );
    let altitudes = || steps(0.0, 100.0, 300);
    for (pressure, text) in [(1e2, "0.1"), (1e3, "1"), (1e4, "10"), (1e5, "100")] {
        let speed = |km: f64| (2.0 * pressure / density(km * 1e3)).sqrt();
        plot.curve(altitudes().map(|km| (speed(km), km)), Color::Orbit);
        plot.label([speed(7.0), 7.0], v(-6.0, 2.0), text, RIGHT(Color::Orbit));
    }
    for mach in [1.0, 5.0, 20.0] {
        let sound =
            |km: f64| mach * US_STANDARD_1976.speed_of_sound(f64::min(km, 86.0) * 1e3);
        plot.dashed(altitudes().map(|km| (sound(km), km)), Color::Motion);
        let text = format!("Mach {mach:.0}");
        plot.label(
            [sound(94.0), 94.0],
            v(-4.0, 0.0),
            &text,
            RIGHT(Color::Motion),
        );
    }
    let circle = |km: f64| (gravity(km * 1e3) * (RADIUS + km * 1e3)).sqrt();
    plot.curve(altitudes().map(|km| (circle(km), km)), Color::Frame);
    let upright = Text {
        size: 11.5,
        color: Color::Frame,
        turn: FRAC_PI_2,
        ..Text::default()
    };
    let at = plot.at(circle(20.0), 20.0) + v(9.0, 0.0);
    plot.canvas().text(at, "circular orbit", upright);
    // Where the Delta-glider's wing can just carry it: the slowest flight with lift alone.
    let lift = delta_glider(20f64.to_radians(), 0.0).lift;
    let slowest = |km: f64| {
        let force = 0.5 * density(km * 1e3) * AREA * lift / 15_000.0;
        let round = (RADIUS + km * 1e3).recip();
        (gravity(km * 1e3) / (force + round)).sqrt()
    };
    plot.curve(altitudes().map(|km| (slowest(km), km)), Color::Other);
    for (km, text, color) in [
        (91.0, "slowest flight of the Delta-glider", Color::Other),
        (83.0, "dynamic pressure, in kPa", Color::Orbit),
    ] {
        plot.label([12.0, km], DVec2::ZERO, text, LEFT(color));
    }
    plot.finish()
}
