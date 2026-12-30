//! What a key or a button asks for, and how the world answers.
//!
//! Port of: Src/Orbiter/Orbiter.cpp

use std::time::Instant;

use bevy::prelude::*;
use orbiter_core::dates::{Date, tt_to_utc, utc_to_tt};
use orbiter_core::hud::Mode;
use orbiter_sim::displays;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::hud::HeadUp;
use orbiter_sim::jump::jump_to;
use orbiter_sim::orders;
use orbiter_sim::panels;
use orbiter_sim::panels::{Panels, VirtualCockpit};
use orbiter_sim::pilot::{Control, Focus, Pilot};
use orbiter_sim::playback::decides_warp;
use orbiter_sim::session::FlightResources;
use orbiter_sim::{Clock, advance_frame};
use orbiter_view::camera::{CurrentView, Observer};
use orbiter_view::displays::Pressed;
use orbiter_view::input::{Action, Controls, Keymap};
use orbiter_view::lines::Shown;
use orbiter_view::panels::{Deck, Touch};

use crate::gauge::{Gauge, Part};
use crate::joystick;
use crate::logbook;
use crate::options::Limits;
use crate::orrery::now;
use crate::panel::Notice;
use crate::pictures::Shoot;
use crate::questions::Reply;
use crate::stage::{self, Current, Flights, Stage};
use crate::work::{self, Work};

// ANCHOR: wish
/// Something that people can ask for. A button carries its wish as a component.
#[derive(Component, Clone, Debug, PartialEq)]
pub(crate) enum Wish {
    /// The next slower power of ten. C++: `Orbiter::DecWarpFactor`.
    SlowDown,
    /// The next faster one. C++: `Orbiter::IncWarpFactor`.
    SpeedUp,
    /// Stops the time, or lets it go on. C++: `Orbiter::TogglePause`.
    Pause,
    /// To this moment of the real world.
    Now,
    /// To another date.
    Later(Span),
    /// Shows something, or hides it.
    Toggle(Layer),
    /// Travels to a body.
    Visit(Entity),
    /// Something for the ship of the pilot.
    Ship(Order),
    /// Saves the flight. C++: `Orbiter::Quicksave`.
    Save,
    /// Ends the flight. C++: `Orbiter::CloseSession`.
    Leave,
    /// Something that needs more words than fit on a button (Volume 4).
    Work(Work),
}

/// A step in the calendar, forward or back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Span {
    Months(i32),
    Hours(i32),
}

/// The things that can be hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layer {
    Orbits,
    Names,
    Sky,
    Places,
    Forces,
    Axes,
}
// ANCHOR_END: wish

// ANCHOR: grant
/// Whether the time stands still. C++: `Orbiter::bRunning`, the other way round.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Paused(pub(crate) bool);

/// Does what somebody asks for.
pub(crate) fn grant(world: &mut World, wish: Wish) {
    match wish {
        // As in the original, the speed cannot be changed while the time stands still.
        // During a film it is that of the recording.
        Wish::SlowDown | Wish::SpeedUp
            if world.resource::<Paused>().0 || decides_warp(world) => {}
        Wish::SlowDown => world.resource_mut::<Clock>().slow_down(),
        Wish::SpeedUp => world.resource_mut::<Clock>().speed_up(),
        Wish::Pause => {
            let mut paused = world.resource_mut::<Paused>();
            paused.0 = !paused.0;
        }
        Wish::Now => jump_to(world, now()),
        Wish::Later(span) => {
            let date = world.resource::<Clock>().date();
            jump_to(world, later(date, span));
        }
        Wish::Toggle(layer) => {
            let mut shown = world.resource_mut::<Shown>();
            let layer = layer.of(&mut shown);
            *layer = !*layer;
        }
        Wish::Visit(body) => {
            let now = *world.resource::<CurrentView>();
            world.resource_mut::<Observer>().travel_to(body, &now);
        }
        Wish::Ship(order) => obey(world, order),
        Wish::Save => save(world),
        Wish::Leave => stage::leave(world),
        Wish::Work(work) => work::carry_out(world, work),
    }
}

/// A date after a step in the calendar. Months and hours are those of a clock on the
/// wall, in UTC, but the dates here are in terrestrial time.
fn later(date: f64, span: Span) -> f64 {
    let utc = tt_to_utc(date);
    utc_to_tt(match span {
        Span::Hours(hours) => utc + f64::from(hours) / 24.0,
        // `Date` has no fractions of a second, so only the whole days go through it.
        Span::Months(months) => {
            Date::from_mjd(utc.floor()).plus_months(months).mjd() + utc.fract()
        }
    })
}

