# Changing an Orbit

Your ship is in an orbit, but it is not the right one. The Space Station flies a hundred kilometers
higher. And its orbit is tilted against yours by seven tenths of a degree. That does not sound like
much. But a quarter of a revolution after the point where both orbits cross, seven tenths of a
degree are 83 kilometers.

Each of these errors has its own remedy: a burn at the right place, in the right direction, for the
right time. And each has a price in meters per second. In this chapter you learn to compute the
price before you pay it. Then we build the instrument that counts down to the burn, and at the end a
program flies both maneuvers without a pilot.

**In this chapter you will learn:**

- how to compute the two burns that lead from one circle to another
- why the cheapest way up takes half a revolution
- why turning the plane of an orbit is so expensive, and where it is cheapest
- what a weak engine costs, and how to get most of it back
- how the Align Planes MFD turns all this into a countdown

## Up and down

You know from Chapter 7 what a push forward does. The place where you push stays on the orbit, and
the opposite side rises. So the way to a higher circle needs two burns. The first one lifts the
opposite side up to the new altitude. Half a revolution later you are there, but you are too slow to
stay, and you would fall back to where you came from. A second push lifts the low side as well.

![Two burns along the velocity, half a revolution apart. Between them the ship flies half an ellipse.](../images/ch12-transfer.svg)

This way is named after Walter Hohmann, who described it in 1925, long before the first rocket left
the atmosphere. Between two circles it is the cheapest way with two burns, because both pushes go
exactly along the path and nothing is lost in turning the velocity.

To compute it, we need one formula, the vis-viva equation of Volume 1, Chapter 7. It gives the speed
$v$ at the distance $r$ from the center, on an orbit with the semi-major axis $a$:

$$
v^2 = \mu\left(\frac{2}{r} - \frac{1}{a}\right).
$$

A circle has $a = r$, so its speed is $\sqrt{\mu/r}$. The ellipse touches the inner circle at $r_1$
and the outer one at $r_2$, so its length is $r_1 + r_2$, and half of it is $a = (r_1 + r_2)/2$. The
price of each burn is the difference of two speeds at the same place:

$$
\Delta v_1 = \sqrt{\frac{2\mu}{r_1} - \frac{\mu}{a}} - \sqrt{\frac{\mu}{r_1}},
\qquad
\Delta v_2 = \sqrt{\frac{\mu}{r_2}} - \sqrt{\frac{2\mu}{r_2} - \frac{\mu}{a}}.
$$

From 300 kilometers up to the Space Station each burn is about 30 meters per second, less than a car
on a highway. The flight between them takes 46 minutes. Notice something strange: you have pushed
forward twice, and in the end you are slower than before. The engine has paid for the height, and a
bit of your speed has gone into it as well.

For small changes there is a rule that fits into a pilot's head. In a low orbit around the Earth, *one
meter per second moves the opposite side by 3.5 kilometers.* Exercise 2 shows where the number comes
from.

## Turning the plane

Two orbits around the same body lie in two planes, and these planes meet in a line through the
center of the body. The orbit goes through this line twice, at the *nodes*. At the ascending node,
the ship comes up through the plane of its target. At the descending node, it goes down through it.

![Two orbits in different planes meet at two nodes. To change from one to the other, the velocity needs another direction, and its length stays the same.](../images/ch12-plane.svg)

You can change the plane only at a node. The reason is simple. After a burn, your new orbit still
goes through the place where you were. If this place is not in the plane of the target, the new
orbit cannot lie in this plane.

At the node the velocity has to turn by the angle $i$ between the planes, and its length shall stay
the same. The old velocity, the new one and the burn form a triangle with two equal sides. Half of
it is a triangle with a right angle, and so

$$
\Delta v = 2 v \sin\frac{i}{2}.
$$

