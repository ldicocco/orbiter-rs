//! The window that records a flight, and that belongs to a film.
//!
//! Port of: Src/Orbiter/DlgRecorder.cpp

use bevy::prelude::*;
use bevy_egui::egui::{Button, ProgressBar, TextEdit, Ui};
use orbiter_core::settings;
use orbiter_sim::Clock;
use orbiter_sim::playback::Film;
use orbiter_sim::recorder;

use super::Window;
use super::cues::Cues;
use crate::control::Wish;
use crate::films::next_name;
use crate::stage::Current;
use crate::work::{Work, settings_in_use};

// ANCHOR: recorder
/// A recorder with two buttons, and what can be chosen. C++: `DlgRecorder`.
#[derive(Default)]
pub(super) struct Recorder {
    /// The name that somebody is typing.
    name: String,
    /// The events of the film, if somebody changes them.
    cues: Option<Cues>,
}

impl Window for Recorder {
    fn size(&self) -> [f32; 2] {
        [360.0, 330.0]
    }

    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let before = settings_in_use(world);
        let mut now = before.clone();
        let film = world.get_resource::<Film>();
        let work = match film {
            Some(film) => playing(ui, world, film, &mut now.recorder),
            None => self.recording(ui, world, &mut now.recorder),
        };
        let mut work = work.or((now != before).then(|| Work::Use(Box::new(now))));
        let current = world.get_resource::<Current>();
        let has_film = current.is_some_and(|current| current.film.is_some());
        match &mut self.cues {
            Some(cues) => {
                ui.separator();
                work = work.or(cues.show(ui, world));
                if ui.button("Close the list").clicked() {
                    self.cues = None;
                }
            }
            None if has_film => {
                if let Some(film) = film
                    && ui.button("Change the notes and views").clicked()
                {
                    self.cues = Some(Cues::new(film.events().to_vec()));
                }
            }
            None => {}
        }
        work.map(Wish::Work)
    }
}
// ANCHOR_END: recorder

impl Recorder {
    // ANCHOR: recording
    /// C++: `DlgRecorder::DrawNormalRecording`.
    fn recording(
        &mut self,
        ui: &mut Ui,
        world: &World,
        settings: &mut settings::Recorder,
    ) -> Option<Work> {
        let mut work = None;
        let recorder = world.get_resource::<recorder::Recorder>();
        let is_recording = recorder.is_some();
        ui.horizontal(|ui| {
            let word = if is_recording { "Stop" } else { "Record" };
            if ui.add(Button::new(word).selected(is_recording)).clicked() {
                work = Some(Work::Record);
            }
            if let Some(recorder) = recorder {
                let length = recorder.length(world.resource::<Clock>());
                ui.label(format!("{length:.0} s"));
            }
        });
        let name = next_name(world).unwrap_or_default();
        ui.label(format!(
            "The film will be in the Launchpad, as Playback/{name}"
        ));
        let field = TextEdit::singleline(&mut self.name).hint_text("another name");
        if ui.add(field.desired_width(f32::INFINITY)).changed() {
            work = Some(Work::NameFilm(self.name.clone()));
        }
        ui.separator();
        ui.checkbox(&mut settings.warp, "Write down the time warp");
        ui.checkbox(&mut settings.focus, "Write down changes to another ship");
        ui.add_enabled_ui(!is_recording, |ui| {
            ui.checkbox(&mut settings.real_time, "Measure pauses in real time");
            ui.checkbox(&mut settings.over_ground, "Places over the ground");
            ui.checkbox(
                &mut settings.against_horizon,
                "Attitudes against the horizon",
            );
        });
        work
    }
    // ANCHOR_END: recording
}

// ANCHOR: playing
/// C++: `DlgRecorder::DrawPlaying`.
fn playing(
    ui: &mut Ui,
    world: &World,
    film: &Film,
    settings: &mut settings::Recorder,
) -> Option<Work> {
    let (time, end) = (film.time(world.resource::<Clock>()), film.end());
    let part = (time / end.max(f64::MIN_POSITIVE)) as f32;
    ui.add(ProgressBar::new(part).text(format!("{time:.0} of {end:.0} s")));
    let stop = ui.button("Stop, and fly on from here");
    ui.separator();
    ui.checkbox(&mut settings.notes, "Notes on the screen");
    ui.checkbox(&mut settings.replay_warp, "As fast as recorded");
    ui.checkbox(&mut settings.replay_camera, "Views of the film");
    ui.checkbox(&mut settings.replay_focus, "In the ships of the film");
    stop.clicked().then_some(Work::Record)
}
// ANCHOR_END: playing
