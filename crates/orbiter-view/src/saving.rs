//! What a scenario says about the camera and about the cockpit around the pilot.
//!
//! Port of: Src/Orbiter/Camera.cpp, Src/Orbiter/Pane.cpp

use bevy::prelude::*;
use orbiter_core::blocks::{block, exchange};
use orbiter_core::camera::{Preset, Setting, Tied, Tracker};
use orbiter_core::config::Config;
use orbiter_core::scenario::Notes;

use crate::camera::{Observer, Tie};
use crate::panels::{Deck, Interior};

/// The views that somebody wants to have again. C++: `Camera::preset`.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Presets(pub Vec<Preset>);

// ANCHOR: setting
impl Observer {
    /// The camera as a scenario describes it, or none if it looks at nothing.
    pub fn setting(&self, names: impl Fn(Entity) -> Option<String>) -> Option<Setting> {
        let target = names(self.target()?)?;
        let (tracker, mode) = match self.tie {
            Tie::Track(tracker, other) => {
                (tracker, Tied::Track(tracker.mode(), other.and_then(names)))
            }
            Tie::Ground(planet, observer) => {
                (Tracker::default(), Tied::Ground(names(planet)?, observer))
            }
            Tie::Cockpit(_) => {
                let tracker = Tracker::default();
                (tracker, Tied::Track(tracker.mode(), None))
            }
        };
        Some(Setting {
            target: Some(target),
            external: self.cockpit().is_none(),
            tracker,
            mode,
            aperture: self.aperture,
        })
    }
}

/// What the camera of a scenario is tied to, if everything is there that it names.
pub fn tie(
    setting: &Setting,
    mut find: impl FnMut(&str) -> Option<Entity>,
) -> Option<Tie> {
    match &setting.mode {
        Tied::Ground(name, observer) => Some(Tie::Ground(find(name)?, *observer)),
        Tied::Track(mode, name) => {
            let other = name.as_deref().and_then(find);
            Some(Tie::Track(setting.tracker.tied(*mode), other))
        }
    }
}

/// Exchanges the blocks about the camera and the cockpit in the text of a scenario.
/// C++: `Camera::Write`, `Pane::Write`.
pub fn save(world: &World, text: &str) -> String {
    /// Everything that comes after the camera.
    const NEXT: [&str; 5] = ["HUD", "MFD", "PANEL", "VC", "SHIPS"];
    let names = |thing| world.get::<Name>(thing).map(ToString::to_string);
    let observer = world.get_resource::<Observer>();
    let Some(setting) = observer.and_then(|observer| observer.setting(names)) else {
        return text.to_owned();
    };
    let config = Config::parse(text);
    let old = config.list("CAMERA").unwrap_or_default().iter();
    // The presets are a list in the list, and come last.
    let old = old.take_while(|line| !line.entry().is("BEGIN_PRESET"));
    let mut notes: Notes = old.map(|line| line.entry()).collect();
    setting.write(&mut notes);
    let presets = world.get_resource::<Presets>();
    let presets = presets.map_or(&[][..], |Presets(all)| all);
    let lines: String = presets.iter().map(|one| format!("    {one}\n")).collect();
    let lines = match lines.as_str() {
        "" => String::new(),
        lines => format!("  BEGIN_PRESET\n{lines}  END_PRESET\n"),
    };
    let camera = block("CAMERA", "", format_args!("{notes}{lines}"));
    let text = exchange(text, &["CAMERA"], &camera, &NEXT);

    let deck = world.get_resource::<Deck>();
    let around = match deck.map(|deck| deck.interior) {
        Some(Interior::Panel(_)) => block("PANEL", "", ""),
        Some(Interior::Room(_)) => block("VC", "", ""),
        Some(Interior::Glass) | None => String::new(),
    };
    exchange(&text, &["PANEL", "VC"], &around, &NEXT[4..])
}
// ANCHOR_END: setting

#[cfg(test)]
mod tests {
    use orbiter_core::camera::{GroundObserver, Heading, TrackMode};

    use super::*;

    #[test]
    fn a_camera_is_found_again() {
        let mut world = World::new();
        let [ship, moon] = ["GL-01", "Moon"].map(|n| world.spawn(Name::new(n)).id());
        let old = "BEGIN_CAMERA\n  TARGET Earth\nEND_CAMERA\n\nBEGIN_VC\nEND_VC\n\n\
                   BEGIN_SHIPS\nEND_SHIPS\n";
        // Without a camera nothing changes.
        assert_eq!(save(&world, old), old);
        let heading = Heading {
            azimuth: 0.5,
            elevation: -0.25,
        };
        let tracker = Tracker::new(3.0, heading).tied(TrackMode::TargetTo);
        let ground = GroundObserver {
            longitude: 1.0,
            latitude: 0.5,
            altitude: 2.0,
            heading: None,
        };
        for tie in [Tie::Track(tracker, Some(moon)), Tie::Ground(moon, ground)] {
            let mut observer = Observer::default();
            observer.jump_to(ship);
            observer.tie = tie;
            world.insert_resource(observer);
            let text = save(&world, old);
            let setting = Setting::read(&Config::parse(&text)).expect("a good block");
            let setting = setting.expect("a block");
            assert_eq!(setting.target.as_deref(), Some("GL-01"));
            assert!(setting.external);
            match (tie, setting.mode) {
                (Tie::Track(..), Tied::Track(mode, other)) => {
                    assert_eq!(mode, TrackMode::TargetTo);
                    assert_eq!(other.as_deref(), Some("Moon"));
                    assert_eq!(setting.tracker.distance, 3.0);
                }
                (Tie::Ground(..), Tied::Ground(planet, seen)) => {
                    assert_eq!(planet, "Moon");
                    assert!((seen.longitude - 1.0).abs() < 1e-7);
                }
                (tie, mode) => panic!("{tie:?} became {mode:?}"),
            }
            assert!(!text.contains("VC"), "there is no deck");
        }
        // With a view that somebody likes.
        let preset = Preset(Setting {
            target: Some("Moon".to_owned()),
            external: true,
            tracker: Tracker::default(),
            mode: Tied::Track(TrackMode::GlobalFrame, None),
            aperture: default(),
        });
        world.insert_resource(Presets(vec![preset.clone()]));
        let once = save(&world, old);
        assert!(once.contains(&format!("  BEGIN_PRESET\n    {preset}\n  END_PRESET")));
        assert_eq!(save(&world, &once), once, "and not twice");
        // Behind an instrument panel.
        let mut observer = Observer::default();
        observer.sit_down(ship);
        world.insert_resource(observer);
        let mut deck = Deck::default();
        deck.interior = Interior::Panel(0);
        world.insert_resource(deck);
        let text = save(&world, old);
        assert!(text.contains("  MODE Cockpit\n"));
        let blocks = "END_CAMERA\n\nBEGIN_PANEL\nEND_PANEL\n\nBEGIN_SHIPS\nEND_SHIPS\n";
        assert!(text.ends_with(blocks), "{text}");
    }
}
