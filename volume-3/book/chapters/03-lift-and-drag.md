# Chapter 3 · Lift and Drag

Hold your hand out of the window of a moving car, flat, and tilt it a little. It rises. Tilt it
more, and it rises more strongly; tilt it too far, and it is only pushed back. You have just
measured the two curves that this chapter is about.

A wing pushes air down, and the air pushes the wing up. How much air, and how far down, is a
question for wind tunnels and large computers. A simulator takes their answer as a table. What
remains for us is to put this table to work on a ship that can meet the air from every side.

**In this chapter you will learn:**

- how the angle of attack and the slip angle are measured in the ship's own frame
- what lift and drag coefficients are, and what happens at the stall
- why lift is never free: induced drag
- why flight at the speed of sound is expensive
- how an airfoil becomes a force and a torque on a rigid body
- how the simulator lets forces change while a step is running

## The angle that matters

![The forces on a ship in level flight. The angle of attack is between the nose and the air that comes toward it.](../images/ch03-forces.svg)

The air sees only the velocity relative to itself. It does not know where the horizon is, and it
does not care where the nose points in the sky. So we take the velocity of the ship over the ground,
which is also the velocity through the air because there is no wind, and turn it into the ship's own
axes: $x$ to the right, $y$ up, $z$ forward. Two angles describe where the air comes from:

$$
\alpha = \operatorname{atan2}(-v_y, v_z), \qquad \beta = \operatorname{atan2}(-v_x, v_z).
$$

$\alpha$ is the **angle of attack**. It is positive when the nose points above the path, so that the
air comes from below. $\beta$ is the **slip angle**, and it is positive when the ship drifts to its
left. Do not confuse the angle of attack with the pitch. An airliner that lands has its nose three
degrees above the horizon and a path three degrees below it. Its angle of attack is six degrees.

In Rust, all this is a small struct with three numbers in it:

```rust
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
```

The **Mach number** is the speed as a part of the speed of sound. We need it later.

Lift and drag are forces, and in Chapter 1 we have seen what every force of the air looks like: the
dynamic pressure times an area times a number. For the area we take that of the wing, $S$:

$$
L = c_L(\alpha, M)\thinspace  q_\infty\thinspace  S, \qquad D = c_D(\alpha, M)\thinspace  q_\infty\thinspace  S.
$$

This is a definition, not a law. Drag is the part against the motion, and lift is the part across
it, in the direction $(0, v_z, -v_y)$. The physics is hidden in the two coefficients, and the good
thing about them is that they do not depend on the size, the speed or the air. You can measure them
with a model in a wind tunnel.

![The wing of the Delta-glider: lift grows evenly up to 20 degrees and then collapses.](../images/ch03-coefficients.svg)

For small angles, the lift grows evenly with the angle. It is not zero at zero degrees, because the
wing is curved. At 20 degrees something breaks: the air can no longer follow the upper side of the
wing, it separates, and the lift falls while most of the drag stays. This is the **stall**. It has
nothing to do with the engine, and it can happen at every speed. All that counts is the angle.

These are the numbers for the wing of the Delta-glider:

```text
the wing of the Delta-glider at Mach 0.3
  angle     lift     drag   lift/drag   moment
   -10°   -0.114    0.031        -3.7   0.0068
    -2°    0.000    0.015         0.0   0.0039
     0°    0.082    0.017         4.8   0.0027
     3°    0.206    0.029         7.1   0.0010
     6°    0.329    0.052         6.3  -0.0008
    10°    0.494    0.101         4.9  -0.0031
    15°    0.700    0.190         3.7  -0.0060
    20°    1.000    0.365         2.7  -0.0080
    25°    0.800    0.280         2.9  -0.0100
    40°    0.457    0.244         1.9  -0.0057
    60°    0.000    0.315         0.0   0.0000
```

## What lift costs

A wing carries a ship by pushing air down. It gives this air momentum, which is what we want, but
also energy, which we have to pay for. To get a momentum $p$ out of a mass $m$ of air costs the
energy $p^2/2m$. So it is best to push a lot of air a little. A long, narrow wing reaches far more
air than a short, broad one, and that is why sailplanes look like sailplanes.

