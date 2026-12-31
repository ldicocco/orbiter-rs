//! Orbits on a flat screen, seen from above some plane.
//!
//! Port of: Src/Orbiter/Mfd.cpp, Src/Orbiter/MfdOrbit.cpp
//!
//! The original's functions are `UpdateEllipse`, `UpdateHyperbola` and `DisplayOrbit`.

use std::f64::consts::{PI, TAU};

use glam::{DQuat, DVec2, DVec3};

use super::SIDE;
use crate::elements::Orbit;
use crate::gravity::StateVector;
use crate::kepler::true_from_eccentric;
use crate::sketch::{Ink, Sketch};

// ANCHOR: chart
/// A map of the space around a body, which is in the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chart {
    /// Turns the axes of the orbits into those of the map: x to the right, z up, and y
    /// toward the pilot.
    pub view: DQuat,
    /// Units of the screen for a meter.
    pub scale: f64,
}

/// The largest distance that is on the screen, from its middle.
pub(super) const RADIUS: f64 = SIDE * 4.0 / 9.0;

impl Chart {
    /// A map on which all these orbits have room.
    pub fn new<'a>(
        view: DQuat,
        orbits: impl IntoIterator<Item = (&'a Orbit, StateVector)>,
    ) -> Self {
        let farthest = orbits
            .into_iter()
            .map(|(orbit, state)| {
                // An open orbit goes to infinity. The part around the periapsis is enough.
                let near = 2.0 * orbit.periapsis_distance();
                let far = orbit.apoapsis_distance();
                far.unwrap_or(near.max(state.position.length()))
            })
            .fold(0.0, f64::max);
        Self {
            view,
            scale: RADIUS / farthest,
        }
    }

    /// The place on the screen.
    pub fn place(&self, point: DVec3) -> DVec2 {
        let seen = self.view * point * self.scale;
        DVec2::new(seen.x, -seen.z) + SIDE / 2.0
    }

    /// The line from the middle of the screen to its edge, in the direction of a point.
    pub fn ray(&self, point: DVec3) -> [DVec2; 2] {
        let center = DVec2::splat(SIDE / 2.0);
        let direction = (self.place(point) - center).normalize_or_zero();
        [center, center + RADIUS * direction]
    }
}

/// Turns an orbit into the plane of the screen, around the line in which both planes meet.
/// C++: `IRotMatrix`.
pub fn onto(state: StateVector) -> DQuat {
    let normal = state.angular_momentum().try_normalize();
    normal.map_or(DQuat::IDENTITY, |normal| {
        DQuat::from_rotation_arc(normal, DVec3::Y)
    })
}
// ANCHOR_END: chart

// ANCHOR: path
impl Chart {
    /// Draws the orbit itself.
    pub fn path(&self, sketch: &mut Sketch, orbit: &Orbit) {
        sketch.line(self.points(orbit));
    }

    /// Draws an orbit on which nobody flies yet.
    pub fn dashed_path(&self, sketch: &mut Sketch, orbit: &Orbit) {
        sketch.dashed(self.points(orbit), 4.0);
    }

    /// The points of an orbit on the screen. C++: `UpdateEllipse`, `UpdateHyperbola`.
    fn points(&self, orbit: &Orbit) -> impl Iterator<Item = DVec2> {
        const POINTS: i32 = 96;
        let steps = (0..=POINTS).map(|step| f64::from(step) / f64::from(POINTS));
        let e = orbit.elements.eccentricity;
        let farthest = orbit.apoapsis_distance();
        let fits = farthest.is_some_and(|distance| distance <= self.limit());
        // From one edge of the screen to the other, if the orbit leaves it.
        let edge = (orbit.semi_latus_rectum / self.limit() - 1.0) / e;
        let end = edge.clamp(-1.0, 1.0).acos();
        steps.map(move |part| {
            let angle = if fits {
                // Equal steps of the eccentric anomaly are close together where the
                // curve is sharp.
                true_from_eccentric((part - 0.5) * TAU, e)
            } else {
                (2.0 * part - 1.0) * end
            };
            self.place(orbit.state_at_true_anomaly(angle).position)
        })
    }

    /// Farther away nothing is on the screen, in meters.
    fn limit(&self) -> f64 {
        0.75 * SIDE / self.scale
    }

    /// The place on an orbit at an angle from the periapsis, but not outside of the screen.
    fn on(&self, orbit: &Orbit, angle: f64) -> DVec2 {
        let radius = orbit.radius(angle);
        let point = orbit.state_at_true_anomaly(angle).position;
        self.place(if (0.0..self.limit()).contains(&radius) {
            point
        } else {
            // On an open orbit there are directions without a place. There the radius is
            // negative.
            point * (self.limit() / radius)
        })
    }
}
// ANCHOR_END: path

