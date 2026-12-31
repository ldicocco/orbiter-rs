//! The head-up display over the scene, while the camera is in the cockpit.
//!
//! Port of: Src/Orbiter/Pane.cpp, Src/Vessel/Atlantis/Atlantis/Atlantis.cpp
//! Not ported: the brightness of the display; displays that a module draws itself
//!
//! What it shows is decided in `orbiter_core::hud`.

use std::f64::consts::PI;

use bevy::prelude::*;
use orbiter_core::camera::{View, Viewfinder};
use orbiter_core::frames::Frame;
use orbiter_core::glam::DVec3;
use orbiter_core::hud::{Glass, Mode, OverGround, Target, docking, orbit, surface};
use orbiter_core::sketch::{Ink, Sketch};
use orbiter_core::vessel::Device;
use orbiter_sim::air::Nearby;
use orbiter_sim::animations::{AnimationStates, Switches};
use orbiter_sim::celestials::Rotation;
use orbiter_sim::displays::{Cockpit, Displays};
use orbiter_sim::docking::Guide;
use orbiter_sim::hud::HeadUp;
use orbiter_sim::pilot::SmallThrusters;
use orbiter_sim::stack::Shuttle;
use orbiter_sim::turning::Attitude;
use orbiter_sim::{Clock, State};

use crate::camera::Observer;
use crate::frame;
use crate::labels::{Finder, look_through};
use crate::panels::room::Pane;
use crate::panels::{Around, Interiors};

// ANCHOR: show
/// Shows the display to a pilot in the cockpit: in the whole window, or in a virtual
/// cockpit only on its glass.
fn show(
    display: Res<HeadUp>,
    observer: Res<Observer>,
    finder: Res<Finder>,
    interiors: Interiors,
    world: &World,
    mut lines: Gizmos<OnGlass>,
    mut lines_in_room: Gizmos<OnPane>,
) {
    let Some(ship) = observer.cockpit().filter(|_| display.is_on) else {
        return;
    };
    let cockpit = Cockpit { world, ship };
    if let Around::Room(room, chair) = interiors.around(ship) {
        let Some((Attitude(turning), State { position, .. })) =
            world.get(ship).zip(world.get(ship))
        else {
            return;
        };
        let view = View {
            position: finder.0.view.position - *position,
            ..finder.0.view
        };
        let front = room.chairs.first().unwrap_or(chair);
        let pane = Pane::new([front, chair], &view, turning.attitude, *position);
        let Some(pane) = pane else { return };
        if let Some(sketch) = sketch(*display, cockpit, pane.finder) {
            draw_on_pane(&sketch, &pane, &mut lines_in_room);
        }
    } else if let Some(sketch) = sketch(*display, cockpit, finder.0) {
        draw(&sketch, &finder, &mut lines);
    }
}

/// What the display shows at this moment.
fn sketch(display: HeadUp, cockpit: Cockpit, finder: Viewfinder) -> Option<Sketch> {
    let Cockpit { world, ship } = cockpit;
    let Attitude(turning) = world.get(ship)?;
    let glass = Glass {
        finder,
        nose: turning.attitude * DVec3::Z,
        ink: display.ink(),
    };
    let center = display.reference.or(cockpit.center(ship))?;
    let motion = cockpit.motion(ship, center)?;
    let name = cockpit.name(center);
    let mut sketch = match display.mode {
        Mode::Orbit => orbit(&glass, motion, name),
        Mode::Surface => {
            let Rotation(spin) = world.get(center)?;
            let date = cockpit.clock().date();
            let radius = cockpit.radius(center)?;
            let view = OverGround::new(motion, spin, radius, date);
            let nearby = world.get(ship).and_then(|Nearby(around)| around.as_ref());
            let is_here = cockpit.center(ship) == Some(center);
            let view = match nearby.filter(|_| is_here) {
                Some(around) => view.near(around),
                None => view,
            };
            let base = world.resource::<Displays>().destination(world);
            let base = base.filter(|base| is_here && base.body == center);
            let fix = base.and_then(|base| cockpit.fix(base.base.place(radius)));
            let base = fix.map(|fix| fix.bearing);
            surface(&glass, OverGround { base, ..view }, name)
        }
        Mode::Docking => show_way(&glass, cockpit, display.guide),
    };
    if shows_wheels(cockpit) {
        glass.wheels(&mut sketch);
    }
    let shuttle = world.get::<Shuttle>(ship);
    if shuttle.is_some_and(|shuttle| !shuttle.stage.has_tank()) {
        /// How far down the engines for the orbit push.
        const DOWN: f64 = 15.0 * PI / 180.0;
        let way = DVec3::new(0.0, -DOWN.sin(), DOWN.cos());
        glass.engines(&mut sketch, turning.attitude * way);
        // DIVERGES: the original shows this only in the virtual cockpit.
        match world.get(ship) {
            Some(SmallThrusters::Turn) => glass.note(&mut sketch, "RCS ROT"),
            Some(SmallThrusters::Move) => glass.note(&mut sketch, "RCS LIN"),
            Some(SmallThrusters::Off) | None => {}
        }
    }
    Some(sketch)
}