The price is called **induced drag**. With the **aspect ratio** $A$, the span squared over the area,
and an efficiency $\epsilon$ that is a little below one,

$$
c_{D,i} = \frac{c_L^2}{\pi A \epsilon}.
$$

You can sometimes see it: at the tips of the wings, the air flows from below to above and leaves two
long vortices behind. The Delta-glider has an aspect ratio of 1.5, which is dreadful, and pays
accordingly.

What a pilot without engines wants to know is the ratio $L/D$. A steady glide has a balance of three
forces: weight, lift and drag. The path must be so steep that a part of the weight pulls the ship
forward against the drag, and the geometry gives

$$
\frac{\text{distance}}{\text{height}} = \frac{L}{D} = \frac{c_L}{c_D}.
$$

This is the **glide ratio**: how many meters a ship moves forward for each meter that it loses. It
does not contain the weight. A heavy glider flies as far as a light one, only faster.

![Lift against drag for the Delta-glider. The dashed lines from the origin touch the curves at the best glide ratio.](../images/ch03-polar.svg)

A good sailplane reaches 50, an airliner 18, the Delta-glider 7, and the Space Shuttle about 4.5
when it was slow. The figure shows how to find the best angle without any calculation. Draw a line
from the origin that just touches the curve.

## The wall that is a hill

When a ship moves, the news of its coming runs ahead of it with the speed of sound, and the air
makes way. Near the speed of sound the news comes too late. The air piles up into shock waves, and
these cost energy, which is called **wave drag**. In the 1940s some people thought of it as a wall.
It is a hill: beyond the speed of sound, the coefficient falls again.

![The additional drag of shock waves, as the Delta-glider uses it.](../images/ch03-wave.svg)

The original describes the hill with four numbers: where it begins, where it is highest, where it
begins to fall, and how high it is. Add this to a table for the lift, and you have a wing:

```rust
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
```

The drag has four parts. The first two are the wing itself, once pointing into the flow and once
standing across it. Then come the price of the lift and the shock waves. (`has_waves` is there for a
freighter of Volume 4, whose author did without them.)

> [!NOTE]
> **Different from the original.** There, a wing is a C++ function in the library of the ship, which
> is called with the angle, the Mach number and the Reynolds number. We have turned the functions of
> the ships that come with Orbiter into tables. They compute the same numbers, and a table can stand
> in a file one day. Volume 4 will need this for ships that readers build themselves.

## From a wing to a ship

A ship has more than one wing. The Delta-glider has a wing and a fin, five rudders, and five things
that it can stick out into the air, such as the landing gear, the nose cone, and the air brakes.

```rust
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
```

The `profile` of an airfoil is a `Section`. For all ships of this volume it is the `Profile` from
above. There is a second kind, for a wing that somebody knows only as a function in a script. We
will put such a wing into a wind tunnel (Volume 4, Chapter 11).

Each part has a `place`, and that is what makes a ship out of numbers. A force that does not attack
at the center of mass turns the ship (Volume 2, Chapter 2). So we need no extra formula for "the
tail keeps the nose straight". It follows from a fin that is far behind.

This is the whole computation:

```rust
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
```

It begins with three directions, against the motion, across it upward, and across it to the side.
Then each part adds its push, and the method `push` of `AirLoad` adds the torque in the same breath,
so that nobody can forget it.

The function `damping` at the end brakes every turn of the ship. When a ship rolls, the wing that
goes down meets the air from below and is pushed up, so the air resists. The original does not
compute this from the wings, but uses three numbers for the three axes. In the formula there is a
strange `+ 30.0`. It means that a ship is braked as if it always had 30 meters per second more than
it has. Without it, a hovering ship would spin like a top in dense air.

So what does a Delta-glider feel? Let us put one into the air at 5 kilometers with 200 meters per
second:

```text
a whole Delta-glider at 200 m/s, 5 km high
              lift, kN   drag, kN   torque, kN m
  0 degrees      109.2       25.9          -14.6
  6 degrees      436.7       72.6         -138.9
  gear down      436.7       84.4         -150.6
  elevator up    401.6       93.2           96.6
```

