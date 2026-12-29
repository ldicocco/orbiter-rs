//! Lamps on the ground: along a runway, before it, and beside it for the glide slope.
//!
//! Port of: Src/Orbiter/Baseobj.cpp

use glam::DVec3;

use super::Fields;
use super::shapes::Land;
use crate::config::Mistake;

// ANCHOR: lights
/// The lamps of a runway. C++: `RunwayLights`.
#[derive(Clone, Debug, PartialEq)]
pub struct RunwayLights {
    /// The two ends of the runway, in meters.
    pub ends: [DVec3; 2],
    /// Its width, in meters.
    pub width: f64,
    /// How many lamps are on each side.
    pub count: u32,
    /// The lamps that show the glide slope by their colors.
    pub papi: Option<Papi>,
    /// The lamps that show it by their places.
    pub vasi: Option<Vasi>,
}

/// Four lamps on each side of the runway. The higher a ship is, the more of them it sees
/// white: two on the glide slope. ("Precision Approach Path Indicator".)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Papi {
    /// The angle of the glide slope, in radians.
    pub slope: f64,
    /// By which angle a ship has to be higher to see one more white lamp, in radians.
    pub step: f64,
    /// Where they are, in meters behind the beginning of the runway.
    pub place: f64,
}

/// White lamps on posts before a red bar. On the glide slope they are at the same height
/// for the eye. ("Visual Approach Slope Indicator".)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vasi {
    /// The angle of the glide slope, in radians.
    pub slope: f64,
    /// How far the lamps are before the bar, in meters.
    pub gap: f64,
    /// Where the bar is, in meters behind the beginning of the runway.
    pub place: f64,
}

/// A row of lamps. C++: `BeaconArray`.
#[derive(Clone, Debug, PartialEq)]
pub struct BeaconRow {
    /// Its two ends, in meters.
    pub ends: [DVec3; 2],
    /// How many lamps it has.
    pub count: u32,
    /// Their size.
    pub size: f64,
    /// Their color: red, green and blue, from 0 to 1.
    pub color: [f64; 3],
}
// ANCHOR_END: lights

impl RunwayLights {
    pub(super) fn read(fields: &Fields) -> Result<Self, Mistake> {
        let papi = fields.numbers("PAPI")?;
        let vasi = fields.numbers("VASI")?;
        Ok(Self {
            ends: fields.ends()?,
            width: fields.number("WIDTH")?.unwrap_or(20.0),
            count: fields.count("COUNT1")?.unwrap_or(40).max(2),
            papi: papi.map(|[slope, step, place]| Papi {
                slope: f64::to_radians(slope),
                step: f64::to_radians(step),
                place,
            }),
            vasi: vasi.map(|[slope, gap, place]| Vasi {
                slope: f64::to_radians(slope),
                gap,
                place,
            }),
        })
    }
}

impl BeaconRow {
    pub(super) fn read(fields: &Fields) -> Result<Self, Mistake> {
        Ok(Self {
            ends: fields.ends()?,
            count: fields.count("COUNT")?.unwrap_or(10),
            size: fields.number("SIZE")?.unwrap_or(1.0),
            color: fields.numbers("COL")?.unwrap_or([1.0; 3]),
        })
    }

    /// Its lamps.
    pub fn lamps(&self, land: &Land) -> impl Iterator<Item = Lamp> {
        let last = f64::from(self.count.max(2) - 1);
        (0..self.count).map(move |index| {
            let place = self.ends[0].lerp(self.ends[1], f64::from(index) / last);
            Lamp {
                place: place + DVec3::Y * land.ground(place),
                color: self.color,
                size: self.size,
            }
        })
    }
}

/// A lamp that shines now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    /// Its place in the axes of the base.
    pub place: DVec3,
    /// Its color: red, green and blue.
    pub color: [f64; 3],
    /// Its size.
    pub size: f64,
}

/// Who looks at the lamps, and when.
#[derive(Clone, Copy, Debug)]
pub struct Viewer {
    /// The place of the eye, in the axes of the base.
    pub eye: DVec3,
    /// The direction in which it looks.
    pub look: DVec3,
    /// The sine of the angle between the Sun and the horizon.
    pub sun: f64,
    /// The time in seconds.
    pub time: f64,
}