impl Layer {
    fn of(self, shown: &mut Shown) -> &mut bool {
        match self {
            Self::Orbits => &mut shown.orbits,
            Self::Names => &mut shown.names,
            Self::Sky => &mut shown.sky,
            Self::Places => &mut shown.places,
            Self::Forces => &mut shown.forces,
            Self::Axes => &mut shown.axes,
        }
    }
}
// ANCHOR_END: grant

/// Saves the flight, and tells the pilot where it is.
fn save(world: &mut World) {
    let name = world.get_resource::<Current>();
    let name = name.map(|current| current.name.clone());
    let places = world.resource::<Flights>().0.clone();
    let (Some(name), Some(places)) = (name, places) else {
        return;
    };
    let result = logbook::quicksave(world, places.flights(), &name);
    let news = match result {
        Ok(name) => format!("Saved as {name}"),
        Err(error) => format!("Not saved: {error}"),
    };
    tell(world, news);
}

/// Tells the pilot something, for a few seconds.
pub(crate) fn tell(world: &mut World, news: String) {
    let now = world.resource::<Time<Real>>().elapsed();
    world.insert_resource(Notice::new(news, now));
}

/// Something that a pilot can ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Order {
    /// Something for the ship itself.
    Ship(orders::Order),
    /// Into the cockpit, or out of it. C++: `Orbiter::SetView`.
    Cockpit,
    /// Glass around the pilot, or an instrument panel. C++: `Pane::TogglePanelMode`.
    NextInterior,
    /// The head-up display on or off. C++: `Pane::ToggleHUD`.
    HeadUp,
    /// Its next mode.
    NextHeadUpMode,
    /// Its next color.
    NextHeadUpColor,
    /// Another reference: the next receiver, or a body whose name somebody types.
    HeadUpReference,
    /// A ship whose name somebody types.
    HeadUpTarget,
    /// Back to the ship before. C++: `Orbiter::SetFocusObject`.
    ShipBefore,
    /// A hand on a control, as long as somebody keeps a button in a window down.
    Hold(Control),
}

/// Does what the pilot asks for.
fn obey(world: &mut World, order: Order) {
    match order {
        Order::Ship(order) => {
            if let Some(ship) = world.resource::<Focus>().0 {
                orders::obey(world, ship, order);
            }
        }
        Order::Cockpit => {
            let ship = world.resource::<Focus>().0;
            let mut observer = world.resource_mut::<Observer>();
            match ship {
                Some(ship) if observer.cockpit().is_none() => observer.sit_down(ship),
                _ => observer.stand_up(),
            }
        }
        Order::NextInterior => {
            let Some(ship) = world.resource::<Observer>().cockpit() else {
                return;
            };
            let has_panels = world.get::<Panels>(ship).is_some();
            let has_cockpit = world.get::<VirtualCockpit>(ship).is_some();
            let mut deck = world.resource_mut::<Deck>();
            deck.next(has_panels, has_cockpit);
            world.resource_mut::<Observer>().sit_down(ship);
        }
        Order::HeadUp => {
            let mut display = world.resource_mut::<HeadUp>();
            display.is_on = !display.is_on;
        }
        Order::NextHeadUpMode => world.resource_mut::<HeadUp>().change_mode(),
        Order::NextHeadUpColor => world.resource_mut::<HeadUp>().change_color(),
        Order::HeadUpReference | Order::HeadUpTarget => {
            let mut display = *world.resource::<HeadUp>();
            let Some(ship) = world.resource::<Observer>().cockpit() else {
                return;
            };
            match (display.mode, order) {
                (Mode::Docking, Order::HeadUpReference) => {
                    display.change_receiver(Cockpit { world, ship });
                    world.insert_resource(display);
                }
                (Mode::Orbit, Order::HeadUpReference)
                | (Mode::Docking, Order::HeadUpTarget) => {
                    let mut reply = world.get_resource_or_init::<Reply>();
                    reply.ask_for_reference();
                }
                _ => {}
            }
        }
        Order::ShipBefore => {
            if let Before(Some(ship)) = *world.resource::<Before>() {
                board(world, ship);
            }
        }
        Order::Hold(control) => world.resource_mut::<Held>().0.push(control),
    }
}

// ANCHOR: board
/// The ship that somebody flew before this one. C++: `g_pfocusobj`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Before(pub(crate) Option<Entity>);

/// Sits down in another ship, if it has a seat for a pilot. A camera outside travels there.
/// C++: `Orbiter::SetFocusObject`.
pub(crate) fn board(world: &mut World, ship: Entity) {
    let Focus(old) = *world.resource::<Focus>();
    if old == Some(ship) || world.get::<Pilot>(ship).is_none() {
        return;
    }
    world.insert_resource(Focus(Some(ship)));
    world.insert_resource(Before(old));
    let mut observer = world.resource_mut::<Observer>();
    if observer.cockpit().is_some() {
        observer.sit_down(ship);
    } else {
        grant(world, Wish::Visit(ship));
    }
}
// ANCHOR_END: board

