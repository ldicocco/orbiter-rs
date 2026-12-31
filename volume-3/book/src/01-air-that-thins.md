# Air That Thins

On 14 October 2012 Felix Baumgartner stepped out of a capsule under a balloon, 39 kilometers above
New Mexico. Less than a minute later the fall was faster than sound. Then something happened that no
falling stone in a schoolbook does: the fall became slower and slower, although gravity pulled as
before.

The reason stands above every point of the ground: a column of air, ten tonnes for each square
meter. It carries itself, and from this one fact follows how it thins with the altitude. In this
chapter the planets of our simulator get their air, and at the end we repeat the jump.

**In this chapter you will learn:**

- why pressure is the weight of the air above
- what a scale height is, and how large it is on other planets
- how density turns into a force that grows with the square of the speed
- what terminal speed is, and why it changes during a fall
- how a planet gets air in the simulator, and where that air ends

## A column that carries itself

![A slice of air is carried by the pressure below it, which must be larger than the pressure above it by the weight of the slice.](../images/ch01-column.svg)

Cut a thin slice out of the air. It does not fall, so the forces on it cancel. From below, the
pressure $p$ pushes it up; from above, a slightly smaller pressure pushes it down; and it has a
weight. Let the slice have the thickness $dh$ and an area of one square meter. Then it has the mass
$\varrho\,dh$, with the density $\varrho$, and

$$
\frac{dp}{dh} = -\varrho\, g.
$$

Add up all slices from here to the end of the air, and you see what pressure is: the weight of
everything above one square meter. At sea level it is 101,325 newtons. Divide by $g$ and you get
10.3 tonnes. You do not notice them, because they press on you from all sides, also from inside.

The equation has two unknowns, the pressure and the density. The **ideal gas law** connects them:

$$
p = \varrho R T.
$$

$R$ is the gas constant of the mixture, 287 J/(kg K) for the Earth's air, and $T$ is the absolute
temperature. Warm air of the same pressure is thinner, and that is why a balloon rises.

Suppose that the temperature is the same everywhere. Then density is proportional to pressure, and
the equation says that $p$ falls at a rate that is proportional to $p$ itself. Only one kind of
function does this:

$$
p(h) = p_0\, e^{-h/H}, \qquad H = \frac{R T}{g} = \frac{p_0}{\varrho_0\, g}.
$$

$H$ is the **scale height**. Every climb by $H$ leaves 37 percent of the pressure, and every climb
by $0.69\,H$ leaves half of it. For the Earth with 288 K, $H$ is 8 kilometers, and the pressure
halves every 5.5 kilometers.

There is a second way to read the formula. $\varrho_0\,H$ is the mass of the whole column. So $H$ is
the height that the atmosphere would have if it were as dense everywhere as it is on the ground. A
layer of 8 kilometers on a ball with a radius of 6371: the skin of an apple is thicker.

Do we believe this? Let us add up the slices. In Rust, the law is four lines:

```rust
{{#include ../../../crates/orbiter-core/src/atmosphere.rs:exponential}}
```

And this is the weight of the slices above an altitude:

```rust
{{#include ../../code/examples/ch01_fall.rs:column}}
```

```text
{{#include ../../code/output/ch01_fall.txt:1:6}}
```

The air really carries itself. At 50 kilometers, two thousandths of it are left above you. (The
scale height is not the 8.4 kilometers that belong to 288 K, because the original's file gives the
Earth the density of air at 0 °C.)

## Other worlds

