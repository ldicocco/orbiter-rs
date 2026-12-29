//! What a ship looks like, and the parts of it that move by themselves once they have begun.
//!
//! Port of: Src/Vessel/Common/Instrument.cpp
//! Not ported: the switches in the cockpit that start them (Volume 4)
//!
//! The simulation knows only the names of the meshes. Drawing them is the business of
//! `orbiter-view`.

use bevy::prelude::*;
use orbiter_core::animation::Animations;
use orbiter_core::config::Mistake;
use orbiter_core::glam::DVec3;
use orbiter_core::scenario::Notes;

use crate::{Clock, SimStep, StepPhase};

// ANCHOR: shape
/// How a ship looks.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Shape {
    /// The names of its meshes, and where they are.
    pub meshes: Vec<(String, DVec3)>,
    /// What moves on them.
    pub animations: Animations,
}

/// How far the animations of a [`Shape`] are. A program that wants to move something changes
/// only these numbers, and the picture follows.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct AnimationStates(pub Vec<Progress>);

/// The state of one animation. C++: `AnimState2`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Progress {
    /// From 0 to 1.
    pub state: f64,
    /// How much it changes in a second.
    pub speed: f64,
}
// ANCHOR_END: shape

impl From<&Animations> for AnimationStates {
    fn from(animations: &Animations) -> Self {
        let begin = animations.list.iter().map(|animation| Progress {
            state: animation.start,
            speed: 0.0,
        });
        Self(begin.collect())
    }
}

// ANCHOR: run
/// Moves what has begun to move, until it arrives. C++: `AnimState2::Process`.
fn run(clock: Res<Clock>, mut ships: Query<&mut AnimationStates>) {
    let seconds = clock.step();
    for mut states in &mut ships {
        if states.0.iter().all(|progress| progress.speed == 0.0) {
            continue;
        }
        for progress in &mut states.0 {
            let state = progress.state + progress.speed * seconds;
            progress.state = state.clamp(0.0, 1.0);
            if state != progress.state {
                progress.speed = 0.0;
            }
        }
    }
}
// ANCHOR_END: run

// ANCHOR: notes
impl AnimationStates {
    /// The states that a scenario gives, such as `GEAR 1 0`. What it does not mention begins
    /// as the design says. C++: `AnimState2::ParseScenarioLine`.
    pub fn read(animations: &Animations, notes: &Notes) -> Result<Self, Mistake> {
        let mut states = Self::from(animations);
        for (progress, animation) in states.0.iter_mut().zip(&animations.list) {
            let Some(word) = animation.word else { continue };
            let numbers = notes.read(word, |item| {
                let state = item.number()?;
                Ok((state, item.all_numbers().nth(1)))
            });
            if let Some((state, speed)) = numbers? {
                progress.state = state.clamp(0.0, 1.0);
                let speed = speed.unwrap_or(0.0);
                // At its end, an animation cannot go on.
                let is_over =
                    (speed > 0.0 && state >= 1.0) || (speed < 0.0 && state <= 0.0);
                progress.speed = if is_over { 0.0 } else { speed };
            }
        }
        Ok(states)
    }

    /// Writes them as they are now. An animation that is as in the design is not mentioned.
    /// C++: `AnimState2::SaveState`.
    pub fn write(&self, animations: &Animations, notes: &mut Notes) {
        let design = Self::from(animations);
        let states = self.0.iter().zip(&design.0);
        for ((progress, usual), animation) in states.zip(&animations.list) {
            let Some(word) = animation.word else { continue };
            let Progress { state, speed } = progress;
            if progress == usual {
                notes.remove(word);
            } else {
                notes.set(word, format_args!("{state:.4} {speed:.4}"));
            }
        }
    }

    /// The states alone, without their speeds.
    pub fn states(&self) -> Vec<f64> {
        self.0.iter().map(|progress| progress.state).collect()
    }
}
// ANCHOR_END: notes

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(SimStep, run.in_set(StepPhase::Publish));
}

#[cfg(test)]
mod tests {
    use orbiter_core::ships::delta_glider;

    use super::*;
    use crate::{SimulationPlugin, advance};

    // ANCHOR: test_gear
    #[test]
    fn the_gear_comes_out_and_stops() {
        let animations = delta_glider(false).animations;
        let mut notes = Notes::default();
        notes.set("GEAR", "0.4 0.15");
        let states = AnimationStates::read(&animations, &notes).expect("numbers");
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 60_000.0 });
        let ship = app.world_mut().spawn(states).id();
        let gear = |app: &App| app.world().get::<AnimationStates>(ship).unwrap().0[0];

        advance(app.world_mut(), 2.0);
        assert!((gear(&app).state - 0.7).abs() < 1e-12);
        advance(app.world_mut(), 3.0);
        let arrived = Progress {
            state: 1.0,
            speed: 0.0,
        };
        assert_eq!(gear(&app), arrived);

        let states = app.world().get::<AnimationStates>(ship).unwrap();
        states.write(&animations, &mut notes);
        assert_eq!(notes.get("GEAR"), Some("1.0000 0.0000"));
        assert_eq!(notes.get("NOSECONE"), None);
    }
    // ANCHOR_END: test_gear
}
