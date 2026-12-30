//! The small window in which somebody types an answer: to a script, to a display of the
//! cockpit, or to the head-up display.
//!
//! Port of: Src/Orbiter/Select.cpp

use std::mem;

use bevy::prelude::*;
use bevy_egui::egui::{self, Align2, Context, Id, Key};
use orbiter_script::requests::Question;
use orbiter_sim::displays::{Cockpit, Displays, Side};
use orbiter_sim::hud::HeadUp;
use orbiter_sim::session::FlightResources;
use orbiter_view::camera::Observer;

// ANCHOR: asker
/// Who wants to know something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asker {
    Script,
    Display(Side),
    HeadUp,
}

/// What somebody is typing. C++: class `InputBox`.
#[derive(Resource, Debug, Default)]
pub(crate) struct Reply {
    text: String,
    /// The question to which it belongs.
    question: Option<(Asker, String)>,
    /// Whether the last answer was not understood.
    is_wrong: bool,
    /// Whether the pilot wants another reference for the head-up display.
    head_up: bool,
}

impl Reply {
    /// The head-up display asks for its reference.
    pub(crate) fn ask_for_reference(&mut self) {
        self.head_up = true;
    }
}

/// The first question that nobody has answered yet.
fn question(world: &World) -> Option<(Asker, String)> {
    let script = world.get_resource::<Question>();
    let script = script.and_then(|question| question.title.clone());
    let display = || {
        let displays = world.get_resource::<Displays>()?;
        Side::all().find_map(|side| {
            let title = displays.at(side).question()?;
            Some((Asker::Display(side), title.to_owned()))
        })
    };
    let head_up = || {
        world.get_resource::<Reply>().filter(|it| it.head_up)?;
        let title = world.get_resource::<HeadUp>()?.question()?;
        Some((Asker::HeadUp, title.to_owned()))
    };
    let script = script.map(|title| (Asker::Script, title));
    script.or_else(display).or_else(head_up)
}
// ANCHOR_END: asker

// ANCHOR: ask
/// What the pilot has done with the window.
enum Said {
    /// This is the answer.
    Answer,
    /// Take the question away.
    Nothing,
}

impl Reply {
    /// Whether the window is there.
    pub(crate) fn is_open(&self) -> bool {
        self.question.is_some()
    }

    /// Shows the question and what somebody has typed so far.
    fn show(&mut self, ctx: &Context) -> Option<Said> {
        let (asker, question) = self.question.as_ref()?;
        let title = match asker {
            Asker::Script => "A script asks".to_owned(),
            Asker::Display(Side::Left) => "Left display".to_owned(),
            Asker::Display(Side::Right) => "Right display".to_owned(),
            Asker::Display(Side::Number(number)) => format!("Display {number}"),
            Asker::HeadUp => "Head-up display".to_owned(),
        };
        let window = egui::Window::new(title).id(Id::new("question"));
        let window = window.collapsible(false).order(egui::Order::Foreground);
        let window = window.anchor(Align2::CENTER_CENTER, [0.0; 2]);
        let answer = window.show(ctx, |ui| {
            ui.label(question);
            let field = ui.text_edit_singleline(&mut self.text);
            let is_done =
                field.lost_focus() && ui.input(|it| it.key_pressed(Key::Enter));
            self.is_wrong &= !field.changed();
            field.request_focus();
            if self.is_wrong {
                let color = ui.visuals().error_fg_color;
                ui.colored_label(color, "The instrument does not know this.");
            }
            ui.horizontal(|ui| {
                if ui.button("Answer").clicked() || is_done {
                    return Some(Said::Answer);
                }
                // A script waits for its answer, and an instrument can live without one.
                let can_go = *asker != Asker::Script;
                let has_gone = can_go
                    && (ui.button("Cancel").clicked()
                        || ui.input(|it| it.key_pressed(Key::Escape)));
                has_gone.then_some(Said::Nothing)
            })
            .inner
        });
        answer?.inner?
    }
}

/// Shows the question that somebody has asked, and brings back the answer.
/// C++: `InputBox::Open`, `InputBox::ConsumeKey`.
pub(crate) fn ask(ctx: &Context, world: &mut World) {
    let question = question(world);
    let mut reply = mem::take(&mut *world.get_resource_or_init::<Reply>());
    if reply.question != question {
        reply = Reply {
            head_up: question.is_some() && reply.head_up,
            question,
            ..default()
        };
    }
    let said = reply.show(ctx);
    let asker = reply.question.as_ref().map(|(asker, _)| *asker);
    if let (Some(said), Some(asker)) = (said, asker) {
        let text = matches!(said, Said::Answer).then_some(&*reply.text);
        if answer(world, asker, text) {
            reply = Reply::default();
        } else {
            reply.is_wrong = true;
        }
    }
    world.insert_resource(reply);
}

/// Gives the answer to the one who asked, or none if there is no answer. The result says
/// whether the question is gone.
fn answer(world: &mut World, asker: Asker, text: Option<&str>) -> bool {
    match asker {
        Asker::Script => {
            let text = text.unwrap_or_default().to_owned();
            world.resource_mut::<Question>().reply(text);
            true
        }
        Asker::Display(side) => {
            world.resource_mut::<Displays>().at_mut(side).enter(text)
        }
        Asker::HeadUp => {
            let ship = world.resource::<Observer>().cockpit();
            let (Some(text), Some(ship)) = (text, ship) else {
                return true;
            };
            let mut display = *world.resource::<HeadUp>();
            let is_known = display.enter(Cockpit { world, ship }, text);
            if is_known {
                world.insert_resource(display);
            }
            is_known
        }
    }
}
// ANCHOR_END: ask

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<Reply>();
}
