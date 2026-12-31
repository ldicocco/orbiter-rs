//! What the air does to a ship: lift and drag of its wings, of its rudders and of
//! everything that sticks out, and the brake on every turn.
//!
//! All directions are along the ship's axes, and torques are those of a left-handed
//! frame: the force times the place, in this order.
//!
//! Port of: Src/Orbiter/Vessel.cpp, Src/Orbiter/OrbiterAPI.cpp
//! Not ported: a wing whose module computes all six forces and torques at once
//!   (`FORCE_AND_MOMENT`), which no ship of the original has; the Reynolds number, which no
//!   ship uses; the torques of the old flight model, which are zero in every file
//!
//! Here a wing is a table and a few numbers. In the original it is a function of the
//! module. For ships whose authors have such a function, there is a wind tunnel.

use std::f64::consts::PI;
use std::ops::Add;
use std::sync::Arc;

use glam::DVec3;
use serde::Deserialize;

// ANCHOR: coefficients
/// The three numbers that describe a wing in the air.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Coefficients {
    /// Lift, across the flow.
    pub lift: f64,
    /// Drag, along the flow.
    pub drag: f64,
    /// The torque; positive raises the nose.
    pub moment: f64,
}

/// How a wing answers to the angle at which the air meets it.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    /// Rows with an angle in degrees, the lift and the moment, from −180 to 180 degrees.
    /// Between two rows, both change evenly.
    pub table: Vec<[f64; 3]>,
    /// The drag of a wing that points into the flow.
    pub least_drag: f64,
    /// How much is added when it stands across the flow.
    pub broadside_drag: f64,
    /// How slender the wing is: its span over its mean width.
    pub aspect_ratio: f64,
    /// How well the lift is spread over the span. The best wing has 1.
    pub efficiency: f64,
    /// Whether shock waves brake it near the speed of sound, too.
    pub has_waves: bool,
}

impl Profile {
    /// The coefficients at an angle in radians and a Mach number.
    pub fn at(&self, angle: f64, mach: f64) -> Coefficients {
        let degrees = angle.to_degrees();
        let rows = self.table.windows(2).find_map(|pair| match pair {
            [low, high] if degrees <= high[0] => Some((low, high)),
            _ => None,
        });
        let [lift, moment] = rows.map_or([0.0; 2], |(low, high)| {
            let part = (degrees - low[0]) / (high[0] - low[0]);
            [1, 2].map(|column| low[column] + (high[column] - low[column]) * part)
        });
        let own = self.least_drag + self.broadside_drag * angle.sin().powi(2);
        let induced = induced_drag(lift, self.aspect_ratio, self.efficiency);
        let waves = if self.has_waves { wave_drag(mach) } else { 0.0 };
        Coefficients {
            lift,
            drag: own + induced + waves,
            moment,
        }
    }
}

/// The drag that comes with lift, for an aspect ratio and an efficiency.
/// C++: `oapiGetInducedDrag`.
pub fn induced_drag(lift: f64, aspect_ratio: f64, efficiency: f64) -> f64 {
    lift * lift / (PI * aspect_ratio * efficiency)
}

/// The drag of shock waves, with the numbers that all ships of the original use.
/// C++: `oapiGetWaveDrag`.
pub fn wave_drag(mach: f64) -> f64 {
    const BEGIN: f64 = 0.75;
    const FULL: f64 = 1.0;
    const FALLING: f64 = 1.1;
    const HIGHEST: f64 = 0.04;
    match mach {
        m if m < BEGIN => 0.0,
        m if m < FULL => HIGHEST * (m - BEGIN) / (FULL - BEGIN),
        m if m < FALLING => HIGHEST,
        m => HIGHEST * ((FALLING * FALLING - 1.0) / (m * m - 1.0)).sqrt(),
    }
}
// ANCHOR_END: coefficients

