//! Parts V and VI: missions, ships and places.
//!
//! `flight`, `meeting`, `lunar` and `entry` compute the flights; the other modules draw
//! them, one per chapter.

mod climb;
mod docking;
mod drawing;
mod entry;
mod fleet;
mod flight;
mod home;
mod lunar;
mod meeting;
mod moonward;
mod orbits;
mod places;

use crate::Figure;

/// The figures of the chapters.
pub const FIGURES: &[Figure] = &[
    ("ch21-window", climb::window),
    ("ch21-climb", climb::climb),
    ("ch21-profile", climb::profile),
    ("ch21-cut-off", climb::cut_off),
    ("ch21-insertion", climb::insertion),
    ("ch21-timeline", climb::events),
    ("ch22-directions", orbits::directions),
    ("ch22-ladder", orbits::ladder),
    ("ch22-orbit-mfd", orbits::before_the_burn),
    ("ch22-planes", orbits::planes),
    ("ch22-price", orbits::price),
    ("ch22-align-mfd", orbits::align),
    ("ch22-timeline", orbits::events),
    ("ch23-phasing", docking::phasing),
    ("ch23-waiting", docking::waiting),
    ("ch23-sync-mfd", docking::sync),
    ("ch23-arrival", docking::arrival),
    ("ch23-closing", docking::closing),
    ("ch23-view", docking::view),
    ("ch23-docking-mfd", docking::instrument),
    ("ch23-timeline", docking::events),
    ("ch24-transfer", moonward::transfer),
    ("ch24-capture", moonward::capture),
    ("ch24-eight", moonward::eight),
    ("ch24-transfer-mfd", moonward::transfer_mfd),
    ("ch24-touchdown", moonward::touchdown),
    ("ch24-fuel", moonward::fuel),
    ("ch24-timeline", moonward::events),
    ("ch25-geometry", home::geometry),
    ("ch25-track", home::track),
    ("ch25-choice", home::choice),
    ("ch25-profile", home::profile),
    ("ch25-bank", home::bank),
    ("ch25-pattern", home::pattern),
    ("ch25-slope", home::slope),
    ("ch25-hsi", home::hsi),
    ("ch25-lights", home::lights),
    ("ch25-timeline", home::events),
    ("ch26-sizes", fleet::sizes),
    ("ch26-delta-glider", fleet::delta_glider),
    ("ch26-shuttle-a", fleet::shuttle_a),
    ("ch26-small", fleet::small),
    ("ch26-atlantis", fleet::atlantis),
    ("ch26-performance", fleet::performance),
    ("ch26-stations", fleet::stations),
    ("ch26-cargo", fleet::cargo),
    ("ch27-world", places::world),
    ("ch27-california", places::california),
    ("ch27-cape", places::cape),
    ("ch27-brighton", places::brighton),
    ("ch27-planes", places::planes),
    ("ch27-lunar-orbit", places::lunar_orbit),
];