// ANCHOR: marks
impl Chart {
    /// Draws an orbit with its special points and the ship on it.
    /// C++: `Instrument_Orbit::DisplayOrbit`.
    pub fn orbit(
        &self,
        sketch: &mut Sketch,
        orbit: &Orbit,
        now: StateVector,
        ink: Ink,
    ) {
        /// Half the size of a mark.
        const HALF: f64 = 3.0;
        sketch.ink = ink;
        self.path(sketch, orbit);
        sketch.line([DVec2::splat(SIDE / 2.0), self.place(now.position)]);
        disc(sketch, self.on(orbit, 0.0), HALF);
        if orbit.is_closed() {
            sketch.circle(self.on(orbit, PI), HALF);
        }
        let to_node = orbit.elements.node - orbit.elements.periapsis;
        let [up, down] = [to_node, to_node + PI].map(|angle| self.on(orbit, angle));
        let square = |center: DVec2| {
            [[-HALF, -HALF], [HALF, -HALF], [HALF, HALF], [-HALF, HALF]]
                .map(|corner| center + DVec2::from(corner))
        };
        sketch.area(square(up));
        sketch.outline(square(down));
        sketch.dashes(up, down, 3.0);
    }

    /// Draws the body in the middle.
    pub fn body(&self, sketch: &mut Sketch, radius: f64, ink: Ink) {
        sketch.ink = ink;
        sketch.circle(DVec2::splat(SIDE / 2.0), radius * self.scale);
    }
}

/// A filled circle.
pub fn disc(sketch: &mut Sketch, center: DVec2, radius: f64) {
    let corners = (0..16).map(|corner| TAU * f64::from(corner) / 16.0);
    sketch.area(corners.map(|angle| center + radius * DVec2::from_angle(angle)));
}
// ANCHOR_END: marks

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::Elements;
    use crate::sketch::Mark;

    fn orbit(eccentricity: f64) -> Orbit {
        let elements = Elements {
            semi_major_axis: 1e7 / (1.0 - eccentricity),
            eccentricity,
            inclination: 0.7,
            node: 1.0,
            periapsis: 3.5,
            mean_longitude: 3.6,
        };
        Orbit::new(elements, 3.986e14)
    }

    fn points(sketch: &Sketch) -> Vec<DVec2> {
        let lines = sketch.marks().filter_map(|(_, mark)| match mark {
            Mark::Line(points) => Some(points.clone()),
            _ => None,
        });
        lines.flatten().collect()
    }

    #[test]
    fn an_orbit_in_its_own_plane_has_its_true_shape() {
        let orbit = orbit(0.4);
        let now = orbit.state_at(0.0);
        let chart = Chart::new(onto(now), [(&orbit, now)]);
        let mut sketch = Sketch::new(Ink([255; 3]));
        chart.path(&mut sketch, &orbit);
        let far = orbit.apoapsis_distance().unwrap();
        let away = points(&sketch)
            .into_iter()
            .map(|point| point.distance(DVec2::splat(SIDE / 2.0)) / RADIUS * far);
        let [mut low, mut high] = [f64::INFINITY, 0.0];
        for distance in away {
            low = f64::min(low, distance);
            high = f64::max(high, distance);
        }
        assert!((low / 1e7 - 1.0).abs() < 1e-12, "{low}");
        assert!((high / far - 1.0).abs() < 1e-12, "{high}");
        // The turn leaves the line of nodes where it is.
        let node = DVec3::new(1_f64.cos(), 0.0, 1_f64.sin());
        assert!((chart.view * node).distance(node) < 1e-14);
    }

    #[test]
    fn an_orbit_that_leaves_the_screen_ends_at_its_edge() {
        let near = orbit(0.1);
        let chart = Chart::new(DQuat::IDENTITY, [(&near, near.state_at(0.0))]);
        // The other end of this orbit is farther away than Neptune.
        let far = orbit(1.0 - 1e-6);
        let mut sketch = Sketch::new(Ink([255; 3]));
        chart.dashed_path(&mut sketch, &far);
        let dashes = sketch.marks().count();
        assert!((10..200).contains(&dashes), "{dashes}");
    }

    #[test]
    fn an_open_orbit_ends_at_the_edge() {
        let orbit = orbit(1.8);
        let now = orbit.state_at(0.0);
        let chart = Chart::new(onto(now), [(&orbit, now)]);
        let mut sketch = Sketch::new(Ink([255; 3]));
        chart.orbit(&mut sketch, &orbit, now, Ink([255; 3]));
        let far = points(&sketch)
            .into_iter()
            .map(|point| point.distance(DVec2::splat(SIDE / 2.0)))
            .fold(0.0, f64::max);
        assert!((far / (0.75 * SIDE) - 1.0).abs() < 0.03, "{far}");
    }
}
