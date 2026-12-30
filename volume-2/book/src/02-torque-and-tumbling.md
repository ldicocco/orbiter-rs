# Torque and Tumbling

In 1985 the cosmonaut Vladimir Dzhanibekov unscrewed a wing nut on board the space station Salyut 7.
It flew off its bolt, spinning, and after a few seconds it turned over by itself, spun on, and
turned over again. No force had touched it.

The same happens to a Delta-glider that is left alone in a pitching turn. Our simulator will show
it, without a line of code that mentions it. All it needs is an answer to the question that Chapter
1 left open: an attitude follows from the angular velocity, but what does the angular velocity
follow?

**In this chapter you will learn:**

- why a push beside the center of mass both moves and turns a ship
- what a moment of inertia is, and why a ship has three of them
- how Euler's equations follow from the conservation of angular momentum
- why a turn about the middle axis is unstable
- how the Earth itself turns a long satellite
- how one integrator moves and turns a ship at the same time

## Torque

![One engine of two has failed. The other still accelerates the ship as before, and turns it.](../images/ch02-lever.svg)

A force $\mathbf{F}$ accelerates the center of mass by $\mathbf{F}/m$, wherever it acts on the ship.
This surprises many people, so let us say it again: the engine at the side accelerates the ship
exactly as much as one in the middle would. The turn comes in addition. It is not taken from the
motion.

What turns the ship is the **torque**. Its size is the force times the lever arm, the distance
between the center of mass and the line along which the force acts. As a vector it is
$\mathbf{r}\times\mathbf{F}$ in textbooks, with the place $\mathbf{r}$ of the engine as seen from
the center of mass. In the original's left-handed axes the factors change places, as they did for
the angular momentum of an orbit in Volume 1:

$$
\mathbf{M} = \mathbf{F}\times\mathbf{r}.
$$

The vector points along the axis about which the force wants to turn the ship, with the signs of
Chapter 1. Test it with the figure: the force points forward, along $z$, and the engine is to the
right, at positive $x$. So $\mathbf{M}$ points along $\mathbf{z}\times\mathbf{x}=\mathbf{y}$, and a
positive turn about $y$ brings the nose to the left. That is right, because the right engine pushes
the right side forward.

## Three moments of inertia

A torque changes the angular velocity as a force changes the velocity. What the mass is for the
force, the **moment of inertia** is for the torque. Each piece of the ship counts with its mass and
with the *square* of its distance from the axis:

$$
I = \sum_i m_i d_i^2.
$$

One factor of the distance is there because a piece farther out has to move faster. The other is
there because the torque reaches it with a longer lever. So a ton at the wing tip is much harder to
turn than a ton in the middle.

The distance depends on the axis, and so a ship has not one moment of inertia but one for every
axis. It could be worse. Every body, however crooked, has three axes at right angles to each other
for which the matter is simple: about them, torque and turn point in the same direction. They are
the **principal axes**, and their three moments say everything about all others. The original
assumes that they are the ship's own $x$, $y$ and $z$. For something that is symmetric from left to
right, this is nearly true.

Another convention helps. A ship burns fuel, and all its moments shrink with its mass. The original
stores the moments *per kilogram*, as $\mathbf{J} = \mathbf{I}/m$, in square meters. You can read
them as the square of a typical distance from the axis:

| Ship | $J_x$ (pitch) | $J_y$ (yaw) | $J_z$ (bank) |
|---|---|---|---|
| ShuttlePB | 2.28 | 2.31 | 0.79 |
| Delta-glider | 15.5 | 22.1 | 7.7 |
| ISS, in the file `Vessels/ISS.cfg` | 395 | 559 | 290 |

The Delta-glider is long and flat. Most of its mass is near the long axis, so it banks easily. It is
hardest to yaw, because then both the length and the wings are in the way. The torque is divided by
the mass, too, and from here on $\mathbf{T}$ is the torque per kilogram.

## Euler's equations

Now to the wing nut. Without a torque nothing should change. But what is "nothing"?

It is not the angular velocity. The quantity that a free body keeps is its **angular momentum**. Per
kilogram and in the axes of the ship, it is

$$
\mathbf{L} = (J_x w_x,\; J_y w_y,\; J_z w_z).
$$

As the three moments are different, $\mathbf{L}$ points in another direction than $\mathbf{w}$,
unless the ship turns about one of its principal axes.

Seen from outside, $\mathbf{L}$ is fixed. Now sit in the ship. It turns, and everything outside
seems to turn the other way, the stars as well as the vector $\mathbf{L}$. In the ship's axes
$\mathbf{L}$ therefore changes all the time, although nobody touches it. Its change per second is a
cross product, as the velocity of a point on a wheel is one: $-\mathbf{L}\times\mathbf{w}$ in our
left-handed axes. A torque adds to it:

