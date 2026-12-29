//! What a key or a button asks for, and how the world answers.
//!
//! Port of: Src/Orbiter/Orbiter.cpp
//! Not ported: the wishes that need an instrument panel or a dialog

use bevy::ecs::component::Mutable;
use bevy::prelude::*;
use orbiter_core::dates::{Date, tt_to_utc, utc_to_tt};
use orbiter_core::vessel::Device;
use orbiter_sim::air::Rudders;
use orbiter_sim::animations::{Turn, operate};
use orbiter_sim::autopilots::{Autopilot, Program};
use orbiter_sim::displays;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::docking::undock_first;
use orbiter_sim::hud::HeadUp;
use orbiter_sim::jump::jump_to;
use orbiter_sim::pilot::{Focus, Pilot, SmallThrusters};
use orbiter_sim::{Clock, advance};
use orbiter_view::camera::{CurrentView, Observer};
use orbiter_view::displays::Pressed;
use orbiter_view::input::{Action, Controls, Keymap};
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
    /// Something for the ship of the pilot.
    Ship(Order),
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
        Wish::Ship(order) => obey(world, order),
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
        }
    }
}
// ANCHOR_END: grant

/// Something that a pilot can ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Order {
    /// Small thrusters turn the ship, or move it. C++: `Vessel::ToggleAttMode`.
    ChangeThrusterMode,
    /// Small thrusters off, or on again.
    SwitchThrusters,
    /// Connects the rudders with the stick, or not. C++: `Vessel::ToggleADCtrlMode`.
    SwitchRudders,
    /// Opens or closes something on the ship.
    Operate(Device, Turn),
    /// Starts or ends a program of the ship. C++: `Vessel::TglNavMode`.
    Autopilot(Program),
    /// Into the cockpit, or out of it. C++: `Orbiter::SetView`.
    Cockpit,
    /// The head-up display on or off. C++: `Pane::ToggleHUD`.
    HeadUp,
    /// Its next mode.
    NextHeadUpMode,
    /// Its next color.
    NextHeadUpColor,
    /// What it shows the way to.
    HeadUpReference,
    /// Lets a docked ship go. C++: `Vessel::UndockInteractive`.
    Undock,
    /// Sits down in another ship: so many places further in the list.
    /// C++: `Orbiter::SetFocusObject`.
    ChangeShip(isize),
}

/// Does what the pilot asks for.
fn obey(world: &mut World, order: Order) {
    match order {
        Order::ChangeThrusterMode => change(world, SmallThrusters::change),
        Order::SwitchThrusters => change(world, SmallThrusters::switch),
        Order::SwitchRudders => change(world, Rudders::switch),
        Order::Autopilot(program) => {
            change(world, |autopilot: &mut Autopilot| autopilot.toggle(program));
        }
        Order::Operate(device, turn) => {
            if let Some(ship) = world.resource::<Focus>().0 {
                operate(world, ship, device, turn);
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
        Order::HeadUp => {
            let mut display = world.resource_mut::<HeadUp>();
            display.is_on = !display.is_on;
        }
        Order::NextHeadUpMode => world.resource_mut::<HeadUp>().change_mode(),
        Order::NextHeadUpColor => world.resource_mut::<HeadUp>().change_color(),
        Order::HeadUpReference => {
            if let Some(ship) = world.resource::<Observer>().cockpit() {
                let mut display = *world.resource::<HeadUp>();
                display.change_receiver(Cockpit { world, ship });
                world.insert_resource(display);
            }
        }
        Order::Undock => {
            if let Some(ship) = world.resource::<Focus>().0 {
                undock_first(world, ship);
            }
        }
        Order::ChangeShip(places) => {
            let old = world.resource::<Focus>().0;
            if let Some(new) = ship_after(world, old, places) {
                world.insert_resource(Focus(Some(new)));
                let mut observer = world.resource_mut::<Observer>();
                if observer.cockpit().is_some() {
                    observer.sit_down(new);
                } else {
                    grant(world, Wish::Visit(new));
                }
            }
        }
    }
}

/// Changes a component of the ship with the pilot, if it has this one.
fn change<C: Component<Mutability = Mutable>>(
    world: &mut World,
    change: impl FnOnce(&mut C),
) {
    let ship = world.resource::<Focus>().0;
    if let Some(mut part) = ship.and_then(|ship| world.get_mut::<C>(ship)) {
        change(&mut part);
    }
}

/// The ship so many places after another one, in the order of the names. After the last
/// one comes the first.
fn ship_after(world: &mut World, old: Option<Entity>, places: isize) -> Option<Entity> {
    let mut ships = world.query_filtered::<(&Name, Entity), With<Pilot>>();
    let mut ships: Vec<_> = ships.iter(world).collect();
    ships.sort_by_key(|(name, ship)| (name.as_str(), *ship));
    let place = ships.iter().position(|(_, ship)| Some(*ship) == old)?;
    let place = isize::try_from(place).ok()? + places;
    let place = place.rem_euclid(isize::try_from(ships.len()).ok()?);
    Some(ships[usize::try_from(place).ok()?].1)
}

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
        (
            Action::ChangeThrusterMode,
            Wish::Ship(Order::ChangeThrusterMode),
        ),
        (Action::SwitchThrusters, Wish::Ship(Order::SwitchThrusters)),
        (Action::SwitchRudders, Wish::Ship(Order::SwitchRudders)),
        (Action::Cockpit, Wish::Ship(Order::Cockpit)),
        (Action::HeadUp, Wish::Ship(Order::HeadUp)),
        (Action::NextHeadUpMode, Wish::Ship(Order::NextHeadUpMode)),
        (Action::NextHeadUpColor, Wish::Ship(Order::NextHeadUpColor)),
        (Action::HeadUpReference, Wish::Ship(Order::HeadUpReference)),
        (Action::Undock, Wish::Ship(Order::Undock)),
        (Action::NextShip, Wish::Ship(Order::ChangeShip(1))),
        (Action::PreviousShip, Wish::Ship(Order::ChangeShip(-1))),
    ];
    let programs = Program::ALL.map(|program| {
        (
            Action::Autopilot(program),
            Wish::Ship(Order::Autopilot(program)),
        )
    });
    let switches = [
        (Device::Gear, Turn::Other),
        (Device::NoseCone, Turn::Other),
        (Device::AirBrake, Turn::Open),
        (Device::AirBrake, Turn::Close),
    ];
    let switches = switches.map(|(device, turn)| {
        (
            Action::Operate(device, turn),
            Wish::Ship(Order::Operate(device, turn)),
        )
    });
    for (action, wish) in wishes.into_iter().chain(programs).chain(switches) {
        if controls.asks_for(action) {
            commands.queue(move |world: &mut World| grant(world, wish));
        }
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

/// One step of the simulation for every frame of the window, as in the original.
fn step_with_the_frame(world: &mut World) {
    let frame = world.resource::<Time<Real>>().delta_secs_f64();
    if frame > 0.0 && !world.resource::<Paused>().0 {
        advance(world, frame);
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

/// The clock runs with the window, and the keys of the camera's plugin control it.
pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Paused>().add_systems(
        Update,
        (
            (listen, fly).run_if(resource_exists::<Keymap>),
            step_with_the_frame,
            work_displays.run_if(resource_exists::<Messages<Pressed>>),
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
