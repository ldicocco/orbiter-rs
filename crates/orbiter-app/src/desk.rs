//! The desk of the pilot: a menu and windows over the scene.
//!
//! Port of: Src/Orbiter/MenuInfoBar.cpp, Src/Orbiter/DlgMgr.cpp, Src/Orbiter/DialogWin.cpp
//! Not ported: pictures instead of words; a menu that slides out of its edge

mod camera;
mod controls;
mod cues;
mod editor;
mod facts;
mod functions;
mod helpers;
mod keys;
mod map;
mod meter;
mod pictures;
mod recorder;
mod save;
mod settings;
mod ships;
mod things;
mod time;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_egui::egui::{self, Align2, Context, Ui};
#[cfg(feature = "screenshots")]
use bevy_egui::input::EguiInputEvent;
use bevy_egui::input::EguiWantsInput;
use bevy_egui::{EguiContext, EguiPrimaryContextPass, PrimaryEguiContext};
use orbiter_sim::session::FlightResources;
use orbiter_view::input::{Action, Keymap, Tool};
use orbiter_view::pad::KeysAreTaken;

use crate::control::{Paused, Wish, grant};
use crate::extensions::OwnWindows;
use crate::pictures::Curtain;
use crate::questions::{self, Reply};
use crate::stage::Stage;
use crate::work::Work;

// ANCHOR: window
/// What is in a window. It can look at everything in the world, and change nothing. What
/// somebody asks for with its buttons is a wish.
trait Window: Send + Sync {
    /// Shows the window as it is now. The widgets change only what the window itself
    /// remembers, such as a name that somebody is typing.
    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish>;

    /// The width and the height that it has at first.
    fn size(&self) -> [f32; 2] {
        [320.0, 380.0]
    }
}
// ANCHOR_END: window

// ANCHOR: desk
/// The windows, and whether the menu is there.
#[derive(Resource)]
pub(crate) struct Desk {
    windows: Vec<(Tool, Box<dyn Window>)>,
    /// What is open. The last one was opened last.
    open: Vec<Tool>,
    menu: Menu,
}

/// All windows, closed. After a flight they forget what somebody has typed.
impl Default for Desk {
    fn default() -> Self {
        /// A window whose first state is its default one.
        fn new<W: Window + Default + 'static>(tool: Tool) -> (Tool, Box<dyn Window>) {
            (tool, Box::<W>::default())
        }
        Self {
            windows: vec![
                new::<ships::Ships>(Tool::Ships),
                new::<camera::Camera>(Tool::Camera),
                new::<time::Time>(Tool::Time),
                new::<facts::Facts>(Tool::Facts),
                new::<map::Map>(Tool::Map),
                new::<settings::Settings>(Tool::Settings),
                new::<helpers::Helpers>(Tool::Helpers),
                new::<controls::Controls>(Tool::Controls),
                new::<editor::Editor>(Tool::Editor),
                new::<functions::Functions>(Tool::Functions),
                new::<recorder::Recorder>(Tool::Recorder),
                new::<pictures::Pictures>(Tool::Pictures),
                new::<save::Save>(Tool::Save),
                new::<keys::Keys>(Tool::Keys),
                new::<meter::Meter>(Tool::Meter),
            ],
            open: Vec::new(),
            menu: Menu::default(),
        }
    }
}

impl Desk {
    /// Opens a window, or closes it.
    pub(crate) fn toggle(&mut self, tool: Tool) {
        let before = self.open.len();
        self.open.retain(|other| *other != tool);
        if self.open.len() == before {
            self.open.push(tool);
        }
    }

    /// Shows the menu until somebody asks again.
    pub(crate) fn toggle_menu(&mut self) {
        self.menu.is_pinned = !self.menu.is_pinned;
    }

    /// Whether anything is over the scene.
    pub(crate) fn is_busy(&self) -> bool {
        self.menu.is_visible() || !self.open.is_empty()
    }

