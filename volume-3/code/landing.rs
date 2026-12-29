//! Down to a place on a world without air, for Chapter 17: a law for the braking and one for
//! the last way. Both know nothing but the way that is left and the velocity.

use orbiter_core::glam::DVec3;

use super::rocket::arrive;

// ANCHOR: way
/// The way that is left to a place on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    /// The distance over the ground, in meters.
    pub distance: f64,
    /// The height above the place, in meters.
    pub height: f64,
}

/// Where the braking ends and the ship begins to look for its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    /// The way that is left there.
    pub way: Way,
    /// The speed over the ground, in m/s.
    pub speed: f64,
}

/// Two and a half kilometers before the pad.
impl Default for Gate {
    fn default() -> Self {
        Self {
            way: Way {
                distance: 2500.0,
                height: 500.0,
            },
            speed: 50.0,
        }
    }
}
// ANCHOR_END: way

// ANCHOR: brake
impl Gate {
    /// The distance from the place at which a ship begins to brake that has this speed and
    /// becomes slower by `braking` m/s in every second.
    pub fn begin(&self, speed: f64, braking: f64) -> f64 {
        self.way.distance + (speed.powi(2) - self.speed.powi(2)) / (2.0 * braking)
    }

    /// The acceleration that leads to the gate, without the part that carries the ship: to
    /// the right, up, and toward the place. The velocity has the same axes. `None` if the
    /// ship is there.
    pub fn brake(&self, way: Way, velocity: DVec3) -> Option<DVec3> {
        let left = way.distance - self.way.distance;
        let time = 2.0 * left / (velocity.z + self.speed);
        (time > 1.0).then(|| DVec3 {
            x: arrive(0.0, velocity.x, time),
            y: arrive(self.way.height - way.height, velocity.y, time),
            z: (self.speed.powi(2) - velocity.z.powi(2)) / (2.0 * left),
        })
    }
}
// ANCHOR_END: brake

// ANCHOR: settle
impl Gate {
    /// The acceleration from the gate to the ground, in the same axes.
    pub fn settle(&self, way: Way, velocity: DVec3) -> DVec3 {
        /// The braking on the last way, in m/s².
        const BRAKING: f64 = 1.0;
        /// So high above the place the ship stops, in meters.
        const STOP: f64 = 40.0;
        // On the last meters the speed shrinks with the distance.
        let forward = (2.0 * BRAKING * way.distance)
            .sqrt()
            .min(way.distance / 4.0)
            .min(self.speed);
        let climb = if way.distance > 10.0 {
            // Down on a straight line, to a point above the place.
            let slope = (self.way.height - STOP) / self.way.distance;
            let line = STOP + slope * way.distance;
            (line - way.height) / 5.0 - slope * velocity.z
        } else {
            -(way.height / 5.0).clamp(1.0, 8.0)
        };
        // A wrong velocity shrinks to 37 percent in two seconds.
        (DVec3::new(0.0, climb, forward) - velocity) / 2.0
    }
}
// ANCHOR_END: settle

/// A ship as a point above a round world without air. It obeys the laws above, and its
/// engines have limits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Model {
    /// The weight of a kilogram on the ground, in m/s².
    pub gravity: f64,
    /// The distance of the place from the center, in meters.
    pub radius: f64,
    /// The accelerations that the engines give backward, upward and downward, in m/s².
    pub engines: [f64; 3],
}

/// Where the ship is, and its velocity in the axes of the way.
pub type Moment = (Way, DVec3);

impl Model {
    /// The braking from the lowest point of an orbit to the gate, in steps of a tenth of a
    /// second, with a part of the thrust.
    pub fn brake(&self, gate: Gate, height: f64, share: f64) -> Vec<Moment> {
        const STEP: f64 = 0.1;
        let radius = self.radius + height;
        // On the ellipse the ship is a little faster than on a circle.
        let speed = 1.014 * self.radius * (self.gravity / radius).sqrt();
        let way = Way {
            distance: gate.begin(speed, share * self.engines[0]),
            height,
        };
        let start = (way, DVec3::Z * speed);
        std::iter::successors(Some(start), |(way, velocity)| {
            let push = gate.brake(*way, *velocity)?;
            let radius = self.radius + way.height;
            let weight = self.gravity * (self.radius / radius).powi(2)
                - velocity.z.powi(2) / radius;
            let [main, hover, down] = self.engines;
            let hover = (push.y + weight).clamp(-down, hover);
            let main = push.z.clamp(-main, 0.0);
            let velocity = velocity + DVec3::new(0.0, hover - weight, main) * STEP;
            let way = Way {
                distance: way.distance - velocity.z * self.radius / radius * STEP,
                height: way.height + velocity.y * STEP,
            };
            (way.height > 0.0).then_some((way, velocity))
        })
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A glider above the Moon.
    const MOON: Model = Model {
        gravity: 1.62,
        radius: 1735.6e3,
        engines: [18.6, 10.6, 0.29],
    };

    #[test]
    fn little_thrust_leads_to_the_gate() {
        let gate = Gate::default();
        let path = MOON.brake(gate, 17.5e3, 0.38);
        let (way, velocity) = path[path.len() - 1];
        assert!((way.distance - gate.way.distance).abs() < 100.0);
        assert!((way.height - gate.way.height).abs() < 5.0);
        assert!((velocity.z - gate.speed).abs() < 10.0 && velocity.y.abs() < 5.0);
    }

    #[test]
    fn full_thrust_leaves_no_time_to_fall() {
        let path = MOON.brake(Gate::default(), 17.5e3, 0.9);
        let (way, _) = path[path.len() - 1];
        assert!(way.height > 10e3);
    }

    #[test]
    fn a_ship_on_its_line_brakes_evenly() {
        let gate = Gate::default();
        let speed = 1000.0;
        let way = Way {
            distance: gate.begin(speed, 5.0),
            ..gate.way
        };
        let push = gate.brake(way, DVec3::Z * speed).expect("a way");
        assert!((push - DVec3::NEG_Z * 5.0).length() < 1e-9);
    }

    #[test]
    fn a_ship_that_stands_above_its_pad_sinks() {
        let way = Way {
            distance: 0.0,
            height: 30.0,
        };
        let push = Gate::default().settle(way, DVec3::ZERO);
        assert_eq!(push, DVec3::NEG_Y * 3.0);
    }
}
