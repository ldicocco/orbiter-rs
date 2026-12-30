//! The program `orbiter`: the simulator with the ships of `orbiter-extras`.
//!
//! New: this part starts everything. The rest of `Orbiter.cpp` is in `lib.rs`.

use bevy::prelude::*;
use orbiter_app::Simulator;

// ANCHOR: main
fn main() -> AppExit {
    Simulator::default().with(orbiter_extras::plugin).run()
}
// ANCHOR_END: main