    // ANCHOR: show
    /// Shows everything that is open. The answer is what somebody has asked for in this
    /// frame.
    fn show(&mut self, ctx: &Context, world: &World) -> Vec<Wish> {
        let mut wishes = Vec::new();
        if self.menu.is_visible() {
            wishes.extend(self.menu.show(ctx, world, &self.open));
        }
        let Self { windows, open, .. } = self;
        for ((tool, content), place) in windows.iter_mut().zip(0_u8..) {
            if !open.contains(tool) {
                continue;
            }
            let mut stays = true;
            let window = egui::Window::new(tool.to_string())
                .default_pos(first_place(place, content.size(), ctx))
                .default_size(content.size())
                .open(&mut stays);
            let answer = window.show(ctx, |ui| content.show(ui, world));
            wishes.extend(answer.and_then(|answer| answer.inner).flatten());
            if !stays {
                open.retain(|other| other != tool);
            }
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            open.pop();
        }
        wishes
    }
    // ANCHOR_END: show
}
// ANCHOR_END: desk

/// Where a window is at first: in turn on the left side and on the right one, and every
/// pair a little lower than the one before.
fn first_place(number: u8, [width, _]: [f32; 2], ctx: &Context) -> [f32; 2] {
    let pair = f32::from(number / 2);
    let from_edge = 20.0 + 35.0 * pair;
    let left = if number.is_multiple_of(2) {
        from_edge
    } else {
        ctx.content_rect().right() - width - from_edge
    };
    [left, 80.0 + 20.0 * pair]
}

// ANCHOR: menu
/// The row of words at the upper edge. C++: `MenuInfoBar`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Menu {
    /// Whether it stays, because somebody has pressed the key.
    is_pinned: bool,
    /// Whether the mouse is at the upper edge.
    is_near: bool,
}

impl Menu {
    /// Its height, in points.
    const HEIGHT: f32 = 30.0;

    fn is_visible(self) -> bool {
        self.is_pinned || self.is_near
    }

    fn show(self, ctx: &Context, world: &World, open: &[Tool]) -> Option<Wish> {
        let keymap = world.get_resource::<Keymap>();
        let paused = world.get_resource::<Paused>().copied().unwrap_or_default();
        let mut wish = None;
        let mut entry =
            |ui: &mut Ui, name: &str, action: Action, is_on, wanted: Wish| {
                let word = ui.selectable_label(is_on, name);
                let key = keymap.and_then(|keymap| keymap.key(action));
                let word = match key {
                    Some(key) => word.on_hover_text(keys::spoken(key)),
                    None => word,
                };
                if word.clicked() {
                    wish = Some(wanted);
                }
            };
        let area = egui::Area::new("menu".into()).anchor(Align2::CENTER_TOP, [0.0; 2]);
        area.show(ctx, |ui| {
            egui::Frame::menu(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (name, tool) in [
                        ("Ships", Tool::Ships),
                        ("Camera", Tool::Camera),
                        ("Time", Tool::Time),
                        ("Info", Tool::Facts),
                        ("Map", Tool::Map),
                        ("Record", Tool::Recorder),
                        ("Pictures", Tool::Pictures),
                        ("Controls", Tool::Controls),
                        ("Helpers", Tool::Helpers),
                        ("Functions", Tool::Functions),
                        ("Settings", Tool::Settings),
                        ("Keys", Tool::Keys),
                    ] {
                        let is_open = open.contains(&tool);
                        let wanted = Wish::Work(Work::Open(tool));
                        entry(ui, name, Action::Open(tool), is_open, wanted);
                    }
                    ui.separator();
                    entry(ui, "Pause", Action::Pause, paused.0, Wish::Pause);
                    let save = Wish::Work(Work::Open(Tool::Save));
                    let is_open = open.contains(&Tool::Save);
                    entry(ui, "Save", Action::Quicksave, is_open, save);
                    entry(ui, "Leave", Action::Quit, false, Wish::Leave);
                });
            });
        });
        wish
    }
}

/// Shows the menu while the mouse is at the upper edge of the window, in the middle. The
/// texts about the camera and the time are in the corners.
fn look_for_mouse(
    window: Option<Single<&bevy::window::Window, With<PrimaryWindow>>>,
    mut desk: ResMut<Desk>,
) {
    let Some(window) = window else { return };
    let reach = if desk.menu.is_near { Menu::HEIGHT } else { 4.0 };
    let half = 0.5 * window.width();
    let is_near = window
        .cursor_position()
        .is_some_and(|at| at.y < reach && (at.x - half).abs() < 0.6 * half);
    if desk.menu.is_near != is_near {
        desk.menu.is_near = is_near;
    }
}
// ANCHOR_END: menu

