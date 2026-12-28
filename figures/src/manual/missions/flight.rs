//! The flights of Chapters 21 to 25, computed.
//!
//! The manual quotes times, speeds and amounts of fuel. They come from here: point masses
//! in a plane, with the Delta-glider's real masses, thrust and lift, integrated with small
//! steps. The tests of this folder compare them with what the text says. The climb and the
//! way to the Moon follow a flight that was recorded in the original (`Flights/DG to the
//! moon`).
//!
//! What it leaves out: the time to turn the ship, wind, the bulge of the Earth, and what a
//! pilot does wrong. The simulator will replace it.

use orbiter_core::bodies::{Body, find};
use orbiter_core::glam::DVec2;

use crate::canvas::v;

pub fn earth() -> &'static Body {
    find("Earth").expect("the catalogue has the Earth")
}

pub fn moon() -> &'static Body {
    find("Moon").expect("the catalogue has the Moon")
}

/// The mean distance of the Moon, in meters.
pub fn moon_distance() -> f64 {
    moon().orbit.expect("the Moon has an orbit").semi_major_axis
}

/// The Delta-glider: `DeltaGlider.h` and `VLiftCoeff` in `DeltaGlider.cpp`.
pub mod glider {
    /// Both main engines, in vacuum, in newtons ("complex flight model").
    pub const THRUST: f64 = 3.2e5;
    /// The hover engines, together.
    pub const HOVER: f64 = 1.1e5 + 2.0 * 3.63e4;
    /// The exhaust speed in vacuum, in m/s. The original calls it the specific impulse.
    pub const EXHAUST: f64 = 4e4;
    /// At normal pressure the engines have this part of their thrust.
    const AT_SEA_LEVEL: f64 = 0.8;
    pub const MAIN_TANK: f64 = 12_900.0;
    /// Empty ship, four people and a full tank for the attitude thrusters, in kilograms.
    pub const DRY: f64 = 11_000.0 + 4.0 * 85.0 + 600.0;
    pub const FULL: f64 = DRY + MAIN_TANK;
    /// The area of the wing, in m².
    const WING: f64 = 90.0;
    /// The area of the vertical fins, in m².
    const FINS: f64 = 15.0;

    /// The speed change that a mass of fuel gives a ship of mass `mass`, in m/s.
    #[cfg(test)]
    pub fn delta_v(mass: f64, fuel: f64) -> f64 {
        EXHAUST * (mass / (mass - fuel)).ln()
    }

    /// The fuel for a change of speed, in kilograms.
    pub fn fuel(mass: f64, delta_v: f64) -> f64 {
        mass * (1.0 - (-delta_v / EXHAUST).exp())
    }

    /// The length of a burn at full thrust, in seconds.
    pub fn burn(mass: f64, delta_v: f64) -> f64 {
        fuel(mass, delta_v) * EXHAUST / THRUST
    }

    pub fn thrust(pressure: f64) -> f64 {
        THRUST * (1.0 - (1.0 - AT_SEA_LEVEL) * pressure / 101_325.0)
    }

    /// The coefficients of lift and drag at an angle of attack (radians) and Mach number.
    pub fn coefficients(attack: f64, mach: f64) -> [f64; 2] {
        const TABLE: [(f64, f64); 7] = [
            (-60.0, 0.0),
            (-30.0, -0.4),
            (-2.0, 0.0),
            (15.0, 0.7),
            (20.0, 1.0),
            (25.0, 0.8),
            (60.0, 0.0),
        ];
        let degrees = attack.to_degrees();
        let lift = TABLE
            .windows(2)
            .find(|pair| (pair[0].0..=pair[1].0).contains(&degrees))
            .map_or(0.0, |pair| {
                let [(x0, y0), (x1, y1)] = [pair[0], pair[1]];
                y0 + (y1 - y0) * (degrees - x0) / (x1 - x0)
            });
        let wave = match mach {
            m if m < 0.75 => 0.0,
            m if m < 1.0 => 0.04 * (m - 0.75) / 0.25,
            m if m < 1.1 => 0.04,
            m => 0.04 * (0.21 / (m * m - 1.0)).sqrt(),
        };
        let induced = lift * lift / (std::f64::consts::PI * 1.5 * 0.7);
        [lift, 0.015 + 0.4 * attack.sin().powi(2) + induced + wave]
    }

    /// Lift and drag per dynamic pressure, in m².
    pub fn areas(attack: f64, mach: f64) -> [f64; 2] {
        let [lift, drag] = coefficients(attack, mach);
        [lift * WING, drag * WING + 0.03 * FINS]
    }
}

/// Air at an altitude.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    /// In kg/m³.
    pub density: f64,
    /// In Pa.
    pub pressure: f64,
    /// The speed of sound, in m/s.
    pub sound: f64,
}