For small angles this is nearly $v \cdot i$, with the angle in radians. In a low orbit $v$ is 7.7
kilometers per second. One degree is 0.0175 radians, and it costs 134 meters per second, more than
twice the whole way up to the Space Station. A turn of 60 degrees costs as much as the orbital speed
itself.

That is why the launch site is important. A rocket that starts at the right moment flies into the
right plane from the beginning and pays nothing. It also explains where satellites turn their
planes: high up, where they are slow.

The formula is for one sudden push in exactly the right direction. This direction is not quite at a
right angle to the path, but a little backward, by half of the angle $i$. A pilot does something
simpler. The autopilot holds the nose at a right angle to the orbit (Chapter 8), and the direction
turns together with the orbit during the burn. Then the velocity never changes its length, and its
tip moves along an arc of a circle instead of the straight line. The arc is exactly $v \cdot i$
long. At one degree the difference to the straight line is a few millimeters per second, and at 28
degrees it is one percent.

## Engines need time

All these formulas are for a push that takes no time. A real burn takes seconds or minutes, and in
this time the ship moves on. Only one moment of the burn is at the right place. The first half comes
too early and the second one too late.

So the rule is: *begin half the length of the burn before the point.* Then the errors on both sides
have opposite signs, and most of them cancel out. The length is the change of velocity, divided by
the acceleration $F/m$:

$$
t = \frac{\Delta v \cdot m}{F}.
$$

This treats the mass as if it stayed the same, although fuel leaves the ship. For a burn of 100 m/s
with the engine of the ShuttlePB, this is an error of a tenth of a percent.

What does not cancel out is a loss. While the ship moves around the planet, "forward" at the
beginning and at the end are different directions, and a part of the push at one end works against
the push at the other. And there is a second reason. The energy of motion is $v^2/2$ for each
kilogram, so a push of one meter per second adds more of it when $v$ is large. This is the *Oberth
effect*, named after Hermann Oberth. In a long burn the ship climbs, gets slower, and the last part
of the fuel does less than the first.

![What a long burn wastes, for a burn along the velocity from a circular orbit 400 kilometers high. In the lower right part, a tenth of the thrust costs a hundred times the loss.](../images/ch12-losses.svg)

The Delta-glider loses a few meters per second on its way to the Moon. Atlantis, with its weak
orbital engines, would lose a kilometer per second. Real probes with weak engines use a trick. They
divide the burn into parts, and push for some minutes at each passage of the lowest point. Exercise
5 lets you try it.

## In Orbiter

For changes of size and shape the original has no instrument with a countdown. The Transfer MFD of
Chapter 17 can draw an orbit that you plan, but for a small climb a pilot burns and watches `ApA`
and `PeA` in the Orbit MFD until the numbers are right. This works surprisingly well.

For the plane there is an instrument, *Align Planes*, in `MfdAlign.cpp`:

![The Align Planes MFD, drawn by the functions of this chapter, some minutes before the ascending node.](../images/ch12-screen.svg)

- `RInc` is the *relative inclination*, the angle between both planes. `R` below it says how fast it
  changes. During a burn it must be negative.
- The dial shows your orbit from above. `P` is the ship, and it flies against the hands of a clock.
  The yellow line is where the planes meet, with the ascending node `AN` and the descending node
  `DN`.
- `dA` is the angle from the ship to each node, and `TtN` the time to it.
- The lower part is the plan: the direction, the price, the length of the burn `BT`, and the time
  until it begins, `TtB`.

The directions need a moment of thought. At the ascending node the ship is about to rise above the
plane of the target. The push has to stop this motion, and so it goes down, to the *antinormal*
side, `NML-`. At the descending node it goes to the normal side, `NML+`. Both are autopilots of
Chapter 8: `;` is normal and `'` is antinormal.

At the right moment, a yellow `[BURN]` appears instead of the countdown. Hold the main engine until
`RInc` is as small as it can get. It will not become exactly zero. If there is too much left, there
is another node half a revolution later.

