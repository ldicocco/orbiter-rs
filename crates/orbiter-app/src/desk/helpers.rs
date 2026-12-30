//! The window with the switches for lines, names and arrows in the scene.
//!
//! Port of: Src/Orbiter/OptionsPages.cpp

use bevy::prelude::*;
use bevy_egui::egui::{Color32, Grid, Ui};
use orbiter_core::units::{Reading, measured};
use orbiter_sim::forces::Forces;
use orbiter_view::arrows::legend;
use orbiter_view::camera::Observer;
use orbiter_view::lines::Shown;

use super::Window;
use crate::control::{Layer, Wish};

// ANCHOR: helpers
/// What one cannot see from a real ship. C++: `OptionsPage_Visual`.
#[derive(Default)]
pub(super) struct Helpers;

impl Window for Helpers {
    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let shown = *world.resource::<Shown>();
        let mut wish = None;
        for (is_on, layer, name) in [
            (shown.orbits, Layer::Orbits, "Orbits"),
            (shown.names, Layer::Names, "Names of ships and bodies"),
            (shown.places, Layer::Places, "Names of places on the ground"),
            (shown.sky, Layer::Sky, "Lines and names in the sky"),
            (shown.axes, Layer::Axes, "Axes of the ship or the body"),
            (shown.forces, Layer::Forces, "Forces on the ship"),
        ] {
            let mut is_on = is_on;
            if ui.checkbox(&mut is_on, name).changed() {
                wish = Some(Wish::Toggle(layer));
            }
        }
        let ship = world.resource::<Observer>().target();
        let forces = ship.and_then(|ship| Forces::on(world, ship));
        if let Some(forces) = forces.filter(|_| shown.forces) {
            Grid::new("forces").num_columns(2).show(ui, |ui| {
                for (name, force, color) in legend(&forces) {
                    let [red, green, blue] = color
                        .to_f32_array_no_alpha()
                        .map(|part| (255.0 * part) as u8);
                    ui.colored_label(Color32::from_rgb(red, green, blue), name);
                    ui.label(measured(Reading(force.length()), "N"));
                    ui.end_row();
                }
            });
        }
        wish
    }
}
// ANCHOR_END: helpers
