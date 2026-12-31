# Lift and Drag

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
{{#include ../../../crates/orbiter-core/src/aerodynamics.rs:stream}}
```

The **Mach number** is the speed as a part of the speed of sound. We need it later.

Lift and drag are forces, and in Chapter 1 we have seen what every force of the air looks like: the
dynamic pressure times an area times a number. For the area we take that of the wing, $S$:

$$
L = c_L(\alpha, M)\, q_\infty\, S, \qquad D = c_D(\alpha, M)\, q_\infty\, S.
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
{{#include ../../code/output/ch03_wing.txt:1:13}}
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
{{#include ../../../crates/orbiter-core/src/aerodynamics.rs:coefficients}}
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
{{#include ../../../crates/orbiter-core/src/aerodynamics.rs:airframe}}
```

The `profile` of an airfoil is a `Section`. For all ships of this volume it is the `Profile` from
above. There is a second kind, for a wing that somebody knows only as a function in a script. We
will put such a wing into a wind tunnel (Volume 4, Chapter 11).

Each part has a `place`, and that is what makes a ship out of numbers. A force that does not attack
at the center of mass turns the ship (Volume 2, Chapter 2). So we need no extra formula for "the
tail keeps the nose straight". It follows from a fin that is far behind.

This is the whole computation:

```rust
{{#include ../../../crates/orbiter-core/src/aerodynamics.rs:load}}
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
{{#include ../../code/output/ch03_wing.txt:21:26}}
```

The torque is positive if it raises the nose. Look at the second line: at 6 degrees, the air pushes
the nose down with 139 kilonewton meters. If we pull the elevator, it is pushed up. Somewhere
between the two there is a balance, and Chapter 4 is about it. The extended gear costs 12
kilonewtons of drag, and it pulls the nose down, too, because it hangs below the ship.

## Ships without wings

A satellite has no airfoils, only the areas that it shows to the front, the side and the top. For
such a ship, the original uses an older and simpler model: a drag for each axis, and nothing else.

```rust
{{#include ../../../crates/orbiter-core/src/aerodynamics.rs:blunt}}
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
{{#include ../../../crates/orbiter-core/src/rigid.rs:load}}
```

Whoever implements it can say, for every moment within a step, which force and which torque act on a
ship that is there and moves like that. The second method answers the question how long a piece of
the step may be, and Chapter 4 comes back to it. The third one is for ships that touch the ground
(Chapter 10).

A ship in the air of a planet is one such thing:

```rust
{{#include ../../../crates/orbiter-core/src/surroundings.rs:exposure}}
```

Read the method `at` slowly. It gets a place, a velocity and an attitude, and asks what the ship
finds around itself there. This is the same function `Surroundings::new` that fills in the component
for the instruments. It turns the planet to the right date, subtracts the velocity of the ground,
asks the atmosphere for its density, and turns the velocity into the axes of the ship:

```rust
{{#include ../../../crates/orbiter-core/src/surroundings.rs:surroundings}}
```

In the simulator, somebody has to collect the parts of an `Exposure`. They are components of the
ship and of its planet. If the ship cannot reach the air during this step, there is no load, and a
flight in space costs nothing more than before:

```rust
{{#include ../../../crates/orbiter-sim/src/air.rs:winged}}
```

Docked ships are a case of their own. They are one rigid body, but each of them has its wings and
its own attitude. The struct `Formation` in `surroundings.rs` implements `Load` for them. It asks
every ship for its force, turns it into the axes of the first one, and adds everything up.

## At work

`ch03_wing` first answers a simple question. What is the slowest speed at which this wing carries 15
tonnes? The lift must be as large as the weight, and more than $c_L = 1$ is not to be had:

$$
v_\text{min} = \sqrt{\frac{2 m g}{\varrho\,S\,c_{L,\text{max}}}}.
$$

```text
{{#include ../../code/output/ch03_wing.txt:15:19}}
```

On Titan the glider lands at the speed of a bicycle. On Mars it has to touch down with more than the
speed of sound, which is 218 meters per second there. No wing helps on Mars. It has to land on its
engines.

Then the program sends a Delta-glider on its way, 5 kilometers above the Atlantic Ocean. Its engines
are off, and the trim is pulled:

```rust
{{#include ../../code/examples/ch03_wing.rs:glide}}
```

```text
{{#include ../../code/output/ch03_wing.txt:28:31}}
```

The third ship has lost its wings. It falls 4.4 kilometers in 30 seconds, as Galileo would have told
you. The first one has lost 745 meters and is still nearly as fast as at the beginning.

## How we know

The wind tunnel of this chapter is the original's own code. The program in `oracle/flight.cpp`
contains the functions of `Vessel.cpp`, unchanged, and computes forces and torques for three ships
in sixty situations: from all sides, spinning, with the gear half out and the rudders in many
positions. Our numbers must be the same:

```rust
{{#include ../../../crates/orbiter-core/src/aerodynamics.rs:test}}
```

They agree to twelve digits. We need such a test above all for the signs. In a left-handed frame the
torque is force times place, in this order, and the eye of a physicist reads over the difference. A
fin with the wrong sign would not keep the nose straight but throw it around.

A second test flies. A Delta-glider with pulled trim must lose about 100 meters in ten seconds, and
the same ship without wings must fall like a stone:

```rust
{{#include ../../../crates/orbiter-sim/src/air.rs:test_glide}}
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
4. A wing has the drag $c_D = c_0 + k\,c_L^2$. Show that its glide ratio is best when both parts are
   equal. *Hint:* the minimum of $c_D/c_L$.
5. Write down a `Profile` for a sailplane: a lift of 1.4 at 10 degrees, a least drag of 0.01 and an
   aspect ratio of 22. How good is its glide ratio? *Hint:* it need not be exact.
6. In a level turn, a ship is banked, and its lift must also pull it around the curve. How much lift
   does it need with a bank of 30, 60 and 75 degrees, and what is its slowest speed then? *Hint:*
   the vertical part of the lift is still the weight.