The same instrument helps before a launch. For a ship on the ground, it counts down to the moment
when the rotation of the planet carries the launch site through the plane of the target. This part
belongs to Volume 3, Chapter 13.

## In Rust

The maneuvers get a module of their own in `orbiter-core`, away from any instrument. Hohmann's way
is a small type with one constructor:

```rust
{{#include ../../../crates/orbiter-core/src/maneuvers.rs:hohmann}}
```

It works downward as well. Then both burns are negative, and this means backward.

The nodes come from vectors, and not from the inclination and the longitude of the node in the list
of elements. Those are measured against the ecliptic, and here we compare two orbits with each
other. The angular momentum of each orbit is a vector at a right angle to its plane. The angle
between two of them is the tilt. And their cross product is at a right angle to both, so it lies in
both planes at the same time: this is the line of nodes.

```rust
{{#include ../../../crates/orbiter-core/src/maneuvers.rs:node}}
```

The closure `node` is called twice, for the two ends of the line. It returns an `Option`, because an
open orbit does not come back. If the node is behind the ship, or in a direction where the hyperbola
never goes, there is none.

How long does the ship need to the node? An angle has to become a time, and this is Kepler's
equation in its easy direction (Volume 1, Chapter 6). From the true anomaly we get the eccentric
one, from this the mean anomaly, and the mean anomaly grows evenly:

```rust
{{#include ../../../crates/orbiter-core/src/elements.rs:time_to}}
```

**A display with a memory.** All instruments until now were functions of the present. This one needs
the past, for two things. `R` says how fast the tilt changes: the difference to the last picture,
divided by the time between the two. And `[BURN]` has to stay on the screen after the ship has
passed the node, but only if it was there before.

So the trait `Instrument` has a function `observe`, which is called before every picture and may
change the mode. The plan of the last time goes into the plan of this time:

```rust
{{#include ../../../crates/orbiter-core/src/mfd/align.rs:plan}}
```

`Phase::Ground` is the case of a ship that waits for its launch, and `closest` belongs to it. In an
orbit, the variable `near` is the node that is less than a quarter of a revolution away, ahead of
the ship or behind it. Look at the last lines about `burning`: the burn begins when the way to this
node is shorter than half the burn. It then goes on as long as the same node is near.

The mode itself is only glue. It keeps the plan between two pictures:

```rust
{{#include ../../../crates/orbiter-sim/src/displays/align.rs:observe}}
```

The target can also be a plane in which nobody flies. The button `ELS` asks for its inclination and
for the longitude of its ascending node. Must `Plan` know about this? No. We invent something that
flies in this plane, and the instrument treats it like every other target:

```rust
{{#include ../../../crates/orbiter-sim/src/displays/align.rs:plane}}
```

How large the invented orbit is does not matter, because only its plane is used.

## At work

Now a flight without a pilot. The program `ch12_maneuvers` loads the scenario `to-the-station.scn`
from the last chapter, and a small type flies the ship. It can point the nose, wait, and burn until
a condition is fulfilled:

```rust
{{#include ../../code/flight.rs:flight}}
```

It uses the same autopilots and the same engine key as you do. The first maneuver is the plane. The
program reads the instrument, takes the node that comes first, turns the nose, waits, and burns
until the tilt stops getting smaller:

```rust
{{#include ../../code/pilots.rs:align}}
```

```text
{{#include ../../code/output/ch12_maneuvers.txt:2:4}}
```

The tilt was 0.715 degrees, and after four seconds of burning it is a thousandth of a degree. At a
distance of 6700 kilometers from the center, this is about 100 meters.

Then it climbs, with a plan and with a comparison at the end:

```text
{{#include ../../code/output/ch12_maneuvers.txt:7:11}}
```

The flight agrees with the plan within half a meter per second. It does not agree exactly, and the
lines in the middle say why. The plan begins on a circle, but the first orbit was none: its highest
point was six kilometers above its lowest. And the program does not fight for the last meter. It
ends the second burn when the low side is a kilometer below the goal. By the rule of 3.5 kilometers,
this is worth 0.3 m/s.

