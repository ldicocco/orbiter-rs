# Chapter 3 · Lift and Drag

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 1, and Volume 2, Chapter 3. *Orbiter:* `Src/Orbiter/Vessel.cpp`
> (`UpdateAerodynamicForces`), `OrbiterAPI.cpp` (`oapiGetInducedDrag`, `oapiGetWaveDrag`).
> *Programs:* `ch03_wing`.

Hold your hand out of the window of a moving car, flat, and tilt it a little. It rises. Tilt it
more, and it rises more strongly; tilt it too far, and it is only pushed back. You have just
measured the two curves that this chapter is about.

A wing pushes air down, and the air pushes the wing up. How much air, and how far down, is a
question for wind tunnels and large computers. A simulator takes their answer as a table.

**In this chapter you will learn:**

- how the angle of attack and the slip angle are measured in the ship's own frame
- what lift and drag coefficients are, and what happens at the stall
- why lift is never free: induced drag
- why flight at the speed of sound is expensive
- how an airfoil becomes a force and a torque on a rigid body

## The angle that matters

![The forces on a ship in level flight. The angle of attack is between the nose and the air that comes toward it.](../images/ch03-forces.svg)

The air sees only the velocity relative to itself. In the ship's frame ($x$ right, $y$ up, $z$
forward) two angles describe where it comes from:

$$
\alpha = \operatorname{atan2}(-v_y, v_z), \qquad \beta = \operatorname{atan2}(-v_x, v_z).
$$

$\alpha$ is positive when the nose points above the path, and $\beta$ is positive when the ship
drifts to its left. Lift and drag are

$$
L = c_L(\alpha, M)\thinspace  q_\infty\thinspace  S, \qquad D = c_D(\alpha, M)\thinspace  q_\infty\thinspace  S,
$$

with the wing area $S$ and the Mach number $M$. Drag acts against the motion and lift across
it, in the direction $(0, v_z, -v_y)$.

![The wing of the Delta-glider: lift grows evenly up to 20 degrees and then collapses.](../images/ch03-coefficients.svg)

## What lift costs

A wing of finite length leaves two vortices behind, and their energy comes from the ship. With
the aspect ratio $A$ (span squared over area) and an efficiency $\epsilon$ below one,

$$
c_{D,i} = \frac{c_L^2}{\pi A \epsilon}.
$$

The ratio $L/D$ is the glide ratio: how many meters a ship without engines moves forward for
each meter it loses. On the diagram of lift against drag, the best one is where a line from the
origin touches the curve.

![Lift against drag for the Delta-glider. The dashed lines from the origin touch the curves at the best glide ratio.](../images/ch03-polar.svg)

A sailplane reaches 50, an airliner 18, the Delta-glider 7, the Space Shuttle about 4.5 when it
was slow.

## The wall that is a hill

Near the speed of sound the air cannot get out of the way in time, and shock waves form. The
original adds a hill to the drag coefficient:

![The additional drag of shock waves, as the Delta-glider uses it.](../images/ch03-wave.svg)

This is the whole wing, ported:

```rust
/// The three numbers that describe a wing in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coefficients {
    /// Lift, across the flow.
    pub lift: f64,
    /// Drag, along the flow.
    pub drag: f64,
    /// Pitching moment; positive raises the nose.
    pub moment: f64,
}

/// The coefficients at an angle of attack in radians and a Mach number.
pub fn delta_glider(angle: f64, mach: f64) -> Coefficients {
    /// Angle of attack in degrees, lift, moment.
    const TABLE: [[f64; 3]; 9] = [
        [-180.0, 0.0, 0.0],
        [-60.0, 0.0, 0.0],
        [-30.0, -0.4, 0.014],
        [-2.0, 0.0, 0.0039],
        [15.0, 0.7, -0.006],
        [20.0, 1.0, -0.008],
        [25.0, 0.8, -0.010],
        [60.0, 0.0, 0.0],
        [180.0, 0.0, 0.0],
    ];
    let degrees = angle.to_degrees();
    let row = TABLE.windows(2).find_map(|pair| match pair {
        [[from, lift, moment], [to, next_lift, next_moment]] if degrees <= *to => {
            let part = (degrees - from) / (to - from);
            let between = |a: f64, b: f64| a + (b - a) * part;
            Some((between(*lift, *next_lift), between(*moment, *next_moment)))
        }
        _ => None,
    });
    let (lift, moment) = row.unwrap_or_default();
    let profile = 0.015 + 0.4 * angle.sin().powi(2);
    let drag = profile + induced_drag(lift, ASPECT_RATIO, 0.7) + wave_drag(mach);
    Coefficients { lift, drag, moment }
}

/// The drag that comes with lift, for an aspect ratio and an efficiency.
pub fn induced_drag(lift: f64, aspect_ratio: f64, efficiency: f64) -> f64 {
    lift * lift / (PI * aspect_ratio * efficiency)
}

/// The drag of shock waves, as the Delta-glider uses it.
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

## In Orbiter

A vessel has a list of airfoils, each with a reference point, a chord, an area, an aspect ratio
and a function from $(\alpha, M, \mathrm{Re})$ to three coefficients. Horizontal wings make
lift, vertical fins use the slip angle, and a third kind gives a force and a moment.
`VariableDrag` elements add drag for things that open: landing gear, radiator, airbrakes.
Forces attack at the reference points, so torques come by themselves. A damping torque that
grows with the speed stops the rotation (`SetRotDrag`). Vessels without airfoils have only the
drag of their cross sections.

## At work

`ch03_wing` prints the coefficients of a wing and the slowest speed at which it carries a given
weight on Earth, Mars, Venus and Titan. Appendix A has a first version of the table.

## Open questions

- Add-on ships bring their coefficient functions as C++ code. The port needs a table format for
  them (Volume 4, Chapter 10).
- For the projected cross section the original takes the length twice in one term. It looks
  like a slip; the golden vectors will show how much it changes (check).
