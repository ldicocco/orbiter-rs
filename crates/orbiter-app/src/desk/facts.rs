//! The window with everything that is known about something.
//!
//! Port of: Src/Orbiter/DlgInfo.cpp

use bevy::prelude::*;
use bevy_egui::egui::{Grid, ScrollArea, Ui};
use orbiter_sim::bases::SurfaceBase;
use orbiter_sim::facts::about;
use orbiter_sim::pilot::{Focus, Pilot};
use orbiter_view::camera::Observer;

use super::Window;
use super::things::{Kind, choose};
use crate::control::Wish;
use crate::work::Work;

// ANCHOR: facts
/// Facts about a ship, a body or a base. C++: `DlgInfo`.
#[derive(Default)]
pub(super) struct Facts {
    /// What somebody has chosen. Otherwise it is what the camera looks at.
    thing: Option<Entity>,
}

impl Window for Facts {
    fn size(&self) -> [f32; 2] {
        [360.0, 460.0]
    }

    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        // Perhaps it has disappeared in the meantime.
        self.thing = self.thing.filter(|thing| world.get_entity(*thing).is_ok());
        let mut thing = self.thing.or(world.resource::<Observer>().target());
        let mut wish = None;
        ui.horizontal(|ui| {
            let kinds = [Kind::Ships, Kind::Bodies, Kind::Bases];
            if choose(ui, "thing", world, &kinds, &mut thing) {
                self.thing = thing;
            }
            let Some(thing) = thing else { return };
            let is_base = world.get::<SurfaceBase>(thing).is_some();
            if !is_base && ui.button("Look at it").clicked() {
                wish = Some(Wish::Visit(thing));
            }
            let is_own = world.resource::<Focus>().0 == Some(thing);
            let has_seat = world.get::<Pilot>(thing).is_some();
            if has_seat && !is_own && ui.button("Fly it").clicked() {
                wish = Some(Wish::Work(Work::Board(thing)));
            }
        });
        ui.separator();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let sections = thing.map(|thing| about(world, thing));
            for section in sections.into_iter().flatten() {
                ui.strong(section.title);
                Grid::new(section.title).num_columns(2).show(ui, |ui| {
                    for (name, value) in section.rows {
                        ui.weak(name);
                        ui.label(value);
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
            }
        });
        wish
    }
}
// ANCHOR_END: facts
