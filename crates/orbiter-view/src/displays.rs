//! The multifunction displays in the lower corners of the window, while the camera is
//! in the cockpit, and the hand that presses their buttons.
//!
//! Port of: Src/Orbiter/Defpanel.cpp, Src/Orbiter/Pane.cpp
//! Not ported: larger and smaller displays
//!
//! What they show is decided in [`orbiter_sim::displays`].

use bevy::asset::RenderAssetUsages;
use bevy::diagnostic::FrameCount;
use bevy::ecs::query::QueryData;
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
use orbiter_sim::session::{BeginFlight, OfFlight};

use crate::camera::Observer;
use crate::input::letter;
use crate::pad::{Keyboard, KeysAreTaken};
use crate::panels::{Around, Interiors};

/// The image of a display in the window.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(Hovered, RelativeCursorPosition)]
pub struct Screen(pub Side);

/// The part of the window's height that a display takes.
pub const HEIGHT: f32 = 0.38;

fn build(mut commands: Commands) {
    for side in Side::BOTH {
        let [left, right] = match side {
            Side::Right => [auto(), px(0)],
            Side::Left | Side::Number(_) => [px(0), auto()],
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
        let screen = (Screen(side), node, ImageNode::default(), Visibility::Hidden);
        commands.spawn((screen, OfFlight));
    }
}

/// The displays belong to a cockpit of glass. An instrument panel has its own.
fn show(
    observer: Res<Observer>,
    interiors: Interiors,
    mut screens: Query<&mut Visibility, With<Screen>>,
) {
    let mut inside = observer.cockpit().into_iter();
    let is_inside = inside.any(|ship| matches!(interiors.around(ship), Around::Glass));
    for mut visibility in &mut screens {
        visibility.set_if_neq(if is_inside {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

// ANCHOR: paint
/// Turns a drawing into an image, with as many pixels as the window has at this place.
///
/// This takes milliseconds, and all displays change at the same moment. So each frame
/// paints only one of them: the one that was painted before all others.
fn paint(
    displays: Res<Displays>,
    count: Res<FrameCount>,
    mut screens: Query<Monitor>,
    mut images: ResMut<Assets<Image>>,
) {
    // Most frames bring nothing new, and nobody looks at what is hidden.
    let old = screens.iter_mut().filter_map(|monitor| {
        let mfd = displays.at(monitor.screen.0);
        let sketch = frame(mfd.picture().cloned(), mfd.labels());
        let size = monitor.node.size().as_uvec2();
        let is_seen =
            *monitor.visibility != Visibility::Hidden && size.min_element() > 0;
        let is_old = is_seen && !monitor.painted.is_same(&sketch, size);
        is_old.then_some((monitor, sketch, size))
    });
    let oldest = old.min_by_key(|(monitor, ..)| monitor.painted.frame);
    let Some((mut monitor, sketch, size)) = oldest else {
        return;
    };
    let mut canvas = Canvas::new(size.into());
    canvas.draw(&sketch, f64::from(size.y) / FRAME.y);
    let extent = Extent3d {
        width: size.x,
        height: size.y,
        ..default()
    };
    monitor.image.image = images.add(Image::new(
        extent,
        TextureDimension::D2,
        canvas.bytes().to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    ));
    *monitor.painted = Painted {
        drawing: Some((sketch, size)),
        frame: count.0,
    };
}

/// A display in the window and its image.
#[derive(QueryData)]
#[query_data(mutable)]
struct Monitor {
    screen: &'static Screen,
    node: &'static ComputedNode,
    visibility: &'static Visibility,
    image: &'static mut ImageNode,
    painted: &'static mut Painted,
}

/// What is on an image.
#[derive(Component, Default)]
struct Painted {
    drawing: Option<(Sketch, UVec2)>,
    /// The frame in which it was painted.
    frame: u32,
}

impl Painted {
    fn is_same(&self, sketch: &Sketch, size: UVec2) -> bool {
        let is_it = |(old, was): &(Sketch, UVec2)| *was == size && old == sketch;
        self.drawing.as_ref().is_some_and(is_it)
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
    interiors: Interiors<'w, 's>,
    displays: Res<'w, Displays>,
    screens: Query<'w, 's, (&'static Screen, &'static RelativeCursorPosition)>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    raw: Res<'w, ButtonInput<KeyCode>>,
    taken: Res<'w, KeysAreTaken>,
    keyboard: Res<'w, Keyboard>,
}

impl Hands<'_, '_> {
    /// The keys as they are, because the displays want letters and no numeric pad.
    /// While somebody types in a window, only those that a script presses are left.
    fn keys(&self) -> &ButtonInput<KeyCode> {
        if self.taken.0 {
            &self.keyboard.0
        } else {
            &self.raw
        }
    }

    /// The button on which the mouse has just been clicked.
    fn click(&self) -> Option<(Finger, Side, Knob)> {
        let ship = self.observer.cockpit();
        let around = ship.map(|ship| self.interiors.around(ship));
        let is_click = self.mouse.just_pressed(MouseButton::Left)
            && matches!(around, Some(Around::Glass));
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

    /// The button for the key that has just been pressed. The key `Shift` on the left
    /// side is for the left display.
    fn key(&self) -> Option<(Finger, Side, Knob)> {
        let keys = self.keys();
        let side = if keys.pressed(KeyCode::ShiftLeft) {
            Side::Left
        } else if keys.pressed(KeyCode::ShiftRight) {
            Side::Right
        } else {
            return None;
        };
        keys.get_just_pressed().find_map(|&key| {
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
            Finger::Key(key) => self.keys().pressed(key),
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
        .add_systems(BeginFlight, build)
        .add_systems(PreUpdate, feel.after(crate::pad::Keys))
        .add_systems(PostUpdate, (show, paint).chain().after(crate::Look));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn desk() -> App {
        let mut app = App::new();
        app.init_resource::<Observer>()
            .init_resource::<crate::panels::Deck>()
            .init_resource::<Displays>()
            .init_resource::<Time<Real>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<KeysAreTaken>()
            .init_resource::<Keyboard>()
            .add_message::<Pressed>()
            .add_systems(Update, feel);
        app
    }

    /// A capital letter in a text field is no button of a display.
    #[test]
    fn who_types_presses_no_button() {
        use KeyCode::{F1, ShiftLeft};
        let mut app = desk();
        app.insert_resource(KeysAreTaken(true));
        let count = |app: &mut App| {
            app.update();
            let mut pressed = app.world_mut().resource_mut::<Messages<Pressed>>();
            pressed.drain().count()
        };
        let mut raw = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        for key in [ShiftLeft, F1] {
            raw.press(key);
        }
        assert_eq!(count(&mut app), 0);
        // But a script can do it at any time.
        let Keyboard(keys) = &mut *app.world_mut().resource_mut::<Keyboard>();
        for key in [ShiftLeft, F1] {
            keys.press(key);
        }
        assert_eq!(count(&mut app), 1);
    }

    #[test]
    fn a_held_key_counts_again_and_again() {
        let mut app = desk();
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