$$
\dot{\mathbf{L}} = \mathbf{T} - \mathbf{L}\times\mathbf{w}.
$$

That is all. Written out for the three axes, these are **Euler's equations**:

$$
J_x \dot w_x = T_x - (J_y - J_z)\, w_y w_z,
$$

$$
J_y \dot w_y = T_y - (J_z - J_x)\, w_z w_x,
$$

$$
J_z \dot w_z = T_z - (J_x - J_y)\, w_x w_y.
$$

In a textbook the brackets have the opposite sign, because its $\mathbf{w}$ has. Look at the last
terms. They are zero for a body like a ball, where all moments are equal. They are zero, too, if
only one of the three rates is not zero, so a clean turn about a principal axis goes on forever. In
all other cases each pair of rates changes the third one. A ship that yaws *and* banks begins to
pitch.

## Tumbling

"A clean turn goes on forever" is true, and it does not help, because nothing is clean. Let the
Delta-glider pitch with $w$ about $x$, and give it a tiny yaw and a tiny bank. Then $\dot w_x$ is a
product of two tiny numbers, and $w_x$ stays $w$. For the other two, Euler's equations say

$$
\dot w_y = \frac{J_x - J_z}{J_y}\, w\, w_z, \qquad \dot w_z = \frac{J_y - J_x}{J_z}\, w\, w_y.
$$

Each of them feeds the other. If $J_x$ is the middle one of the three moments, both factors are
positive. A little yaw makes bank, the bank makes more yaw, and both grow like money in a bank, with
the rate

$$
\lambda = w \sqrt{\frac{(J_y - J_x)(J_x - J_z)}{J_y J_z}}.
$$

At 10 degrees per second the disturbance of the Delta-glider doubles every 7 seconds. If $J_x$ is
the largest or the smallest moment, one of the factors is negative. Then the yaw makes bank and the
bank *removes* yaw, and the disturbance only goes around in a small circle.

![A Delta-glider pitching with 10 degrees per second and a hundredth of that in yaw, without any torque. It turns over again and again.](../images/ch02-tumble.svg)

At first nothing seems to happen. The yaw doubles and doubles again, but from almost nothing. After
40 seconds it is large enough to matter, and in the next 20 the ship turns over. Now it pitches with
the *opposite* sign: in its own axes the turn has reversed. For somebody outside it still turns the
same way around, but its belly is where its back was.

Growth says how it begins. For the whole story there is a picture. A free ship keeps two numbers,
the length of $\mathbf{L}$ and the energy of its turn:

$$
E = \frac{1}{2}\left(\frac{L_x^2}{J_x} + \frac{L_y^2}{J_y} + \frac{L_z^2}{J_z}\right).
$$

In the space of the three components of $\mathbf{L}$, the first makes a sphere, and the second an
ellipsoid. The tip of $\mathbf{L}$ has to be on both, so it moves along the line where they cut each
other.

![Every curve is a free tumble of a Delta-glider, drawn as the path of its angular momentum in the ship's own frame. Around two axes the paths are closed loops. Through the third they part.](../images/ch02-sphere.svg)

Around the largest and the smallest axis the lines are small loops, and what begins near them stays
there. Around the middle axis they are not loops at all. A path that comes near this axis is led
away again, over to the other side of the sphere, where it comes near the opposite end of the axis.
This is the wing nut, at one glance.

## The Earth turns a ship

There is one torque that needs no engine. The lower end of a long ship is nearer to the Earth than
its upper end, and is pulled a little more. If the ship is tilted, this difference turns it toward
the vertical. It is the same tide that pulls the oceans, and that has turned the Moon until it
always shows us the same side.

With the unit vector $\mathbf{e}$ toward the center of the Earth, in the ship's axes, the torque per
kilogram is

$$
\mathbf{T} = \frac{3\mu}{r^3}\, (\mathbf{J}\mathbf{e}) \times \mathbf{e}.
$$

In a low orbit, this is at most a few hundred-thousandths of a newton meter per kilogram for a
Delta-glider, far less than any thruster gives. But it never stops, and it costs nothing. In April
1984 the Space Shuttle *Challenger* left a satellite in orbit that had no thrusters and no
gyroscopes: the Long Duration Exposure Facility, LDEF, a big drum covered with experiments. It was
built so that the tide kept its long axis vertical. It stayed like this for nearly six years, until
another Shuttle brought it home in January 1990.

![The long axis of LDEF swings about the vertical like a very slow pendulum. A large swing takes longer than a small one.](../images/ch02-gradient.svg)

A pendulum without friction swings forever, so LDEF had a damper that slowly took the swing away.
The original has a number for it, `GravityGradientDamping`. The file of LDEF sets it to 10, and the
Delta-glider has 20. It only works together with the Earth's torque.

## In Orbiter

The class `RigidBody` in `Rigidbody.cpp` has a function `EulerInv_full`, and its comment gives
Euler's equations as we have them. The integrators in `BodyIntegrator.cpp` treat position, velocity,
attitude and spin together, stage by stage. Three decisions are worth knowing:

- **Thrust and torque of the engines are computed once per frame** and stay the same during the
  stages. But the thrust turns with the ship. Gravity is computed again at every stage.
- **The Earth's torque is off** unless the user switches on the option `DistributedVesselMass`. It
  is also off when a frame covers more than a tenth of an orbit.
- **During very long steps**, when the ship follows its ellipse (Volume 1, Chapter 18), the last
  terms of Euler's equations are left out. The spin stays as it is, and nothing tumbles.

As a last resort, the spin is limited to $100\pi$ radians per second. The comment in the source
calls this 100 Hz, but it is 50 turns per second.

## In Rust

What a ship is for a torque fits into a small structure, in the new module `rigid`:

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:body}}
```

The cross product of `glam` does what its formula says, whatever hands the axes have. We only have
to put the factors into the right order. The Earth's torque is just as short:

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:tide}}
```

