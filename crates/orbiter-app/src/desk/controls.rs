//! The window with the controls of the ship.
//!
//! Port of: Src/Vessel/DeltaGlider/DeltaGlider.cpp, Src/Vessel/ShuttleA/ShuttleA.cpp,
//!   Src/Vessel/Atlantis/Atlantis/Atlantis.cpp
//! Not ported: a window of its own for every class of ships
//!
//! In the original every ship brings its own dialogs along. Here one window shows what
//! a ship says about itself.

use bevy::prelude::*;
use bevy_egui::egui::{Grid, ProgressBar, ScrollArea, Ui};
use orbiter_core::autopilot::Direction;
use orbiter_core::lamps::{Lamp, Source};
use orbiter_core::ships::atlantis::ARM;
use orbiter_sim::animations::{AnimationStates, Switches, Turn};
use orbiter_sim::arm::{Arm, Joint};
use orbiter_sim::autopilots::{Autopilot, Program};
use orbiter_sim::displays::Cockpit;
use orbiter_sim::docking::DockedTo;
use orbiter_sim::lamps::Lamps;
use orbiter_sim::orders::{Order as ShipOrder, Toggle};
use orbiter_sim::pilot::{Control, Focus, Lever, SmallThrusters};

use super::Window;
use super::things;
use crate::control::{Order, Wish};

// ANCHOR: controls
/// The devices, the lamps and the autopilots of the ship of the pilot.
#[derive(Default)]
pub(super) struct Controls;

impl Window for Controls {
    fn size(&self) -> [f32; 2] {
        [380.0, 560.0]
    }

    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let Some(ship) = world.resource::<Focus>().0 else {
            ui.label("You are in no ship.");
            return None;
        };
        let mut order = None;
        ui.strong(things::name(world, Some(ship)));
        ScrollArea::vertical().show(ui, |ui| {
            let orders = [
                devices(ui, world, ship),
                lamps(ui, world, ship),
                autopilots(ui, world, ship),
                ports(ui, Cockpit { world, ship }),
            ];
            let orders = orders.into_iter().flatten().map(Order::Ship);
            order = orders.chain(arm(ui, world, ship)).next();
        });
        order.map(Wish::Ship)
    }
}

/// Everything that opens and closes.
fn devices(ui: &mut Ui, world: &World, ship: Entity) -> Option<ShipOrder> {
    let Switches(switches) = world.get::<Switches>(ship)?;
    let states = world.get::<AnimationStates>(ship)?.states();
    let mut order = None;
    Grid::new("devices").num_columns(4).show(ui, |ui| {
        for switch in switches {
            let state = states.get(switch.animation).copied().unwrap_or(0.0);
            ui.label(switch.name());
            ui.add(ProgressBar::new(state as f32).desired_width(60.0));
            for (turn, name) in [(Turn::Open, "Open"), (Turn::Close, "Close")] {
                if ui.button(name).clicked() {
                    order = Some(ShipOrder::Operate(switch.device, turn));
                }
            }
            ui.end_row();
        }
    });
    order
}
// ANCHOR_END: controls

fn lamps(ui: &mut Ui, world: &World, ship: Entity) -> Option<ShipOrder> {
    let lamps = world.get::<Lamps>(ship)?;
    let mut order = None;
    ui.separator();
    for (lamp, name) in [
        (Lamp::Navigation, "Navigation lights"),
        (Lamp::Collision, "Beacon"),
        (Lamp::Strobe, "Strobe"),
        (Lamp::Port, "Light at the docking port"),
        (Lamp::Docking, "Search light for docking"),
        (Lamp::Landing, "Search light for landing"),
    ] {
        let mut is_lit = lamps.lit.contains(&lamp);
        if has(lamps, lamp) && ui.checkbox(&mut is_lit, name).changed() {
            order = Some(ShipOrder::Put(Toggle::Lamp(lamp), is_lit));
        }
    }
    order
}

