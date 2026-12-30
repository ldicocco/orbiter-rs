//! A list from which somebody chooses a ship, a body or a base.
//!
//! New: the original has a tree in the dialog `Select`, and a text field in most others.

use bevy::prelude::*;
use bevy_egui::egui::{ComboBox, TextEdit, Ui};
use orbiter_sim::bases::SurfaceBase;
use orbiter_sim::celestials::Celestial;
use orbiter_sim::ships::Ship;

// ANCHOR: things
/// What a list contains.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Ships, in the order of their names.
    Ships,
    /// The Sun, the planets and the moons, as they are in the catalogue.
    Bodies,
    /// The bases of all bodies, in the order of their names.
    Bases,
}

/// Everything of one kind, with its name.
pub(super) fn things(world: &World, kind: Kind) -> Vec<(String, Entity)> {
    match kind {
        Kind::Ships => {
            let ships = world.try_query_filtered::<(&Name, Entity), With<Ship>>();
            let ships = ships.into_iter().flat_map(|mut ships| {
                let ships = ships.iter(world);
                let ships = ships.map(|(name, ship)| (name.to_string(), ship));
                ships.collect::<Vec<_>>()
            });
            sorted(ships)
        }
        Kind::Bodies => {
            let Some(mut bodies) = world.try_query::<(&Celestial, &Name, Entity)>()
            else {
                return Vec::new();
            };
            let mut bodies: Vec<_> = bodies.iter(world).collect();
            bodies.sort_unstable();
            let bodies = bodies.into_iter();
            bodies
                .map(|(_, name, body)| (name.to_string(), body))
                .collect()
        }
        Kind::Bases => {
            let bases = world.try_query::<(&SurfaceBase, Entity)>();
            let bases = bases.into_iter().flat_map(|mut bases| {
                let bases = bases.iter(world);
                let bases =
                    bases.map(|(base, entity)| (base.base.name.clone(), entity));
                bases.collect::<Vec<_>>()
            });
            sorted(bases)
        }
    }
}

fn sorted(things: impl Iterator<Item = (String, Entity)>) -> Vec<(String, Entity)> {
    let mut things: Vec<_> = things.collect();
    things.sort_unstable();
    things
}

/// The name of a thing, or a dash if there is none.
pub(super) fn name(world: &World, thing: Option<Entity>) -> String {
    let thing = thing.and_then(|thing| world.get_entity(thing).ok());
    let name = thing.and_then(|thing| {
        let base = thing
            .get::<SurfaceBase>()
            .map(|base| base.base.name.clone());
        base.or_else(|| thing.get::<Name>().map(ToString::to_string))
    });
    name.unwrap_or_else(|| "–".to_owned())
}
// ANCHOR_END: things

// ANCHOR: choose
/// A list that opens on a click. A few letters make it shorter. The answer is whether
/// somebody has chosen something else.
pub(super) fn choose(
    ui: &mut Ui,
    id: &str,
    world: &World,
    kinds: &[Kind],
    chosen: &mut Option<Entity>,
) -> bool {
    let before = *chosen;
    let search = ui.id().with(id).with("search");
    let list = ComboBox::from_id_salt(id)
        .selected_text(name(world, before))
        .width(170.0)
        .height(320.0);
    list.show_ui(ui, |ui| {
        let mut words: String =
            ui.data(|data| data.get_temp(search)).unwrap_or_default();
        ui.add(
            TextEdit::singleline(&mut words)
                .hint_text("Search")
                .desired_width(150.0),
        );
        let wanted = words.to_lowercase();
        ui.data_mut(|data| data.insert_temp(search, words));
        for kind in kinds {
            let mut things = things(world, *kind);
            things.retain(|(name, _)| name.to_lowercase().contains(&wanted));
            if things.is_empty() {
                continue;
            }
            ui.weak(match kind {
                Kind::Ships => "Ships",
                Kind::Bodies => "Sun, planets and moons",
                Kind::Bases => "Bases",
            });
            for (name, thing) in things {
                ui.selectable_value(chosen, Some(thing), name);
            }
        }
    });
    *chosen != before
}
// ANCHOR_END: choose
