//! Fire and smoke: the flames of engines, the puffs behind them, and the glow around a
//! ship that is too fast for the air.
//!
//! Port of: Src/Orbiter/Vessel.cpp, Orbitersdk/include/OrbiterAPI.h
//! Not ported: pictures of flames and puffs that a ship brings with it
//!
//! Nothing here changes the way of a ship.

use glam::DVec3;

// ANCHOR: flame
/// The fire behind an engine. C++: `EXHAUSTSPEC`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flame {
    /// The engine, as an index.
    pub thruster: usize,
    /// Where it begins, in the axes of the ship.
    pub place: DVec3,
    /// Where the fire goes. This is against the force on the ship.
    pub direction: DVec3,
    /// How long it is at full thrust, in meters. C++: `lsize`.
    pub length: f64,
    /// How wide it is, in meters. C++: `wsize`.
    pub width: f64,
    /// How much it flickers, from 0 to 1. C++: `modulate`.
    pub flicker: f64,
}

/// Puffs that an engine blows out one after the other. C++: the arguments of
/// `VESSEL::AddExhaustStream`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jet {
    /// The engine, as an index.
    pub thruster: usize,
    /// Where the puffs begin.
    pub place: DVec3,
    /// Where they go.
    pub direction: DVec3,
    /// What they are like.
    pub puffs: Puffs,
}
// ANCHOR_END: flame

// ANCHOR: nozzle
/// How the gas behind a nozzle looks. The original always shows the same picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plume {
    /// By how many meters its radius grows on a meter of its way.
    pub widening: f64,
    /// How clear the bright knots in it are, from 0 to 1.
    pub knots: f64,
}

impl Plume {
    /// The gas in air of this pressure, in pascals.
    ///
    /// It leaves the nozzle with a pressure of its own. Thin air does not hold it
    /// together. Thick air presses it back again and again.
    pub fn at(pressure: f64) -> Self {
        /// The angle of a jet in dense air, and in space, as a slope.
        const SLOPES: [f64; 2] = [0.04, 0.4];
        /// The pressure of the gas at the end of the nozzle, in pascals.
        const OWN: f64 = 1e4;
        let outside = pressure / (pressure + OWN);
        Self {
            widening: SLOPES[1] + (SLOPES[0] - SLOPES[1]) * outside,
            knots: outside.powi(2),
        }
    }
}
// ANCHOR_END: nozzle

// ANCHOR: scale
/// How a number becomes an opacity. C++: `LEVELMAP` and `ATMSMAP`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    /// Always opaque.
    Flat,
    /// From nothing to everything on a straight line between two numbers.
    Linear([f64; 2]),
    /// The square root of the same.
    Root([f64; 2]),
    /// Every factor of ten counts the same.
    Logarithm([f64; 2]),
}

impl Scale {
    /// The opacity for a number.
    pub fn of(self, number: f64) -> f64 {
        let between = |[least, most]: [f64; 2], number: f64| {
            ((number - least) / (most - least)).clamp(0.0, 1.0)
        };
        match self {
            Self::Flat => 1.0,
            Self::Linear(ends) => between(ends, number),
            Self::Root(ends) => between(ends, number).sqrt(),
            Self::Logarithm(ends) if number > 0.0 => {
                between(ends.map(f64::ln), number.ln())
            }
            Self::Logarithm(_) => 0.0,
        }
    }
}
// ANCHOR_END: scale

// ANCHOR: puffs
/// What the puffs of a jet are like. C++: `PARTICLESTREAMSPEC`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puffs {
    /// How large a new puff is, in meters. C++: `srcsize`.
    pub size: f64,
    /// How many begin in a second. C++: `srcrate`.
    pub rate: f64,
    /// How fast they leave the ship, in m/s. C++: `v0`.
    pub speed: f64,
    /// How much their speeds differ, as a part of `speed`. C++: `srcspread`.
    pub spread: f64,
    /// How long one lasts, in seconds. C++: `lifetime`.
    pub life: f64,
    /// By how much it grows in a second, in meters. C++: `growthrate`.
    pub growth: f64,
    /// How the air slows it down: the part of its speed that it loses in a second, at
    /// the beginning. C++: `atmslowdown`.
    pub slowdown: f64,
    /// Whether it glows. Otherwise it is lit by the Sun. C++: `ltype`.
    pub glows: bool,
    /// The opacity for the thrust, as a part of the largest thrust.
    pub by_level: Scale,
    /// The opacity for the density of the air, in kg/m³.
    pub by_air: Scale,
}

impl Puffs {
    /// How opaque a new puff is.
    pub fn opacity(&self, level: f64, density: f64) -> f64 {
        self.by_level.of(level) * self.by_air.of(density)
    }

