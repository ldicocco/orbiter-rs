//! Tables for the light in the air, so that a picture of the sky needs only short sums.
//!
//! New: the tables are after Bruneton and Neyret (2008) and Hillaire (2020).

use std::f64::consts::PI;

use glam::DVec3;

use super::{Colors, Mixture, Sight, phase};

// ANCHOR: table
/// Colors for pairs of numbers from 0 to 1. Between the entries it is interpolated, as a
/// graphics card does it with a picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// Columns and rows.
    pub size: [usize; 2],
    /// Row after row.
    pub entries: Vec<Colors>,
}

impl Table {
    fn new(size: [usize; 2], entry: impl Fn([f64; 2]) -> Colors) -> Self {
        let [columns, rows] = size;
        let part = |index: usize, count: usize| index as f64 / (count - 1) as f64;
        let entry = &entry;
        let entries = (0..rows).flat_map(|row| {
            (0..columns)
                .map(move |column| entry([part(column, columns), part(row, rows)]))
        });
        Self {
            size,
            entries: entries.collect(),
        }
    }

    /// The color at a place. Outside it is that of the edge.
    pub fn at(&self, place: [f64; 2]) -> Colors {
        let [columns, rows] = self.size;
        let split = |part: f64, count: usize| {
            let place = part.clamp(0.0, 1.0) * (count - 1) as f64;
            let first = (place as usize).min(count - 2);
            (first, place - first as f64)
        };
        let [(column, u), (row, v)] = [split(place[0], columns), split(place[1], rows)];
        let along = |row: usize| {
            let first = row * columns + column;
            self.entries[first].lerp(self.entries[first + 1], u)
        };
        along(row).lerp(along(row + 1), v)
    }
}
// ANCHOR_END: table

// ANCHOR: sky
/// The air of a planet with its tables. All lights are for a Sun that gives one lux.
#[derive(Clone, Debug, PartialEq)]
pub struct Sky {
    /// What the air is made of.
    pub mixture: Mixture,
    /// The part of a light from space that arrives, by its direction and the altitude.
    pub rays: Table,
    /// The light that has been scattered more than once, by the height of the Sun and the
    /// altitude. It comes from all sides alike.
    pub echoes: Table,
    /// The light of the whole sky on level ground, by the same two.
    pub domes: Table,
}

/// What the air puts between the eye and a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Veil {
    /// The light that the air sends to the eye.
    pub light: Colors,
    /// The part that is left of the light from behind.
    pub left: Colors,
}

impl Sky {
    /// Computes the tables. It takes a moment.
    pub fn new(mixture: Mixture) -> Self {
        let mut sky = Self {
            mixture,
            rays: Table::new([256, 64], |place| {
                let sight = mixture.sight_of(place);
                let way = sight.crossings(mixture.top, mixture.radius);
                mixture.left(sight, way.map_or(0.0, |[_, way]| way.max(0.0)))
            }),
            echoes: Table::new([2, 2], |_| DVec3::ZERO),
            domes: Table::new([2, 2], |_| DVec3::ZERO),
        };
        // The second table is made with the first, and the third with both.
        sky.echoes = Table::new([64, 16], |place| sky.echo(mixture.hour_of(place)));
        sky.domes = Table::new([64, 16], |place| sky.dome(mixture.hour_of(place)));
        sky
    }
}
// ANCHOR_END: sky

// ANCHOR: mapping
impl Mixture {
    /// The place in the table of rays. Most entries are for directions near the horizon,
    /// where a small angle makes a large difference (Bruneton and Neyret, 2008).
    fn place_of(&self, sight: Sight) -> [f64; 2] {
        let Self { radius, top, .. } = *self;
        let altitude = sight.altitude.clamp(0.0, top);
        // The way along the horizon from the ground to the altitude, and to the top.
        let [here, all] = [altitude, top]
            .map(|altitude| (altitude * (2.0 * radius + altitude)).sqrt());
        let sight = Sight { altitude, ..sight };
        let way = sight.crossings(top, radius).map_or(0.0, |[_, way]| way);
        let [shortest, longest] = [top - altitude, here + all];
        [(way - shortest) / (longest - shortest), here / all]
    }

