//! Instrument panels and cockpits in the window, and the pointer as a hand on them.
//!
//! New: in the original, the graphics client draws them.
//!
//! What a panel or a cockpit shows is decided in [`orbiter_sim::panels`]. This module does
//! what both have in common. How a flat panel comes into the window is in `flat`, and how a
//! cockpit comes into the scene in `room`.

pub(crate) mod flat;
pub(crate) mod room;

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use orbiter_core::canvas::Canvas;
use orbiter_core::glam::DVec2;
use orbiter_core::mesh::{Corner, MeshGroup};
use orbiter_core::mfd::SIDE;
use orbiter_core::panel::{Area, Hanging, Placement, Ray};
use orbiter_core::sketch::Sketch;
use orbiter_sim::displays::{Cockpit, Displays, Side};
use orbiter_sim::panels::{
    Chair, Console, Panel, Panels, Room, Sheet, Text, VirtualCockpit,
};
use orbiter_sim::session::{BeginFlight, FlightResources, OfFlight};

use crate::camera::{Observer, PointerIsTaken};
use crate::globes::Pictures;
use crate::models::Drawing;

// ANCHOR: deck
/// What a pilot can choose. C++: `Pane::panelmode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Interior {
    /// Only glass, with two displays in the corners.
    #[default]
    Glass,
    /// The panel with this number.
    Panel(usize),
    /// The cockpit as a room, in the seat with this number.
    Room(usize),
}

/// What is around a pilot who has chosen: not every ship has everything.
#[derive(Clone, Copy, Debug, Default)]
pub enum Around<'a> {
    /// Only glass.
    #[default]
    Glass,
    /// This panel.
    Panel(&'a Panel),
    /// This room, seen from this seat.
    Room(&'a Room, &'a Chair),
}

impl Interior {
    /// What is there of it in a ship with these panels and this cockpit.
    pub fn around<'a>(
        self,
        panels: Option<&'a Panels>,
        cockpit: Option<&'a VirtualCockpit>,
    ) -> Around<'a> {
        let found = match self {
            Self::Glass => None,
            Self::Panel(number) => panels
                .and_then(|Panels(all)| all.get(number))
                .map(Around::Panel),
            Self::Room(seat) => cockpit.and_then(|VirtualCockpit(room)| {
                Some(Around::Room(room, room.chairs.get(seat)?))
            }),
        };
        found.unwrap_or_default()
    }
}

impl<'a> Around<'a> {
    /// The instruments.
    pub fn console(self) -> Option<&'a Console> {
        match self {
            Self::Glass => None,
            Self::Panel(panel) => Some(&panel.console),
            Self::Room(room, _) => Some(&room.console),
        }
    }
}

/// The interior that the pilot has chosen, and where the panel is in the window.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Deck {
    /// The choice.
    pub interior: Interior,
    /// How far a panel is shifted up when it appears, in its own units.
    pub lift: f64,
    placement: Option<(Hanging, Placement)>,
}

impl Deck {
    /// The next interior that a ship has: glass, a panel, a room, and glass again.
    /// C++: `Pane::TogglePanelMode`.
    pub fn next(&mut self, has_panels: bool, has_cockpit: bool) {
        let place = match self.interior {
            Interior::Glass => 0,
            Interior::Panel(_) => 1,
            Interior::Room(_) => 2,
        };
        let all = [
            Some(Interior::Glass),
            has_panels.then_some(Interior::Panel(0)),
            has_cockpit.then_some(Interior::Room(0)),
        ];
        let mut following = all.into_iter().cycle().skip(place + 1).flatten();
        self.interior = following.next().unwrap_or_default();
        self.placement = None;
    }

    /// The place on the panel for a place in the window.
    fn on_panel(&self, place: Vec2) -> Option<DVec2> {
        let (_, placement) = self.placement?;
        Some(placement.on_panel(place.as_dvec2()))
    }
}
// ANCHOR_END: deck

/// What is around the pilots of ships.
#[derive(SystemParam)]
pub struct Interiors<'w, 's> {
    deck: Res<'w, Deck>,
    ships: Query<'w, 's, (Option<&'static Panels>, Option<&'static VirtualCockpit>)>,
}

impl Interiors<'_, '_> {
    /// What the pilot of a ship sees around.
    pub fn around(&self, ship: Entity) -> Around<'_> {
        let ship = self.ships.get(ship);
        ship.map_or(Around::Glass, |(panels, cockpit)| {
            self.deck.interior.around(panels, cockpit)
        })
    }
}

