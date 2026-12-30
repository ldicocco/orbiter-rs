//! A small helicopter that a script flies: the text is in `ships/Quadcopter.lua`.
//!
//! Port of: Src/Vessel/Quadcopter/Quadcopter.cpp, Src/Vessel/Quadcopter/Quadcopter.h

use bevy::prelude::*;
use orbiter_core::config::{Config, Mistake};
use orbiter_sim::modules::{AddShips, LongestStep, Module};

use crate::helm::{self, Source};

// ANCHOR: quadcopter
const NAME: &str = "Quadcopter";

fn source(config: &Config) -> Result<Source, Mistake> {
    let code = include_str!("../ships/Quadcopter.lua");
    Ok(Source::built_in(NAME, code, config))
}

/// Adds the Quadcopter.
pub(crate) fn plugin(app: &mut App) {
    app.add_ship(Module {
        design: Some(|brief| helm::design(&source(brief.config)?, brief)),
        rig: |ship, notes| {
            helm::rig(ship, notes, source)?;
            // It is so light that the rotors turn it over if nobody looks for longer.
            ship.insert(LongestStep(0.02));
            Ok(())
        },
        write: helm::write,
        ..Module::new(NAME)
    });
}
// ANCHOR_END: quadcopter
