//! A flat panel in front of the scene, with a camera of its own.
//!
//! New: in the original, the graphics client draws the panels.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{CameraOutputMode, ClearColorConfig, RenderTarget};
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::BlendState;
use bevy::sprite_render::AlphaMode2d;
use orbiter_core::glam::DVec2;
use orbiter_core::mesh::Corner;
use orbiter_core::panel::{Hanging, Zoom};
use orbiter_sim::panels::{Console, Highlight, Panel, Panels};
use orbiter_sim::session::OfFlight;

use super::{
    Around, Board, Deck, InWindow, Interior, Moving, Paint, Shape, Slate, Workshop,
    sheet,
};
use crate::camera::Observer;
use crate::input::{Action, Controls};
use crate::models::{Drawing, Texture};

// ANCHOR: hang
/// The keys and the wheel, as far as they move a panel.
#[derive(SystemParam)]
pub(super) struct Pulls<'w, 's> {
    controls: Controls<'w>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    wheel: Res<'w, AccumulatedMouseScroll>,
    time: Res<'w, Time<Real>>,
    window: Single<'w, 's, &'static Window>,
}

impl Pulls<'_, '_> {
    /// How far the panel moves in this frame. The key for the left moves the view to the
    /// left, and so the panel to the right.
    fn way(&self) -> DVec2 {
        use Action::{ShiftDown, ShiftLeft, ShiftRight, ShiftUp};
        /// In points per second. C++: `CfgLogicPrm.PanelScrollSpeed`.
        const PACE: f64 = 300.0;
        let right = -self.controls.balance([ShiftLeft, ShiftRight]);
        let down = self.controls.balance([ShiftDown, ShiftUp]);
        DVec2::new(right, down) * PACE * self.time.delta_secs_f64()
    }

    /// How much larger the panel becomes, around the pointer.
    // DIVERGES: in the original the panel glides from one of two sizes to the other.
    fn zoom(&self) -> Zoom {
        let ctrl = [KeyCode::ControlLeft, KeyCode::ControlRight];
        let notches = match self.wheel.unit {
            _ if !self.keys.any_pressed(ctrl) => 0.0,
            MouseScrollUnit::Line => self.wheel.delta.y,
            MouseScrollUnit::Pixel => self.wheel.delta.y / 40.0,
        };
        let pointer = self.window.cursor_position();
        Zoom {
            factor: (0.1 * f64::from(notches)).exp(),
            around: pointer.unwrap_or_default().as_dvec2(),
        }
    }

    /// The panel beside this one, if somebody asks for it.
    fn neighbor(&self, panel: &Panel) -> Option<usize> {
        use Action::{PanelAbove, PanelBelow, PanelToLeft, PanelToRight};
        let keys = [PanelToLeft, PanelToRight, PanelAbove, PanelBelow];
        let mut pairs = keys.into_iter().zip(panel.neighbors);
        pairs.find_map(|(key, panel)| panel.filter(|_| self.controls.asks_for(key)))
    }
}

/// Hangs the panel into the window, and moves it.
pub(super) fn hang(
    pulls: Pulls,
    observer: Res<Observer>,
    panels: Query<&Panels>,
    mut deck: ResMut<Deck>,
) {
    let panels = observer.cockpit().and_then(|ship| panels.get(ship).ok());
    let Around::Panel(panel) = deck.interior.around(panels, None) else {
        return;
    };
    if let Some(number) = pulls.neighbor(panel) {
        deck.interior = Interior::Panel(number);
        deck.placement = None;
        return;
    }
    let hanging = Hanging {
        size: panel.size,
        edge: panel.edge,
        window: pulls.window.size().as_dvec2(),
    };
    let now = match deck.placement {
        Some((old, placement)) if old == hanging => placement,
        _ => {
            let first = hanging.first();
            let up = DVec2::new(0.0, -deck.lift * first.scale);
            hanging.moved(first, up, Zoom::default())
        }
    };
    let placement = hanging.moved(now, pulls.way(), pulls.zoom());
    let new = Deck {
        placement: Some((hanging, placement)),
        ..*deck
    };
    deck.set_if_neq(new);
}
// ANCHOR_END: hang

