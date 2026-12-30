//! The light inside a cockpit: labels that shine, and a lamp above the pilot.
//!
//! Port of: Src/Vessel/DeltaGlider/LightSubsys.cpp

use bevy::prelude::*;
use orbiter_core::config::Mistake;
use orbiter_core::scenario::Notes;

// ANCHOR: light
/// What shines in a cockpit. C++: `InstrumentLight`, `CockpitLight`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct CockpitLight {
    /// Whether the labels of the instruments shine.
    pub labels: bool,
    /// The number of their color. Only a scenario can change it. C++: `light_col`.
    color: u8,
    /// How bright they are, from 0 to 1.
    label_level: f64,
    /// The lamp above the pilot.
    pub lamp: Option<Flood>,
    /// How bright it is, from 0 to 1.
    lamp_level: f64,
}

/// The color of the lamp. Red light leaves the eyes used to the dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flood {
    /// To see everything.
    White,
    /// To see the stars, too.
    Red,
}

/// Something that a knob makes brighter or darker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dimmer {
    /// The labels.
    Labels,
    /// The lamp.
    Lamp,
}

impl Default for CockpitLight {
    fn default() -> Self {
        Self {
            labels: false,
            color: 0,
            label_level: 0.5,
            lamp: None,
            lamp_level: 0.7,
        }
    }
}

impl CockpitLight {
    /// How far a knob is turned, from 0 to 1.
    pub fn level(&self, dimmer: Dimmer) -> f64 {
        match dimmer {
            Dimmer::Labels => self.label_level,
            Dimmer::Lamp => self.lamp_level,
        }
    }

    /// Turns a knob by a part of its way. C++: `InstrumentLight::ModBrightness`.
    pub fn dim(&mut self, dimmer: Dimmer, by: f64) {
        let level = match dimmer {
            Dimmer::Labels => &mut self.label_level,
            Dimmer::Lamp => &mut self.lamp_level,
        };
        *level = (*level + by).clamp(0.0, 1.0);
    }

    /// The color in which the labels shine, if they do. At 0, they are not quite dark.
    /// C++: `InstrumentLight::SetLight`.
    pub fn shining_labels(&self) -> Option<[f64; 3]> {
        const COLORS: [[f64; 3]; 3] =
            [[0.35, 1.0, 0.35], [1.0, 0.7, 0.15], [0.6, 0.6, 1.0]];
        let color = COLORS[usize::from(self.color).min(COLORS.len() - 1)];
        let level = 0.2 + 0.8 * self.label_level;
        self.labels.then(|| color.map(|part| part * level))
    }

    /// The light of the lamp, if it is on. C++: `CockpitLight::SetLight`.
    pub fn shining_lamp(&self) -> Option<[f64; 3]> {
        let color = match self.lamp? {
            Flood::White => [1.0; 3],
            Flood::Red => [0.6, 0.05, 0.0],
        };
        let level = 0.2 + 0.8 * self.lamp_level;
        Some(color.map(|part| part * level))
    }
}
// ANCHOR_END: light

// ANCHOR: notes
impl CockpitLight {
    /// Reads lines such as `INSTRLIGHT 1 0 0.50` and `FLOODLIGHT 2 0.70`.
    pub(crate) fn read(notes: &Notes) -> Result<Self, Mistake> {
        let rest = Self::default();
        let labels = notes.read("INSTRLIGHT", |line| line.numbers())?;
        let [is_on, color, label_level] =
            labels.unwrap_or([0.0, 0.0, rest.label_level]);
        let lamp = notes.read("FLOODLIGHT", |line| line.numbers())?;
        let [lamp, lamp_level] = lamp.unwrap_or([0.0, rest.lamp_level]);
        Ok(Self {
            labels: is_on != 0.0,
            color: color.clamp(0.0, 2.0) as u8,
            label_level: label_level.clamp(0.0, 1.0),
            lamp: match lamp {
                1.0 => Some(Flood::White),
                2.0 => Some(Flood::Red),
                _ => None,
            },
            lamp_level: lamp_level.clamp(0.0, 1.0),
        })
    }

    /// Writes them, if something is not as usual.
    pub(crate) fn write(&self, notes: &mut Notes) {
        let rest = Self::default();
        let labels = |light: &Self| (light.labels, light.color, light.label_level);
        if labels(self) == labels(&rest) {
            notes.remove("INSTRLIGHT");
        } else {
            let is_on = u8::from(self.labels);
            let line = format_args!("{is_on} {} {:.2}", self.color, self.label_level);
            notes.set("INSTRLIGHT", line);
        }
        if (self.lamp, self.lamp_level) == (rest.lamp, rest.lamp_level) {
            notes.remove("FLOODLIGHT");
        } else {
            let lamp = match self.lamp {
                None => 0,
                Some(Flood::White) => 1,
                Some(Flood::Red) => 2,
            };
            notes.set("FLOODLIGHT", format_args!("{lamp} {:.2}", self.lamp_level));
        }
    }
}
// ANCHOR_END: notes

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scenario_remembers_the_light() {
        let mut notes = Notes::default();
        assert_eq!(CockpitLight::read(&notes), Ok(CockpitLight::default()));
        notes.set("INSTRLIGHT", "1 1 0.25");
        notes.set("FLOODLIGHT", "2 1.00");
        let mut light = CockpitLight::read(&notes).expect("numbers");
        assert_eq!(light.lamp, Some(Flood::Red));
        assert_eq!(light.shining_lamp(), Some([0.6, 0.05, 0.0]));
        let labels = light.shining_labels().expect("they are on");
        assert!((labels[0] - 0.4).abs() < 1e-12, "{labels:?}");
        let mut again = Notes::default();
        light.write(&mut again);
        assert_eq!(again.get("INSTRLIGHT"), Some("1 1 0.25"));
        assert_eq!(again.get("FLOODLIGHT"), Some("2 1.00"));

        light = CockpitLight::default();
        light.write(&mut again);
        assert_eq!(
            [again.get("INSTRLIGHT"), again.get("FLOODLIGHT")],
            [None; 2]
        );
        // A knob ends at both sides.
        light.dim(Dimmer::Lamp, 0.6);
        assert_eq!(light.level(Dimmer::Lamp), 1.0);
        light.dim(Dimmer::Lamp, -2.0);
        assert_eq!(light.level(Dimmer::Lamp), 0.0);
        assert_eq!(light.level(Dimmer::Labels), 0.5);
    }
}
