//! The first picture: three bodies of the catalogue, lit by the Sun.
//!
//! New: a scene to test the way from the simulation to the screen. Volume 1, Part V
//!   replaces it.

use std::f64::consts::FRAC_PI_2;

use bevy::camera::{Exposure, Hdr};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::light::{Atmosphere, atmosphere::ScatteringMedium, light_consts::lux};
use bevy::pbr::{AtmosphereMode, AtmosphereSettings};
use bevy::prelude::*;
use orbiter_core::bodies::{Body, find};
use orbiter_core::glam::DVec3;
use orbiter_sim::State;
use orbiter_view::{Eye, frame};

use crate::stage::Stage;

/// Where the camera looks from: around the Earth, in the original's frame.
#[derive(Resource)]
struct Orbit {
    longitude: f64,
    latitude: f64,
    /// The distance from the center of the Earth, in its radii.
    distance: f64,
}

/// The place of the Earth in this scene.
const EARTH: DVec3 = DVec3::new(1.496e11, 0.0, 0.0);

impl Default for Orbit {
    fn default() -> Self {
        Self {
            longitude: 2.35,
            latitude: 0.25,
            distance: 3.2,
        }
    }
}

pub(crate) fn plugin(app: &mut App) {
    let scene = Stage::FirstLight;
    app.init_resource::<Orbit>()
        .add_systems(OnEnter(scene), spawn_scene)
        .add_systems(
            Update,
            (look_around, place_camera, go_back)
                .chain()
                .run_if(in_state(scene)),
        );
}

fn body(name: &str) -> &'static Body {
    find(name).expect("a body of the catalogue")
}

fn spawn_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut media: ResMut<Assets<ScatteringMedium>>,
) {
    let mut globe = |body: &Body, color: Color, position: DVec3, unlit: bool| {
        let radius = body.radius as f32;
        (
            Name::new(body.name),
            DespawnOnExit(Stage::FirstLight),
            State {
                position,
                ..default()
            },
            Transform::default(),
            Mesh3d(meshes.add(Sphere::new(radius).mesh().uv(256, 128))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: 0.9,
                unlit,
                ..default()
            })),
        )
    };
    let earth = body("Earth");
    // To the left of the Earth in the first view.
    let to_moon = DVec3::new(0.92, -0.05, -0.38).normalize() * 3.844e8;
    commands.spawn((
        globe(earth, Color::srgb(0.05, 0.12, 0.28), EARTH, false),
        Atmosphere {
            inner_radius: earth.radius as f32,
            outer_radius: earth.radius as f32 + 1e5,
            ..Atmosphere::earth(media.add(ScatteringMedium::earth(256, 256)))
        },
    ));
    // Unlit, because Bevy looks up the sunlight's color for a surface inside the
    // atmosphere, also for one that is far outside, and would paint the Moon dark red.
    let gray = Color::srgb(0.5, 0.48, 0.45);
    commands.spawn(globe(body("Moon"), gray, EARTH + to_moon, true));

    // The Sun is at the origin, so its light travels in the direction of the Earth.
    commands.spawn((
        DespawnOnExit(Stage::FirstLight),
        DirectionalLight {
            illuminance: lux::RAW_SUNLIGHT,
            ..default()
        },
        Transform::default().looking_to(frame::direction(EARTH), Vec3::Y),
    ));

    commands.spawn((
        DespawnOnExit(Stage::FirstLight),
        Camera3d::default(),
        Hdr,
        Msaa::Off,
        AtmosphereSettings {
            // The lookup tables are made for a camera near the ground.
            rendering_method: AtmosphereMode::Raymarched,
            sky_max_samples: 32,
            ..default()
        },
        Exposure { ev100: 14.0 },
        Tonemapping::AcesFitted,
    ));
    commands.spawn((
        DespawnOnExit(Stage::FirstLight),
        Text::new(
            "The Earth and the Moon. Drag to look around, scroll to change the distance, \
             press Escape to go back.",
        ),
        TextFont {
            font_size: FontSize::Px(14.0),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(12),
            bottom: px(12),
            ..default()
        },
    ));
}

fn look_around(
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut orbit: ResMut<Orbit>,
) {
    if buttons.pressed(MouseButton::Left) {
        let drag = motion.delta.as_dvec2() * 0.004;
        orbit.longitude += drag.x;
        orbit.latitude =
            (orbit.latitude + drag.y).clamp(-0.98 * FRAC_PI_2, 0.98 * FRAC_PI_2);
    }
    if scroll.delta.y != 0.0 {
        let zoom = (f64::from(scroll.delta.y) * -0.05).exp();
        orbit.distance = (orbit.distance * zoom).clamp(1.05, 100.0);
    }
}

fn go_back(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<Stage>>) {
    if keys.just_pressed(KeyCode::Escape) {
        next.set(Stage::Launchpad);
    }
}

/// Moves the eye through the simulated world. Bevy's camera only turns.
fn place_camera(
    orbit: Res<Orbit>,
    mut eye: ResMut<Eye>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
) {
    let (sin_lng, cos_lng) = orbit.longitude.sin_cos();
    let (sin_lat, cos_lat) = orbit.latitude.sin_cos();
    let away = DVec3::new(cos_lat * cos_lng, sin_lat, cos_lat * sin_lng);
    eye.0 = EARTH + away * orbit.distance * body("Earth").radius;
    camera.look_to(frame::direction(-away), Vec3::Y);
}
