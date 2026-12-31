//! Lines that nobody sees in reality: orbits, grids in the sky and constellations.
//!
//! New: in the original the lines of the sky are drawn by the graphics client, and
//!   orbits only by its instruments and its map.

use std::f64::consts::{PI, TAU};

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::constellations::Constellations;
use orbiter_core::elements::Orbit;
use orbiter_core::files::FileError;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::rotation::Equator;
use orbiter_core::settings::View;
use orbiter_sim::State;
use orbiter_sim::celestials::{Mass, Orbits};
use orbiter_sim::ground::Landed;
use orbiter_sim::session::BeginFlight;
use orbiter_sim::ships::Ship;

use crate::camera::Observer;
use crate::globes::Pictures;
use crate::{Eye, frame};

// ANCHOR: shown
/// Which of the invisible things are shown.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    /// The orbits of planets, moons and ships.
    pub orbits: bool,
    /// The names of all bodies and a mark where they are.
    pub names: bool,
    /// The ecliptic, the celestial equator with its grid, and the constellations.
    /// C++: `PLN_ENABLE`.
    pub sky: bool,
    /// The names of cities, craters and bases. C++: `MKR_ENABLE`.
    pub places: bool,
    /// The forces on the ship at which the camera looks. C++: `BFV_ENABLE`.
    pub forces: bool,
    /// Its axes, or those of the body. C++: `FAV_ENABLE`.
    pub axes: bool,
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            orbits: true,
            names: true,
            sky: false,
            places: false,
            forces: false,
            axes: false,
        }
    }
}
// ANCHOR_END: shown

/// What the settings say.
impl From<&View> for Shown {
    fn from(view: &View) -> Self {
        Self {
            orbits: view.orbits,
            names: view.names,
            sky: view.planetarium,
            places: view.places,
            forces: view.forces,
            axes: view.axes,
        }
    }
}

/// Thin lines that every body hides.
#[derive(Default, Reflect, GizmoConfigGroup)]
struct Thin;

// ANCHOR: orbits
/// The number of pieces of an orbit.
const PIECES: i32 = 256;

/// The angles from a body to the corners of its orbit, from half a revolution behind it to
/// half a revolution ahead. Close to the body, where the camera may be, they are dense.
fn corners() -> impl Iterator<Item = f64> {
    (-PIECES / 2..=PIECES / 2).map(|corner| {
        let part = f64::from(corner) / f64::from(PIECES / 2);
        part.powi(3) * PI
    })
}

/// Something that goes around something else.
#[derive(QueryData)]
struct InOrbit {
    entity: Entity,
    state: &'static State,
    orbits: &'static Orbits,
    mass: Option<&'static Mass>,
    is_ship: Has<Ship>,
}