/// Everything that decides what is in the window.
#[derive(SystemParam)]
struct InWindow<'w, 's> {
    interiors: Interiors<'w, 's>,
    observer: Res<'w, Observer>,
}

impl InWindow<'_, '_> {
    fn around(&self) -> Around<'_> {
        let ship = self.observer.cockpit();
        ship.map_or(Around::Glass, |ship| self.interiors.around(ship))
    }

    /// The ship, the choice, and the instruments.
    fn get(&self) -> Option<(Entity, Interior, &Console)> {
        let ship = self.observer.cockpit()?;
        let console = self.interiors.around(ship).console()?;
        Some((ship, self.interiors.deck.interior, console))
    }
}

// ANCHOR: board
/// A console in the window: the ship and the interior.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(OfFlight)]
struct Board {
    ship: Entity,
    interior: Interior,
}

impl Board {
    /// The room is the same from every seat.
    fn new(ship: Entity, interior: Interior) -> Self {
        let interior = match interior {
            Interior::Room(_) => Interior::Room(0),
            other => other,
        };
        Self { ship, interior }
    }

    fn around(self, world: &World) -> Around<'_> {
        self.interior
            .around(world.get(self.ship), world.get(self.ship))
    }
}

/// The mesh and the pictures of a board, on their way from the disk.
#[derive(Component)]
struct Reading(Task<Drawing>);

/// Makes a mesh for the graphics card from corners and triangles.
type Make = fn(&[Corner], &[[u16; 3]]) -> Mesh;

/// A group whose corners move.
#[derive(Component)]
struct Moving {
    group: usize,
    shape: Shape,
    /// The corners as they are at the moment.
    now: Vec<Corner>,
    mesh: Handle<Mesh>,
}

impl Moving {
    fn new(group: usize, shape: Shape, mesh: Handle<Mesh>) -> Self {
        Self {
            group,
            shape,
            now: Vec::new(),
            mesh,
        }
    }
}

/// The corners of a group as they are in the file, with space for those that are added.
struct Shape {
    corners: Vec<Corner>,
    triangles: Vec<[u16; 3]>,
    make: Make,
}

impl Shape {
    fn new(group: MeshGroup, added: usize, make: Make) -> Self {
        let MeshGroup {
            mut corners,
            mut triangles,
            ..
        } = group;
        triangles.extend(squares(corners.len(), added));
        corners.resize(corners.len() + added, Corner::default());
        Self {
            corners,
            triangles,
            make,
        }
    }

    fn mesh(&self, corners: &[Corner]) -> Mesh {
        (self.make)(corners, &self.triangles)
    }
}

/// Something on which a sketch is painted.
#[derive(Component)]
struct Slate {
    source: Source,
    area: Area,
    paint: Paint,
    painted: Option<(Option<Sketch>, UVec2)>,
}

/// Where the sketch comes from.
#[derive(Clone, Copy)]
enum Source {
    Display(Side),
    /// A text, and its width and height in the units of the drawing.
    Sheet(Text, DVec2),
}

/// The material that shows it.
#[derive(Clone)]
enum Paint {
    Flat(Handle<ColorMaterial>),
    Solid(Handle<StandardMaterial>),
}

impl Slate {
    fn new(source: Source, area: Area, paint: Paint) -> Self {
        Self {
            source,
            area,
            paint,
            painted: None,
        }
    }

    /// A display on a group that shows one whole picture.
    fn display(side: Side, corners: &[Corner], paint: Paint) -> Self {
        let area = Area::on_picture(corners, [0.0, 0.0, 1.0, 1.0]);
        let area = area.unwrap_or(Area::flat([0.0; 4]));
        Self::new(Source::Display(side), area, paint)
    }

    fn sheet(sheet: &Sheet, area: Area, paint: Paint) -> Self {
        Self::new(Source::Sheet(sheet.text, sheet.size), area, paint)
    }
}