    /// How opaque it still is at an age, as a part of its first opacity.
    pub fn fade(&self, age: f64) -> f64 {
        (1.0 - age / self.life).clamp(0.0, 1.0)
    }

    /// How large it is at an age.
    pub fn diameter(&self, age: f64) -> f64 {
        self.size + self.growth * age
    }

    /// How far a puff gets that begins with this velocity against the air.
    pub fn drift(&self, velocity: DVec3, age: f64) -> DVec3 {
        if self.slowdown == 0.0 {
            return velocity * age;
        }
        velocity * -(-self.slowdown * age).exp_m1() / self.slowdown
    }
}
// ANCHOR_END: puffs

// ANCHOR: spread_out
/// Where a puff is that cannot go through the ground. What it would be below the ground,
/// it goes along the ground.
///
/// `room` is the way down to the ground from the place where it began, and `aside` a
/// horizontal direction with the length 1.
pub fn spread_out(drift: DVec3, up: DVec3, room: f64, aside: DVec3) -> DVec3 {
    let deep = -(drift.dot(up) + room);
    if deep <= 0.0 {
        return drift;
    }
    drift + deep * (up + aside)
}
// ANCHOR_END: spread_out

// ANCHOR: trail
/// How to make a trail without holes from puffs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trail {
    /// How many puffs begin in a second.
    pub rate: f64,
    /// How far one is behind the other, in meters.
    pub spacing: f64,
}

impl Trail {
    /// The trail behind a ship with this speed against the air.
    // DIVERGES: the original always makes `rate` puffs per second. At 200 m/s there are
    // holes of 40 meters between them.
    pub fn new(puffs: &Puffs, speed: f64) -> Self {
        /// How many puffs lie over each other at the beginning.
        const LAYERS: f64 = 4.0;
        /// No trail has more puffs than this.
        const MOST: f64 = 900.0;
        let fastest = speed.max(puffs.speed);
        let dense = LAYERS * fastest / puffs.size;
        let rate = dense.min(MOST / puffs.life).max(puffs.rate);
        Self {
            rate,
            spacing: fastest / rate,
        }
    }

    /// How opaque a single puff has to be, so that all puffs over a place are together as
    /// opaque as they shall be.
    pub fn share(&self, opacity: f64, diameter: f64) -> f64 {
        1.0 - (1.0 - opacity).powf((self.spacing / diameter).min(1.0))
    }
}
// ANCHOR_END: trail

// ANCHOR: plasma
/// The power that the air delivers to every square meter that is in its way, in W/m².
pub fn friction(density: f64, speed: f64) -> f64 {
    0.5 * density * speed.powi(3)
}

/// The glow around a ship that is too fast for the air. C++: `ReentryRenderSpec`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plasma {
    /// The power of the air from which on there are flames, in W/m². C++: `plimit`.
    pub limit: f64,
    /// The length and the width of the flames, in sizes of the ship.
    pub length: f64,
    /// See `length`.
    pub width: f64,
}

impl Default for Plasma {
    fn default() -> Self {
        Self {
            limit: 6e7,
            length: 9.0,
            width: 2.0,
        }
    }
}

impl Plasma {
    /// How strong the glow is at a density and a speed, from 0 to 1.
    // DIVERGES: the original draws flames above `limit` and nothing below. No ship with
    // wings that comes home from a low orbit reaches it, but every fast jet near the
    // ground does. Here the glow begins at a sixtieth, and only air that a shock heats
    // to some thousand degrees can glow.
    pub fn strength(&self, density: f64, speed: f64) -> f64 {
        let power = Scale::Logarithm([self.limit / 60.0, self.limit]);
        let hot = Scale::Linear([2e3, 4e3]);
        power.of(friction(density, speed)) * hot.of(speed)
    }