// ANCHOR: tunnel
/// A wing in a wind tunnel: its coefficients at many angles and at many speeds. This is for
/// a wing that somebody knows only as a function.
// New: the original asks the function in every step.
#[derive(Clone, Debug, PartialEq)]
pub struct Tunnel {
    /// For every speed, the coefficients at every whole degree from −180 to 180.
    runs: Vec<Vec<Coefficients>>,
}

impl Tunnel {
    /// The speeds of the wind. They are close together where shock waves begin.
    const MACHS: [f64; 24] = [
        0.0, 0.3, 0.5, 0.6, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0, 1.05, 1.1, 1.15, 1.2,
        1.3, 1.5, 2.0, 3.0, 5.0, 8.0, 12.0, 20.0, 30.0,
    ];

    /// Measures a wing. The function gets an angle in radians and a Mach number, and its
    /// first mistake ends the experiment.
    pub fn measure<E>(
        wing: impl Fn(f64, f64) -> Result<Coefficients, E>,
    ) -> Result<Self, E> {
        /// A little less than half a turn: at −180 degrees exactly, some functions look
        /// for a row before the first one of their tables.
        const END: f64 = PI - 1e-9;
        let run = |&mach: &f64| {
            let angles = (-180..=180).map(|degrees| f64::from(degrees).to_radians());
            angles
                .map(|angle| wing(angle.clamp(-END, END), mach))
                .collect()
        };
        let runs = Self::MACHS.iter().map(run).collect::<Result<_, _>>()?;
        Ok(Self { runs })
    }

    /// The coefficients between the measured ones, which change evenly.
    pub fn at(&self, angle: f64, mach: f64) -> Coefficients {
        let place = (angle.to_degrees() + 180.0).clamp(0.0, 360.0);
        let next = Self::MACHS.partition_point(|&other| other < mach);
        let next = next.clamp(1, Self::MACHS.len() - 1);
        let [low, high] = [next - 1, next].map(|run| {
            let run = &self.runs[run];
            let first = (place as usize).min(run.len() - 2);
            run[first].toward(run[first + 1], place - first as f64)
        });
        let [slow, fast] = [next - 1, next].map(|run| Self::MACHS[run]);
        // Nobody has measured what is beyond the ends.
        low.toward(high, ((mach - slow) / (fast - slow)).clamp(0.0, 1.0))
    }
}

impl Coefficients {
    /// A part of the way from these coefficients to others.
    fn toward(self, other: Self, part: f64) -> Self {
        let mix = |from: f64, to: f64| from + (to - from) * part;
        Self {
            lift: mix(self.lift, other.lift),
            drag: mix(self.drag, other.drag),
            moment: mix(self.moment, other.moment),
        }
    }
}

/// How somebody has written down what a wing does.
#[derive(Clone, Debug, PartialEq)]
pub enum Section {
    /// As a table for lift and moment, and a formula for the drag.
    Formula(Profile),
    /// As measurements for everything.
    Measured(Arc<Tunnel>),
}

impl Section {
    /// The coefficients at an angle in radians and a Mach number.
    pub fn at(&self, angle: f64, mach: f64) -> Coefficients {
        match self {
            Self::Formula(profile) => profile.at(angle, mach),
            Self::Measured(tunnel) => tunnel.at(angle, mach),
        }
    }
}

impl From<Profile> for Section {
    fn from(profile: Profile) -> Self {
        Self::Formula(profile)
    }
}

impl From<Tunnel> for Section {
    fn from(tunnel: Tunnel) -> Self {
        Self::Measured(Arc::new(tunnel))
    }
}
// ANCHOR_END: tunnel

// ANCHOR: airframe
/// To where a wing pushes. C++: `AIRFOIL_ORIENTATION`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Lift {
    /// Up or down, as a wing. The angle that counts is that of attack.
    Vertical,
    /// To a side, as a fin. The angle that counts is that of slip.
    Horizontal,
}