/// Puts the right board into the window, and takes the old one away.
fn change(
    shown: InWindow,
    boards: Query<(Entity, &Board)>,
    pictures: Option<Res<Pictures>>,
    mut commands: Commands,
) {
    let wanted = shown.get();
    let board = wanted.map(|(ship, interior, _)| Board::new(ship, interior));
    let mut is_there = false;
    for (entity, old) in &boards {
        if Some(*old) == board {
            is_there = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let (Some(board), Some((.., console)), Some(pictures)) = (board, wanted, pictures)
    else {
        return;
    };
    if !is_there {
        let (Pictures(orbiter), form) = (pictures.clone(), console.mesh.clone());
        let read = async move { Drawing::read(&orbiter, form.model(&orbiter)) };
        let task = AsyncComputeTaskPool::get().spawn(read);
        commands.spawn((
            board,
            Reading(task),
            Transform::default(),
            Visibility::default(),
        ));
    }
}
// ANCHOR_END: board

/// The triangles of the squares that are added to a group.
fn squares(first: usize, count: usize) -> impl Iterator<Item = [u16; 3]> {
    let firsts = (first..first + count).step_by(4);
    let firsts = firsts.filter_map(|first| u16::try_from(first).ok());
    firsts.flat_map(|first| [[0, 1, 2], [3, 2, 1]].map(|t| t.map(|n: u16| first + n)))
}

/// A rectangle for a sheet.
fn sheet(area: &Area) -> [Corner; 4] {
    [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].map(|[x, y]| Corner {
        place: area.corner + area.right * x + area.down * y,
        picture: DVec2::new(x, y),
        ..default()
    })
}

/// The parts of the boards, on their way to the graphics card.
#[derive(SystemParam)]
struct Workshop<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    images: ResMut<'w, Assets<Image>>,
    flat: ResMut<'w, Assets<ColorMaterial>>,
    solid: ResMut<'w, Assets<StandardMaterial>>,
}

/// Builds a board as soon as its files have been read.
fn build(
    shown: InWindow,
    mut boards: Query<(Entity, &Board, &mut Reading)>,
    mut workshop: Workshop,
    mut commands: Commands,
) {
    for (entity, board, mut reading) in &mut boards {
        let Some(drawing) = block_on(poll_once(&mut reading.0)) else {
            continue;
        };
        commands.entity(entity).remove::<Reading>();
        let interiors = &shown.interiors;
        match interiors.around(board.ship) {
            Around::Glass => {}
            Around::Panel(panel) => {
                workshop.build_panel(entity, drawing, &panel.console, &mut commands);
            }
            Around::Room(place, _) => {
                workshop.build_room(entity, drawing, place, &mut commands);
            }
        }
    }
}

// ANCHOR: arrange
/// Moves the needles, the switches and the levers.
fn arrange(
    world: &World,
    boards: Query<(&Board, &Children)>,
    parts: Query<&Moving>,
    mut commands: Commands,
) {
    for (board, children) in &boards {
        let Some(console) = board.around(world).console() else {
            continue;
        };
        let cockpit = Cockpit {
            world,
            ship: board.ship,
        };
        let dials = cockpit.dials();
        for &part in children {
            let Ok(moving) = parts.get(part) else {
                continue;
            };
            let mut corners = moving.shape.corners.clone();
            console.arrange(cockpit, &dials, moving.group, &mut corners);
            // Most switches stay where they are.
            if corners == moving.now {
                continue;
            }
            let (mesh, id) = (moving.shape.mesh(&corners), moving.mesh.id());
            commands.queue(move |world: &mut World| {
                if let Some(mut moving) = world.get_mut::<Moving>(part) {
                    moving.now = corners;
                }
                // An error means that the panel has just been taken away.
                let _ = world.resource_mut::<Assets<Mesh>>().insert(id, mesh);
            });
        }
    }
}
// ANCHOR_END: arrange

// ANCHOR: write
/// How many pixels of the window there are for a unit of a board.
#[derive(SystemParam)]
struct Density<'w, 's> {
    deck: Res<'w, Deck>,
    observer: Res<'w, Observer>,
    window: Single<'w, 's, &'static Window>,
}

impl Density<'_, '_> {
    /// On an area of a flat panel, or of a room in which the eyes are in this seat.
    fn on(&self, area: &Area, around: Around) -> f64 {
        let pixels = f64::from(self.window.scale_factor());
        match around {
            Around::Glass => 0.0,
            Around::Panel(_) => {
                let placement = self.deck.placement;
                placement.map_or(0.0, |(_, placement)| placement.scale * pixels)
            }
            Around::Room(_, chair) => {
                let distance = area.corner.distance(chair.eyes);
                let height = 2.0 * self.observer.aperture.half_angle().tan() * distance;
                let density = f64::from(self.window.height()) * pixels / height;
                // Not a new picture for every step of the zoom.
                density.log2().round().exp2()
            }
        }
    }
}

/// Paints the displays and the texts.
fn write(
    world: &World,
    density: Density,
    shown: InWindow,
    boards: Query<(&Board, &Children)>,
    slates: Query<&Slate>,
    mut commands: Commands,
) {
    let around = shown.around();
    for (board, children) in &boards {
        let cockpit = Cockpit {
            world,
            ship: board.ship,
        };
        let dials = cockpit.dials();
        for &part in children {
            let Ok(slate) = slates.get(part) else {
                continue;
            };
            let (sketch, units) = match slate.source {
                Source::Display(side) => {
                    let display = world.resource::<Displays>().at(side);
                    (display.picture().cloned(), DVec2::splat(SIDE))
                }
                Source::Sheet(text, units) => {
                    (Some(cockpit.write(text, &dials)), units)
                }
            };
            let Area { right, down, .. } = slate.area;
            let size = DVec2::new(right.length(), down.length());
            let size = size * density.on(&slate.area, around);
            let size = size.ceil().as_uvec2().max(UVec2::ONE);
            let is_same =
                |(old, was): &(Option<Sketch>, UVec2)| *was == size && *old == sketch;
            if slate.painted.as_ref().is_some_and(is_same) {
                continue;
            }
            let is_glass = matches!(slate.source, Source::Sheet(..));
            let image = sketch.as_ref().map(|sketch| {
                paint(sketch, size, f64::from(size.y) / units.y, is_glass)
            });
            commands.queue(move |world: &mut World| {
                let image =
                    image.map(|image| world.resource_mut::<Assets<Image>>().add(image));
                let Some(mut slate) = world.get_mut::<Slate>(part) else {
                    return;
                };
                slate.painted = Some((sketch, size));
                let paint = slate.paint.clone();
                paint.show(world, image);
            });
        }
    }
}

impl Paint {
    /// Shows an image, or black.
    fn show(self, world: &mut World, image: Option<Handle<Image>>) {
        let color = match image {
            Some(_) => Color::WHITE,
            None => Color::BLACK,
        };
        match self {
            Self::Flat(paint) => {
                let mut materials = world.resource_mut::<Assets<ColorMaterial>>();
                if let Some(mut material) = materials.get_mut(&paint) {
                    material.color = color;
                    material.texture = image;
                }
            }
            Self::Solid(paint) => {
                let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
                if let Some(mut material) = materials.get_mut(&paint) {
                    material.base_color = color;
                    material.base_color_texture = image;
                }
            }
        }
    }
}

/// A sketch as an image, on black or on clear glass.
fn paint(sketch: &Sketch, size: UVec2, scale: f64, is_glass: bool) -> Image {
    let new = if is_glass { Canvas::clear } else { Canvas::new };
    let mut canvas = new(size.into());
    canvas.draw(sketch, scale);
    let pixels = if is_glass {
        canvas.glass()
    } else {
        canvas.bytes().to_vec()
    };
    Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            ..default()
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}
// ANCHOR_END: write

// ANCHOR: touch
/// What the hand does on the panel. The program passes it on to the ship.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    /// It begins to press.
    Begin(Interior, Ray),
    /// It is still there.
    Stay(Ray),
    /// It leaves.
    End,
}