The torque is positive if it raises the nose. Look at the second line: at 6 degrees, the air pushes
the nose down with 139 kilonewton meters. If we pull the elevator, it is pushed up. Somewhere
between the two there is a balance, and Chapter 4 is about it. The extended gear costs 12
kilonewtons of drag, and it pulls the nose down, too, because it hangs below the ship.

## Ships without wings

A satellite has no airfoils, only the areas that it shows to the front, the side and the top. For
such a ship, the original uses an older and simpler model: a drag for each axis, and nothing else.

```rust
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
```

There is a trap in it. A file has the drag coefficients in the line `CW`, and the original halves
them when it reads them. Then it multiplies with the dynamic pressure, which has a one half of its
own. So a drag coefficient of 10 in a file means 5 in every textbook. We keep this, because a
satellite should sink as it does in Orbiter. If you write a file for a ship of your own, write twice
the number that you want.

And without the line `CW`, there is no drag at all. This was the reason why the ISS did not sink in
Chapter 2.

## Forces inside of a step

Now the wing has to fly. In Volume 2, a ship had engines, and they pushed with the same force during
a whole step. A force of the air is different. It depends on the attitude and the velocity, and it
changes both. The original computes it once, at the beginning of a step, and lets it act until the
end. At 60 frames per second this is good enough. With longer steps, the ship begins to tremble.

We want the force to be asked for whenever the integrator needs an acceleration. The integrator is
in `rigid.rs`, and it must not know what a wing is. So it gets a trait:

```rust
/// Forces that depend on where a ship is and on how it moves, such as those of the air.
pub trait Load {
    /// The force and the torque per kilogram along the ship's axes, `time` seconds
    /// after the beginning of the step. The state is seen from the body around which
    /// the ship flies.
    fn at(&self, time: f64, course: StateVector, turning: Turning) -> [DVec3; 2];

    /// The longest part of a step, in seconds, in which the integrators can follow these
    /// forces at the moment.
    fn longest_part(&self, time: f64, course: StateVector, turning: Turning) -> f64;

    /// Where a ship that touches the ground is at another moment of the step, if it
    /// stands still from now on. `None` if it does not touch the ground.
    fn resting(
        &self,
        _now_and_then: [f64; 2],
        _course: StateVector,
        _turning: Turning,
    ) -> Option<(StateVector, Turning)> {
        None
    }
}
```

Whoever implements it can say, for every moment within a step, which force and which torque act on a
ship that is there and moves like that. The second method answers the question how long a piece of
the step may be, and Chapter 4 comes back to it. The third one is for ships that touch the ground
(Chapter 10).

A ship in the air of a planet is one such thing:

```rust
/// A ship that the air can touch during a step.
#[derive(Clone, Debug)]
pub struct Exposure<'a> {
    /// The body around which it flies.
    pub body: Neighborhood<'a>,
    /// The date at the beginning of the step.
    pub date: f64,
    /// Its wings and rudders.
    pub frame: &'a Airframe,
    /// Its mass, in kilograms.
    pub mass: f64,
    /// Its moments of inertia per kilogram, in m².
    pub inertia: DVec3,
    /// The distance from its center to the farthest part, in meters.
    pub size: f64,
    /// How far its rudders are turned.
    pub controls: AirControls,
    /// The states of its animations.
    pub states: Vec<f64>,
}

impl Exposure<'_> {
    /// What the ship finds around itself, `time` seconds after the beginning of the step.
    pub fn surroundings(
        &self,
        time: f64,
        course: StateVector,
        turning: Turning,
    ) -> Surroundings {
        let date = self.date + time / DAY;
        // The air does not ask for the mountains below.
        let body = Neighborhood {
            relief: None,
            ..self.body
        };
        Surroundings::new(course, turning.attitude, &body, date)
    }

    /// The force of the air.
    pub fn air_load(&self, stream: Stream, spin: DVec3) -> AirLoad {
        self.frame.load(&Posture {
            stream,
            spin,
            controls: self.controls,
            states: &self.states,
            // The parts of a step are short enough for the brake.
            stopping: DVec3::INFINITY,
            bulk: self.mass * self.size,
        })
    }
}

impl Load for Exposure<'_> {
    fn at(&self, time: f64, course: StateVector, turning: Turning) -> [DVec3; 2] {
        let stream = self.surroundings(time, course, turning).stream;
        if stream.density == 0.0 {
            return [DVec3::ZERO; 2];
        }
        let load = self.air_load(stream, turning.spin);
        [load.force, load.torque].map(|push| push / self.mass)
    }

    fn longest_part(&self, time: f64, course: StateVector, turning: Turning) -> f64 {
        /// The part of a radian of an oscillation that a piece may cover.
        const PART: f64 = 0.3;
        /// The part of the way through the air in which it hardly changes, in meters.
        const LAYER: f64 = 3e3;
        let around = self.surroundings(time, course, turning);
        let heaviness = self.inertia.min_element() * self.mass;
        let fastest =
            self.frame
                .fastest_change(&around.stream, heaviness, self.mass * self.size);
        let layer = LAYER.max(around.altitude.abs() / 10.0);
        (PART / fastest).min(layer / around.velocity.y.abs())
    }
}
```

