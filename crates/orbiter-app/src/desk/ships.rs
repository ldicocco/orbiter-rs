//! The window with all ships, to change to another one.
//!
//! Port of: Src/Orbiter/DlgFocus.cpp

use bevy::prelude::*;
use bevy_egui::egui::{Grid, ScrollArea, TextEdit, Ui};
use orbiter_core::units::{Distance, measured};
use orbiter_sim::displays::Cockpit;
use orbiter_sim::docking::DockedTo;
use orbiter_sim::ground::Landed;
use orbiter_sim::loading::VesselClass;
use orbiter_sim::pilot::{Focus, Pilot};
use orbiter_view::input::Tool;

use super::Window;
use super::things::{self, Kind, things};
use crate::control::{Before, Order as ShipOrder, Wish};
use crate::work::Work;

// ANCHOR: ships
/// In which order the ships are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Order {
    #[default]
    Name,
    Distance,
    Class,
    Place,
}

/// The list of the ships. C++: `DlgFocus`.
#[derive(Default)]
pub(super) struct Ships {
    search: String,
    order: Order,
}

/// A row of the list.
struct Row {
    ship: Entity,
    name: String,
    class: String,
    place: String,
    /// The distance from the ship of the pilot, in meters.
    away: Option<f64>,
}

impl Row {
    fn new(cockpit: Cockpit, name: String, ship: Entity) -> Self {
        let Cockpit { world, ship: own } = cockpit;
        let class = world.get::<VesselClass>(ship);
        let center = things::name(world, cockpit.center(ship));
        let mut ports = cockpit.ports(ship);
        let partner = ports.find_map(|port| {
            let DockedTo(other) = world.get::<DockedTo>(port)?;
            cockpit.ship_of(*other)
        });
        let place = match partner {
            Some(partner) => {
                format!("docked to {}", things::name(world, Some(partner)))
            }
            None if world.get::<Landed>(ship).is_some() => format!("on {center}"),
            None => format!("around {center}"),
        };
        let from = cockpit.place(own);
        let to = cockpit.place(ship).filter(|_| ship != own);
        Self {
            ship,
            name,
            class: class.map(|class| class.0.clone()).unwrap_or_default(),
            place,
            away: from.zip(to).map(|(from, to)| from.distance(to)),
        }
    }
}

impl Window for Ships {
    fn size(&self) -> [f32; 2] {
        [460.0, 320.0]
    }

    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let mut wish = None;
        let focus = world.resource::<Focus>().0;
        ui.horizontal(|ui| {
            let search = TextEdit::singleline(&mut self.search).hint_text("Search");
            ui.add(search.desired_width(120.0));
            ui.weak("by");
            for (order, name) in [
                (Order::Name, "name"),
                (Order::Distance, "distance"),
                (Order::Class, "class"),
                (Order::Place, "place"),
            ] {
                ui.selectable_value(&mut self.order, order, name);
            }
        });
        ui.separator();
        let cockpit = Cockpit {
            world,
            ship: focus.unwrap_or(Entity::PLACEHOLDER),
        };
        let wanted = self.search.to_lowercase();
        let ships = things(world, Kind::Ships).into_iter();
        let mut rows: Vec<_> = ships
            // Some things fly, but nobody can sit in them.
            .filter(|(_, ship)| world.get::<Pilot>(*ship).is_some())
            .map(|(name, ship)| Row::new(cockpit, name, ship))
            .filter(|row| {
                let words = format!("{} {} {}", row.name, row.class, row.place);
                words.to_lowercase().contains(&wanted)
            })
            .collect();
        match self.order {
            Order::Name => {}
            Order::Class => rows.sort_by(|one, other| one.class.cmp(&other.class)),
            Order::Place => rows.sort_by(|one, other| one.place.cmp(&other.place)),
            Order::Distance => rows.sort_by(|one, other| {
                let away = |row: &Row| row.away.unwrap_or(0.0);
                away(one).total_cmp(&away(other))
            }),
        }
        ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
            Grid::new("ships")
                .num_columns(4)
                .striped(true)
                .show(ui, |ui| {
                    for row in rows {
                        if ui
                            .selectable_label(focus == Some(row.ship), &row.name)
                            .clicked()
                        {
                            wish = Some(Wish::Work(Work::Board(row.ship)));
                        }
                        ui.label(&row.class);
                        ui.label(&row.place);
                        let away = row.away.map(|away| measured(Distance(away), "m"));
                        ui.label(away.unwrap_or_default());
                        ui.end_row();
                    }
                });
        });
        ui.separator();
        ui.horizontal(|ui| {
            let before = world.get_resource::<Before>().and_then(|before| before.0);
            if let Some(before) = before
                && ui
                    .button(format!("Back to {}", things::name(world, Some(before))))
                    .clicked()
            {
                wish = Some(Wish::Ship(ShipOrder::ShipBefore));
            }
            if ui.button("Controls of the ship").clicked() {
                wish = Some(Wish::Work(Work::Open(Tool::Controls)));
            }
        });
        wish
    }
}
// ANCHOR_END: ships