/// Whether the ship has a lamp for this switch.
fn has(lamps: &Lamps, lamp: Lamp) -> bool {
    let mut beacons = lamps.beacons.iter().map(|beacon| beacon.lamp);
    let mut lights = lamps.lights.iter().map(|(light, _)| light.source);
    beacons.any(|other| other == lamp)
        || lights.any(|source| source == Source::Lamp(lamp))
}

fn autopilots(ui: &mut Ui, world: &World, ship: Entity) -> Option<ShipOrder> {
    let autopilot = world.get::<Autopilot>(ship)?;
    let mut order = None;
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        for program in [
            Program::KillRotation,
            Program::HoldLevel,
            Program::Toward(Direction::Prograde),
            Program::Toward(Direction::Retrograde),
            Program::Toward(Direction::Normal),
            Program::Toward(Direction::Antinormal),
            Program::HoldAltitude,
        ] {
            let is_on = autopilot.is_on(program);
            if ui.selectable_label(is_on, program.to_string()).clicked() {
                order = Some(ShipOrder::Autopilot(program));
            }
        }
    });
    if let Some(small) = world.get::<SmallThrusters>(ship) {
        let words = format!("Small thrusters: {small}");
        if ui.button(words).clicked() {
            order = Some(ShipOrder::ChangeThrusterMode);
        }
    }
    order
}

// ANCHOR: arm
/// The joints of a robot arm, with buttons that move them as long as they are held, and
/// what its hand can do. C++: `RMSDialog::OnDraw`.
fn arm(ui: &mut Ui, world: &World, ship: Entity) -> Option<Order> {
    let arm = world.get::<Arm>(ship)?;
    let states = world.get::<AnimationStates>(ship)?.states();
    let mut order = None;
    ui.separator();
    Grid::new("arm").num_columns(4).show(ui, |ui| {
        let names = [
            "Shoulder, sideways",
            "Shoulder, up",
            "Elbow",
            "Wrist, up",
            "Wrist, sideways",
            "Wrist, around itself",
        ];
        for ((joint, name), state) in Joint::ALL.into_iter().zip(names).zip(ARM) {
            ui.label(name);
            let state = states.get(state).copied().unwrap_or(0.0);
            ui.add(ProgressBar::new(state as f32).desired_width(60.0));
            let lever = Lever::Joint(joint);
            for (sign, control) in
                [("–", Control::Lower(lever)), ("+", Control::Raise(lever))]
            {
                if ui.button(sign).is_pointer_button_down_on() {
                    order = Some(Order::Hold(control));
                }
            }
            ui.end_row();
        }
    });
    ui.horizontal(|ui| {
        for (name, about, what) in [
            (
                "Hand",
                "Takes a satellite, or lets it go",
                ShipOrder::Grapple,
            ),
            (
                "Bay",
                "The same with the clamp in the bay",
                ShipOrder::Arrest,
            ),
        ] {
            if ui.button(name).on_hover_text(about).clicked() {
                order = Some(Order::Ship(what));
            }
        }
        if ui.selectable_label(arm.folds, "Fold").clicked() {
            order = Some(Order::Ship(ShipOrder::FoldArm));
        }
    });
    order
}
// ANCHOR_END: arm

/// The ports to which something is docked.
fn ports(ui: &mut Ui, cockpit: Cockpit) -> Option<ShipOrder> {
    let ports = cockpit.ports(cockpit.ship);
    let partners = ports.filter_map(|port| {
        let DockedTo(other) = cockpit.world.get::<DockedTo>(port)?;
        cockpit.ship_of(*other)
    });
    let names = partners.map(|ship| things::name(cockpit.world, Some(ship)));
    let names: Vec<_> = names.collect();
    if names.is_empty() {
        return None;
    }
    ui.separator();
    ui.label(format!("Docked to {}", names.join(", ")));
    ui.button("Undock").clicked().then_some(ShipOrder::Undock)
}
