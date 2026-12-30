//! Pictures of the program without a visible window, for the books
//! (`tools/screenshot.py`).
//!
//! New: macOS draws nothing into a window while the screen is dark or locked, and a window
//!   takes the keyboard away from whoever works at the computer. This module lets the camera
//!   draw into an image instead, and there is no window at all.

use std::env;
use std::time::Duration;

use bevy::app::{PluginGroupBuilder, ScheduleRunnerPlugin};
use bevy::camera::{CameraUpdateSystems, ImageRenderTarget, RenderTarget};
use bevy::dev_tools::ci_testing::CiTestingCustomEvent;
use bevy::prelude::*;
use bevy::render::render_resource::{PollType, TextureFormat};
use bevy::render::renderer::RenderDevice;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::winit::WinitPlugin;
use orbiter_view::sound::Loudspeaker;

use crate::launchpad;

/// Whether a tool has started the program.
pub(crate) fn is_wanted() -> bool {
    env::var_os("ORBITER_OFFSCREEN").is_some()
}

/// Whether the next frame is wanted at once, because somebody measures.
fn hurries() -> bool {
    env::var_os("ORBITER_OFFSCREEN").is_some_and(|word| word == "fast")
}

/// Bevy without a connection to the screen, the keyboard and the mouse.
pub(crate) fn bevy(plugins: impl PluginGroup) -> PluginGroupBuilder {
    // As on a screen. Maps and mountains come from other threads, and need their time.
    let rate = if hurries() { f64::INFINITY } else { 60.0 };
    let frame = Duration::from_secs_f64(1.0 / rate);
    plugins
        .build()
        .disable::<WinitPlugin>()
        .add(ScheduleRunnerPlugin::run_loop(frame))
}

/// The image into which the cameras draw.
#[derive(Resource)]
pub(crate) struct Canvas(pub(crate) RenderTarget);

/// Makes an image as large as the window on a screen with two pixels per point.
fn make_canvas(
    window: Single<&Window>,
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
    commands.insert_resource(Canvas(target));
}

/// Gives this image to every new camera that wants to draw into the window.
fn turn_to_image(
    canvas: Res<Canvas>,
    mut cameras: Query<&mut RenderTarget, Added<Camera>>,
) {
    for mut target in &mut cameras {
        if matches!(*target, RenderTarget::Window(_)) {
            *target = canvas.0.clone();
        }
    }
}

/// Saves the picture when the tool asks for it, and then quits. Presses the buttons of the
/// Launchpad, too.
fn obey(
    mut asked: MessageReader<CiTestingCustomEvent>,
    canvas: Res<Canvas>,
    mut commands: Commands,
) {
    for CiTestingCustomEvent(name) in asked.read() {
        if let Some(wish) = name.strip_prefix("ask ") {
            let wish = wish.to_owned();
            commands.queue(move |world: &mut World| launchpad::ask(world, &wish));
            continue;
        }
        let mut save = save_to_disk(format!("screenshot-{name}.png"));
        commands
            // `Screenshot::image` would look for a target with a scale factor of 1.
            .spawn(Screenshot(canvas.0.clone()))
            .observe(
                move |captured: On<ScreenshotCaptured>,
                      mut exit: MessageWriter<AppExit>| {
                    save(captured);
                    exit.write(AppExit::Success);
                },
            );
    }
}

/// Waits until the picture is drawn. A window does this by itself, but nobody waits for an
/// image. Where the processor has to draw, hundreds of frames would stand in a queue.
fn wait(device: Res<RenderDevice>) {
    if let Err(error) = device.poll(PollType::wait_indefinitely()) {
        warn!("the graphics do not answer: {error}");
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(PreStartup, make_canvas)
        .add_systems(Update, obey)
        .add_systems(PostUpdate, turn_to_image.before(CameraUpdateSystems))
        // Nobody wants to hear forty flights while a book is made.
        .insert_resource(Loudspeaker::None);
    if let Some(render) = app.get_sub_app_mut(RenderApp).filter(|_| !hurries()) {
        render.add_systems(Render, wait.in_set(RenderSystems::PostCleanup));
    }
}
