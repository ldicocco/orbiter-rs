//! Ships that come as plugins, as other people could write them. This crate uses only what
//! the others show to everybody.
//!
//! New: in the original every ship with a program is a plugin.

pub mod sail;
pub mod sail_mode;

use bevy::prelude::*;

/// Adds all ships of this crate.
pub fn plugin(app: &mut App) {
    app.add_plugins(sail::plugin);
}