    /// The other way round.
    fn sight_of(&self, [u, v]: [f64; 2]) -> Sight {
        let Self { radius, top, .. } = *self;
        let all = (top * (2.0 * radius + top)).sqrt();
        let here = v * all;
        let altitude = here * here / ((here * here + radius * radius).sqrt() + radius);
        let [shortest, longest] = [top - altitude, here + all];
        let way = shortest + u * (longest - shortest);
        let up = if way > 0.0 {
            (all * all - here * here - way * way) / (2.0 * way * (radius + altitude))
        } else {
            1.0
        };
        Sight {
            altitude,
            up: up.clamp(-1.0, 1.0),
        }
    }

    /// The place in the other two tables: by the height of the Sun and the altitude.
    /// Here, too, the entries are close together where the Sun is on the horizon.
    fn place_of_hour(&self, hour: Sight) -> [f64; 2] {
        let sun = hour.up.abs().sqrt().copysign(hour.up);
        let altitude = hour.altitude.clamp(0.0, self.top);
        [0.5 + 0.5 * sun, (altitude / self.top).sqrt()]
    }

    /// The other way round.
    fn hour_of(&self, [u, v]: [f64; 2]) -> Sight {
        let sun = 2.0 * u - 1.0;
        Sight {
            altitude: v * v * self.top,
            up: sun * sun.abs(),
        }
    }
}
// ANCHOR_END: mapping

// ANCHOR: sunlight
impl Sky {
    /// The part of the light from a direction in space that arrives at a place, if the
    /// planet is not in the way.
    pub fn ray(&self, sight: Sight) -> Colors {
        if sight.to_ground(self.mixture.radius).is_some() {
            return DVec3::ZERO;
        }
        self.thinned(sight)
    }

    /// The same for somebody who takes care of the shadow of the planet.
    pub fn thinned(&self, sight: Sight) -> Colors {
        self.rays.at(self.mixture.place_of(sight))
    }

    /// The light of the Sun and that of the whole sky on level ground, when the Sun
    /// stands in this direction.
    pub fn daylight(&self, sun: Sight) -> [Colors; 2] {
        [
            self.ray(sun) * sun.up.max(0.0),
            self.domes.at(self.mixture.place_of_hour(sun)),
        ]
    }
}
// ANCHOR_END: sunlight

// ANCHOR: march
/// Where the Sun is for somebody who looks along a line of sight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunAt {
    /// The cosine of the angle between the Sun and the vertical at the eye.
    pub up: f64,
    /// The cosine of the angle between the Sun and the direction of the sight.
    pub ahead: f64,
}

/// How a line of sight is cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steps {
    /// The number of its parts.
    pub count: u32,
    /// How far all borders between the steps move toward the eye, in steps, from 0 to 1.
    pub shift: f64,
}

impl Steps {
    /// Steps whose borders stay in place.
    pub fn of(count: u32) -> Self {
        Self { count, shift: 0.0 }
    }
}

impl Sky {
    /// What the air does along a line of sight, up to a place this way ahead.
    pub fn veil(&self, sight: Sight, way: f64, sun: SunAt) -> Veil {
        self.march(sight, way, sun, Steps::of(64))
    }

    /// The same with a number of steps of your own.
    pub fn march(&self, sight: Sight, way: f64, sun: SunAt, steps: Steps) -> Veil {
        let mixture = &self.mixture;
        let phases = mixture.parts.map(|part| phase(part.forward, sun.ahead));
        self.sum(sight, way, sun.up, sun.ahead, steps, |sun, place| {
            let ray = self.ray(sun);
            let echo = self.echoes.at(place);
            phases.map(|phase| ray * phase + echo)
        })
    }

