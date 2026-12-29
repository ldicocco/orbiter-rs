//! What a key or a button asks for, and how the world answers.
//!
//! Port of: Src/Orbiter/Orbiter.cpp
//! Not ported: the wishes that need a ship, a cockpit or a dialog (Volume 2)

use bevy::prelude::*;
use orbiter_core::dates::{Date, tt_to_utc, utc_to_tt};
use orbiter_sim::jump::jump_to;
use orbiter_sim::{Clock, advance};
use orbiter_view::camera::{CurrentView, Observer};
use orbiter_view::input::{Action, Controls};
use orbiter_view::lines::Shown;

use crate::orrery::now;

// ANCHOR: wish
/// Something that people can ask for. A button carries its wish as a component.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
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
        Wish::SlowDown | Wish::SpeedUp if world.resource::<Paused>().0 => {}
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
    }
}

/// A date after a step in the calendar. Months and hours are those of a clock on the wall, in
/// UTC, but the dates here are in terrestrial time.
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
        }
    }
}
// ANCHOR_END: grant

impl Wish {
    /// Whether this wish is fulfilled at the moment, so that its button is lit.
    pub(crate) fn is_granted(
        self,
        paused: Paused,
        shown: Shown,
        at: Option<Entity>,
    ) -> bool {
        match self {
            Self::Pause => paused.0,
            Self::Toggle(Layer::Orbits) => shown.orbits,
            Self::Toggle(Layer::Names) => shown.names,
            Self::Toggle(Layer::Sky) => shown.sky,
            Self::Visit(body) => at == Some(body),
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
    ];
    for (action, wish) in wishes {
        if controls.asks_for(action) {
            commands.queue(move |world: &mut World| grant(world, wish));
        }
    }
}

/// One step of the simulation for every frame of the window, as in the original.
fn step_with_the_frame(world: &mut World) {
    let frame = world.resource::<Time<Real>>().delta_secs_f64();
    if frame > 0.0 && !world.resource::<Paused>().0 {
        advance(world, frame);
    }
}
// ANCHOR_END: listen

/// The clock runs with the window, and the keys of the camera's plugin control it.
pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Paused>().add_systems(
        Update,
        (
            listen.run_if(resource_exists::<orbiter_view::input::Keymap>),
            step_with_the_frame,
        )
            .chain(),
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
        grant(app.world_mut(), sky);
        assert!(is_on(&app));
    }
}