/// The U.S. Standard Atmosphere of 1976: its layers up to 86 kilometers, its densities at
/// a few altitudes above.
pub fn air(altitude: f64) -> Air {
    const GAS: f64 = 287.053;
    const HYDROSTATIC: f64 = 9.80665 / GAS;
    /// Geopotential altitude in meters, change of temperature in K/m.
    const LAYERS: [(f64, f64); 8] = [
        (0.0, -0.0065),
        (11_000.0, 0.0),
        (20_000.0, 0.001),
        (32_000.0, 0.0028),
        (47_000.0, 0.0),
        (51_000.0, -0.0028),
        (71_000.0, -0.002),
        (84_852.0, 0.0),
    ];
    const ABOVE: [(f64, f64); 7] = [
        (86_000.0, 6.958e-6),
        (100_000.0, 5.604e-7),
        (120_000.0, 2.222e-8),
        (150_000.0, 2.076e-9),
        (200_000.0, 2.541e-10),
        (300_000.0, 1.916e-11),
        (500_000.0, 5.215e-13),
    ];
    if altitude >= 86_000.0 {
        let density =
            ABOVE
                .windows(2)
                .find(|pair| altitude < pair[1].0)
                .map_or(0.0, |pair| {
                    let part = (altitude - pair[0].0) / (pair[1].0 - pair[0].0);
                    pair[0].1 * (pair[1].1 / pair[0].1).powf(part)
                });
        return Air {
            density,
            pressure: density * GAS * 200.0,
            sound: 275.0,
        };
    }
    let height = 6_356_766.0 * altitude / (6_356_766.0 + altitude);
    let (mut pressure, mut temperature) = (101_325.0, 288.15);
    for pair in LAYERS.windows(2) {
        let [(from, rate), (to, _)] = [pair[0], pair[1]];
        let part = (height.min(to) - from).max(0.0);
        pressure *= if rate == 0.0 {
            (-HYDROSTATIC * part / temperature).exp()
        } else {
            (1.0 + rate * part / temperature).powf(-HYDROSTATIC / rate)
        };
        temperature += rate * part;
    }
    Air {
        density: pressure / (GAS * temperature),
        pressure,
        sound: (1.4 * GAS * temperature).sqrt(),
    }
}

/// One step of the method of Runge and Kutta.
pub fn runge_kutta<const N: usize>(
    state: [f64; N],
    step: f64,
    rate: impl Fn([f64; N]) -> [f64; N],
) -> [f64; N] {
    let add = |k: [f64; N], h: f64| std::array::from_fn(|i| state[i] + k[i] * h);
    let k1 = rate(state);
    let k2 = rate(add(k1, step / 2.0));
    let k3 = rate(add(k2, step / 2.0));
    let k4 = rate(add(k3, step));
    std::array::from_fn(|i| {
        state[i] + step / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i])
    })
}

/// The size and shape of an orbit, from a state in its plane.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub a: f64,
    pub e: f64,
}

impl Shape {
    pub fn of(mu: f64, position: DVec2, velocity: DVec2) -> Self {
        let r = position.length();
        let energy = velocity.length_squared() / 2.0 - mu / r;
        let momentum = position.perp_dot(velocity);
        Self {
            a: -mu / (2.0 * energy),
            e: (1.0 + 2.0 * energy * momentum * momentum / (mu * mu))
                .max(0.0)
                .sqrt(),
        }
    }

    pub fn between(periapsis: f64, apoapsis: f64) -> Self {
        Self {
            a: (periapsis + apoapsis) / 2.0,
            e: (apoapsis - periapsis) / (apoapsis + periapsis),
        }
    }

    /// The distance at a true anomaly.
    pub fn radius(self, anomaly: f64) -> f64 {
        self.a * (1.0 - self.e * self.e) / (1.0 + self.e * anomaly.cos())
    }

    pub fn periapsis(self) -> f64 {
        self.a * (1.0 - self.e)
    }

    pub fn apoapsis(self) -> f64 {
        self.a * (1.0 + self.e)
    }

    pub fn speed(self, mu: f64, r: f64) -> f64 {
        (mu * (2.0 / r - 1.0 / self.a)).sqrt()
    }

    pub fn period(self, mu: f64) -> f64 {
        std::f64::consts::TAU * (self.a.powi(3) / mu).sqrt()
    }
}

/// How the ship is flown at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Control {
    /// The angle between the nose and the horizon, in radians.
    pub pitch: f64,
    /// The bank angle, in radians.
    pub bank: f64,
    /// The throttle of the main engines, from 0 to 1.
    pub throttle: f64,
}