The integrators need nothing new. In Volume 1 we wrote them for anything that implements the trait
`Motion`: something that can be moved on with a constant rate. We now have a second thing of this
kind, the attitude together with the spin:

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:turning}}
```

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:motion}}
```

You know `change` from Chapter 1. The rate of an attitude is four plain numbers. We add them like
any other numbers, and only at the end of a step we make the attitude a unit quaternion again. The
original does it differently: it nudges the attitude stage by stage and corrects its length each
time. We will see what that costs.

Turning and falling belong together, because an engine pushes to where the nose points. Do we need a
third implementation, for both? No. Two motions at once are a motion, too:

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:pair}}
```

With these few lines the seven integrators of the Runge-Kutta kind know how to move and turn a ship
at the same time. The four symplectic ones also want the trait `Kicked` from Volume 1, Chapter 9.
They change place and velocity in turns. For a body that rotates this means: its attitude goes on
with a constant spin, and then the torque changes the spin.

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:kicked}}
```

That makes all eleven. This is what the traits were for.

A step of a whole ship looks like this. A `Craft` is the body, the push and torque of its engines,
and the switch for the Earth's torque. The fourth part, the `load`, is what the air and the ground
do to a ship. In this volume there is none:

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:craft_step}}
```

If nothing pushes and the Earth's torque is off, the way does not care about the turn. Then the ship
falls as in Volume 1, and turns by itself in `spun`. This keeps every flight of Volume 1 exactly as
it was, down to the last digit. If something pushes, or if the Earth turns the ship, both go through
the integrator as a pair. (Steps that are very long are an exception. We come to them below.)

In the world, the ship gets four components: `Attitude` and `NextAttitude`, which are to each other
as `State` and `NextState`, then `Rigid` with the body, and `Push`:

```rust
{{#include ../../../crates/orbiter-sim/src/turning.rs:fly}}
```

Three pieces of this system are for Volume 3: `Winged` are the wings of the ship, `Shod` are its
feet, and `outside` is everything that touches them. For a ship in empty space, `outside` is `None`,
and `buried` finds nothing. The type `Alone` says which ships this system moves: those that stand on
the ground, or are tied to another ship, or repeat a recorded flight belong to other systems, which
come later.

`Voyage` contains what this system shares with `fall`, its brother for points. Every system in the
phase `Forces` may add something to `Push`, and at the end of the step it is set back to zero.
Nobody does so yet. That changes in the next chapter.

A push is in newtons, and a `Craft` wants it per kilogram, so the system divides by the mass. The
function `mean_mass` knows that a ship becomes lighter while it pushes. Chapter 4 explains it.

## At work

The program leaves three ships alone. Each turns about each of its axes with 10 degrees per second,
and with a hundredth of that about the other two:

```rust
{{#include ../../code/examples/ch02_tumble.rs:over}}
```

```text
{{#include ../../code/output/ch02_tumble.txt:1:11}}
```

All three turn over if they pitch, and none if it yaws or banks. The ShuttlePB takes its time,
because its two large moments are nearly the same.

The original has a scenario for this, *The rotation model*. A Delta-glider tumbles wildly in it. We
load it into our world, tell the world what a Delta-glider is, and let it run at 60 frames per
second:

```text
{{#include ../../code/output/ch02_tumble.txt:13:27}}
```

The first three columns are the rates that the pilot sees, in degrees per second. They change all
the time. The energy, in joules per kilogram, does not. The angular momentum does not, either:
neither its length nor the direction in which it points among the stars, which are the last three
numbers. Remember that no line of code asks for this. It follows from Euler's equations and from the
attitude, and it holds only if the two fit together.

## How finely do we have to look?

A frame at a high time warp can be minutes long, and a ship tumbles many times in it. How large may
one part of a step be? We measure it. A Delta-glider tumbles for an hour, and the parts of the best
integrator cover this angle each:

```text
{{#include ../../code/output/ch02_tumble.txt:29:35}}
```

At 20 degrees, the energy is right to two parts in ten billion, after an hour of tumbling. At 90
degrees the error is hundreds of thousands of times larger. The original aims at 20 degrees, too,
but it never makes more than ten parts. If the ship turns by more than 200 degrees per frame, the
parts get larger and larger, and the tumble gets out of hand. The limit protects the frame rate. Our
computers are faster, so we allow a thousand parts:

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:spun}}
```

And beyond that? Then the ship turns more than fifty times from one frame to the next. Nobody can
see how it points, and we leave it as it is. When the time warp goes down, it tumbles on with the
right energy and the right angular momentum.

## LDEF

The last lines of the program put LDEF into its orbit, 10 degrees off the vertical, and print its
largest swing in the first revolution, and then after each of five days:

```text
{{#include ../../code/output/ch02_tumble.txt:37:39}}
```

Without the damper it swings on, and after five days there is no sign of a numerical error. With it,
the swing is gone after three days. A little less than one degree remains, and Exercise 5 asks why.

## How we know

The original's functions are the first judge. Euler's equations agree with `EulerInv_full` to 14
digits. For the integrators there is a surprise. If we nudge the attitude as the original does,
eight of its ten methods agree with ours to the last digit, in twenty steps with the Earth's torque.
A second test asks how good each method is:

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:test_order}}
```

The original would fail this one. A method of order 8 should make an error 256 times smaller if the
steps are half as long. With nudges it is only four times smaller, even with the best method: the
attitude never gets better than second order. Ours keeps the order that is in the name. So the
difference between the two is not an accident, and we know its size.

The other tests need no original. A free ship keeps its energy and its angular momentum in steps of
any length. If a ship turns while it pushes, its velocity goes around in a circle. After a full turn
it stands still again, but somewhere else, and we can compute by hand where:

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:test_push}}
```

## What it leaves out

- The principal axes are the ship's axes, always. When a ship has burned its fuel or docked to
  another one, this is not quite true. Chapter 15 finds the axes of two ships together.
- A real ship bends, and its fuel sloshes. That takes energy, but no angular momentum. Exercise 3
  shows what comes of it.
- The world does not yet know which ship has which moments of inertia. Every ship gets the
  original's guess for one that says nothing about itself, 20, 20 and 10 square meters. The next
  chapter changes that.

## Summary

- A force beside the center of mass accelerates the ship as if it were in the center, and adds the
  torque $\mathbf{F}\times\mathbf{r}$.
- A ship has three moments of inertia. The original stores them per kilogram, in square meters.
- A free ship keeps its angular momentum, not its angular velocity. In the axes of the ship, this
  gives Euler's equations.
- A turn about the axis with the middle moment is unstable, and the ship turns over again and again.
- The Earth pulls at the lower end of a ship a little more, which can keep a satellite upright.
- A pair of motions is a motion. Our integrators move and turn a ship at once, and keep their order.

## Exercises

1. A Delta-glider of 15 tons has two main engines with 160 kilonewtons each, one meter to the left
   and one meter to the right. The left one fails. How long does it take until the ship has turned
   by 90 degrees? You may leave out the last terms of Euler's equations. *Hint:* the angular
   acceleration is constant.
2. Make the disturbance of the pitching Delta-glider a hundred times smaller. How much later does it
   turn over? First guess it from the formula for $\lambda$, then change the program. *Hint:* how
   long does it take until something has grown by a factor of 100?
3. The glider in *The rotation model* is not quite stiff. Its wings bend, and slowly the energy of
   its turn becomes heat. How does it turn in the end, how fast, and how much energy has it lost by
   then? *Hint:* for a given $\mathbf{L}$, about which axis is the energy smallest? The first
   American satellite, Explorer 1, was built to spin about its long axis, and did not do so for
   long.
4. Between the planets, a ship tumbles with 10 degrees per second, at a time warp of 10,000 and 60
   frames per second. How large are the parts of a step in the original, and how many parts do we
   need? *Hint:* the original makes at most ten.
5. Why does LDEF not hang exactly vertical in the end? Compute the angle. *Hint:* its damper brakes *every*
   turn, as seen from the stars. But a satellite that always points to the Earth turns once per
   revolution.
