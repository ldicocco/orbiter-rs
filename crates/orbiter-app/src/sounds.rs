//! Sound: what the pilot has chosen, and whether time stands still.
//!
//! Port of: Sound/XRSound/src/XRSoundDLL.cpp

use bevy::prelude::*;
use orbiter_view::sound::{Mixer, SoundPlugin};

use crate::choices::Choices;
use crate::control::Paused;
use crate::pictures::Shoot;

// ANCHOR: mix
/// Tells the mixer what it needs to know. C++: `XRSoundDLL::clbkPause`.
fn mix(
    choices: Res<Choices>,
    paused: Res<Paused>,
    shoot: Res<Shoot>,
    mut mixer: ResMut<Mixer>,
) {
    mixer.set_if_neq(Mixer {
        settings: choices.now.sound.clone(),
        is_paused: paused.0,
        step: shoot.step(),
    });
}
// ANCHOR_END: mix

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins(SoundPlugin).add_systems(
        PostUpdate,
        mix.run_if(resource_exists::<Choices>)
            .before(orbiter_view::Look),
    );
}