    /// Adds up the light along a line. `source` says how bright one lost part of the
    /// light makes each of the parts of the air at a place, for a direction to the Sun
    /// there.
    fn sum(
        &self,
        sight: Sight,
        way: f64,
        sun_up: f64,
        sun_ahead: f64,
        steps: Steps,
        source: impl Fn(Sight, [f64; 2]) -> [Colors; 3],
    ) -> Veil {
        let Mixture { radius, parts, .. } = self.mixture;
        let from_center = radius + sight.altitude;
        // ANCHOR: steps
        // Short steps where the air is thick: around the lowest place of the line.
        let lowest = (-from_center * sight.up).clamp(0.0, way);
        let [before, behind] = [lowest.sqrt(), (way - lowest).sqrt()];
        let root = |step: f64| {
            let part = ((step - steps.shift) / f64::from(steps.count)).clamp(0.0, 1.0);
            part * (before + behind) - before
        };
        let after = |root: f64| lowest + root * root.abs();
        // ANCHOR_END: steps
        let mut veil = Veil {
            light: DVec3::ZERO,
            left: DVec3::ONE,
        };
        for step in (0..=steps.count).map(f64::from) {
            let roots = [step, step + 1.0].map(root);
            let [begin, end] = roots.map(after);
            let middle = after(0.5 * (roots[0] + roots[1]));
            let altitude = sight.altitude_after(middle, radius);
            let sun = Sight {
                altitude,
                up: (from_center * sun_up + middle * sun_ahead) / (radius + altitude),
            };
            let sources = source(sun, self.mixture.place_of_hour(sun));
            let mut lost = DVec3::ZERO;
            let mut light = DVec3::ZERO;
            for (part, source) in parts.iter().zip(sources) {
                let density = part.spread.density(altitude);
                lost += density * part.extinction();
                light += density * part.scattering * source;
            }
            // Within a step the air is the same everywhere, and the sum has an exact
            // value.
            let left = (-lost * (end - begin)).exp();
            let share = (DVec3::ONE - left) / lost.max(DVec3::splat(1e-30));
            veil.light += veil.left * light * share;
            veil.left *= left;
        }
        veil
    }
}
// ANCHOR_END: march

// ANCHOR: echoes
/// Directions that are spread evenly over a ball: the cosine of the angle from the
/// vertical, and that of the angle around it. The other half of the ball is the same.
fn directions(rings: u32, columns: u32) -> impl Iterator<Item = [f64; 2]> {
    (0..rings).flat_map(move |ring| {
        (0..columns).map(move |column| {
            let up = 1.0 - (f64::from(ring) + 0.5) * 2.0 / f64::from(rings);
            let around = (f64::from(column) + 0.5) * PI / f64::from(columns);
            [up, around.cos()]
        })
    })
}

impl Sky {
    /// What a line of sight in a direction meets, as seen from a place with this height
    /// of the Sun.
    fn line(&self, hour: Sight, [up, around]: [f64; 2]) -> (Sight, f64, SunAt, bool) {
        let Mixture { radius, top, .. } = self.mixture;
        let sight = Sight { up, ..hour };
        let ground = sight.to_ground(radius);
        let way = ground
            .or_else(|| Some(sight.crossings(top, radius)?[1]))
            .unwrap_or(0.0);
        let aside = ((1.0 - up * up) * (1.0 - hour.up * hour.up)).sqrt();
        let sun = SunAt {
            up: hour.up,
            ahead: up * hour.up + aside * around,
        };
        (sight, way, sun, ground.is_some())
    }

    /// The light that arrives at a place after being scattered at least twice (Hillaire,
    /// 2020). It is taken to be the same from all sides, and to scatter as often again as
    /// it did the first time.
    fn echo(&self, hour: Sight) -> Colors {
        const EVEN: f64 = 1.0 / (4.0 * PI);
        let Mixture { radius, ground, .. } = self.mixture;
        let (rings, columns) = (16, 8);
        let mut once = DVec3::ZERO;
        let mut again = DVec3::ZERO;
        for direction in directions(rings, columns) {
            let (sight, way, sun, meets_ground) = self.line(hour, direction);
            let steps = Steps::of(20);
            let first = self.sum(sight, way, sun.up, sun.ahead, steps, |sun, _| {
                [self.ray(sun) * EVEN; 3]
            });
            once += first.light;
            if meets_ground {
                let up = ((radius + hour.altitude) * sun.up + way * sun.ahead) / radius;
                let sun = Sight { altitude: 0.0, up };
                once += first.left * ground * self.ray(sun) * up.max(0.0) / PI;
            }
            // The same for a light that is 1 everywhere.
            again += self
                .sum(sight, way, sun.up, sun.ahead, steps, |_, _| [DVec3::ONE; 3])
                .light;
        }
        let count = f64::from(rings * columns);
        // 1 + f + f² + … = 1 / (1 − f)
        once / count / (DVec3::ONE - again / count)
    }