// ANCHOR: camera
/// The flat camera in front of the scene, and everything that it sees.
#[derive(Component)]
#[require(OfFlight)]
pub(super) struct FlatCamera;

/// The scene and its lines are on layer 0.
const LAYER: RenderLayers = RenderLayers::layer(1);

pub(super) fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        FlatCamera,
        Camera2d,
        Camera {
            order: 1,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            // What this camera leaves transparent shows the picture of the other one.
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            ..default()
        },
        LAYER,
    ));
}

/// The flat camera works only while there is a panel. The texts and buttons of the program
/// belong to the camera that draws last, or the panel would hide them.
pub(super) fn switch_camera(
    shown: InWindow,
    scene: Single<(Entity, &RenderTarget), With<Camera3d>>,
    flat: Single<(Entity, &mut Camera), With<FlatCamera>>,
    mut commands: Commands,
) {
    let is_shown = matches!(shown.around(), Around::Panel(_));
    let (scene, target) = *scene;
    let (flat, mut camera) = flat.into_inner();
    if camera.is_active == is_shown {
        return;
    }
    camera.is_active = is_shown;
    let [first, last] = if is_shown {
        [scene, flat]
    } else {
        [flat, scene]
    };
    commands.entity(first).remove::<IsDefaultUiCamera>();
    commands.entity(last).insert(IsDefaultUiCamera);
    commands.entity(flat).insert(target.clone());
}
// ANCHOR_END: camera

// ANCHOR: behind
/// A text that belongs to the scene, such as the name of a town. It belongs to the camera of
/// the scene, and so a panel hides it.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(crate) struct BehindPanels;

pub(super) fn put_behind(
    scene: Single<Entity, With<Camera3d>>,
    texts: Query<Entity, (With<BehindPanels>, Without<UiTargetCamera>)>,
    mut commands: Commands,
) {
    for text in &texts {
        commands.entity(text).insert(UiTargetCamera(*scene));
    }
}
// ANCHOR_END: behind

// ANCHOR: flat
/// Corners and triangles for the flat camera: its y points up, and that of a panel down.
fn flat(corners: &[Corner], triangles: &[[u16; 3]]) -> Mesh {
    let places = corners.iter().map(|corner| {
        let place = corner.place.as_vec3();
        [place.x, -place.y, 0.0]
    });
    let picture = corners.iter().map(|corner| corner.picture.as_vec2());
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places.collect::<Vec<_>>())
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, picture.collect::<Vec<_>>())
    .with_inserted_indices(Indices::U16(triangles.as_flattened().to_vec()))
}
// ANCHOR_END: flat