/// Draws the ellipse on which every body would go on, if there were only the one in the
/// middle.
fn draw_orbits(
    eye: Res<Eye>,
    observer: Option<Res<Observer>>,
    orbiting: Query<InOrbit, Without<Landed>>,
    centers: Query<(&State, &Mass, Has<Orbits>)>,
    mut lines: Gizmos<Thin>,
) {
    // The own orbit goes right through the eyes of a pilot.
    let own = observer.and_then(|observer| observer.cockpit());
    for body in orbiting.iter().filter(|body| own != Some(body.entity)) {
        let Ok((center, center_mass, is_planet)) = centers.get(body.orbits.0) else {
            continue;
        };
        let around = StateVector::from(*body.state) - StateVector::from(*center);
        // Both bodies pull: a moon is not much lighter than its planet.
        let mass = center_mass.0 + body.mass.map_or(0.0, |mass| mass.0);
        let orbit = Orbit::from_state(around, GRAVITATIONAL_CONSTANT * mass);
        if !orbit.is_closed() {
            continue;
        }
        // The moons of a planet that is far away would be a spot of ink.
        let size = around.position.length() / center.position.distance(eye.0);
        let visible = if is_planet {
            ((size - 0.02) / 0.05).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if visible == 0.0 {
            continue;
        }
        let color = match (body.is_ship, is_planet) {
            (true, _) => Srgba::rgb(0.45, 0.85, 0.5),
            (false, true) => Srgba::rgb(0.65, 0.65, 0.7),
            (false, false) => Srgba::rgb(0.4, 0.6, 0.95),
        };
        let here = orbit.true_anomaly_at(0.0);
        lines.linestrip_gradient(corners().map(|angle| {
            let place = orbit.state_at_true_anomaly(here + angle).position;
            // Bright behind the body and faint ahead of it: so one sees where it is going.
            let behind = if angle <= 0.0 {
                angle / TAU + 1.0
            } else {
                angle / TAU
            };
            let alpha = visible * (0.1 + 0.7 * behind.powi(2));
            (
                frame::relative(center.position + place, eye.0),
                color.with_alpha(alpha as f32),
            )
        }));
    }
}
// ANCHOR_END: orbits

// ANCHOR: sky
/// The distance at which the sky is drawn, in meters. Everything else is closer.
const SKY: f64 = 1e18;

/// The plane of the Earth's equator at J2000. C++: `Obliquity`.
const EQUATOR: Equator = Equator {
    node: 0.0,
    obliquity: 0.409_092_804_2,
};

/// The constellations, or none without the original's files.
#[derive(Resource, Default)]
pub(crate) struct Sky(pub(crate) Constellations);

/// A circle in the sky at a latitude, or through a longitude and both poles.
fn circle(at: impl Fn(f64) -> Place) -> impl Iterator<Item = DVec3> {
    (0..=120).map(move |step| at(TAU * f64::from(step) / 120.0).into())
}

fn draw_sky(sky: Res<Sky>, mut lines: Gizmos<Thin>) {
    let parallel = |latitude: f64| {
        circle(move |longitude| Place {
            longitude,
            latitude,
            radius: SKY,
        })
    };
    let meridian = |longitude: f64| {
        circle(move |latitude| Place {
            longitude,
            latitude,
            radius: SKY,
        })
    };
    let grid = Srgba::new(0.35, 0.45, 0.65, 0.18);
    let equator = Srgba::new(0.35, 0.55, 0.9, 0.5);
    let ecliptic = Srgba::new(0.9, 0.75, 0.3, 0.5);
    let figures = Srgba::new(0.55, 0.55, 0.65, 0.35);

    let turn = EQUATOR.rotation();
    for latitude in [-60.0_f64, -30.0, 30.0, 60.0] {
        let circle = parallel(latitude.to_radians());
        lines.linestrip(circle.map(|place| frame::direction(turn * place)), grid);
    }
    // Each circle is two meridians.
    for longitude in [0.0_f64, 30.0, 60.0, 90.0, 120.0, 150.0] {
        let circle = meridian(longitude.to_radians());
        lines.linestrip(circle.map(|place| frame::direction(turn * place)), grid);
    }
    let circle = parallel(0.0).map(|place| frame::direction(turn * place));
    lines.linestrip(circle, equator);
    lines.linestrip(parallel(0.0).map(frame::direction), ecliptic);
    for ends in &sky.0.lines {
        let [from, to] = ends.map(|end| frame::direction(end * SKY));
        lines.line(from, to, figures);
    }
}
// ANCHOR_END: sky

pub(crate) fn read_sky(mut commands: Commands, pictures: Option<Res<Pictures>>) {
    let sky = match pictures.as_deref().map(read_constellations) {
        Some(Ok(sky)) => sky,
        Some(Err(error)) => {
            warn!("there are no constellations: {error}");
            Constellations::default()
        }
        None => Constellations::default(),
    };
    commands.insert_resource(Sky(sky));
}

fn read_constellations(
    Pictures(orbiter): &Pictures,
) -> Result<Constellations, FileError> {
    let read = |name| orbiter.read_bytes(&format!("Config/CSphere/Data/{name}.bin"));
    let [(_, lines), (_, names)] = [read("const_lines")?, read("const_labels")?];
    Ok(Constellations::read(&lines, &names))
}

fn configure(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<Thin>();
    config.line.width = 1.5;
}

pub(crate) fn plugin(app: &mut App) {
    app.init_gizmo_group::<Thin>()
        .init_resource::<Shown>()
        .add_systems(BeginFlight, read_sky)
        .add_systems(Startup, configure)
        .add_systems(
            PostUpdate,
            (
                draw_orbits.run_if(|shown: Res<Shown>| shown.orbits),
                draw_sky.run_if(|shown: Res<Shown>| shown.sky),
            )
                .in_set(crate::Place),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_orbit_is_closed_and_passes_through_the_body() {
        let corners: Vec<_> = corners().collect();
        assert!(corners.is_sorted());
        assert!((corners[corners.len() - 1] - corners[0] - TAU).abs() < 1e-12);
        assert!(corners.contains(&0.0));
        // The piece next to a planet is not longer than the distance to its moons.
        let first = corners.iter().find(|angle| **angle > 0.0);
        assert!(first.is_some_and(|angle| angle * 1.5e11 < 4e8));
    }
}