const WHITE: [f64; 3] = [1.0; 3];
const RED: [f64; 3] = [1.0, 0.0, 0.0];

// ANCHOR: papi
impl Papi {
    /// How many of its four lamps are white for somebody who sees them at this angle
    /// above the ground, in radians.
    pub fn whites(&self, angle: f64) -> usize {
        // `as` cuts off the decimals and turns everything below zero into zero.
        (((angle - self.slope) / self.step + 2.5) as usize).min(4)
    }
}
// ANCHOR_END: papi

// ANCHOR: lamps
impl RunwayLights {
    /// The lamps that shine now, as this viewer sees them. They always greet a ship that
    /// comes along the runway, from whichever side. C++: `RunwayLights::Update`.
    // DIVERGES: every lamp stands a meter above the ground. The original takes the
    // height in the file, which in old bases already has the correction for the round
    // globe in it, and corrects it a second time. Its lamps can be twenty meters below
    // the runway.
    pub fn lamps(&self, land: &Land, viewer: &Viewer) -> Vec<Lamp> {
        let [mut near, mut far] = self.ends.map(|end| end.with_y(0.0));
        if viewer.look.dot(far - near) < 0.0 {
            (near, far) = (far, near);
        }
        let along = (far - near).normalize_or_zero();
        let right = DVec3::new(along.z, 0.0, -along.x);
        let edge = right * self.width / 2.0;
        let lamp = |place: DVec3, height: f64, color, size| Lamp {
            place: place.with_y(land.ground(place) + 1.0 + height),
            color,
            size,
        };
        let white = |place| lamp(place, 0.0, WHITE, 1.0);
        let mut lamps = Vec::new();

        let gap = (far - near) / f64::from(2 * self.count - 2);
        if viewer.sun < 0.2 {
            let row = |start: DVec3, gap: DVec3, count: u32| {
                let places =
                    (0..count).map(move |index| start + gap * f64::from(index));
                places.map(|place| lamp(place, 0.0, WHITE, 0.5))
            };
            lamps.extend(row(near, gap, 2 * self.count - 1));
            lamps.extend(row(near + edge, 2.0 * gap, self.count));
            lamps.extend(row(near - edge, 2.0 * gap, self.count));
        }
        // Six lamps lead to the runway, and a flash runs along them ten times a second.
        lamps.extend((1..=6).map(|index| white(near - 4.0 * gap * f64::from(index))));
        let flash = 15.5 - (viewer.time * 10.0).floor().rem_euclid(16.0);
        lamps.push(white(near - 4.0 * gap * flash));
        // Seven red ones say where it ends.
        lamps.extend(
            (-3..=3)
                .map(|index| lamp(far + edge * f64::from(index) / 1.5, 0.0, RED, 1.0)),
        );

        if let Some(papi) = &self.papi {
            let middle = near + along * papi.place;
            let height = viewer.eye.y - land.ground(middle);
            let distance = (middle - viewer.eye).dot(along).abs();
            let whites = papi.whites(height.atan2(distance));
            for index in 0..4 {
                // The lamps on the outside become white first.
                let color = if index >= 4 - whites { WHITE } else { RED };
                let aside = 3.0 * edge + right * 20.0 * index as f64;
                lamps.extend(
                    [aside, -aside].map(|at| lamp(middle + at, 0.0, color, 1.0)),
                );
            }
        }
        if let Some(vasi) = &self.vasi {
            let bar = near + along * vasi.place + 2.0 * edge;
            let height = vasi.gap * vasi.slope.tan();
            lamps.extend([0.0, 7.0, 14.0].map(|aside| {
                let place = bar - along * vasi.gap + right * aside;
                lamp(place, 1.0 + height, WHITE, 1.0)
            }));
            // The original draws the bar as a red rectangle, 60 meters wide.
            lamps.extend((0..=15).map(|index| {
                lamp(bar + right * 4.0 * f64::from(index), 1.0, RED, 1.0)
            }));
        }
        lamps
    }
}
// ANCHOR_END: lamps