/// A wing or a fin, together with the part of the hull that belongs to it.
/// C++: `AirfoilSpec`.
#[derive(Clone, Debug, PartialEq)]
pub struct Airfoil {
    /// To where it pushes.
    pub lift: Lift,
    /// Where the forces attack.
    pub place: DVec3,
    /// Its length in the direction of flight, in meters.
    pub chord: f64,
    /// Its area, in m².
    pub area: f64,
    /// How it answers to the air.
    pub profile: Section,
}

/// What a pilot or an autopilot can move against the air. C++: `AIRCTRL_TYPE`, in the
/// same order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[expect(missing_docs, reason = "the names say it")]
pub enum AirControl {
    Elevator,
    Rudder,
    Aileron,
    Flap,
    ElevatorTrim,
    RudderTrim,
}

/// A small surface at the end of a wing or a fin. C++: `CtrlsurfSpec`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlSurface {
    /// The control that moves it.
    pub control: AirControl,
    /// Its area, in m².
    pub area: f64,
    /// Its coefficient of lift when it is turned all the way. C++: `dCl`.
    pub lift: f64,
    /// Where its force attacks.
    pub place: DVec3,
    /// The axis around which it turns, one of ±x and ±y.
    pub axis: DVec3,
    /// The animation that shows it, as an index.
    pub animation: Option<usize>,
}

/// Something that can be put into the flow, such as a wheel. C++: `DragElementSpec`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragElement {
    /// The animation that puts it there, as an index.
    pub animation: usize,
    /// Drag coefficient times area when it is out completely, in m².
    pub drag_area: f64,
    /// Where its force attacks.
    pub place: DVec3,
    /// How much of it is out for the state of the animation.
    pub exposure: Exposure,
}

// ANCHOR: exposure
/// How something comes out into the flow while its animation runs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Exposure {
    /// As much as the animation says.
    #[default]
    Even,
    /// Fast at first, and completely after a third of the way, as a door that turns away
    /// from a hull. C++: `Atlantis::SetBayDoorPosition`.
    Quick {
        /// The state at which it begins.
        from: f64,
    },
}

impl Exposure {
    /// The part that is out, from 0 to 1.
    pub fn at(self, state: f64) -> f64 {
        match self {
            Self::Even => state,
            Self::Quick { from } => (3.0 * (state - from)).clamp(0.0, 1.0).sqrt(),
        }
    }
}
// ANCHOR_END: exposure

/// Everything of a ship that the air can touch.
#[derive(Clone, Debug, PartialEq)]
pub struct Airframe {
    /// The areas that the ship shows to the side, up and ahead, in m². C++: `cs`.
    pub cross_sections: DVec3,
    /// How strongly the air brakes a turn around each axis. C++: `rdrag`.
    pub turning_drag: DVec3,
    /// Wings and fins.
    pub airfoils: Vec<Airfoil>,
    /// Rudders of all kinds.
    pub surfaces: Vec<ControlSurface>,
    /// The seconds in which a control goes from the middle to its end.
    pub delay: f64,
    /// What can stick out.
    pub drag_elements: Vec<DragElement>,
    /// The drag coefficients of a ship without wings, in a flow from the side, from below
    /// and from ahead. Without them and without wings, the air does not touch the ship.
    /// C++: `CWx`, `CWy`, `CWz`.
    pub blunt: Option<DVec3>,
}

/// C++: `Vessel::DefaultGenericCaps`.
impl Default for Airframe {
    fn default() -> Self {
        Self {
            cross_sections: DVec3::splat(20.0),
            turning_drag: DVec3::splat(0.01),
            airfoils: Vec::new(),
            surfaces: Vec::new(),
            delay: 1.0,
            drag_elements: Vec::new(),
            blunt: None,
        }
    }
}
// ANCHOR_END: airframe

// ANCHOR: stream
/// The air that meets a ship.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stream {
    /// The velocity of the ship through the air along its own axes, in m/s.
    pub velocity: DVec3,
    /// The density of the air, in kg/m³.
    pub density: f64,
    /// The speed as a part of that of sound.
    pub mach: f64,
}