Read the method `at` slowly. It gets a place, a velocity and an attitude, and asks what the ship
finds around itself there. This is the same function `Surroundings::new` that fills in the component
for the instruments. It turns the planet to the right date, subtracts the velocity of the ground,
asks the atmosphere for its density, and turns the velocity into the axes of the ship:

```rust
/// Where a ship is and how it moves as seen from the ground. C++: `SurfParam`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surroundings {
    /// The longitude, the latitude and the distance from the center.
    pub place: Place,
    /// The altitude above the mean radius, in meters. C++: `alt0`.
    pub altitude: f64,
    /// The ground below.
    pub ground: Ground,
    /// Heading, pitch and bank.
    pub angles: Leveled,
    /// The velocity over the ground: to the east, up, and to the north, in m/s.
    pub velocity: DVec3,
    /// The air at this place.
    pub air: Option<Air>,
    /// The air as it meets the ship.
    pub stream: Stream,
}

/// The ground at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// Its altitude above the mean radius, in meters.
    pub elevation: f64,
    /// The direction away from it: to the east, up, and to the north.
    pub normal: DVec3,
}

/// A plain at the mean radius.
impl Default for Ground {
    fn default() -> Self {
        Self {
            elevation: 0.0,
            normal: DVec3::Y,
        }
    }
}

impl Surroundings {
    /// The surroundings of a ship at a date. The state is seen from the center of the
    /// body, and the attitude is that in the global frame. C++: `SurfParam::Set`.
    pub fn new(
        ship: StateVector,
        attitude: DQuat,
        body: &Neighborhood,
        date: f64,
    ) -> Self {
        let (body_attitude, daylight) = body.moment(date);
        let to_body = body_attitude.inverse();
        let position = to_body * ship.position;
        let place = Place::from(position);
        let horizon = place.horizon();
        let over_ground =
            to_body * ship.velocity - body.spin.velocity_of_ground(position);

        let altitude = place.radius - body.radius;
        let air = body.atmosphere.and_then(|atmosphere| {
            let place = [place.longitude, place.latitude];
            let air = atmosphere.at(altitude, place, &daylight)?;
            Some((air, atmosphere.speed_of_sound(&air)))
        });
        let speed = over_ground.length();
        Self {
            place,
            altitude,
            ground: body.ground(place),
            angles: (horizon.rotation.inverse() * to_body * attitude).into(),
            velocity: horizon.direction_from_parent(over_ground),
            air: air.map(|(air, _)| air),
            stream: Stream {
                velocity: attitude.inverse() * (body_attitude * over_ground),
                density: air.map_or(0.0, |(air, _)| air.density),
                mach: air.map_or(0.0, |(_, sound)| speed / sound),
            },
        }
    }

    /// The altitude above the ground, in meters. C++: `alt`.
    pub fn height(&self) -> f64 {
        self.altitude - self.ground.elevation
    }

    /// The pressure of the air, in pascals.
    pub fn pressure(&self) -> f64 {
        self.air.map_or(0.0, |air| air.pressure)
    }

    /// The speed over the ground, in m/s. C++: `groundspd`.
    pub fn speed(&self) -> f64 {
        self.velocity.length()
    }
}
```

