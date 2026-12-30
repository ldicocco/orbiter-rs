//! The settings during a flight.
//!
//! Port of: Src/Orbiter/DlgOptions.cpp

use bevy::prelude::*;
use bevy_egui::egui::Ui;

use super::Window;
use crate::control::Wish;
use crate::joystick::Devices;
use crate::launchpad::settings_page;
use crate::work::{Work, settings_in_use};

// ANCHOR: settings
/// The same page as in the Launchpad. C++: `DlgOptions`.
#[derive(Default)]
pub(super) struct Settings;

impl Window for Settings {
    fn size(&self) -> [f32; 2] {
        [420.0, 460.0]
    }

    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let before = settings_in_use(world);
        let mut now = before.clone();
        ui.weak("Realistic ships and uneven gravity count from the next flight on.");
        let devices = world.get_resource::<Devices>();
        let devices = devices.map_or(&[][..], |Devices(all)| all);
        settings_page(ui, &mut now, devices);
        (now != before).then(|| Wish::Work(Work::Use(Box::new(now))))
    }
}
// ANCHOR_END: settings