// ANCHOR: draw
/// Shows the desk, and then does what somebody has asked for.
fn run(ctx: &Context, world: &mut World) {
    if world
        .get_resource::<Curtain>()
        .is_some_and(|curtain| curtain.0)
    {
        return;
    }
    let wishes =
        world.resource_scope(|world, mut desk: Mut<Desk>| desk.show(ctx, world));
    for wish in wishes {
        grant(world, wish);
    }
    show_own(ctx, world);
    questions::ask(ctx, world);
}

// ANCHOR: show_own
/// Shows the open windows of plugins. They can change the world while they are shown, so it
/// must not be in use.
fn show_own(ctx: &Context, world: &mut World) {
    world.try_resource_scope(|world, mut windows: Mut<OwnWindows>| {
        for window in &mut windows.0 {
            let tool = Tool::Own(window.title);
            let is_open = world.resource::<Desk>().open.contains(&tool);
            if is_open && !window.show(ctx, world) {
                world.resource_mut::<Desk>().toggle(tool);
            }
        }
    });
}
// ANCHOR_END: show_own

/// The same with the paper on which the program draws.
fn draw(world: &mut World) -> Result {
    let mut contexts =
        world.query_filtered::<&mut EguiContext, With<PrimaryEguiContext>>();
    let ctx = contexts.single_mut(world)?.get_mut().clone();
    run(&ctx, world);
    Ok(())
}
// ANCHOR_END: draw

/// While somebody types in a window, no key is meant for the ship.
fn take_keys(
    desk: Res<Desk>,
    reply: Res<Reply>,
    wants: Option<Res<EguiWantsInput>>,
    mut taken: ResMut<KeysAreTaken>,
) {
    let wants = wants.is_some_and(|wants| wants.wants_keyboard_input());
    let is_busy = desk.is_busy() || reply.is_open();
    taken.set_if_neq(KeysAreTaken(is_busy && wants));
}

pub(crate) fn plugin(app: &mut App) {
    let is_flying = in_state(Stage::Flight);
    app.init_flight_resource::<Desk>()
        .add_systems(PreUpdate, take_keys)
        .add_systems(Update, look_for_mouse.run_if(is_flying.clone()))
        .add_systems(EguiPrimaryContextPass, draw.run_if(is_flying));
}

/// What a script can ask for: `open TITLE`, where the title is that of a window, `menu`,
/// `record`, `video` for 25 pictures per second, `click X Y` for a place on the screen, or
/// `lua LINE` for a line in the terminal.
#[cfg(feature = "screenshots")]
pub(crate) fn ask(world: &mut World, text: &str) -> bool {
    let work = match text {
        "menu" => Some(Work::Menu),
        "record" => Some(Work::Record),
        "video" => Some(Work::Picture(crate::pictures::Wanted {
            hides: true,
            rate: Some(25.0),
        })),
        _ => None,
    };
    if let Some(work) = work {
        grant(world, Wish::Work(work));
        return true;
    }
    if let Some(place) = text.strip_prefix("click ") {
        click(world, place);
        return true;
    }
    if let Some(line) = text.strip_prefix("lua ") {
        crate::scripts::enter(world, line);
        return true;
    }
    let Some(title) = text.strip_prefix("open ") else {
        return false;
    };
    let own = world.get_resource::<OwnWindows>();
    let own = own.map_or(&[][..], |windows| &windows.0);
    let own: Vec<_> = own.iter().map(|window| Tool::Own(window.title)).collect();
    let mut desk = world.resource_mut::<Desk>();
    let tools = desk.windows.iter().map(|(tool, _)| *tool).chain(own);
    let tool = tools
        .into_iter()
        .find(|tool| tool.to_string().eq_ignore_ascii_case(title));
    if let Some(tool) = tool {
        desk.toggle(tool);
    }
    true
}

/// Presses the button of the mouse at a place, and lets it go. The place is in points, of
/// which the picture has 1280 × 720, and not in its pixels.
#[cfg(feature = "screenshots")]
fn click(world: &mut World, place: &str) {
    let mut numbers = place.split(' ').filter_map(|word| word.parse().ok());
    let mut contexts = world.query_filtered::<Entity, With<PrimaryEguiContext>>();
    let context = contexts.single(world).ok();
    let (Some(x), Some(y), Some(context)) = (numbers.next(), numbers.next(), context)
    else {
        return;
    };
    let pos = egui::pos2(x, y);
    let press = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    };
    for event in [egui::Event::PointerMoved(pos), press(true), press(false)] {
        world.write_message(EguiInputEvent { context, event });
    }
}

#[cfg(test)]
mod tests;
