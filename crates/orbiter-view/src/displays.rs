//! The multifunction displays in the lower corners of the window, while the camera is in the
//! cockpit, and the hand that presses their buttons.
//!
//! Port of: Src/Orbiter/Defpanel.cpp, Src/Orbiter/Pane.cpp
//! Not ported: larger and smaller displays; more than two of them (Volume 4)
//!
//! What they show is decided in [`orbiter_sim::displays`].

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::RelativeCursorPosition;
use orbiter_core::canvas::Canvas;
use orbiter_core::glam::DVec2;
use orbiter_core::mfd::{FRAME, Knob, frame};
use orbiter_core::sketch::Sketch;
use orbiter_sim::displays::{Displays, Side};

use crate::camera::Observer;
use crate::input::letter;

/// The image of a display in the window.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(Hovered, RelativeCursorPosition)]
pub struct Screen(pub Side);

/// The part of the window's height that a display takes.
pub const HEIGHT: f32 = 0.38;

fn build(mut commands: Commands) {
    for side in Side::BOTH {
        let [left, right] = match side {
            Side::Left => [px(0), auto()],
            Side::Right => [auto(), px(0)],
        };
        let node = Node {
            position_type: PositionType::Absolute,
            bottom: px(0),
            left,
            right,
            height: percent(100.0 * HEIGHT),
            aspect_ratio: Some((FRAME.x / FRAME.y) as f32),
            ..default()
        };
        commands.spawn((Screen(side), node, ImageNode::default(), Visibility::Hidden));
    }
}

