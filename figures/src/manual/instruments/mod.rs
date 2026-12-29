//! Part IV: the HUD and the multifunction displays.

mod air;
pub mod approach;
mod coast;
mod displays;
mod flight;
mod glass;
mod hud;
mod map;
pub mod orbit;
mod planes;
mod radio;
pub mod transfer;

use crate::Figure;

pub const FIGURES: &[Figure] = &[
    ("ch13-symbols", hud::symbols),
    ("ch13-orbit", hud::orbit),
    ("ch13-azimuth", hud::azimuth),
    ("ch13-attitudes", hud::attitudes),
    ("ch13-surface", hud::surface),
    ("ch13-docking", hud::docking),
    ("ch14-parts", displays::parts),
    ("ch14-pages", displays::pages),
    ("ch14-selection", displays::selection),
    ("ch14-menu", displays::menu),
    ("ch14-keyboard", displays::keyboard),
    ("ch15-orbit", orbit::screen),
    ("ch15-graph", orbit::graph),
    ("ch15-ellipse", orbit::ellipse),
    ("ch15-angles", orbit::angles),
    ("ch15-projections", orbit::projections),
    ("ch15-escape", orbit::escape),
    ("ch15-burns", orbit::burns),
    ("ch16-surface", air::surface),
    ("ch16-speeds", air::speeds),
    ("ch16-hsi", air::hsi),
    ("ch16-needle", air::needle),
    ("ch16-map", map::screen),
    ("ch16-parameters", map::parameters),
    ("ch16-ground-track", map::ground_track),
    ("ch17-docking", approach::docking),
    ("ch17-corridor", approach::corridor),
    ("ch17-corrections", approach::corrections),
    ("ch17-vtol", approach::vtol),
    ("ch17-cone", approach::cone),
    ("ch18-align", planes::align),
    ("ch18-planes", planes::two_planes),
    ("ch18-launch", planes::launch),
    ("ch18-sync", planes::sync),
    ("ch18-phasing", planes::phasing),
    ("ch19-transfer", transfer::screen),
    ("ch19-space", transfer::in_space),
    ("ch19-tuning", transfer::tuning),
    ("ch19-numerical", transfer::numerical),
    ("ch20-com-nav", radio::screen),
    ("ch20-ranges", radio::ranges),
    ("ch20-signal", radio::signal),
    ("ch20-landing-system", radio::landing_system),
    ("ch20-radials", radio::radials),
];
