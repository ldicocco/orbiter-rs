# The Orbit MFD

You press the main engine key for thirty seconds and let it go. The ship is quiet again, the stars
stand still, and out of the window nothing has changed. But something has: your orbit is a different
one, and an hour from now you will be thousands of kilometers higher than you would have been. How
can you see that?

If a pilot of Orbiter could keep only one instrument, it would be the one of this chapter. It draws
the orbit and prints a list of eighteen numbers, and it answers the most important question of space
flight: if I do nothing from now on, where will I be? Hold the engine key and watch the ellipse
grow. Many people have understood orbits in this moment.

We have everything for it. The orbit from a position and a velocity is from Volume 1, Chapter 7, and
the screen with its buttons is from the last chapter. What is left is a drawing.

**In this chapter you will learn:**

- what the drawing and the eighteen numbers mean, and which of them a pilot really reads
- why the ellipse is a statement about now, and not about the future
- how to show orbits in different planes on one flat screen
- what the number after the `G` says, and why it is red long before you reach the Moon
- how to write a mode with choices: a body, a target, a plane

## The screen

![The Orbit MFD for a ship on its way up to the ISS, drawn by the functions of this chapter. The ship is green, the target yellow.](../images/ch11-screen.svg)

The gray circle is the Earth in its true size. The green ellipse is your orbit, and the green line
from the center ends at your ship. Three kinds of marks are on the ellipse:

- The filled disc is the *periapsis*, the lowest point, and the ring opposite it is the *apoapsis*,
  the highest.
- The filled square is the *ascending node*. There the ship goes from the south side of the
  reference plane to the north side. The empty square is the descending node, and the dashed line
  connects both.
- Everything in yellow is the same for the target.

The list next to it has the elements of Volume 1, Chapter 7, and values that come from them.
Eighteen numbers look like a lot. Most of the time a pilot looks at six of them:

| Line | Meaning | The question behind it |
|---|---|---|
| `PeA` or `PeR` | altitude of the periapsis, or its distance from the center | Will I hit the air? |
| `ApA` or `ApR` | the same for the apoapsis | Was the burn long enough? |
| `PeT`, `ApT` | seconds until the ship is there | When is the next burn? |
| `Ecc` | eccentricity | Is the orbit a circle? |
| `Inc` | inclination | Am I in the right plane? |

The button `DST` changes between distances from the center and altitudes above the surface. If you
forget it, you make an error of 6371 kilometers.

The others are for special moments. `SMa` and `SMi` are half the length and half the width of the
ellipse, `T` is the time for one revolution. `Rad` or `Alt` is where the ship is now, and `Vel` is
its speed. `LAN`, `LPe` and `AgP` are angles that say how the ellipse lies in space. The last four
say in different ways where the ship is on it: `TrA` is the angle from the periapsis, and `MnA` the
angle that grows evenly with the time. `TrL` and `MnL` are the same two, counted from the reference
direction.

## Now, not later

Where do the numbers come from? The instrument takes the position and the velocity of the ship,
relative to the body in the middle, and computes the one orbit that goes through this place with
this velocity. It does this anew for every picture. It has no memory.

Such an orbit is called *osculating*, from the Latin word for kissing. It touches the real path at
the place where the ship is now, with the same direction and the same speed. The ship would follow
it if from now on only this body pulled, as a perfect sphere, and if no engine ran.

As long as this is nearly true, the ellipse stands still. When it moves, you learn something. While
an engine runs, it changes many times in a minute. When the Moon pulls at the ship, it changes
slowly, without any engine. And when nothing seems to happen, but `ApA` gets smaller with every
revolution, you have found the uppermost air (Volume 3).

## A flat picture of space

An orbit is a flat curve, but it lies in a plane that is tilted in space. Two orbits lie in two
planes. A screen is flat too, and so we have to choose from where we look.

