# Bases

Brighton Beach is a name, a longitude and a latitude, and below that a list: a hangar here, a tank
there, six landing pads around a hall, a monorail to a second hall in the distance. Someone wrote it
with a text editor many years ago. Since then, people have built hundreds of bases like that, on
planets and moons, and not one of them had to write a line of code.

Such a file is a small language for places. In this chapter we learn to read it. We build what it
describes, we put it on a round planet with mountains, and at the end we fly into a wall.

**In this chapter you will learn:**

- how a base describes places with meters instead of angles
- why a large base has to be bent
- how to read a list of objects, and what to do with a word that nobody knows
- how to make houses, barns and tanks from three strokes
- how a train that never brakes to zero arrives exactly on time
- what happens to a ship that hits a building

## Meters instead of degrees

An architect does not work with longitudes. A base has its own axes, and its file gives the place of
everything in meters:

```text
LPAD1
	POS 200 0 0
	ROT 270
	TEX Lpad01
	NAV 132.20
END
```

This is the first landing pad of Brighton Beach. It is 200 meters from the center of the base on the
$x$ axis, at the height 0, turned by 270 degrees, painted with the picture `Lpad01`, and it has a
radio transmitter on 132.20 MHz.

![Cape Canaveral, from the numbers in its file. The x axis points south, z points east, and y up.](../images/ch12-canaveral.svg)

The axes are unusual. $x$ points to the south, $y$ up, and $z$ to the east. Like all axes in Orbiter
they are left-handed: they come from the axes of the horizon, with east, up and north, by a quarter
turn about the vertical. The center is at the longitude $\lambda_0$ and the latitude $\phi_0$ of the
entry `Location`. On a planet with the radius $R$, a step of one meter to the south lowers the
latitude by $1/R$, in radians. A step to the east changes the longitude by more than that, because
the circles of latitude get smaller toward the poles:

$$
\phi = \phi_0 - \frac{x}{R}, \qquad \lambda = \lambda_0 + \frac{z}{R\cos\phi_0}.
$$

```rust
{{#include ../../../crates/orbiter-core/src/base.rs:site}}
```

These formulas are those of a flat map. They are right near the center and get worse with the
distance, because $\cos\phi$ changes, too. Five kilometers away from the center of Cape Canaveral,
the error is less than two meters.

## A plane on a sphere

A plane touches a sphere at one point only. Everywhere else the sphere falls away below it. How far?
A radius of the planet, a line of the length $d$ on the plane and the line from the center of the
planet to its end are a right triangle:

$$
h = \sqrt{R^2 + d^2} - R \approx \frac{d^2}{2R}.
$$

The square makes the difference between a small base and a large one. For the pads around the hall
of Brighton Beach the fall is one centimeter. The ends of Cape Canaveral are another matter:

![How far the round Earth falls below a flat base, and three places of Cape Canaveral.](../images/ch12-curvature.svg)

Whoever puts a launch pad at the height 0 of the file gets one that floats two meters above the
marsh. In the early days, authors solved this by hand. They put distant objects a little lower, with
numbers from a pocket calculator. Later the language got an entry for it: with
`MapObjectsToSphere = TRUE`, the program does this work, and 0 is always the ground.

Then the ground got mountains (Chapter 8), and now nothing is level any more. So each object has to
find its own height. A building is moved up or down as a whole, by the height of the terrain at its
place. A runway or a landing pad cannot float with one end. It follows the ground with every corner.
All this is the work of `Land`. It knows the height of the terrain at each place and compares it
with the height at the center of the base:

```rust
{{#include ../../../crates/orbiter-core/src/base/shapes.rs:land}}
```

`rise` is the mountain, `fall` is the sphere, and `ground` is both. If the base does not follow the
globe, `lift` leaves `fall` out, because the numbers in the file already have it.

> [!NOTE]
> **Different from the original.** The lamps along the runways are an exception from the exception.
> Many files still have the old corrections for them and set `MapObjectsToSphere`, too. The original
> corrects them twice, and its lamps can be twenty meters below the runway. Ours stand one meter
> above the ground, whatever the file says.

## A small language

These are the words that the language knows:

