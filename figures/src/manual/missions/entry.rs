//! The way home of Chapter 25: out of orbit, through the air, down to the runway.

use super::flight::{Control, Moment, Shape, air, earth, glider, step, wind};
use crate::canvas::v;

/// Where the air begins to matter, by convention.
pub const INTERFACE: f64 = 120e3;

/// The speed change that lowers the periapsis of a circular orbit, both as altitudes.
pub fn deorbit(orbit: f64, periapsis: f64) -> f64 {
    let (mu, r) = (earth().mu(), earth().radius + orbit);
    let ellipse = Shape::between(earth().radius + periapsis, r);
    (mu / r).sqrt() - ellipse.speed(mu, r)
}

/// How a ship falls from the burn to the beginning of the air: the angle of its path
/// below the horizon, its speed, and the angle flown around the Earth.
pub fn fall(orbit: f64, periapsis: f64) -> [f64; 3] {
    let (mu, r) = (earth().mu(), earth().radius + orbit);
    let ellipse = Shape::between(earth().radius + periapsis, r);
    let here = earth().radius + INTERFACE;
    let speed = ellipse.speed(mu, here);
    let momentum = r * ellipse.speed(mu, r);
    let p = momentum * momentum / mu;
    // The true anomaly, on the way down.
    let anomaly = ((p / here - 1.0) / ellipse.e).clamp(-1.0, 1.0).acos();
    [
        (momentum / (here * speed)).clamp(-1.0, 1.0).acos(),
        speed,
        std::f64::consts::PI - anomaly,
    ]
}

/// The flight through the air without engines, from the interface to an altitude of ten
/// kilometers.
pub struct Entry {
    pub moments: Vec<Moment>,
    /// The bank angle at every moment, in radians.
    pub banks: Vec<f64>,
    pub wind: f64,
}

/// Enters with a speed (relative to the stars) and an angle below the horizon. The pilot
/// holds 40 degrees of attack, banks to keep the sink rate, and lowers the nose late.
pub fn entry(
    speed: f64,
    angle: f64,
    mass: f64,
    inclination: f64,
    banking: bool,
) -> Entry {
    const STEP: f64 = 0.5;
    /// The sink rate that the pilot keeps while fast, in m/s.
    const SINK: f64 = 60.0;
    let wind = wind(inclination);
    let mut now = Moment {
        time: 0.0,
        position: v(0.0, earth().radius + INTERFACE),
        velocity: v(angle.cos(), -angle.sin()) * speed,
        mass,
        pitch: 0.0,
        attack: 40f64.to_radians(),
    };
    let (mut moments, mut banks) = (vec![now], vec![0.0]);
    while now.altitude() > 10e3 && now.altitude() < 200e3 && now.time < 6_000.0 {
        let speed = now.air_velocity(wind).length();
        let mach = now.mach(wind);
        let r = now.position.length();
        let up = now.position / r;
        let vertical = now.velocity.dot(up);
        let level = earth().mu() / (r * r)
            - (now.velocity.length_squared() - vertical * vertical) / r;
        let pressure = air(now.altitude()).density * speed * speed / 2.0;
        let gliding = mach < 3.0;
        let wanted = if gliding { -0.2 * speed } else { -SINK };
        let need = level + (wanted - vertical) * 0.05;
        let (attack, bank) = if gliding {
            // Wings level: as much attack as the glide needs.
            let lift = need * now.mass / (pressure * 90.0);
            let wanted = (-2.0 + lift / 0.7 * 17.0).clamp(0.0, 14.0f64).to_radians();
            let attack = now.attack + (wanted - now.attack).clamp(-0.02, 0.02);
            (attack, 0.0)
        } else {
            // From 40 degrees above Mach 10 to 14 degrees at Mach 3.
            let attack = (14.0 + (mach - 3.0) / 7.0 * 26.0).clamp(14.0, 40.0f64);
            let lift =
                glider::areas(attack.to_radians(), mach)[0] * pressure / now.mass;
            let bank = if banking && lift > 0.5 {
                (need / lift).clamp(0.0, 1.0).acos()
            } else {
                0.0
            };
            (attack.to_radians(), bank)
        };
        let control = Control {
            pitch: now.climb(wind) + attack,
            bank,
            throttle: 0.0,
        };
        now = step(now, control, wind, STEP);
        moments.push(now);
        banks.push(bank);
    }
    Entry {
        moments,
        banks,
        wind,
    }
}

impl Entry {
    /// The deceleration by the air, in units of g.
    pub fn load(&self, m: &Moment) -> f64 {
        let areas = glider::areas(m.attack, m.mach(self.wind));
        areas[0].hypot(areas[1]) * m.dynamic_pressure(self.wind) / m.mass / 9.81
    }

    /// The greatest load of the whole entry, in units of g.
    pub fn greatest_load(&self) -> f64 {
        self.moments
            .iter()
            .map(|m| self.load(m))
            .fold(0.0, f64::max)
    }

    /// Lift divided by the area that the original uses for the limit of 16 kPa.
    #[cfg(test)]
    pub fn wing_load(&self, m: &Moment) -> f64 {
        glider::areas(m.attack, m.mach(self.wind))[0] * m.dynamic_pressure(self.wind)
            / 190.0
    }
}

#[cfg(test)]
mod tests {
    use super::super::flight::quoted;
    use super::*;

    const MASS: f64 = 14_190.0;
    const INCLINATION: f64 = 0.495;

    fn from(periapsis: f64) -> Entry {
        let [angle, speed, _] = fall(299e3, periapsis);
        entry(speed, angle, MASS, INCLINATION, true)
    }

    #[test]
    fn a_flat_entry_skips_and_a_steep_one_does_not() {
        let end =
            |e: &Entry| e.moments.last().expect("the entry has moments").altitude();
        assert!(end(&from(100e3)) > INTERFACE, "100 km is too flat");
        assert!(end(&from(40e3)) < 10.1e3, "40 km comes down");
        assert!(
            end(&from(-771e3)) < 10.1e3,
            "the original's checklist comes down"
        );
    }

    #[test]
    fn the_loads_of_the_two_plans() {
        let (gentle, steep) = (from(40e3), from(-771e3));
        quoted(
            "load of the manual's plan",
            gentle.greatest_load(),
            3.7,
            0.15,
        );
        assert!(steep.greatest_load() > gentle.greatest_load());
        let wing = gentle
            .moments
            .iter()
            .map(|m| gentle.wing_load(m))
            .fold(0.0, f64::max);
        assert!(wing < 3e3, "far below the limit of 16 kPa: {wing}");
        let [angle, ..] = fall(299e3, 40e3);
        quoted("angle of the entry", angle.to_degrees(), 1.05, 0.05);
        quoted("the original's burn", deorbit(299e3, -771e3), 345.0, 2.0);
    }
}