![The same two orbits, seen from above the equator and from above the ship's own orbit.](../images/ch11-planes.svg)

The button `PRJ`, for *projection*, chooses one of three planes. We look down on it from above, so
that the plane is the screen:

- the reference plane, which is the ecliptic or the equator,
- the plane of the ship's orbit,
- the plane of the target's orbit.

Only in its own plane does an orbit show its true shape. In every other one it looks narrower. A
circle that is tilted by the angle $i$ becomes an ellipse whose width is $\cos i$ times its length.
How can you tell such a false ellipse from a true one? Look at the body in the middle. For a tilted
circle it is in the center of the ellipse. For a true ellipse it is in a focus.

To look down on a plane, we turn everything until the plane lies flat. For the reference plane there
is nothing to turn, because our coordinates belong to it: x and z are in the plane, and y is up. For
the orbit of a ship, the direction that has to go up is the one at a right angle to the orbit, and
this is the direction of the angular momentum. With our left-handed axes it is
$\mathbf{h} = \mathbf{v} \times \mathbf{r}$ (Volume 1, Chapter 5). So we need a turn that takes
$\mathbf{h}$ to the y axis.

There are many such turns, because afterwards we could still turn the picture on the screen. The
best one is the shortest. It turns around the line in which both planes meet, and this is the line
of nodes. So the nodes stay where they are when you press `PRJ`, and the rest of the picture folds
around them.

The rest is simple. A point has x, y and z after the turn. We draw it at x and z and forget y.

## Whose orbit?

An ellipse needs a body in its focus. Near the Earth there is no doubt. But on the way to the Moon,
whose orbit should the instrument show?

The number after the `G` at the bottom is a help. It is the share of the reference body in the
attraction of all bodies:

$$
G = \frac{m/r^2}{\sum_i m_i/r_i^2}
$$

The strengths are simply added, without their directions. If another body pulls more strongly than
the reference body, the number turns red.

![How much of the attraction comes from whom, on a straight line from the Earth to the Moon.](../images/ch11-shares.svg)

Follow the curves from the left to the right, and you find a surprise. Between 259,000 and 356,000
kilometers, the strongest body is neither the Earth nor the Moon. It is the Sun. Should you now look
at your orbit around the Sun? No. The Sun pulls the ship and the Earth in nearly the same way, so
both fall together, and between them this pull is not noticed. That is why the Moon goes around the
Earth, although the Sun attracts it more than twice as strongly.

So the red number is a warning and not an order. It says: look at who else is here. For the choice
itself we have the rule of Volume 1, Chapter 14, and the button `AR`, for *automatic reference*,
uses it.

## In Orbiter

`Instrument_Orbit` in `MfdOrbit.cpp` has nine buttons. `UpdateDraw` turns the states of ship and
target into the frame that `FRM` has chosen, computes the elements, chooses the scale so that the
largest distance fits on the screen, and draws. The points of an ellipse come from its equation, for
a hyperbola as well, and matrices turn them.

An open orbit has no apoapsis and no period, and the original prints `N/A` for them, *not
available*. The hyperbola ends where the screen ends.

The button `HUD` copies the reference to the head-up display. Then the direction of flight there is
the one relative to the same body. This is important when you arrive at the Moon, because prograde
relative to the Moon and prograde relative to the Earth are not the same direction.

## In Rust

As with the head-up display, what is on the screen is decided by a function without any world around
it. It gets the settings and the facts, and returns a drawing. These are the facts:

```rust
{{#include ../../../crates/orbiter-core/src/mfd/orbit.rs:facts}}
```

And this is the function, from the title to the list:

```rust
{{#include ../../../crates/orbiter-core/src/mfd/orbit.rs:draw}}
```

The look at another plane is a value of type `DQuat`, a turn as in Chapter 1. For the reference
plane it is `IDENTITY`, the turn that does nothing. For an orbit it comes from the function `onto`.
The library `glam` has the shortest turn between two directions already, so there is not much left:

```rust
{{#include ../../../crates/orbiter-core/src/mfd/chart.rs:chart}}
```

The type `Chart` will also draw the orbits of the next chapters. For the path itself we ask the
orbit for its place at 97 angles:

```rust
{{#include ../../../crates/orbiter-core/src/mfd/chart.rs:path}}
```

Why the *eccentric* anomaly for an ellipse? With equal steps of the true anomaly, the points would
be close together near the periapsis and far apart at the other end. With equal steps of the
eccentric anomaly they lie as if on a circle that was pressed flat. There they are closest where the
curve is sharpest.

The list is a table of names and values. A value that does not exist is a `None`, and only at the
end does it become the text ` N/A`:

```rust
{{#include ../../../crates/orbiter-core/src/mfd/orbit.rs:lines}}
```

**The mode** in `orbiter-sim` connects this with the world. It has three fields: the settings, a
reference and a target. The method `facts` looks up what the drawing needs:

```rust
{{#include ../../../crates/orbiter-sim/src/displays/orbit.rs:mode}}
```

Every step can fail. The ship may be alone in the world, or the chosen body may be gone. The `?`
after each step ends the method with `None`, and then the screen says `no data`. A target that has
disappeared is no failure. It is just not drawn.

> [!NOTE]
> **Different from the original.** There the instrument keeps the reference that it had at the
> beginning, until you press `AR`. If you fly to the Moon and forget it, you look at an orbit around
> the Earth with a red number. Here the reference changes by itself, as long as you have not chosen
> one with `REF`. `AR` goes back to this.

The buttons are one `match`, and four of its arms take a setting to its next value:

```rust
{{#include ../../../crates/orbiter-sim/src/displays/orbit.rs:instrument}}
```

`REF` and `TGT` return early. They answer with a question, and the display from the last chapter
shows the list. A key that this mode does not know is `Ignored`. The functions `read` and `write`
translate the settings from the words of a scenario and back. As targets you get everything that
moves around the same body, with the nearest first.

## At work

The scenario `to-the-station.scn` is the beginning of a journey that will take three chapters. A
ShuttlePB is in an orbit 300 kilometers high, and the Space Station is higher and ahead:

```sh
cargo run --release -- --scenario volume-2/code/scenarios/to-the-station.scn
```

![A screenshot of the program: the cockpit of the ShuttlePB with the Orbit MFD on the left. The station is the yellow orbit.](../images/screens/ch11-cockpit.png)

Try the buttons. Look at the station's orbit with `PRJ`, and at its numbers with `MOD`. Then hold
the main engine key and watch the green ellipse.

Without a window we can do the same. The program `ch11_orbit_mfd` loads the scenario of Chapter 7,
presses `MOD` once, and prints the words of the display at their places:

```text
{{#include ../../code/output/ch11_orbit_mfd.txt:1:21}}
```

The ship and Mir are 200 meters apart, and with four digits their orbits are the same. This
instrument shows orbits. It does not show neighbors. For the last kilometers a pilot needs another
one (Chapter 14).

Now the main engine burns for half a minute, in the direction of flight:

```text
{{#include ../../code/output/ch11_orbit_mfd.txt:23:31}}
```

Compare `PeA`, `ApA` and `Alt`. The ship is at an altitude of 2000 kilometers before the burn and
after it, because half a minute is short. The periapsis is there, too. But the apoapsis moves up,
more than 100 kilometers per second of burning. The place where you push stays, and the opposite
side of the orbit moves. This is the rule of Chapter 7, and here you see it happen.

The last flight has no engine at all. A ship falls away from the Earth, up to the distance of the
Moon, but the Moon is somewhere else. For six days, only gravity works:

```text
{{#include ../../code/output/ch11_orbit_mfd.txt:33:41}}
```

If there were only the Earth, all columns except `Rad` would always have the same numbers. But the
Sun and the Moon pull a little, and so the ellipse changes from day to day. The periapsis is 179
kilometers higher after six days. If you had planned to come back to the air of the Earth at this
point, you would miss it. `Inc` changes, too, by 0.14 degrees.

And look at `G`. It is red from the second day on, down to 0.31. Nevertheless the ellipse around the
Earth is a good description of this flight during all six days.

## How we know

**The elements** are those of Volume 1, and there they are compared with the original's own code,
with 13 digits.

**The shape.** A test draws an orbit in its own plane, measures the distances of all points of the
drawing from the middle, and compares the smallest and the largest with the periapsis and the
apoapsis. It also turns the direction of the node and asks whether it has stayed where it was.

**The list.** A test writes the numbers for a circle 400 kilometers high, and for the same ship with
one and a half times the speed. The second one is a hyperbola, and it must have `N/A` in the right
lines.

**The frame.** The orbits in `to-the-station.scn` are written in the ecliptic, because this is the
way of all scenarios. They were computed from other numbers, relative to the equator: an inclination
of 51.10 degrees for the ship and of 51.64 for the station. When the display shows these numbers
with `FRM` at `EQU`, everything between the file and the screen has worked, and also the tilted axis
of the Earth. You can check it in the screenshot.

## What it leaves out

- The real path. An ellipse is honest only near the present. The original draws a path under all
  forces in another mode, for flights to the Moon (Chapter 17).
- Typing a name. You choose from a list.
- Saving the settings with a flight. `write` is ready for it, but nobody calls it before Volume 4
  (Chapter 6).
- Forgotten targets. If you change to another ship, your target stays the same, even if it is the
  ship in which you now sit. Then the display shows one orbit twice.

## Summary

- The Orbit MFD computes the osculating orbit from position and velocity, anew for every picture. It
  says where you will be if nothing disturbs you.
- Read `PeA` and `ApA` first, then `PeT` and `ApT`. Mind whether the display counts from the center
  or from the surface.
- Only in its own plane does an orbit show its true shape. The shortest turn from one plane to
  another leaves the line of nodes in place.
- `G` is the share of the reference body in all attraction. Red means that another body pulls more.
  It does not mean that the reference is wrong.
- The drawing is a function of settings and facts, and the mode in the simulation only looks up the
  facts.

## Exercises

1. The ship is in a circular orbit 2000 kilometers high. What do `PeA` and `ApA` show after a push
   of 100 m/s forward? After 726 m/s forward, and after 726 m/s backward? Compare with the table of
   the burn. *Hint: `Orbit::from_state`.*
2. A circular orbit is tilted by 51.6 degrees. How much narrower does it look with `PRJ` at the
   equator? At what tilt is it half as wide as long, and what do you see at 90 degrees?
3. At what distance from the Earth do the Earth and the Sun pull a ship with the same strength? *Hint:
   near the Earth, the distance to the Sun is always about the same.*
4. A ship passes its periapsis, 2000 kilometers high, with 1.5 times the speed of a circular orbit.
   What does `PeT` show half an hour before and half an hour after? How fast will the ship be far
   away? *Hint: far away, only the kinetic energy is left.*
5. In the table of the six days, the Sun pulls more than twice as strongly as the Earth. Why does
   the ellipse hardly change? Compute how differently the Sun pulls the ship and the Earth, and
   compare this with the pull of the Earth.