| Word | What it is |
|---|---|
| `BLOCK`, `HANGAR`, `HANGAR2`, `HANGAR3`, `TANK` | simple buildings, with a place, a size, an angle and pictures |
| `LPAD1`, `LPAD2`, `LPAD2A` | landing pads, with a number and perhaps a transmitter |
| `RUNWAY`, `RUNWAYLIGHTS`, `BEACONARRAY` | everything that goes from one end to the other |
| `TRAIN1`, `TRAIN2` | a monorail on the ground, and one that hangs |
| `SOLARPLANT` | solar panels that turn with the Sun |
| `MESH` | any mesh file |

In Rust this is an `enum`, and each variant has a type with its entries:

```rust
{{#include ../../../crates/orbiter-core/src/base.rs:base}}
```

Our reader for files of settings (Volume 1, Chapter 10) knows blocks such as `BEGIN_OBJECTLIST`, but
in there the grammar is another one: a word alone on a line, then entries without a `=`, then `END`.
An iterator that two loops share is enough for it. The outer loop takes the word, and `take_while`
takes the lines up to the `END`:

```rust
{{#include ../../../crates/orbiter-core/src/base.rs:read}}
```

`by_ref` is the important word here. Without it, `take_while` would keep the iterator for itself,
and the outer loop could not go on.

What should happen to a word that nobody knows? The original skips it without saying so. If it is
the name of an object, its loop ends there, and everything below is missing: a typing error in the
third line, and half of the base is not there. The author of an addon then sits before the screen
and wonders. We go on with the next object, and we remember what we did not understand. The program
shows these lines as warnings, with the name of the base and the number of the line. For this, the
reader needs a list of the words and their entries, and this list is the dictionary of the language
at the same time:

```rust
{{#include ../../../crates/orbiter-core/src/base.rs:words}}
```

Numbers can be wrong, too. A runway with four billion pieces would fill the memory before anybody
sees it. So nothing in a base comes more than 1000 times in a row, whatever the file says. The
original has no such limit, and no base that we know comes near it.

## Houses from three strokes

![The five buildings of the language, made of the triangles that the program draws.](../images/ch12-shapes.svg)

None of these buildings needs a mesh file. A block comes in all sizes: Cape Canaveral has more than
a hundred of them, and they differ only in their numbers and pictures.

A **part** is a heap of triangles with one picture:

```rust
{{#include ../../../crates/orbiter-core/src/base/shapes.rs:part}}
```

All five shapes come from three strokes. A *fan* is a flat face without dents. All its triangles
share the first corner. A *strip* is a band between two lines, such as a roof or the side of a tank.
And a *wall* is a rectangle that stands on the ground:

```rust
{{#include ../../../crates/orbiter-core/src/base/shapes.rs:strokes}}
```

Two details need care. The corners of a triangle go around clockwise if you look at its front. The
renderer does not draw the back, so a wall with the wrong order is a hole. And each corner has a **normal**,
the direction from which it gets the most light. The corners of a block have three different ones,
because three walls meet there. Therefore each wall has corners of its own. On the round side of a
tank it is the other way around: two neighbors share the normal, the light goes smoothly from one to
the other, and twelve flat sides look like a cylinder.

With these strokes, a box is twenty lines:

```rust
{{#include ../../../crates/orbiter-core/src/base/shapes.rs:block}}
```

The numbers `repeats` come from the file. In `TEX1 Fcd07 3 1` the picture of a facade is repeated
three times along the wall. So one picture with a few windows is enough for buildings of all sizes.
For the night there may be a second picture with the same name and `_n` at its end. There the
windows are bright and the rest is black. When the Sun is low, the program adds it to the first one.

![Habana after sunset. The pictures for the night make the windows shine, and two monorails hang from their posts.](../images/screens/ch12-habana.png)

## Many houses, few strokes

A graphics card draws a million triangles in no time, but it does not like to be interrupted. Every
change of the picture means new instructions. Cape Canaveral has 178 objects, and most of them have
three parts. If each part were a mesh of its own, that would be hundreds of interruptions for a view
with a few thousand triangles.

But nearly everything there stands still and uses the same dozen of pictures. So we throw all parts
with the same picture into one mesh:

```rust
{{#include ../../../crates/orbiter-core/src/base/shapes.rs:gather}}
```

This is what the original does, too. The price is that no single house can move any more. That is
why trains and panels are not among the parts: they have meshes of their own. The key of the
`BTreeMap` begins with `!part.lies_flat`, so the runways and pads come first. They lie exactly on
the ground, and two surfaces at the same place flicker: in one frame rounding lets one of them win,
in the next frame the other. The renderer is told to draw them as if they were half a percent nearer
than they are.