/// The pointer as a finger.
#[derive(SystemParam)]
struct Finger<'w, 's> {
    shown: InWindow<'w, 's>,
    sight: room::Sight<'w, 's>,
    window: Single<'w, 's, &'static Window>,
}

impl Finger<'_, '_> {
    /// Where it points: straight onto a flat panel, or from the eye into the room.
    fn ray(&self) -> Option<Ray> {
        let place = self.window.cursor_position()?;
        match self.shown.around() {
            Around::Glass => None,
            Around::Panel(_) => {
                self.shown.interiors.deck.on_panel(place).map(Ray::onto)
            }
            Around::Room(..) => self.sight.ray(self.shown.observer.cockpit()?, place),
        }
    }

    /// Whether there is something for the hand. A flat panel hides the scene behind it. In
    /// a room, only the switches are taken, and the mouse can still turn the head.
    fn finds_something(&self) -> bool {
        let ray = self.ray();
        ray.is_some_and(|ray| match self.shown.around() {
            Around::Glass => false,
            Around::Panel(panel) => {
                let place = ray.from.truncate();
                place.cmpge(DVec2::ZERO).all() && place.cmplt(panel.size).all()
            }
            Around::Room(room, _) => room.console.reaches(ray),
        })
    }
}

/// Turns the pointer into a hand. The left button of the mouse presses.
fn feel(
    finger: Finger,
    mouse: Res<ButtonInput<MouseButton>>,
    taken: Res<PointerIsTaken>,
    mut is_down: Local<bool>,
    mut touches: MessageWriter<Touch>,
) {
    let interior = finger.shown.get().map(|(_, interior, _)| interior);
    let ray = finger.ray();
    let begins = mouse.just_pressed(MouseButton::Left) && !taken.by_window;
    match (interior, ray) {
        (Some(interior), Some(ray)) if begins => {
            touches.write(Touch::Begin(interior, ray));
            *is_down = true;
        }
        (Some(_), ray) if *is_down && mouse.pressed(MouseButton::Left) => {
            touches.write_batch(ray.map(Touch::Stay));
        }
        _ if *is_down => {
            touches.write(Touch::End);
            *is_down = false;
        }
        _ => {}
    }
}