impl Stream {
    /// ½ϱv², in pascals. C++: `SurfParam::dynp`.
    pub fn dynamic_pressure(&self) -> f64 {
        0.5 * self.density * self.velocity.length_squared()
    }

    /// The angle of attack: how far the flow comes from below, in radians.
    /// C++: `VESSEL::GetAOA`.
    pub fn angle_of_attack(&self) -> f64 {
        (-self.velocity.y).atan2(self.velocity.z)
    }

    /// The angle of slip: how far the flow comes from the left, in radians.
    /// C++: `VESSEL::GetSlipAngle`.
    pub fn angle_of_slip(&self) -> f64 {
        (-self.velocity.x).atan2(self.velocity.z)
    }

    /// Where drag, lift and side force push. All have the length 1.
    fn directions(&self) -> [DVec3; 3] {
        let DVec3 { x, y, z } = self.velocity;
        [
            -self.velocity,
            DVec3::new(0.0, z, -y),
            DVec3::new(z, 0.0, -x),
        ]
        .map(DVec3::normalize_or_zero)
    }
}
// ANCHOR_END: stream

impl Stream {
    /// The angle of attack as an instrument shows it. Where the air stands still there is
    /// none.
    // DIVERGES: a ship of the original that stands on the ground has a speed of exactly 0.
    // Here it rests on springs, which always move a little.
    pub fn shown_angle_of_attack(&self) -> f64 {
        /// The slowest flow that turns a vane, in m/s.
        const CALM: f64 = 0.1;
        if self.velocity.length() < CALM {
            0.0
        } else {
            self.angle_of_attack()
        }
    }
}

// ANCHOR: controls
/// How far all controls are turned, each from −1 to 1. C++: `ctrlsurf_level`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AirControls([f64; 6]);

impl AirControls {
    /// How far one of them is turned.
    pub fn level(&self, control: AirControl) -> f64 {
        self.0[control as usize]
    }

    /// Turns one of them.
    pub fn set(&mut self, control: AirControl, level: f64) {
        self.0[control as usize] = level.clamp(-1.0, 1.0);
    }

    /// Moves all of them toward their targets, each by not more than `most`.
    /// C++: `Vessel::ApplyControlSurfaceLevels`.
    pub fn follow(&mut self, targets: &Self, most: f64) {
        for (level, target) in self.0.iter_mut().zip(targets.0) {
            *level += (target - *level).clamp(-most, most);
        }
    }
}

/// Two hands on the same rudder.
impl Add for AirControls {
    type Output = Self;

    fn add(mut self, other: Self) -> Self {
        for (level, more) in self.0.iter_mut().zip(other.0) {
            *level = (*level + more).clamp(-1.0, 1.0);
        }
        self
    }
}
// ANCHOR_END: controls

/// A ship in the air at the beginning of a step.
#[derive(Clone, Copy, Debug)]
pub struct Posture<'a> {
    /// The air that it meets.
    pub stream: Stream,
    /// The spin about its own axes, in radians per second.
    pub spin: DVec3,
    /// How far its controls are turned.
    pub controls: AirControls,
    /// The states of its animations, from 0 to 1.
    pub states: &'a [f64],
    /// The torque that stops a spin of 1 rad/s in this step, around each axis: the
    /// moments of inertia over the length of the step.
    pub stopping: DVec3,
    /// Size times mass, in m·kg. The old model wants to know it.
    pub bulk: f64,
}

// ANCHOR: load
/// What the air does to a ship.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AirLoad {
    /// The force along the axes of the ship, in newtons.
    pub force: DVec3,
    /// The torque around them, in N·m.
    pub torque: DVec3,
    /// The lift alone, in newtons, for the instruments. C++: `Vessel::Lift`.
    pub lift: f64,
    /// The drag alone, in newtons. C++: `Vessel::Drag`.
    pub drag: f64,
}

