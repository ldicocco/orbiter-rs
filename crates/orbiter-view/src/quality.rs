//! What a picture can do without on a computer with a slow graphics processor.
//!
//! New: the original leaves the shadows to its settings and the edges to the graphics
//! clients.

use bevy::prelude::*;
use orbiter_core::settings::Picture;

use crate::models::Sunlight;

// ANCHOR: quality
/// Which of the expensive parts a picture has.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Quality(pub Picture);

/// Does what the settings say, also in the middle of a flight.
fn follow(
    quality: Res<Quality>,
    mut cameras: Query<&mut Msaa>,
    mut lamps: Query<&mut DirectionalLight, With<Sunlight>>,
) {
    let picture = &quality.0;
    // All cameras draw into the same picture. So all need the same number of samples.
    for mut samples in &mut cameras {
        samples.set_if_neq(if picture.smooth_edges {
            Msaa::Sample4
        } else {
            Msaa::Off
        });
    }
    for mut lamp in &mut lamps {
        if lamp.shadow_maps_enabled != picture.shadows {
            lamp.shadow_maps_enabled = picture.shadows;
        }
    }
}
// ANCHOR_END: quality

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Quality>()
        .add_systems(PostUpdate, follow.before(crate::Look));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_counts_at_once() {
        let mut app = App::new();
        app.add_plugins(plugin);
        let world = app.world_mut();
        let camera = world.spawn(Msaa::default()).id();
        let sun = world.spawn((Sunlight, DirectionalLight::default())).id();
        let mut check = |shadows, smooth_edges| {
            let quality = Quality(Picture {
                shadows,
                smooth_edges,
            });
            app.insert_resource(quality).update();
            let world = app.world();
            let samples = world.get::<Msaa>(camera).expect("a camera").samples();
            let lamp = world.get::<DirectionalLight>(sun).expect("a lamp");
            (lamp.shadow_maps_enabled, samples)
        };
        assert_eq!(check(true, true), (true, 4));
        assert_eq!(check(false, true), (false, 4));
        assert_eq!(check(true, false), (true, 1));
    }
}