/// One moment of a flight in the plane of the orbit.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub time: f64,
    pub position: DVec2,
    pub velocity: DVec2,
    pub mass: f64,
    /// Nose above the horizon and nose above the path through the air, in radians.
    pub pitch: f64,
    pub attack: f64,
}

impl Moment {
    pub fn altitude(&self) -> f64 {
        self.position.length() - earth().radius
    }

    /// The velocity relative to the turning air.
    pub fn air_velocity(&self, wind: f64) -> DVec2 {
        self.velocity - self.position.perp() * wind
    }

    /// The angle of the path above the horizon, relative to the air.
    pub fn climb(&self, wind: f64) -> f64 {
        let up = self.position.normalize();
        let air = self.air_velocity(wind);
        air.dot(up).atan2(-air.dot(up.perp()))
    }

    pub fn dynamic_pressure(&self, wind: f64) -> f64 {
        air(self.altitude()).density * self.air_velocity(wind).length_squared() / 2.0
    }

    pub fn mach(&self, wind: f64) -> f64 {
        self.air_velocity(wind).length() / air(self.altitude()).sound
    }

    pub fn shape(&self) -> Shape {
        Shape::of(earth().mu(), self.position, self.velocity)
    }

    /// The distance over the ground since the angle 0, in meters.
    pub fn downrange(&self, wind: f64) -> f64 {
        let angle = self
            .position
            .x
            .atan2(self.position.y)
            .rem_euclid(std::f64::consts::TAU);
        (angle - wind.abs() * self.time) * earth().radius
    }
}

/// The turning of the Earth, seen in the plane of an orbit with this inclination, in
/// rad/s. Positive angles are counterclockwise, and all ships fly clockwise.
pub fn wind(inclination: f64) -> f64 {
    -std::f64::consts::TAU / earth().rotation * inclination.cos()
}

/// Flies for one step.
pub fn step(now: Moment, control: Control, wind: f64, seconds: f64) -> Moment {
    let mu = earth().mu();
    let rate = |[x, y, vx, vy, mass]: [f64; 5]| {
        let (position, velocity) = (v(x, y), v(vx, vy));
        let r = position.length();
        let up = position / r;
        let ahead = -up.perp();
        let here = air(r - earth().radius);
        let relative = velocity - position.perp() * wind;
        let speed = relative.length();
        let nose = ahead * control.pitch.cos() + up * control.pitch.sin();
        let mut force = nose * glider::thrust(here.pressure) * control.throttle;
        if speed > 1.0 {
            let path = relative.dot(up).atan2(relative.dot(ahead));
            let [lift, drag] = glider::areas(control.pitch - path, speed / here.sound);
            let pressure = here.density * speed * speed / 2.0;
            let along = relative / speed;
            let above = along.perp() * along.perp().dot(up).signum();
            force += (above * lift * control.bank.cos() - along * drag) * pressure;
        }
        let pull = -up * mu / (r * r);
        let a = pull + force / mass;
        let flow = -glider::THRUST / glider::EXHAUST * control.throttle;
        [vx, vy, a.x, a.y, flow]
    };
    let state = [
        now.position.x,
        now.position.y,
        now.velocity.x,
        now.velocity.y,
        now.mass,
    ];
    let [x, y, vx, vy, mass] = runge_kutta(state, seconds, rate);
    let mut next = Moment {
        time: now.time + seconds,
        position: v(x, y),
        velocity: v(vx, vy),
        mass,
        pitch: control.pitch,
        attack: 0.0,
    };
    next.attack = control.pitch - next.climb(wind);
    next
}