impl AirLoad {
    fn push(&mut self, force: DVec3, place: DVec3) {
        self.force += force;
        self.torque += force.cross(place);
    }
}

impl Airframe {
    /// Whether the air does nothing to it.
    pub fn is_empty(&self) -> bool {
        self.airfoils.is_empty() && self.blunt.is_none()
    }

    /// What the air does to a ship with this frame.
    /// C++: `Vessel::UpdateAerodynamicForces`.
    pub fn load(&self, posture: &Posture) -> AirLoad {
        let stream = &posture.stream;
        if self.airfoils.is_empty() {
            return self.blunt_load(posture);
        }
        // Without any flow from ahead or behind, both angles mean nothing.
        if stream.velocity.z == 0.0 {
            return AirLoad::default();
        }
        let mut load = AirLoad {
            torque: self.damping(posture),
            ..AirLoad::default()
        };
        let pressure = stream.dynamic_pressure();
        let [backward, upward, sideward] = stream.directions();

        for airfoil in &self.airfoils {
            let (across, angle) = match airfoil.lift {
                Lift::Vertical => (upward, stream.angle_of_attack()),
                Lift::Horizontal => (sideward, stream.angle_of_slip()),
            };
            let coefficients = airfoil.profile.at(angle, stream.mach);
            let whole = pressure * airfoil.area;
            let (lift, drag) = (coefficients.lift * whole, coefficients.drag * whole);
            let turn = coefficients.moment * whole * airfoil.chord;
            load.push(across * lift + backward * drag, airfoil.place);
            load.drag += drag;
            match airfoil.lift {
                Lift::Vertical => {
                    load.lift += lift;
                    load.torque.x += turn;
                }
                Lift::Horizontal => load.torque.y += turn,
            }
        }
        for surface in &self.surfaces {
            // An elevator that is pulled up pushes the tail down.
            let level = posture.controls.level(surface.control);
            let across = upward * surface.axis.x + sideward * surface.axis.y;
            let whole = pressure * surface.area;
            let push = -across * level * surface.lift + backward * level.abs();
            load.push(push * whole, surface.place);
        }
        for element in &self.drag_elements {
            let state = posture.states.get(element.animation).copied();
            let exposed = element.exposure.at(state.unwrap_or(0.0));
            let drag = exposed * element.drag_area * pressure;
            load.push(backward * drag, element.place);
            load.drag += drag;
        }
        load
    }

    /// How the air brakes the turn of a ship with wings. The 30 m/s are not physics: with
    /// them, a ship does not turn forever while it hovers.
    fn damping(&self, posture: &Posture) -> DVec3 {
        let speed = posture.stream.velocity.length() + 30.0;
        let pressure = 0.5 * posture.stream.density * speed * speed;
        let brake = self.turning_drag * pressure * self.cross_sections.y;
        // A long step must not turn the ship back.
        -brake.min(posture.stopping) * posture.spin
    }
}
// ANCHOR_END: load

impl Airframe {
    /// How fast the air changes the turn of a ship, in radians per second: the frequency
    /// with which the ship swings around its trimmed position, or the rate at which its
    /// turn is braked. `heaviness` is the least moment of inertia, in kg·m².
    // New: an integrator needs to know which steps are short enough.
    pub fn fastest_change(&self, stream: &Stream, heaviness: f64, bulk: f64) -> f64 {
        /// How much the lift of a thin wing grows per radian, at most.
        const SLOPE: f64 = 4.0;
        if self.airfoils.is_empty() {
            let brake = self.turning_drag.max_element() * stream.density * bulk;
            return self.blunt.map_or(0.0, |_| brake / heaviness);
        }
        let levers = self
            .airfoils
            .iter()
            .map(|airfoil| airfoil.area * airfoil.place.length());
        let stiffness = SLOPE * stream.dynamic_pressure() * levers.sum::<f64>();
        let brake = 0.5
            * stream.density
            * (stream.velocity.length() + 30.0).powi(2)
            * self.cross_sections.y
            * self.turning_drag.max_element();
        (stiffness / heaviness).sqrt().max(brake / heaviness)
    }
}

