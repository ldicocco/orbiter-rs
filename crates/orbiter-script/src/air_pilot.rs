//! The script that flies for the autopilot on the panel of the Delta-glider.
//!
//! Port of: Src/Vessel/DeltaGlider/AAPSubsys.cpp, Src/Vessel/DeltaGlider/DGLua.cpp

use bevy::prelude::*;
use orbiter_sim::SimStep;
use orbiter_sim::air_pilot::{AirPilot, Goal};
use orbiter_sim::modules::Moment;
use orbiter_sim::playback::is_playing;

use crate::scripts::{self, Script};

// ANCHOR: hire
/// The file with the autopilot, in the folder `Script` of the original.
pub(crate) const FILE: &str = "DG/aap";

/// The script that flies a ship, and what the pilot has told it last.
#[derive(Component)]
struct Hired {
    script: Entity,
    told: AirPilot,
}

/// What somebody would type to change something, and nothing to turn it off.
fn line(pilot: &AirPilot, goal: Goal) -> String {
    let (word, value) = match goal {
        Goal::Altitude => ("alt", pilot.value(goal)),
        Goal::Speed => ("spd", pilot.value(goal)),
        Goal::Heading => ("hdg", pilot.value(goal).to_degrees()),
    };
    let value = if pilot.is_on(goal) {
        value.to_string()
    } else {
        String::new()
    };
    format!("aap.{word}({value})")
}

/// Types what the pilot has changed on the panel. The first change starts the script.
/// C++: `AAP::SetValue`, `AAP::SetActive`.
pub(crate) fn tell(world: &mut World) {
    let mut ships = world.query::<(Entity, &AirPilot, Option<&Hired>)>();
    let changed = ships.iter(world).filter_map(|(ship, pilot, hired)| {
        // Somebody can have ended the script, and a new one knows nothing.
        let hired = hired.filter(|hired| world.get::<Script>(hired.script).is_some());
        let old = hired.map_or_else(AirPilot::default, |hired| hired.told);
        let has_changed = |goal: &Goal| {
            let [old, new] = [&old, pilot].map(|it| (it.is_on(*goal), it.value(*goal)));
            // A number counts only while the autopilot holds it.
            old.0 != new.0 || new.0 && old.1 != new.1
        };
        let goals: Vec<_> = Goal::ALL.into_iter().filter(has_changed).collect();
        let script = hired.map(|hired| hired.script);
        (!goals.is_empty()).then_some((ship, *pilot, script, goals))
    });
    for (ship, pilot, script, goals) in changed.collect::<Vec<_>>() {
        if is_playing(world, ship) {
            continue;
        }
        let script = script.unwrap_or_else(|| {
            let name = world.get::<Name>(ship).map_or("", Name::as_str);
            let name = format!("{name} autopilot");
            scripts::open_for(world, &name, Some(ship))
        });
        if let Some(mut script) = world.get_mut::<Script>(script) {
            for goal in goals {
                script.enter(&line(&pilot, goal));
            }
        }
        let told = pilot;
        world.entity_mut(ship).insert(Hired { script, told });
    }
}

/// Without its ship, the script has nothing to do.
fn dismiss(ship: On<Remove<Hired>>, hired: Query<&Hired>, mut commands: Commands) {
    if let Ok(hired) = hired.get(ship.entity) {
        commands.entity(hired.script).try_despawn();
    }
}
// ANCHOR_END: hire

pub(crate) fn plugin(app: &mut App) {
    app.add_observer(dismiss)
        .add_systems(SimStep, tell.in_set(Moment::Steer).before(scripts::work));
}