    /// The light of the whole sky on level ground.
    fn dome(&self, hour: Sight) -> Colors {
        let (rings, columns) = (32, 12);
        let above = directions(rings, columns).filter(|[up, _]| *up > 0.0);
        let light = above.map(|direction| {
            let (sight, way, sun, _) = self.line(hour, direction);
            self.march(sight, way, sun, Steps::of(16)).light * direction[0]
        });
        light.sum::<DVec3>() * 4.0 * PI / f64::from(rings * columns)
    }
}
// ANCHOR_END: echoes

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use super::super::tests::earth;
    use super::*;
    use crate::skylight::brightness;
    use crate::sunlight::SUNLIGHT;

    /// The tables take a moment, and all tests can use the same ones.
    static SKY: LazyLock<Sky> = LazyLock::new(|| Sky::new(earth()));

    fn sun(degrees: f64) -> Sight {
        Sight {
            altitude: 0.0,
            up: degrees.to_radians().sin(),
        }
    }

    #[test]
    fn a_place_in_a_table_finds_its_way_back() {
        let earth = earth();
        for altitude in [0.0, 300.0, 9e3, 60e3] {
            for up in [-0.01, 0.0, 0.02, 0.4, 1.0] {
                let sight = Sight { altitude, up };
                let back = earth.hour_of(earth.place_of_hour(sight));
                assert!((back.altitude - altitude).abs() < 1e-6);
                assert!((back.up - up).abs() < 1e-12);
                if sight.to_ground(earth.radius).is_none() {
                    let back = earth.sight_of(earth.place_of(sight));
                    assert!((back.altitude - altitude).abs() < 1e-5);
                    assert!((back.up - up).abs() < 1e-9, "{sight:?} {back:?}");
                }
            }
        }
    }

    #[test]
    fn the_table_of_rays_is_good_enough() {
        for degrees in [0.0, 0.7, 3.0, 17.0, 90.0] {
            for altitude in [0.0, 2e3, 11e3] {
                let ray = Sight {
                    altitude,
                    ..sun(degrees)
                };
                let [_, way] = ray
                    .crossings(SKY.mixture.top, SKY.mixture.radius)
                    .expect("up");
                let error = SKY.ray(ray) - SKY.mixture.left(ray, way);
                assert!(error.abs().max_element() < 1e-3, "{degrees} {error}");
            }
        }
    }

    /// What the light meters say: 100 000 lux on a summer day, a tenth of it from the
    /// blue sky, some hundred lux at sunset, and a few when the Sun is 6 degrees below
    /// the horizon.
    #[test]
    fn days_and_evenings_are_as_bright_as_outside() {
        let lux = |degrees| {
            SKY.daylight(sun(degrees))
                .map(|light| brightness(light) * SUNLIGHT)
        };
        let [direct, sky] = lux(60.0);
        assert!((80e3..110e3).contains(&direct), "{direct}");
        assert!((5e3..15e3).contains(&sky), "{sky}");
        let [direct, sky] = lux(-0.83);
        assert_eq!(direct, 0.0);
        assert!((300.0..900.0).contains(&sky), "{sky}");
        assert!((2.0..12.0).contains(&lux(-6.0)[1]));
    }

    #[test]
    fn the_sky_is_blue_and_the_evening_red() {
        let look = |up: f64, sun_up: f64| {
            let sight = Sight { altitude: 0.0, up };
            let [_, way] = sight
                .crossings(SKY.mixture.top, SKY.mixture.radius)
                .expect("up");
            // The Sun is ahead.
            let ahead =
                up * sun_up + ((1.0 - up * up) * (1.0 - sun_up * sun_up)).sqrt();
            SKY.veil(sight, way, SunAt { up: sun_up, ahead }).light
        };
        let zenith = look(1.0, 0.8);
        assert!(zenith.z > 2.5 * zenith.x);
        let evening = look(0.02, 0.0);
        assert!(evening.x > 10.0 * evening.z);
    }

    /// Light is not made out of nothing: a white ground below clear air sends back no
    /// more than what came.
    #[test]
    fn nothing_shines_by_itself() {
        let mut mixture = earth();
        mixture.ground = DVec3::ONE;
        for part in &mut mixture.parts {
            part.absorption = DVec3::ZERO;
        }
        let sky = Sky::new(mixture);
        let [direct, dome] = sky.daylight(sun(90.0));
        // Some of it goes up and comes down again, so it can be a little more than 1.
        let all = direct + dome;
        assert!(all.min_element() > 0.9 && all.max_element() < 1.3, "{all}");
    }
}