In the simulator, somebody has to collect the parts of an `Exposure`. They are components of the
ship and of its planet. If the ship cannot reach the air during this step, there is no load, and a
flight in space costs nothing more than before:

```rust
/// What the air has to know about a ship.
#[derive(QueryData)]
pub(crate) struct Winged {
    wings: Option<&'static Wings>,
    rudders: Option<&'static Rudders>,
    states: Option<&'static AnimationStates>,
    hull: Option<&'static Hull>,
}

impl WingedItem<'_, '_> {
    /// The ship in the air of a body, or `None` if it does not meet any during a step
    /// of so many seconds.
    pub(crate) fn exposure<'a>(
        &'a self,
        ship: &Member,
        course: StateVector,
        body: Neighborhood<'a>,
        [date, step]: [f64; 2],
    ) -> Option<Exposure<'a>> {
        let Wings(frame) = self.wings?;
        let air = body.atmosphere?;
        let altitude = course.position.length() - body.radius;
        let lowest = altitude - course.velocity.length() * step;
        if frame.is_empty() || lowest > air.limit {
            return None;
        }
        Some(Exposure {
            body,
            date,
            frame,
            mass: ship.mass,
            inertia: ship.body.inertia,
            size: self.hull.map_or(0.0, |hull| hull.size),
            controls: self.rudders.map_or_else(default, |rudders| rudders.levels),
            states: self.states.map_or_else(Vec::new, AnimationStates::states),
        })
    }
}
```

Docked ships are a case of their own. They are one rigid body, but each of them has its wings and
its own attitude. The struct `Formation` in `surroundings.rs` implements `Load` for them. It asks
every ship for its force, turns it into the axes of the first one, and adds everything up.

## At work

`ch03_wing` first answers a simple question. What is the slowest speed at which this wing carries 15
tonnes? The lift must be as large as the weight, and more than $c_L = 1$ is not to be had:

$$
v_\text{min} = \sqrt{\frac{2 m g}{\varrho\thinspace S\thinspace c_{L,\text{max}}}}.
$$

```text
slowest flight of 15 tonnes
  Earth    51.7 m/s =  186 km/h, in air of 1.225 kg/m³
  Mars    249.2 m/s =  897 km/h, in air of 0.020 kg/m³
  Venus     6.7 m/s =   24 km/h, in air of 65.000 kg/m³
  Titan     8.6 m/s =   31 km/h, in air of 6.131 kg/m³
```

On Titan the glider lands at the speed of a bicycle. On Mars it has to touch down with more than the
speed of sound, which is 218 meters per second there. No wing helps on Mars. It has to land on its
engines.

Then the program sends a Delta-glider on its way, 5 kilometers above the Atlantic Ocean. Its engines
are off, and the trim is pulled:

```rust
let start = Start {
    attack: 6.0,
    ..Start::default()
};
for (name, has_wings, gear) in [
    ("with wings", true, false),
    ("gear down", true, true),
    ("without", false, false),
] {
    let mut flight = start.begin(&orbiter)?;
    flight.steer(AirControl::ElevatorTrim, 1.0);
    if !has_wings {
        let mut ship = flight.app.world_mut().entity_mut(flight.ship);
        ship.insert(Wings::default());
    }
    if gear {
        let world = flight.app.world_mut();
        operate(world, flight.ship, Device::Gear, Turn::Open);
    }
    let begin = flight.around();
    flight.wait(30.0, 0.1);
    let end = flight.around();
```

```text
a flight from 5 km, after 30 s without engines
  with wings     745 m down,   5629 m ahead,  194 m/s
  gear down     1045 m down,   5581 m ahead,  199 m/s
  without       4387 m down,   6004 m ahead,  355 m/s
```

The third ship has lost its wings. It falls 4.4 kilometers in 30 seconds, as Galileo would have told
you. The first one has lost 745 meters and is still nearly as fast as at the beginning.