/// The displays belong to the cockpit.
fn show(observer: Res<Observer>, mut screens: Query<&mut Visibility, With<Screen>>) {
    let is_inside = observer.cockpit().is_some();
    for mut visibility in &mut screens {
        visibility.set_if_neq(if is_inside {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

// ANCHOR: paint
/// Turns the drawings into images, with as many pixels as the window has at this place.
fn paint(
    displays: Res<Displays>,
    mut screens: Query<(&Screen, &ComputedNode, &mut ImageNode, &mut Painted)>,
    mut images: ResMut<Assets<Image>>,
) {
    for (screen, node, mut image, mut painted) in &mut screens {
        let mfd = displays.at(screen.0);
        let sketch = frame(mfd.picture().cloned(), mfd.labels());
        let size = node.size().as_uvec2();
        // Most frames bring nothing new.
        if size.min_element() == 0 || painted.is_same(&sketch, size) {
            continue;
        }
        let mut canvas = Canvas::new(size.into());
        canvas.draw(&sketch, f64::from(size.y) / FRAME.y);
        let extent = Extent3d {
            width: size.x,
            height: size.y,
            ..default()
        };
        image.image = images.add(Image::new(
            extent,
            TextureDimension::D2,
            canvas.bytes().to_vec(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        ));
        *painted = Painted(Some((sketch, size)));
    }
}

/// What is on an image.
#[derive(Component, Default)]
struct Painted(Option<(Sketch, UVec2)>);

impl Painted {
    fn is_same(&self, sketch: &Sketch, size: UVec2) -> bool {
        let is_it = |(old, was): &(Sketch, UVec2)| *was == size && old == sketch;
        self.0.as_ref().is_some_and(is_it)
    }
}
// ANCHOR_END: paint

// ANCHOR: hand
/// Somebody presses a button of a display.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pressed {
    /// The display.
    pub side: Side,
    /// The button.
    pub knob: Knob,
    /// Whether it has been held for a while already.
    pub again: bool,
}

/// With what a button is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Finger {
    Mouse,
    Key(KeyCode),
}

/// A button that is held, and the seconds until it counts again.
struct Held {
    finger: Finger,
    side: Side,
    knob: Knob,
    rest: f64,
}

/// The mouse and the keyboard, as far as they concern the displays.
#[derive(SystemParam)]
struct Hands<'w, 's> {
    observer: Res<'w, Observer>,
    displays: Res<'w, Displays>,
    screens: Query<'w, 's, (&'static Screen, &'static RelativeCursorPosition)>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
}

impl Hands<'_, '_> {
    /// The button on which the mouse has just been clicked.
    fn click(&self) -> Option<(Finger, Side, Knob)> {
        let is_click = self.mouse.just_pressed(MouseButton::Left)
            && self.observer.cockpit().is_some();
        self.screens
            .iter()
            .filter(|_| is_click)
            .find_map(|(screen, cursor)| {
                // From the center, in parts of the width and the height.
                let place = cursor.normalized.filter(|_| cursor.cursor_over())?;
                let place = (place.as_dvec2() + DVec2::splat(0.5)) * FRAME;
                Some((Finger::Mouse, screen.0, Knob::at(place)?))
            })
    }

    /// The button for the key that has just been pressed. The key `Shift` on the left side is
    /// for the left display.
    fn key(&self) -> Option<(Finger, Side, Knob)> {
        let side = if self.keys.pressed(KeyCode::ShiftLeft) {
            Side::Left
        } else if self.keys.pressed(KeyCode::ShiftRight) {
            Side::Right
        } else {
            return None;
        };
        self.keys.get_just_pressed().find_map(|&key| {
            let knob = match key {
                KeyCode::Escape => Knob::Power,
                KeyCode::F1 => Knob::Select,
                KeyCode::Backquote => Knob::Menu,
                key => self.displays.at(side).knob(letter(key)?)?,
            };
            Some((Finger::Key(key), side, knob))
        })
    }

    fn holds(&self, finger: Finger) -> bool {
        match finger {
            Finger::Mouse => self.mouse.pressed(MouseButton::Left),
            Finger::Key(key) => self.keys.pressed(key),
        }
    }
}

/// Finds out which buttons are pressed.
fn feel(
    hands: Hands,
    time: Res<Time<Real>>,
    mut held: Local<Option<Held>>,
    mut pressed: MessageWriter<Pressed>,
) {
    /// The seconds until a button counts again for the first time, and for all others.
    const PAUSES: [f64; 2] = [0.5, 0.1];
    if let Some((finger, side, knob)) = hands.click().or_else(|| hands.key()) {
        pressed.write(Pressed {
            side,
            knob,
            again: false,
        });
        *held = Some(Held {
            finger,
            side,
            knob,
            rest: PAUSES[0],
        });
    } else if let Some(held) = held.as_mut().filter(|held| hands.holds(held.finger)) {
        held.rest -= time.delta_secs_f64();
        if held.rest <= 0.0 {
            held.rest += PAUSES[1];
            pressed.write(Pressed {
                side: held.side,
                knob: held.knob,
                again: true,
            });
        }
    } else {
        *held = None;
    }
}
// ANCHOR_END: hand

pub(crate) fn plugin(app: &mut App) {
    app.register_required_components::<Screen, Painted>()
        .add_message::<Pressed>()
        .add_systems(Startup, build)
        .add_systems(PreUpdate, feel.after(bevy::input::InputSystems))
        .add_systems(PostUpdate, (show, paint).after(crate::Look));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_key_counts_again_and_again() {
        let mut app = App::new();
        app.init_resource::<Observer>()
            .init_resource::<Displays>()
            .init_resource::<Time<Real>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<Pressed>()
            .add_systems(Update, feel);
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::ShiftRight);
        keys.press(KeyCode::F1);
        // The clock begins with its first update.
        let mut time = app.world_mut().resource_mut::<Time<Real>>();
        time.update();
        let mut seen = Vec::new();
        for _ in 0..7 {
            app.update();
            seen.extend(app.world_mut().resource_mut::<Messages<Pressed>>().drain());
            let mut time = app.world_mut().resource_mut::<Time<Real>>();
            let next = time.last_update().unwrap_or(time.startup());
            time.update_with_instant(next + std::time::Duration::from_millis(125));
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();
        }
        // At once, and then in the frames after 0.5, 0.6 and 0.7 seconds.
        let press = |again| Pressed {
            side: Side::Right,
            knob: Knob::Select,
            again,
        };
        assert_eq!(seen, [press(false), press(true), press(true), press(true)]);
    }
}