    /// The glowing trail behind a ship of this size. Its opacity depends on the power and
    /// not on the density. C++: `Vessel::SetDefaultReentryStream`.
    pub fn trail(size: f64) -> Puffs {
        Puffs {
            size: 1.5 * size,
            rate: 15.0,
            speed: 0.0,
            spread: 0.01,
            life: 0.5,
            growth: 3.0,
            slowdown: 3.0,
            glows: true,
            by_level: Scale::Flat,
            by_air: Scale::Logarithm([2e8, 1e11]),
        }
    }
}
// ANCHOR_END: plasma

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_close;

    use super::*;

    const CONTRAIL: Puffs = Puffs {
        size: 8.0,
        rate: 4.0,
        speed: 150.0,
        spread: 0.25,
        life: 3.0,
        growth: 4.0,
        slowdown: 2.0,
        glows: false,
        by_level: Scale::Root([0.0, 2.0]),
        by_air: Scale::Logarithm([1e-4, 1.0]),
    };

    #[test]
    fn scales_end_where_they_should() {
        let ends = [0.01, 1.0];
        for scale in [
            Scale::Linear(ends),
            Scale::Root(ends),
            Scale::Logarithm(ends),
        ] {
            let of = [0.0, 0.01, 1.0, 5.0].map(|number| scale.of(number));
            assert_eq!(of, [0.0, 0.0, 1.0, 1.0], "{scale:?}");
        }
        assert_close(Scale::Logarithm(ends).of(0.1), 0.5, 1e-12);
        assert_close(Scale::Root([0.0, 1.0]).of(0.25), 0.5, 1e-12);
        assert_eq!(Scale::Flat.of(0.0), 1.0);
    }

    #[test]
    fn there_are_no_trails_in_space() {
        assert_eq!(CONTRAIL.opacity(1.0, 0.0), 0.0);
        assert_eq!(CONTRAIL.opacity(0.0, 1.2), 0.0);
        // Full thrust is half of the scale.
        assert_close(CONTRAIL.opacity(1.0, 1.2), 0.5_f64.sqrt(), 1e-12);
    }

    /// The formula against small steps of the law of motion v' = −k v.
    #[test]
    fn the_air_stops_a_puff() {
        let start = DVec3::new(50.0, 0.0, -10.0);
        let mut velocity = start;
        let mut place = DVec3::ZERO;
        let step = 1e-4;
        for _ in 0..15_000 {
            let middle = velocity * (1.0 - CONTRAIL.slowdown * step / 2.0);
            place += middle * step;
            velocity -= middle * CONTRAIL.slowdown * step;
        }
        assert!(place.distance(CONTRAIL.drift(start, 1.5)) < 1e-6);
        // In the end it has gone v/k, however long one waits.
        assert_close(CONTRAIL.drift(start, 100.0).x, 25.0, 1e-12);
        let free = Puffs {
            slowdown: 0.0,
            ..CONTRAIL
        };
        assert_eq!(free.drift(start, 2.0), start * 2.0);
    }

    #[test]
    fn the_ground_turns_a_puff_to_the_side() {
        let [up, aside] = [DVec3::Y, DVec3::X];
        let down = DVec3::new(0.0, -10.0, 3.0);
        assert_eq!(spread_out(down, up, 12.0, aside), down);
        let turned = spread_out(down, up, 4.0, aside);
        assert_eq!(turned, DVec3::new(6.0, -4.0, 3.0));
    }

    #[test]
    fn thin_air_does_not_hold_a_flame_together() {
        let [ground, high, space] = [101_325.0, 1e3, 0.0].map(Plume::at);
        assert!(ground.widening < 0.08 && ground.knots > 0.8, "{ground:?}");
        assert!(high.widening > 0.3 && high.knots < 0.01, "{high:?}");
        assert_eq!([space.widening, space.knots], [0.4, 0.0]);
    }

    #[test]
    fn a_trail_has_no_holes_and_is_as_opaque_as_it_shall_be() {
        for speed in [0.0, 200.0, 1500.0, 7000.0] {
            let trail = Trail::new(&CONTRAIL, speed);
            let count = trail.rate * CONTRAIL.life;
            assert!(trail.rate >= CONTRAIL.rate && count <= 900.0 + 1e-9);
            // The puffs that lie over one place let as much light through as one that is
            // as opaque as the whole trail.
            let layers = CONTRAIL.size / trail.spacing;
            if layers >= 1.0 {
                let share = trail.share(0.6, CONTRAIL.size);
                assert_close((1.0 - share).powf(layers), 0.4, 1e-12);
            }
        }
        assert!(Trail::new(&CONTRAIL, 200.0).spacing <= 2.0);
    }

    #[test]
    fn only_a_fast_ship_glows() {
        let plasma = Plasma::default();
        // A jet near the sea at Mach 2, a ship from a low orbit, and one from the Moon.
        let [jet, home, moon] = [(1.2, 680.0), (3e-5, 7.6e3), (2e-4, 11e3)];
        let [jet, home, moon] = [jet, home, moon].map(|(density, speed)| {
            [
                friction(density, speed) / plasma.limit,
                plasma.strength(density, speed),
            ]
        });
        assert!(jet[0] > 1.0 && jet[1] == 0.0, "{jet:?}");
        assert!(home[0] < 0.2 && home[1] > 0.3, "{home:?}");
        assert!(moon[0] > 1.0 && moon[1] == 1.0, "{moon:?}");
    }
}