## How we know

The wind tunnel of this chapter is the original's own code. The program in `oracle/flight.cpp`
contains the functions of `Vessel.cpp`, unchanged, and computes forces and torques for three ships
in sixty situations: from all sides, spinning, with the gear half out and the rudders in many
positions. Our numbers must be the same:

```rust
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
```

They agree to twelve digits. We need such a test above all for the signs. In a left-handed frame the
torque is force times place, in this order, and the eye of a physicist reads over the difference. A
fin with the wrong sign would not keep the nose straight but throw it around.

A second test flies. A Delta-glider with pulled trim must lose about 100 meters in ten seconds, and
the same ship without wings must fall like a stone:

```rust
#[test]
fn a_glider_glides_and_a_stone_falls() {
    let (mut app, ship) = flight(5e3, 200.0);
    let mut rudders = app.world_mut().get_mut::<Rudders>(ship).expect("wings");
    rudders.trim(1.0);
    let fly = |app: &mut App| {
        let before = nearby(app, ship);
        for _ in 0..100 {
            advance(app.world_mut(), 0.1);
        }
        let after = nearby(app, ship);
        [
            after.altitude - before.altitude,
            after.velocity.y - before.velocity.y,
        ]
    };
    let [height, speed] = fly(&mut app);
    assert!((-110.0..-90.0).contains(&height), "{height}");
    assert!((-20.0..-17.0).contains(&speed), "{speed}");

    // Without its wings the same ship falls as fast as Galileo says.
    app.world_mut().entity_mut(ship).insert(Wings::default());
    let [_, speed] = fly(&mut app);
    assert!((speed + 98.0).abs() < 1.0, "{speed}");
}
```

## What it leaves out

- The coefficients of the Delta-glider were not measured. Somebody has made them up so that it flies
  well. Real ones also depend on the Mach number: a wing has less lift per degree beyond the speed
  of sound.
- The stall is the same whether the angle grows quickly or slowly, and both wings stall together.
  Real ships can fall over one wing and begin to spin.
- Near the ground a wing carries better, because the ground keeps the vortices away. The original
  does not have this ground effect.
- Parts of a ship do not disturb each other. The fin of a Shuttle at 40 degrees is in the shadow of
  the hull and does nothing; ours always works.
- If the air comes exactly from the side, both angles have no meaning, and the original computes no
  force at all. We do the same.

## Summary

- The air sees only the velocity of the ship relative to itself, in the axes of the ship. The angle
  of attack is the angle between the nose and the path.
- Lift and drag are coefficients times dynamic pressure times area. The lift grows with the angle
  until the stall.
- Lift costs induced drag, less for slender wings. Shock waves cost more near the speed of sound.
- The glide ratio is $c_L/c_D$, and it does not depend on the weight.
- Each force attacks at a place, and the torques follow from this.
- The integrator asks a `Load` for forces whenever it needs them. The air is one implementation.

## Exercises

1. Compute the force on your hand outside of the car: 120 square centimeters, 100 kilometers per
   hour, $c_L = 1$. *Hint:* the density on the ground is 1.225 kg/m³.
2. You are 10 kilometers high and all engines have failed. How far do you get in a Delta-glider, in
   a Shuttle and in an airliner? *Hint:* the glide ratios are in this chapter.
3. At which speed does a Delta-glider of 12 tonnes have its best glide on the ground, at 5 and at 10
   kilometers? How fast does it sink? *Hint:* find the best angle first, then make the lift equal to
   the weight.
4. A wing has the drag $c_D = c_0 + k\thinspace c_L^2$. Show that its glide ratio is best when both parts are
   equal. *Hint:* the minimum of $c_D/c_L$.
5. Write down a `Profile` for a sailplane: a lift of 1.4 at 10 degrees, a least drag of 0.01 and an
   aspect ratio of 22. How good is its glide ratio? *Hint:* it need not be exact.
6. In a level turn, a ship is banked, and its lift must also pull it around the curve. How much lift
   does it need with a bank of 30, 60 and 75 degrees, and what is its slowest speed then? *Hint:*
   the vertical part of the lift is still the weight.