impl Wish {
    /// Whether this wish is fulfilled at the moment, so that its button is lit.
    pub(crate) fn is_granted(
        &self,
        paused: Paused,
        shown: Shown,
        at: Option<Entity>,
    ) -> bool {
        match self {
            Self::Pause => paused.0,
            Self::Toggle(layer) => *layer.of(&mut shown.clone()),
            Self::Visit(body) => at == Some(*body),
            _ => false,
        }
    }
}

// ANCHOR: listen
/// Turns keys into wishes.
fn listen(controls: Controls, mut commands: Commands) {
    let wishes = [
        (Action::Slower, Wish::SlowDown),
        (Action::Faster, Wish::SpeedUp),
        (Action::Pause, Wish::Pause),
        (Action::Planetarium, Wish::Toggle(Layer::Sky)),
        (Action::Quicksave, Wish::Save),
        (Action::Quit, Wish::Leave),
        (Action::Cockpit, Wish::Ship(Order::Cockpit)),
        (Action::NextInterior, Wish::Ship(Order::NextInterior)),
        (Action::HeadUp, Wish::Ship(Order::HeadUp)),
        (Action::NextHeadUpMode, Wish::Ship(Order::NextHeadUpMode)),
        (Action::NextHeadUpColor, Wish::Ship(Order::NextHeadUpColor)),
        (Action::HeadUpReference, Wish::Ship(Order::HeadUpReference)),
        (Action::HeadUpTarget, Wish::Ship(Order::HeadUpTarget)),
        (Action::PreviousShip, Wish::Ship(Order::ShipBefore)),
        (Action::Places, Wish::Toggle(Layer::Places)),
        (Action::Menu, Wish::Work(Work::Menu)),
        (Action::Record, Wish::Work(Work::Record)),
    ];
    let wishes = wishes.into_iter();
    let wishes = wishes.filter_map(|(action, wish)| {
        let is_wanted = controls.asks_for(action);
        is_wanted.then_some(wish)
    });
    let orders = controls
        .orders()
        .map(|order| Wish::Ship(Order::Ship(order)));
    let tools = controls.tools().map(|tool| Wish::Work(Work::Open(tool)));
    for wish in wishes.chain(orders).chain(tools) {
        commands.queue(move |world: &mut World| grant(world, wish));
    }
}

// ANCHOR: fly
/// Tells the pilot of the ship what the hands on the keyboard do.
fn fly(controls: Controls, focus: Res<Focus>, mut pilots: Query<&mut Pilot>) {
    for mut pilot in &mut pilots {
        // The time may stand still, and then nobody has asked the pilot since the last
        // frame.
        pilot.let_go();
    }
    let pilot = focus.0.and_then(|ship| pilots.get_mut(ship).ok());
    if let Some(mut pilot) = pilot {
        for (control, strength) in controls.hands() {
            pilot.hold(control, strength);
        }
    }
}
// ANCHOR_END: fly

/// The controls that a button in a window holds. The windows are drawn after the step,
/// so the hand arrives in the next one.
#[derive(Resource, Clone, Debug, Default)]
pub(crate) struct Held(pub(crate) Vec<Control>);

/// Passes the hand on the buttons of the windows on to the ship, after the keyboard has
/// let go of everything.
fn hold(mut held: ResMut<Held>, focus: Res<Focus>, mut pilots: Query<&mut Pilot>) {
    let pilot = focus.0.and_then(|ship| pilots.get_mut(ship).ok());
    let controls = std::mem::take(&mut held.0);
    if let Some(mut pilot) = pilot {
        for control in controls {
            pilot.hold(control, 1.0);
        }
    }
}

// ANCHOR: touch
/// Passes the hand on the instrument panel on to the ship. It comes after the keyboard,
/// which lets go of everything first.
fn touch_panel(world: &mut World) {
    let touches = world
        .resource_mut::<Messages<Touch>>()
        .drain()
        .collect::<Vec<_>>();
    let Some(ship) = world.resource::<Observer>().cockpit() else {
        return;
    };
    let frame = world.resource::<Time<Real>>().delta_secs_f64();
    for touch in touches {
        match touch {
            Touch::Begin(interior, ray) => {
                let panels = world.get::<Panels>(ship).cloned();
                let cockpit = world.get::<VirtualCockpit>(ship).cloned();
                let around = interior.around(panels.as_ref(), cockpit.as_ref());
                if let Some(console) = around.console() {
                    panels::touch(world, ship, console, ray);
                    // A short press already counts in this step.
                    panels::hold(world, ship, ray, 0.0);
                }
            }
            Touch::Stay(ray) => panels::hold(world, ship, ray, frame),
            Touch::End => panels::release(world, ship),
        }
    }
}