![Density in simple atmospheres, from the original's planet files. A straight line on this scale is an exponential law, and a flat line is a small scale height.](../images/ch01-planets.svg)

A scale height grows with the temperature and falls with the gravity, and it is larger for light
gases. On the giant planets, the air is mostly hydrogen, and $H$ is a multiple of ours.

Titan is the surprise. It is a cold moon, only half as large again as ours. But its weak gravity
lets the air reach far up, and there is a lot of it: the pressure on the ground is higher than here,
and the density is five times as high. A person with wings on their arms could fly there. Venus has
50 times the Earth's density on the ground. If you want to land there, you need no parachute, but
you do need a refrigerator. Mars has a sixtieth of the Earth's density: too little to brake a ship,
and too much to ignore it. No planet is more difficult to land on.

## A force that grows with the square

A body with the cross section $A$ that moves with the speed $v$ meets a mass $\varrho v A$ of air in
each second. It gives this air a part of its own speed $v$. Momentum per second is a force, so the
force must have the form $\varrho v A \cdot v$, times a number that says how large the part is. By
tradition there is a one half in it:

$$
D = \frac{1}{2}\varrho v^2\, c_D\, A = q_\infty\, c_D\, A.
$$

$c_D$ is the **drag coefficient**. A flat plate across the flow has about 1.2, a ball one half, and
a good wing one hundredth. The combination $q_\infty = \frac{1}{2}\varrho v^2$ is the **dynamic
pressure**, and it is the most important number of this volume. It is the pressure that you feel on
a hand that you hold out of the window of a car. Wings, rudders, parachutes, the walls of a rocket:
all of them only feel $q_\infty$, and it does not matter to them whether it comes from thick air or
from high speed.

A fall ends in balance. The drag grows until it equals the weight, and from then on the speed stays
the same:

$$
v_t = \sqrt{\frac{2 m g}{\varrho\, c_D A}}.
$$

This is the **terminal speed**. What counts of the body is $m/(c_D A)$, the mass that stands behind
each square meter of drag. Let us call it the *heaviness*; engineers say ballistic coefficient. A
person who lies flat in the air has about 200 kilograms per square meter, a hammer 325, and a
feather about one.

## Three things fall

In August 1971 the astronaut David Scott stood on the Moon, held up a hammer and a feather, and let
them go. They reached the ground together. We can do this experiment everywhere. A falling thing has
an altitude and a speed, and in each step we ask for the density where it is:

```rust
{{#include ../../code/examples/ch01_fall.rs:fall}}
```

The step first goes half the way, and then uses what it finds there for the whole way. You know this
trick from Volume 1, Chapter 8: it makes the error of a step much smaller for the price of a second
evaluation.

```text
{{#include ../../code/output/ch01_fall.txt:22:31}}
```

The last column is the terminal speed near the ground. On the Earth the feather has nearly reached
it after 1.6 meters, and the other two are far away from theirs. Galileo's stones fell together
because they were heavy, not because there was no air.

Look at Mars. There even the feather falls almost like the hammer. A person would fall with 273
meters per second at last, which is faster than sound in that cold air. This one line of the table
explains why every lander on Mars needs a heat shield, *and* a parachute, *and* engines: the air
gives up long before the ship is slow.

## The jump

Now 39 kilometers. The terminal speed depends on the density, and the density on the altitude. With
the exponential law it is

$$
v_t(h) = v_t(0)\, e^{h/2H},
$$

so it halves whenever the body falls by $1.39\,H$, 11 kilometers. High up it is enormous, and nobody
ever reaches it:

```text
{{#include ../../code/output/ch01_fall.txt:33:48}}
```

![A jump from 39 kilometers, computed for a person of 130 kilograms with a suit. The dashed line is the speed of sound in the standard atmosphere.](../images/ch01-fall.svg)

For half a minute this is a fall in a vacuum. Then the terminal speed comes down to meet the falling
person. At the moment when both are equal, drag and weight are in balance, and the speed is at its
maximum. From there on the person falls *faster* than their terminal speed allows, the drag is
larger than the weight, and they become slower for the rest of the way. They follow the terminal
speed like somebody who walks down a stair, always one step behind.

If you want to know how good this is, compare it with the real jump. Its fastest moment was measured
with 377 meters per second, and the parachute opened after 4 minutes and 20 seconds. Our person
reaches 367 meters per second, and after 260 seconds they are 1742 meters above the sea, or a few
hundred meters above New Mexico. We have put in a mass and a drag area that we guessed, and an
atmosphere that knows nothing of the weather on that day.

The table does not use the exponential law, but the standard atmosphere of the next chapter. With
288 K everywhere, the air at 30 kilometers is too dense by more than a half, and the jump is slower:

```text
{{#include ../../code/output/ch01_fall.txt:49:50}}
```

## In Orbiter

A planet file with `AtmPressure0` and `AtmDensity0` has exactly the exponential atmosphere, and
nothing else is needed. `Planet::GetAtmParam` computes $H$ from the two numbers and gives the whole
planet a temperature of 288.16 K. The altitude is measured from the mean radius and not from the
ground, so that there is more air in a valley than on a mountain. Three more entries can follow:
`AtmGasConstant` and `AtmGamma`, which decide the speed of sound, and `AtmAltLimit`, above which
there is a vacuum.

The Earth, Mars and Venus are better off. Their air comes from a module, a small library that the
file of the planet names, and we get to know these in Chapter 2. The other seven worlds with air
have the simple one. This is what all of them say about the ground:

```text
{{#include ../../code/output/ch01_fall.txt:8:20}}
```

We should read such a table with some suspicion, and it does have a few surprises.

- *Io.* A pressure of $10^{-4}$ pascals with a density of $10^{-4}$ kilograms per cubic meter gives
  a scale height of half a meter. A ship that stands on Io has its feet in the air and its nose in a
  vacuum. The author has put question marks behind the numbers in the file. The density should be
  about ten thousand times smaller.
- *Titan.* Its temperature is 94 K, not 288 K. The scale height does not suffer, because it comes
  from the pressure and the density. But the speed of sound is wrong, 339 meters per second instead
  of 194, and with it every Mach number.
- *Triton's* air ends at 20 kilometers, and there a third of it is still left. A ship on its way
  down meets the edge like a step. Exercise 5 asks whether anybody would notice.

All this is harmless, as long as you know it. The port keeps these numbers. They belong to files
that everybody can change, and Exercise 4 is about how.

## In Rust

The state of the air at a place is three numbers:

```rust
{{#include ../../../crates/orbiter-core/src/atmosphere.rs:air}}
```

An `Atmosphere` is a way to compute them, together with the numbers from the file. In the original,
a base class has a virtual function, and each model is a library that is loaded when the program
starts. We know all models when we compile, so an `enum` is enough. The compiler reminds us of every
place that has to change if there is a new one.

```rust
{{#include ../../../crates/orbiter-core/src/atmosphere.rs:model}}
```

The method `at` returns an `Option`. Above the limit there is no air, and somebody who asks has to
say what they do then. The original returns `false` and sets all three numbers to zero.

In the simulated world, the air becomes a component of its planet. A ship gets a component, too. It
says what the ship finds around itself:

```rust
{{#include ../../../crates/orbiter-sim/src/air.rs:components}}
```

`Surroundings` has the longitude, the latitude, the altitude, the velocity over the ground, the
pressure and the density. In every step, one system fills in this component for all ships:

```rust
{{#include ../../../crates/orbiter-sim/src/air.rs:sense}}
```

It runs twice in a step. At the beginning it runs before the forces, because they need the air. At
the end it runs again with the new date, because an instrument that shows the airspeed should not be
one frame behind. The function `look_around` does the same for a world that has just been loaded,
before its first step.

The first customer is already there. In Volume 2, Chapter 4, the system `burn` asked its engines for
their thrust at the pressure zero, and we promised the right number for later. This is what has
changed in it:

```rust
{{#include ../../../crates/orbiter-sim/src/engines.rs:pressure}}
```

A Delta-glider on the runway of Cape Canaveral now has a fifth less thrust than in space.

## How we know

The sum of the slices has shown that the law is a solution of its equation, and the jump that the
force has the right size. What remains is the simulator. A test puts a Delta-glider at one kilometer
and another one above the air, opens the engines of both, and compares what they gain in one step:

```rust
{{#include ../../../crates/orbiter-sim/src/air.rs:test_thrust}}
```

The wings do not disturb this test. The ship has not started to move through the air yet, and
without speed there is no dynamic pressure.

## What it leaves out

- A real drag coefficient is not a number. It depends on the speed, on the shape, and on how sticky
  the air is for a body of this size. Near the speed of sound it can double. Chapter 3 has more of
  this.
- There is no wind and no weather. The air turns with its planet like a solid shell. The original
  has a function for wind, but it is switched off.
- A body in air also floats a little. For a ship this does not matter; for a balloon it is
  everything, and we have none.
- In the simple atmosphere, the gravity does not get weaker with the altitude. At one scale height,
  the error is a quarter of a percent.

## Summary

- Pressure is the weight of the air above one square meter. From this follows $dp/dh = -\varrho g$.
- With the same temperature everywhere, pressure and density fall exponentially, with the scale
  height $H = RT/g$: 8 kilometers on the Earth, 16 to 18 on Venus and Titan.
- Drag is $q_\infty c_D A$, with the dynamic pressure $q_\infty = \frac{1}{2}\varrho v^2$.
- The terminal speed is where the drag equals the weight. It doubles every 11 kilometers upward.
- In the simulator, the air is a component of a planet, and each ship has a component that says what
  it finds around itself. Engines are the first to use it.

## Exercises

1. You sit in an airplane at an altitude of 10 kilometers. How much air is above you, in percent,
   and how large is the force on a window of 25 by 35 centimeters, if the cabin has the pressure of
   an altitude of 2 kilometers? *Hint:* use the scale height of the simple Earth.
2. A molecule of nitrogen on the ground flies with about 500 meters per second. How high would it
   get, if it flew straight up and hit nothing? Compare with the scale height. *Hint:* energy.
3. A parachute has a drag coefficient of 1.5. How large must it be for a landing of 100 kilograms at
   5 meters per second on the Earth? And on Mars, for the 900 kilograms of the rover Curiosity?
   *Hint:* solve the formula of the terminal speed for $A$.
4. How dense should the air of Io be, for its pressure in the file, if it is sulfur dioxide
   ($R = 130$ J/(kg K)) with 110 K? What is the scale height then? The gravity on Io is 1.8 m/s².
   *Hint:* the ideal gas law.
5. Triton's air ends at 20 kilometers. A lander comes down there with 1000 meters per second, a mass
   of 10 tonnes and a drag area of 30 square meters. With what does the edge of the air brake it?
   Would you feel it? *Hint:* the numbers are in the table of this chapter.
6. Let `fall` start at 39 kilometers above Titan, with the person in the pressure suit. How long
   does the fall take? *Hint:* `SimpleAir::of("Titan")` has the air. Bring something to read.
