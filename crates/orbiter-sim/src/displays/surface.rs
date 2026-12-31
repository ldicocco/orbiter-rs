//! The Surface mode of a display.
//!
//! Port of: Src/Orbiter/MfdSurface.cpp
//!
//! What it shows is decided in [`orbiter_core::mfd::surface`].

use bevy::prelude::*;
use orbiter_core::elements::Orbit;
use orbiter_core::hud::Mode;
use orbiter_core::mfd::Button;
use orbiter_core::mfd::surface::{Facts, Speed, draw};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::Sketch;

use super::{About, Answer, Cockpit, Instrument, nothing};
use crate::air::{Envelope, Nearby};
use crate::hud::HeadUp;

// ANCHOR: mode
/// The Surface MFD. C++: `Instrument_Surface`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SurfaceMode {
    speed: Speed,
    /// The time, the speed that is shown and the vertical speed at the last look.
    last: Option<(f64, [f64; 2])>,
    /// How both have changed since the look before.
    accelerations: [f64; 2],
}

impl SurfaceMode {
    fn facts<'w>(&self, cockpit: Cockpit<'w>) -> Option<Facts<'w>> {
        let center = cockpit.center(cockpit.ship)?;
        let Nearby(around) = cockpit.world.get(cockpit.ship)?;
        let radius = cockpit.radius(center)?;
        let motion = cockpit.motion(cockpit.ship, center)?;
        let orbit = Orbit::from_state(motion, cockpit.mu(center)?);
        let turning_points = [
            orbit.periapsis_distance(),
            orbit.apoapsis_distance().unwrap_or(f64::INFINITY),
        ];
        Some(Facts {
            center: cockpit.name(center),
            around: (*around)?,
            atmosphere: cockpit.world.get::<Envelope>(center).map(|air| &air.0),
            orbital_speed: motion.velocity.length(),
            turning_points: turning_points.map(|distance| distance - radius),
            accelerations: self.accelerations,
        })
    }
}

impl Instrument for SurfaceMode {
    fn about(&self) -> About {
        About {
            name: "Surface",
            kind: "Surface",
            key: 'S',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 5] = [
            Button::new("IAS", 'I', ["Indicated airspeed", ""]),
            Button::new("TAS", 'T', ["True airspeed", ""]),
            Button::new("GS", 'G', ["Ground-relative", "speed"]),
            Button::new("OS", 'O', ["Orbital speed", ""]),
            Button::new("HUD", 'H', ["Copy data to HUD", ""]),
        ];
        &BUTTONS
    }

    fn observe(&mut self, cockpit: Cockpit) {
        let now = cockpit.clock().now();
        let speeds = self.facts(cockpit).map(|facts| {
            let speed = facts.speed(self.speed).unwrap_or(0.0);
            [speed, facts.around.velocity.y]
        });
        if let (Some(speeds), Some((then, before))) = (speeds, self.last) {
            if now == then {
                return;
            }
            // The time can also have jumped back.
            if now > then {
                let change =
                    |index: usize| (speeds[index] - before[index]) / (now - then);
                self.accelerations = [change(0), change(1)];
            }
        }
        self.last = speeds.map(|speeds| (now, speeds));
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        match self.facts(cockpit) {
            Some(facts) => draw(self.speed, &facts),
            None => nothing("Surface"),
        }
    }

    fn press(&mut self, key: char, world: &mut World, _ship: Entity) -> Answer {
        self.speed = match key {
            'I' => Speed::Indicated,
            'T' => Speed::True,
            'G' => Speed::Ground,
            'O' => Speed::Orbital,
            'H' => {
                let mut display = world.resource_mut::<HeadUp>();
                display.is_on = true;
                display.mode = Mode::Surface;
                return Answer::Done;
            }
            _ => return Answer::Ignored,
        };
        // Another speed is not an acceleration.
        self.last = None;
        Answer::Done
    }

    fn read(&mut self, notes: &Notes, _find: &dyn Fn(&str) -> Option<Entity>) {
        self.speed = match notes.get("SPDMODE") {
            Some("2") => Speed::True,
            Some("3") => Speed::Indicated,
            Some("4") => Speed::Orbital,
            _ => Speed::Ground,
        };
    }

    fn write(&self, notes: &mut Notes, _name: &dyn Fn(Entity) -> String) {
        let number = match self.speed {
            Speed::Ground => 1,
            Speed::True => 2,
            Speed::Indicated => 3,
            Speed::Orbital => 4,
        };
        notes.set("SPDMODE", number);
    }

    fn interval(&self) -> f64 {
        0.25
    }
}
// ANCHOR_END: mode

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bases::tests::airfield;
    use crate::jump::jump_to;
    use crate::{Clock, advance};

    #[test]
    fn a_jump_back_in_time_does_not_stop_the_accelerations() {
        let (mut app, _, ship) = airfield(0.0);
        let world = app.world_mut();
        let mut mode = SurfaceMode::default();
        mode.observe(Cockpit { world, ship });
        let date = world.resource::<Clock>().date();
        jump_to(world, date - 1.0);
        for _ in 0..2 {
            mode.observe(Cockpit { world, ship });
            advance(world, 0.1);
        }
        // The ship falls. This planet is small, but as heavy as the Earth.
        let [_, climb] = mode.accelerations;
        assert!((-399.0..-397.0).contains(&climb), "{climb}");
    }
}