## The train

Two cabins hang below the monorail of Brighton Beach. One starts at the hall, the other one at the
far end, and they meet halfway:

![Where the two cabins are. In the straight parts of the curves they go at full speed.](../images/ch12-train.svg)

The file gives the highest speed, here 50 m/s, and the length of a *slow zone* at both ends, here
200 meters. In this zone the speed depends on the place: 1 m/s at the stop, the full speed at the
end of the zone, and in between it grows evenly with the distance $s$ from the stop,

$$
v = 1 + g s.
$$

The original takes this speed, multiplies it by the length of the frame, and adds the result to the
place. That is easy, but the train then depends on the frames: with other steps it is at another
place. And a train that is never seen has to be moved all the same. A formula would be better. Speed
is the derivative of the way, so we look for a function whose derivative grows with the function
itself:

$$
\frac{ds}{dt} = 1 + g s \qquad\Rightarrow\qquad s(t) = \frac{e^{g t} - 1}{g}.
$$

You can check it by taking the derivative. This is money with interest. The more you have, the more
you get. Solved for the time, it says how long the train needs for the slow zone: $\ln(v)/g$, with
the full speed $v$.

If the speed at the stop were not 1 but 0, the train would never arrive. Each second it would do a
fixed part of the rest, like Achilles behind the turtle. And it would never leave either. The 1 is
what makes it a train.

Now everything else is symmetry. The arrival is the departure in reverse, and the way back is the
way there in reverse:

```rust
{{#include ../../../crates/orbiter-core/src/base/trains.rs:way}}
```

`exp_m1` is $e^x - 1$ in one function. For a small $x$, $e^x$ is almost 1, and the subtraction would
lose digits.

## Flying into a wall

An object with the entry `COLLISION` is solid, and nearly everything in Brighton Beach has it. Since
Chapter 11 we know what to do with it. Its triangles become convex pieces, as those of a ship do,
and they stay at their place in the axes of the base:

```rust
{{#include ../../../crates/orbiter-sim/src/bases.rs:settle}}
```

The test is that of two ships. We only have to look at the ship from the right place. Seen from the
stars, the walls of a base move with the ground, at up to 465 meters per second. Seen from the base
they stand still, and all velocities are small. `Ground::seen` changes the point of view:

```rust
{{#include ../../../crates/orbiter-sim/src/collisions.rs:walls}}
```

A ship can also begin its flight inside a building, because a scenario can put it anywhere, and the
convex piece of a hangar fills the room. For such a pair there is the rule about ghosts from Chapter
11: as long as they overlap, nothing happens.

The bounce is that of Chapter 11, too, with a partner of infinite mass. Its $1/m$ is zero, its turn
is zero, and what remains is the ship:

```rust
{{#include ../../../crates/orbiter-sim/src/collisions.rs:strike}}
```

A wall is harder on a ship than another ship would be. It gives back a tenth of the speed, and
nothing at all below half a meter per second, so that a ship can lean against it. Its friction is
strong: the 0.8 is as much as a tire has on a dry road.

> [!NOTE]
> **Different from the original.** The original takes the deepest point of the contact and changes
> only the velocity of the ship, not its spin. A ship that hits a corner with its wing slides along
> without turning. Ours turns. The original also adds friction when the pilot pulls the wheel
> brakes, which makes sense for a ship on top of a roof, but not for one that hits a wall.

## In Orbiter

`Base.cpp` reads the file and `Baseobj.cpp` has a class for each word. They write their corners into
a common list, sorted by pictures, and the graphics client gets the finished meshes. A few habits of
the original are different from ours:

- It uses only pictures that are listed in `Config/Base.cfg`, and loads them all at the start. Our
  program takes whatever picture is there, when it is needed.
- The shadows of buildings are flat triangles on the ground, computed by the simulator from the
  direction of the Sun. In our program shadows are the work of the renderer (Chapter 15).
- A pad remembers who stands on it, and a new ship gets a free one by chance. Ours are only places.
  A scenario that says `Brighton Beach:2` means the second pad, and one without a number the center
  of the base.
- The door of a `HANGAR3` and the border of a pad get their light from wrong directions there, and
  the posts of a train have the same length in the valley as on the hill. We have corrected this.

## In the simulation

A base is an entity with its file and its body, and nothing else. Nobody computes anything for it as
long as no ship is near. This makes it cheap to have all 39 of them in the world.