// ANCHOR: build
impl Workshop<'_> {
    /// Paint for a part of a panel.
    fn flat_paint(
        &mut self,
        texture: Option<Handle<Image>>,
        color: Color,
    ) -> Handle<ColorMaterial> {
        self.flat.add(ColorMaterial {
            color,
            alpha_mode: AlphaMode2d::Blend,
            texture,
            ..default()
        })
    }

    /// Builds a panel as soon as its files have been read.
    pub(super) fn build_panel(
        &mut self,
        board: Entity,
        drawing: Drawing,
        console: &Console,
        commands: &mut Commands,
    ) {
        let Drawing { model, pictures } = drawing;
        let textures: Vec<_> = pictures
            .iter()
            .map(|picture| {
                Some(Texture::new(picture.as_ref()?, &mut self.images).image)
            })
            .collect();
        let sheets = console
            .sheets
            .iter()
            .filter_map(|text| Some((text, text.spot.area(&model.groups)?)));
        for (text, area) in sheets {
            let corners = sheet(&area);
            let paint = self.flat_paint(None, Color::NONE);
            commands.spawn((
                ChildOf(board),
                LAYER,
                Transform::from_xyz(0.0, 0.0, 1.0),
                Mesh2d(self.meshes.add(flat(&corners, &[[0, 1, 2], [3, 2, 1]]))),
                MeshMaterial2d(paint.clone()),
                Slate::sheet(text, area, Paint::Flat(paint)),
            ));
        }
        let moving = console.moving();
        let groups = model.groups.into_iter().enumerate();
        for (number, group) in groups.filter(|(n, _)| !console.hidden.contains(n)) {
            // What comes later in the file is in front.
            let place = Transform::from_xyz(0.0, 0.0, 0.01 * number as f32);
            let texture = group.texture.and_then(|index| textures.get(index)?.clone());
            let screen = console.screen(number);
            let paint = match screen {
                Some(_) => self.flat_paint(None, Color::BLACK),
                None => self.flat_paint(texture, Color::WHITE),
            };
            let added = moving.get(&number).copied();
            let shape = Shape::new(group, added.unwrap_or_default(), flat);
            let mesh = self.meshes.add(shape.mesh(&shape.corners));
            let mut part = commands.spawn((
                ChildOf(board),
                LAYER,
                place,
                Mesh2d(mesh.clone()),
                MeshMaterial2d(paint.clone()),
            ));
            if let Some(side) = screen {
                part.insert(Slate::display(side, &shape.corners, Paint::Flat(paint)));
            }
            if added.is_some() {
                part.insert(Moving::new(number, shape, mesh));
            }
        }
    }
}
// ANCHOR_END: build

/// Moves the board to its place. The flat camera has its zero in the middle of the window.
pub(super) fn place(deck: Res<Deck>, mut boards: Query<(&Board, &mut Transform)>) {
    let Some((hanging, placement)) = deck.placement else {
        return;
    };
    let corner = (placement.origin - 0.5 * hanging.window).as_vec2();
    let place = Transform::from_xyz(corner.x, -corner.y, 0.0)
        .with_scale(Vec2::splat(placement.scale as f32).extend(1.0));
    for (board, mut transform) in &mut boards {
        if let Interior::Panel(_) = board.interior {
            transform.set_if_neq(place);
        }
    }
}

// ANCHOR: highlight
/// The place on the panel that blinks, and its corners.
#[derive(Component)]
pub(super) struct Blinking([DVec2; 4]);

/// Lets a place on the panel blink: it is there for 0.7 seconds of every second.
/// C++: `Panel2D::Render`.
pub(super) fn highlight(
    wanted: Res<Highlight>,
    boards: Query<(Entity, &Board)>,
    mut old: Query<(Entity, &Blinking, &ChildOf, &mut Visibility)>,
    time: Res<Time<Real>>,
    (mut meshes, mut paints): (ResMut<Assets<Mesh>>, ResMut<Assets<ColorMaterial>>),
    mut commands: Commands,
) {
    let mut panels = boards.iter();
    let panel = panels.find(|(_, board)| matches!(board.interior, Interior::Panel(_)));
    let mut wanted = panel
        .zip(wanted.0)
        .map(|((board, _), corners)| (board, corners));
    for (entity, Blinking(corners), parent, mut visibility) in &mut old {
        if wanted
            .take_if(|it| *it == (parent.parent(), *corners))
            .is_none()
        {
            commands.entity(entity).despawn();
        }
        let is_on = time.elapsed_secs_f64().fract() < 0.7;
        visibility.set_if_neq(if is_on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if let Some((board, corners)) = wanted {
        let shape = corners.map(|corner| Corner {
            place: corner.extend(0.0),
            ..default()
        });
        commands.spawn((
            ChildOf(board),
            Blinking(corners),
            LAYER,
            // In front of all groups of the panel and of its texts.
            Transform::from_xyz(0.0, 0.0, 5.0),
            Mesh2d(meshes.add(flat(&shape, &[[0, 1, 2], [3, 2, 1]]))),
            // The color of `transp.dds`, which the original loads for it.
            MeshMaterial2d(paints.add(Color::srgba(1.0, 0.5, 0.0, 0.5))),
        ));
    }
}
// ANCHOR_END: highlight