/// The climb of Chapter 21.
pub struct Ascent {
    pub moments: Vec<Moment>,
    pub wind: f64,
    /// The indices of the events in `moments`: lift-off, nose up, nose down, cut-off,
    /// insertion.
    pub events: Vec<(&'static str, usize)>,
}

/// From the runway to a circular orbit whose radius is `target`.
pub fn ascent(inclination: f64, target: f64) -> Ascent {
    const STEP: f64 = 0.5;
    let wind = wind(inclination);
    let ground = v(0.0, earth().radius + 3.0);
    let mut now = Moment {
        time: 0.0,
        position: ground,
        velocity: ground.perp() * wind,
        mass: glider::FULL,
        pitch: 0.0,
        attack: 0.0,
    };
    let (mut moments, mut events) = (vec![now], Vec::new());
    // The run on the runway: thrust against drag and a little friction.
    let up = now.position.normalize();
    let mut speed = 0.0;
    while speed < 150.0 {
        let drag = glider::areas(0.0, 0.3)[1] + 0.8;
        let force = glider::thrust(101_325.0) - drag * 1.225 * speed * speed / 2.0;
        speed += (force / now.mass - 0.03 * 9.8) * STEP;
        now.mass -= glider::THRUST / glider::EXHAUST * STEP;
        now.time += STEP;
        now.position += up.perp() * (wind * ground.length() - speed) * STEP;
        now.position = now.position.normalize() * ground.length();
        now.velocity =
            now.position.perp() * wind - now.position.normalize().perp() * speed;
        moments.push(now);
    }
    events.push(("rotate", moments.len() - 1));
    let mut wanted = 10f64;
    let (mut steep, mut flat) = (false, false);
    while now.shape().apoapsis() < target
        && now.mass > glider::DRY
        && now.altitude() > -9.0
    {
        let altitude = now.altitude();
        if !steep && altitude > 1_000.0 {
            steep = true;
            wanted = 70.0;
            events.push(("nose up", moments.len() - 1));
        }
        if !flat && altitude > 30_000.0 {
            flat = true;
            wanted = 20.0;
            events.push(("nose down", moments.len() - 1));
        }
        let path = now.climb(wind);
        let vertical = now.velocity.dot(now.position.normalize());
        if flat {
            // Keep the flight path marker a little above the horizon.
            let climb = 60.0 - 0.6 * (vertical - 60.0).clamp(-100.0, 200.0);
            let need = (climb - vertical) * 0.05;
            wanted = (20.0 + need * 2.0).clamp(0.0, 25.0);
        }
        // Three degrees per second at most, and no more than 14 degrees of attack in
        // thick air.
        let mut pitch = now.pitch
            + (wanted.to_radians() - now.pitch).clamp(-0.052 * STEP, 0.052 * STEP);
        if now.dynamic_pressure(wind) > 1_000.0 {
            pitch = pitch.clamp(path - 0.05, path + 14f64.to_radians());
        }
        let control = Control {
            pitch,
            bank: 0.0,
            throttle: 1.0,
        };
        // The highest point grows fast at the end.
        let part = if now.shape().apoapsis() > target - 1e5 {
            20.0
        } else {
            1.0
        };
        now = step(now, control, wind, STEP / part);
        moments.push(now);
    }
    events.push(("cut-off", moments.len() - 1));
    // Coast to the highest point, nose along the path.
    while now.velocity.dot(now.position) > 0.0 {
        let control = Control {
            pitch: now.climb(wind),
            bank: 0.0,
            throttle: 0.0,
        };
        now = step(now, control, wind, 1.0);
        moments.push(now);
    }
    events.push(("insertion", moments.len() - 1));
    Ascent {
        moments,
        wind,
        events,
    }
}

impl Ascent {
    pub fn event(&self, name: &str) -> &Moment {
        let index = self.events.iter().find(|event| event.0 == name);
        &self.moments[index.expect("the event has happened").1]
    }
}

/// Compares a computed number with the one that the manual quotes. `within` is half a step
/// of its last digit, or a little more.
#[cfg(test)]
#[track_caller]
pub fn quoted(name: &str, computed: f64, text: f64, within: f64) {
    assert!(
        (computed - text).abs() <= within,
        "{name}: computed {computed}, quoted {text}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_climb_of_chapter_21() {
        let flight = ascent(51.6f64.to_radians(), 6.731e6);
        let speed = |m: &Moment| m.air_velocity(flight.wind).length();
        let rotate = flight.event("rotate");
        quoted("nose wheel up", rotate.time, 16.0, 0.5);
        quoted("speed on the runway", speed(rotate), 150.0, 3.0);
        let steep = flight.event("nose up");
        quoted("one kilometer high", steep.time, 42.5, 0.5);
        quoted("speed there", speed(steep), 293.0, 1.0);
        let flat = flight.event("nose down");
        quoted("thirty kilometers high", flat.time, 149.0, 0.5);
        let end = flight.event("cut-off");
        quoted("cut-off", end.time, 696.0, 1.0);
        quoted("altitude at cut-off", end.altitude() / 1e3, 92.4, 0.1);
        quoted("speed at cut-off", end.velocity.length(), 7_910.0, 1.0);
        quoted("fuel of the climb", glider::FULL - end.mass, 5_567.0, 6.0);
        let top = flight.event("insertion");
        quoted("highest point", top.time, 2_528.0, 1.0);
        quoted("its altitude", top.altitude() / 1e3, 360.3, 0.1);
        let circle = (earth().mu() / top.position.length()).sqrt();
        quoted("insertion", circle - top.velocity.length(), 100.0, 3.0);
    }

    #[test]
    fn delta_v_and_fuel_are_inverse() {
        let fuel = glider::fuel(glider::FULL, 3_130.0);
        quoted(
            "there and back",
            glider::delta_v(glider::FULL, fuel),
            3_130.0,
            1e-6,
        );
        quoted(
            "a full tank",
            glider::delta_v(glider::FULL, glider::MAIN_TANK) / 1e3,
            29.3,
            0.05,
        );
    }
}