The view is lazy, too. A base whose center is within 100 kilometers of the camera is built in the
background, on another processor core, because it has to read files and to ask the terrain for
hundreds of heights. When the camera is farther than 150 kilometers away, the base disappears again.
Two different distances are better than one: a ship that circles at just the limit would otherwise
build the base again and again. The entities of its houses are children of the base, so it is enough
to place one entity in each frame:

```rust
{{#include ../../../crates/orbiter-view/src/bases.rs:stay}}
```

![Brighton Beach on the Moon. All of it is a text file of 191 lines, except for the ship and the ground.](../images/screens/ch12-brighton.png)

## At work

`ch12_base` reads all bases of an installation:

```sh
cargo run --release -p volume-3 --example ch12_base -- data
```

```text
{{#include ../../code/output/ch12_base.txt}}
```

Edwards has 95 objects and needs only four pictures. The 26 bases with one object are launch sites
from all over the world, each with a single pad. They wait for someone with a text editor. And there
is not a single line that means nothing, so the authors of the original have checked their files
well. Only Brighton Beach has solid objects.

## How we know

- **Golden vectors.** `oracle/base.cpp` compiles the original's `Baseobj.cpp` and lets it build one
  object of each kind, with odd sizes and angles, on a hilly ground. The corners have to agree to
  two millimeters, which is what the numbers of the original can resolve. Both may cut a face into
  different triangles, so the test compares the set of corners and the area.
- **The unknown.** A house with a color and a pyramid do not stop the reader:

  ```rust
  {{#include ../../../crates/orbiter-core/src/base/tests.rs:test_strange}}
  ```

- **Walls.** A tower stands on a planet that turns in 90 minutes. A ship flies at it with 5 and with
  200 meters per second and bounces off, and it does so in the axes of the base, which move with the
  ground. A ship that begins in the tower leaves it as if it were air.
- **The files.** A test reads all 39 bases and expects that every line has a meaning.

## What it leaves out

- **Slopes.** A house stands level, and its height is that of its center. On a slope one side is in
  the ground and the other one is in the air. The authors of the original know this. They have made
  the ground flat under their bases, in a layer of the terrain with corrections. Exercise 4 looks
  for the places that they have missed.
- **Doors.** A hangar is a solid block for a ship, and a ship cannot fly in. The meshes of the
  original's hangars have no inside either.
- **Wheels on a roof.** A ship can lie on a roof like a stone, but its wheels feel only the terrain.
- **Radio.** The transmitters of pads and runways are read, and the list `BEGIN_NAVBEACON` has more
  of them. They are silent until the next chapter.

## Summary

- A base has axes to the south, up and to the east, in meters. Two divisions turn a place into a
  longitude and a latitude.
- The sphere falls away with the square of the distance: $d^2/2R$, which is 2 meters at 5
  kilometers.
- A list of words and entries is a language. A good reader says what it did not understand, and goes
  on.
- Fans, strips and walls make all buildings. Those with the same picture are drawn at once.
- A speed that grows evenly with the place makes a way that grows like interest. With the formula, a
  train does not depend on the frames.
- A building is a collision partner with infinite mass that rests in the axes of the base.

## Exercises

1. A builder wants to work without `MapObjectsToSphere` and accepts an error of one meter. How large
   may the base be on the Earth, on the Moon and on Mars? And on Phobos, with a radius of 11
   kilometers? *Hint:* solve $d^2 = 2Rh$ for $d$. Then think again about Phobos.
2. How long does a cabin of Brighton Beach need from one end to the other? How much of this is lost
   in the slow zones? What would change if the slowest speed were 0.1 m/s? *Hint:* the figure with
   the two curves shows what to expect. The time in a zone is $\ln(v_1/v_0)/g$, and $g$ changes,
   too.
3. The front of a `HANGAR3` has only one color, because the original gives all its corners the same
   place on the picture. A comment in the source says that this is "still need to be done". Do it. *Hint:*
   the place on the picture can come from the place on the wall.
4. A house on a slope has one end in the air. Find the buildings of the original for which this is
   worst. *Hint:* compare the terrain at the four corners of an object with the terrain at its
   middle. You need the tiles of Chapter 7.
5. Write a file with a base of your own: a house, a tank and two pads. Put the base onto a mountain
   that you like, and read it with `Base::read`. Then make a mistake in it. What does the reader
   say? *Hint:* the User Manual, Chapter 27, explains every entry.