/// Whether the pointer is over something that belongs to the hand. There, the left button
/// does not turn the head, also while it is held and leaves the place.
fn cover(
    finger: Finger,
    mouse: Res<ButtonInput<MouseButton>>,
    mut taken: ResMut<PointerIsTaken>,
) {
    if mouse.get_pressed().next().is_some() && !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let is_over = finger.finds_something();
    if taken.by_panel != is_over {
        taken.by_panel = is_over;
    }
}
// ANCHOR_END: touch

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<Deck>()
        .add_message::<Touch>()
        .add_systems(BeginFlight, flat::spawn_camera)
        .add_systems(
            PreUpdate,
            (cover, feel).chain().after(bevy::input::InputSystems),
        )
        .add_systems(Update, (flat::hang, room::change_seat))
        .add_systems(
            PostUpdate,
            (
                (flat::switch_camera, flat::put_behind, change, build).chain(),
                (
                    (flat::place, flat::highlight),
                    room::place,
                    room::lighten,
                    room::seat,
                    room::fit_shadows,
                ),
                (arrange, write).chain(),
            )
                .chain()
                .after(crate::Look)
                .before(TransformSystems::Propagate),
        );
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use bevy::light::CascadeShadowConfig;
    use orbiter_sim::panels::cockpit;

    use super::*;
    use crate::models::{Sunlight, shadows};

    #[test]
    fn a_ship_without_panels_stays_in_a_cockpit_of_glass() {
        let mut deck = Deck::default();
        let choices = [(true, true), (true, true), (true, true), (false, true)];
        let interiors = choices.map(|(has_panels, has_cockpit)| {
            deck.next(has_panels, has_cockpit);
            deck.interior
        });
        use Interior::{Glass, Panel, Room};
        assert_eq!(interiors, [Panel(0), Room(0), Glass, Room(0)]);
        // Another ship may not have what the pilot has chosen.
        assert!(deck.interior.around(None, None).console().is_none());
        deck.next(false, false);
        assert_eq!(deck.interior, Glass);
    }

    /// The second flight begins in a room, too, but with another lamp.
    #[test]
    fn every_lamp_gets_the_shadows_of_a_room() {
        let mut app = App::new();
        app.insert_resource(Deck {
            interior: Interior::Room(0),
            ..Deck::default()
        })
        .init_resource::<Observer>()
        .add_systems(Update, room::fit_shadows);
        let world = app.world_mut();
        let cockpit = VirtualCockpit(Arc::new(cockpit::room(false)));
        let ship = world.spawn(cockpit).id();
        world.resource_mut::<Observer>().sit_down(ship);
        let fine = format!("{:?}", shadows(true));
        for _ in 0..2 {
            let lamp = app.world_mut().spawn((Sunlight, shadows(false))).id();
            app.update();
            let now = app.world().get::<CascadeShadowConfig>(lamp);
            assert_eq!(format!("{:?}", now.expect("a lamp")), fine);
            app.world_mut().despawn(lamp);
            app.update();
        }
    }

    #[test]
    fn a_square_has_two_triangles() {
        let triangles: Vec<_> = squares(8, 8).collect();
        assert_eq!(
            triangles,
            [[8, 9, 10], [11, 10, 9], [12, 13, 14], [15, 14, 13]]
        );
    }

    #[test]
    fn the_pointer_finds_its_place_on_the_panel() {
        let hanging = Hanging {
            size: DVec2::new(1280.0, 572.0),
            edge: orbiter_core::panel::Edge::Bottom(190.0),
            window: DVec2::new(1600.0, 900.0),
        };
        let deck = Deck {
            placement: Some((hanging, hanging.first())),
            ..Deck::default()
        };
        // The upper left corner of the panel, and the lower left one of the window.
        assert_eq!(deck.on_panel(Vec2::new(0.0, 422.5)), Some(DVec2::ZERO));
        let corner = deck.on_panel(Vec2::new(0.0, 900.0));
        assert_eq!(corner, Some(DVec2::new(0.0, 382.0)));
        assert_eq!(Deck::default().on_panel(Vec2::ZERO), None);
    }
}