/// The instruments look at the ship after its step.
fn refresh_panel(world: &mut World) {
    if let Some(ship) = world.resource::<Observer>().cockpit() {
        panels::refresh(world, ship);
    }
}
// ANCHOR_END: touch

/// One step of the simulation for every frame of the window, as in the original, or a
/// few if a ship needs them. For tests, every step can have the same length.
fn step_with_the_frame(world: &mut World) {
    let frame = world.resource::<Time<Real>>().delta_secs_f64();
    let frame = world.resource::<Limits>().step.unwrap_or(frame);
    // Whoever makes a video wants a picture for every moment of it.
    let video = world.get_resource::<Shoot>().and_then(Shoot::step);
    let frame = video.unwrap_or(frame);
    if frame > 0.0 && !world.resource::<Paused>().0 {
        let began = Instant::now();
        advance_frame(world, frame);
        let mut gauge = world.resource_mut::<Gauge>();
        gauge.note(Part::Simulation, began.elapsed().as_secs_f64());
    }
}
// ANCHOR_END: listen

/// Presses the buttons of the displays, and draws those that are too old.
fn work_displays(world: &mut World) {
    let mut pressed = world.resource_mut::<Messages<Pressed>>();
    let pressed: Vec<_> = pressed.drain().collect();
    for Pressed { side, knob, again } in pressed {
        displays::press(world, side, knob, again);
    }
    // The pilot can press buttons while the time stands still.
    let frame = world.resource::<Time<Real>>().delta_secs_f64();
    displays::refresh(world, frame);
}

/// The systems that carry out what the pilot wants, and then move the world.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Fly;

/// The clock runs with the window, and the keys of the camera's plugin control it.
pub(crate) fn plugin(app: &mut App) {
    app.configure_sets(Update, Fly.run_if(in_state(Stage::Flight)));
    app.init_resource::<Paused>()
        .init_flight_resource::<Before>()
        .init_flight_resource::<Held>()
        .add_systems(
            Update,
            (
                (listen, fly, joystick::steer)
                    .chain()
                    .run_if(resource_exists::<Keymap>),
                hold,
                touch_panel.run_if(resource_exists::<Messages<Touch>>),
                step_with_the_frame,
                refresh_panel.run_if(resource_exists::<Observer>),
                work_displays.run_if(resource_exists::<Messages<Pressed>>),
            )
                .chain()
                .in_set(Fly),
        );
}

#[cfg(test)]
mod tests {
    use orbiter_core::constants::MJD_J2000;
    use orbiter_sim::SimulationPlugin;

    use super::*;

    fn world() -> App {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: MJD_J2000 })
            .init_resource::<Paused>()
            .init_resource::<Shown>();
        app
    }

    #[test]
    fn the_speed_does_not_change_during_a_pause() {
        let mut app = world();
        let world = app.world_mut();
        for wish in [Wish::SpeedUp, Wish::Pause, Wish::SpeedUp, Wish::Pause] {
            grant(world, wish);
        }
        assert_eq!(world.resource::<Clock>().warp(), 10.0);
        assert_eq!(*world.resource::<Paused>(), Paused(false));
    }

    #[test]
    fn a_month_later_is_at_the_same_time_of_day() {
        let utc = Date::new(2026, 8, 12).at(17, 46, 0).mjd() + 0.25 / 86_400.0;
        let date = utc_to_tt(utc);
        let days = |span| later(date, span) - date;
        assert!((days(Span::Months(1)) - 31.0).abs() < 1e-9);
        assert!((days(Span::Months(-12)) + 365.0).abs() < 1e-9);
        assert!((days(Span::Hours(24)) - 1.0).abs() < 1e-9);
        // There were 27 leap seconds between 1972 and 2017.
        let seconds = (days(Span::Months(-12 * 54)) + 19_723.0) * 86_400.0;
        assert!((-28.0..0.0).contains(&seconds), "{seconds}");
    }

    #[test]
    fn a_layer_can_be_hidden() {
        let mut app = world();
        let sky = Wish::Toggle(Layer::Sky);
        let is_on = |app: &App| {
            let shown = *app.world().resource::<Shown>();
            sky.is_granted(Paused(false), shown, None)
        };
        assert!(!is_on(&app));
        grant(app.world_mut(), sky.clone());
        assert!(is_on(&app));
    }
}