/// Whether the wheels are down. While they move, the answer changes twice in a second.
fn shows_wheels(Cockpit { world, ship }: Cockpit) -> bool {
    let switches = world.get::<Switches>(ship).map(|Switches(all)| all.iter());
    let gear = switches
        .and_then(|mut all| all.find(|switch| switch.device == Device::Gear))
        .and_then(|gear| world.get::<AnimationStates>(ship)?.0.get(gear.animation));
    let now = world.resource::<Clock>().now();
    gear.is_some_and(|gear| match gear.state {
        0.0 => false,
        1.0 => true,
        _ => now.fract() < 0.5,
    })
}
// ANCHOR_END: show

// ANCHOR: way
/// Shows the way to the port to which the guide leads.
fn show_way(glass: &Glass, cockpit: Cockpit, guide: Guide) -> Sketch {
    let ship = cockpit.ship;
    let goal = guide.goal(cockpit, cockpit.ports(ship).next());
    let target = goal.as_ref().and_then(|goal| {
        let motion = cockpit.motion(ship, goal.ship)?;
        // The gates are so close that it matters where the pilot sits.
        let eye = glass.finder.view.position - cockpit.place(ship)?;
        let port = goal.port.and_then(|port| cockpit.port_from_here(port));
        Some(Target {
            name: cockpit.name(goal.ship),
            signal: &goal.name,
            way: -motion.position,
            velocity: motion.velocity,
            port: port.map(|port| Frame {
                origin: port.origin - eye,
                ..port
            }),
        })
    });
    docking(glass, guide.receiver(cockpit), target)
}
// ANCHOR_END: way

// ANCHOR: draw
/// Lines in front of everything else in the scene.
#[derive(Default, Reflect, GizmoConfigGroup)]
struct OnGlass;

/// Draws a sketch on a sheet of glass in front of the camera.
fn draw(sketch: &Sketch, finder: &Finder, lines: &mut Gizmos<OnGlass>) {
    /// The distance of the glass, in meters. What is nearer does not hide the lines:
    /// see `depth_bias` below.
    const DISTANCE: f64 = 2.0;
    for (Ink([red, green, blue]), stroke) in sketch.strokes() {
        let points = stroke.into_iter().map(|point| {
            let seen = finder.0.through(point.into());
            frame::direction(seen * DISTANCE)
        });
        lines.linestrip(points, Color::srgb_u8(red, green, blue));
    }
}

/// The lines have the same width on every screen.
fn choose_width(window: Single<&Window>, mut store: ResMut<GizmoConfigStore>) {
    /// The width in points. A screen may have several pixels for each of them.
    const WIDTH: f32 = 1.2;
    let (config, _) = store.config_mut::<OnGlass>();
    config.line.width = WIDTH * window.scale_factor();
    // In front of everything.
    config.depth_bias = -1.0;
    // These have a place in the room, and what is nearer hides them.
    let (config, _) = store.config_mut::<OnPane>();
    config.line.width = WIDTH * window.scale_factor();
}
// ANCHOR_END: draw

/// Lines on the glass of a virtual cockpit.
#[derive(Default, Reflect, GizmoConfigGroup)]
struct OnPane;

fn draw_on_pane(sketch: &Sketch, pane: &Pane, lines: &mut Gizmos<OnPane>) {
    for (Ink([red, green, blue]), stroke) in sketch.strokes() {
        for line in pane.show(stroke) {
            let points = line.into_iter().map(frame::direction);
            lines.linestrip(points, Color::srgb_u8(red, green, blue));
        }
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.init_gizmo_group::<OnGlass>()
        .init_gizmo_group::<OnPane>()
        .add_systems(Startup, choose_width)
        .add_systems(PostUpdate, show.in_set(crate::Place).after(look_through));
}
