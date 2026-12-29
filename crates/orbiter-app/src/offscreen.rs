//! Pictures of the program without a visible window, for the books
//! (`tools/screenshot.py`).
//!
//! New: macOS draws nothing into a window while the screen is dark or locked. This module
//!   lets the camera draw into an image instead.

use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::dev_tools::ci_testing::CiTestingCustomEvent;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

/// The image into which the camera draws.
#[derive(Resource)]
struct Canvas(RenderTarget);

/// Gives the camera an image as large as the window on a screen with two pixels per point.
fn turn_to_image(
    window: Single<&Window>,
    camera: Single<Entity, With<Camera3d>>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    const SCALE: f32 = 2.0;
    let size = (window.size() * SCALE).as_uvec2();
    let format = TextureFormat::Rgba8UnormSrgb;
    let target = RenderTarget::Image(ImageRenderTarget {
        handle: images.add(Image::new_target_texture(size.x, size.y, format, None)),
        scale_factor: SCALE,
    });
    // Without the marker the panels would stay with the window.
    commands
        .entity(*camera)
        .insert((target.clone(), IsDefaultUiCamera));
    commands.insert_resource(Canvas(target));
}

/// Saves the picture when the tool asks for it.
fn capture(
    mut asked: MessageReader<CiTestingCustomEvent>,
    canvas: Res<Canvas>,
    mut commands: Commands,
) {
    for CiTestingCustomEvent(name) in asked.read() {
        commands
            // `Screenshot::image` would look for a target with a scale factor of 1.
            .spawn(Screenshot(canvas.0.clone()))
            .observe(save_to_disk(format!("screenshot-{name}.png")));
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(PostStartup, turn_to_image)
        .add_systems(Update, capture);
}