At last, the program climbs to 2000 kilometers four times, with weaker and weaker engines:

```text
{{#include ../../code/output/ch12_maneuvers.txt:14:18}}
```

With a tenth of the thrust, nearly nothing is lost. With one percent, the burn takes a third of a
revolution, and nine percent of the fuel are for nothing.

Try the first maneuver yourself. Start the scenario, speed up the time until `TtB` is below 100
seconds, go back to normal time, press `'`, and wait for the yellow word. Then hold the main engine,
and watch `RInc`.

## How we know

**The nodes.** A test takes four orbits against a level plane. For each node it asks the orbit where
the ship will be after `time` seconds. It must be in the plane to a millimeter, with a vertical
velocity of the right sign, and with the speed that the node promised. Two of the orbits are open.
One of them has a single node, and the other has none.

**The triangle.** Another test flies to a node, changes the velocity by the vector that the triangle
demands, and measures the new tilt. It is zero, up to a billionth.

**The transfer.** From the first burn the orbit is computed with the functions of Volume 1. After
`time` seconds the ship is at the outer circle, on the opposite side, and the second burn makes its
speed that of the circle.

**The countdown.** With a tilt of one degree, an acceleration of 1 m/s² and a node 10 degrees ahead,
one can compute everything by hand: 134 m/s, 134 seconds, and a start 67 seconds before the node.
The test does the same, and it also checks that a burn stays on the display behind the node, but
only if it has begun.

And the flight itself is a test. If a sign were wrong anywhere, in the nodes, the display or the
autopilot, the tilt would have grown, the burn would have ended at once, and the 0.715 degrees would
still be there.

## What it leaves out

- A planner. The type `Hohmann` could fill a display with a countdown for climbs, as some add-ons
  have. We have the parts for it now.
- The two burns do not wait for the station. We reach its orbit, but not the station itself. This is
  the problem of the next chapter.
- The turn and the second burn of a climb can be done together, with one push in a direction between
  both. For flights to high orbits this saves a lot. Appendix B has the numbers.

## Summary

- Between two circles, burn forward, fly half a revolution, and burn forward again. Both prices come
  from the vis-viva equation.
- In a low orbit around the Earth, 1 m/s moves the opposite side by 3.5 kilometers.
- The plane can be changed only at a node. The price is $2v\sin(i/2)$, or $v \cdot i$ with the nose
  at a right angle to the orbit. One degree in a low orbit costs 134 m/s.
- At the ascending node push to the antinormal side, at the descending node to the normal side.
- Begin half the length of the burn before the point. Weak engines lose, and several short burns
  lose less than a long one.

## Exercises

1. Satellites for television stand still over the equator, 35,793 kilometers high. What do the two
   burns from an orbit of 300 kilometers cost, and how long does the flight take? *Hint:
   `Hohmann::new`.*
2. Show that a small push $\Delta v$ on a circle with radius $r$ and speed $v$ moves the opposite
   side by about $4r\,\Delta v/v$. What is this for one meter per second, around the Earth and
   around the Moon? *Hint: how does $a$ change when $v$ changes a little?*
3. At what angle does turning the plane cost as much as leaving the Earth from the same orbit? By
   how much is the pilot's way, always at a right angle, more expensive than the sudden push, for 1,
   28 and 90 degrees?
4. An orbit goes from 300 to 3000 kilometers, and you want to turn its plane by 5 degrees. One node
   is at the lowest point and the other at the highest. Which one do you take, and how much do you
   save?
5. A tug has an engine that accelerates it by only 0.24 m/s². It shall climb from 300 kilometers
   until its highest point is 2000 kilometers high. Compare one long burn with four shorter ones,
   each at the lowest point of the orbit. *Hint: between two burns the tug has to go around once.*