// ANCHOR: blunt
impl Airframe {
    /// The old and simple model, for satellites and stations.
    /// C++: `Vessel::UpdateAerodynamicForces_OLD`.
    fn blunt_load(&self, posture: &Posture) -> AirLoad {
        let Some(coefficients) = self.blunt else {
            return AirLoad::default();
        };
        let ahead = posture.stream.velocity.normalize_or_zero();
        // This is half of what the coefficients say, because the dynamic pressure has a ½
        // already. The original does it, and its ships sink accordingly.
        let area = (coefficients * self.cross_sections * 0.5).dot(ahead.abs());
        let drag = area * posture.stream.dynamic_pressure();
        // DIVERGES: the original has no limit here, and warns of instabilities.
        let brake = self.turning_drag * posture.stream.density * posture.bulk;
        AirLoad {
            force: -ahead * drag,
            torque: -brake.min(posture.stopping) * posture.spin,
            drag,
            ..AirLoad::default()
        }
    }
}
// ANCHOR_END: blunt

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, assert_near, cases, number, numbers, section};

    use super::*;
    use crate::ships::{delta_glider, shuttle_pb};

    // ANCHOR: test
    /// Three ships in sixty situations, computed by the original.
    #[test]
    fn the_air_pushes_as_in_the_original() {
        let carina = Airframe {
            cross_sections: DVec3::new(2.45, 6.25, 2.45),
            blunt: Some(DVec3::new(5.0, 0.3, 10.0)),
            ..Airframe::default()
        };
        let glider = delta_glider(false).airframe;
        let pb = shuttle_pb().airframe;
        for case in cases(&section("flight", "air")) {
            let frame = match case["class"].as_str() {
                Some("ShuttlePB") => &pb,
                Some("DeltaGlider") => &glider,
                _ => &carina,
            };
            let vector = |key: &str| DVec3::from(numbers::<3>(&case[key]));
            let mass = number(&case["mass"]);
            let posture = Posture {
                stream: Stream {
                    velocity: vector("velocity"),
                    density: number(&case["density"]),
                    mach: number(&case["mach"]),
                },
                spin: vector("spin"),
                controls: AirControls(numbers(&case["controls"])),
                states: &numbers::<3>(&case["states"]),
                stopping: vector("pmi") * mass / number(&case["step"]),
                bulk: mass * number(&case["size"]),
            };
            let load = frame.load(&posture);
            assert_near(load.force, numbers(&case["force"]), 1e-13);
            assert_near(load.torque, numbers(&case["torque"]), 1e-12);
            assert_close(load.lift, number(&case["lift"]), 1e-12);
            assert_close(load.drag, number(&case["drag"]), 1e-12);
        }
    }
    // ANCHOR_END: test

    // ANCHOR: test_tunnel
    /// Between the measured angles and speeds, a wing in the tunnel does almost what its
    /// formula says.
    #[test]
    fn the_wind_tunnel_finds_the_formula_again() {
        for wing in delta_glider(false).airframe.airfoils {
            let formula = |angle, mach| Ok::<_, ()>(wing.profile.at(angle, mach));
            let tunnel = Tunnel::measure(formula).expect("a formula");
            for tenth in (-1799..1800).step_by(7) {
                let angle = (f64::from(tenth) / 10.0).to_radians();
                for mach in [0.0, 0.42, 0.97, 1.03, 1.12, 2.5, 25.0, 40.0] {
                    let there = wing.profile.at(angle, mach);
                    let here = tunnel.at(angle, mach);
                    assert!((here.lift - there.lift).abs() < 1e-9);
                    assert!((here.moment - there.moment).abs() < 1e-9);
                    let difference = here.drag - there.drag;
                    assert!(difference.abs() < 1e-3, "{tenth} {mach}: {difference}");
                }
            }
        }
    }
    // ANCHOR_END: test_tunnel
}
