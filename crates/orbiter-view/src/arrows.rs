//! Arrows for the forces on a ship and for the axes of a body, for people who want to
//! understand what they see.
//!
//! New: in the original the graphics client draws them.

use bevy::prelude::*;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_sim::celestials::{Radius, Rotation};
use orbiter_sim::forces::Forces;
use orbiter_sim::turning::Attitude;
use orbiter_sim::vessels::Hull;
use orbiter_sim::{Clock, State};

use crate::camera::Observer;
use crate::lines::Shown;
use crate::{Eye, frame};

/// Lines that the ship itself does not hide.
#[derive(Default, Reflect, GizmoConfigGroup)]
struct InFront;

// ANCHOR: arrows
/// The forces with their names and colors, in the order of the legend.
pub fn legend(forces: &Forces) -> [(&'static str, DVec3, Srgba); 5] {
    [
        ("weight", forces.weight, Srgba::rgb(1.0, 0.85, 0.2)),
        ("thrust", forces.thrust, Srgba::rgb(0.4, 0.6, 1.0)),
        ("lift", forces.lift, Srgba::rgb(0.4, 0.95, 0.45)),
        ("drag", forces.drag, Srgba::rgb(1.0, 0.4, 0.35)),
        ("sum", forces.sum(), Srgba::rgb(0.95, 0.95, 0.95)),
    ]
}

/// How long the arrows are, in meters per newton: the longest one is twice as long as the
/// ship is wide, and all others have the right proportion to it.
fn scale(forces: &Forces, size: f64) -> f64 {
    let lengths = legend(forces).map(|(_, force, _)| force.length());
    let longest = lengths.into_iter().fold(0.0, f64::max);
    if longest > 0.0 {
        2.0 * size / longest
    } else {
        0.0
    }
}

/// Draws the forces on the ship at which the camera looks.
fn draw_forces(world: &World, mut lines: Gizmos<InFront>) {
    let (eye, observer) = (world.resource::<Eye>(), world.resource::<Observer>());
    let ship = observer.target().filter(|_| observer.cockpit().is_none());
    let ship = ship.and_then(|ship| world.get_entity(ship).ok());
    let parts = ship.and_then(|ship| {
        let parts = ship.get_components::<(&State, &Attitude, &Hull)>().ok()?;
        Some((parts, Forces::on(world, ship.id())?))
    });
    let Some(((state, Attitude(turning), hull), forces)) = parts else {
        return;
    };
    let scale = scale(&forces, hull.size);
    let start = frame::relative(state.position, eye.0);
    for (_, force, color) in legend(&forces) {
        let way = frame::direction(turning.attitude * force * scale);
        // An arrow without length has no direction for its head.
        if way.length() > 0.02 * hull.size as f32 {
            lines.arrow(start, start + way, color);
        }
    }
}
// ANCHOR_END: arrows

/// Draws the axes of what the camera looks at: x red, y green, z blue.
fn draw_axes(
    clock: Res<Clock>,
    eye: Res<Eye>,
    observer: Res<Observer>,
    ships: Query<(&State, &Attitude, &Hull)>,
    bodies: Query<(&State, &Rotation, &Radius)>,
    mut lines: Gizmos<InFront>,
) {
    let Some(target) = observer.target().filter(|_| observer.cockpit().is_none())
    else {
        return;
    };
    let ship = ships.get(target).ok();
    let ship = ship.map(|(state, turning, hull)| {
        (state.position, turning.0.attitude, 1.5 * hull.size)
    });
    let body = || -> Option<(DVec3, DQuat, f64)> {
        let (state, rotation, radius) = bodies.get(target).ok()?;
        let attitude = rotation.0.attitude_at(clock.date());
        Some((state.position, attitude, 1.5 * radius.0))
    };
    let Some((position, attitude, length)) = ship.or_else(body) else {
        return;
    };
    let start = frame::relative(position, eye.0);
    let axes = [
        (DVec3::X, Srgba::rgb(1.0, 0.35, 0.3)),
        (DVec3::Y, Srgba::rgb(0.4, 0.95, 0.4)),
        (DVec3::Z, Srgba::rgb(0.45, 0.6, 1.0)),
    ];
    for (axis, color) in axes {
        let way = frame::direction(attitude * axis * length);
        lines.arrow(start, start + way, color);
    }
}

fn configure(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<InFront>();
    config.line.width = 2.5;
    // Most forces act in the middle of the ship, where nobody would see them.
    config.depth_bias = -1.0;
}

pub(crate) fn plugin(app: &mut App) {
    app.init_gizmo_group::<InFront>()
        .add_systems(Startup, configure)
        .add_systems(
            PostUpdate,
            (
                draw_forces.run_if(|shown: Res<Shown>| shown.forces),
                draw_axes.run_if(|shown: Res<Shown>| shown.axes),
            )
                .run_if(resource_exists::<Observer>)
                .in_set(crate::Place),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_arrow_is_twice_as_long_as_the_ship() {
        let forces = Forces {
            weight: DVec3::Y * -1e5,
            thrust: DVec3::Z * 3e5,
            ..default()
        };
        // The sum of both is longer than each of them.
        let longest = forces.sum().length();
        assert!((scale(&forces, 10.0) * longest - 20.0).abs() < 1e-9);
        assert_eq!(scale(&Forces::default(), 10.0), 0.0);
    }
}
