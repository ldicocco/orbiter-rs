# Mountains

For its first sixteen years Orbiter's planets were perfectly smooth. In 2016 they got mountains, and
with them a new kind of accident: ships that had been parked safely for a decade were suddenly
inside a hill.

Height data are simple, a table of numbers. The difficulty is that two parts of the program read it
with different needs. The picture wants a rough answer for a million places. The landing gear wants
a precise one for three places, a hundred times per second. What if the two do not agree?

**In this chapter you will learn:**

- how the heights of a planet are stored
- how to get the height between the stored points, and the slope
- which level of detail the physics uses, and why it depends on the altitude
- why Mount Everest is 480 meters too low
- why ships sometimes float or sink, and how the port avoids it

## A tile of heights

![Two neighbors. A tile has one more point than it has cells, so that the points on the common edge exist twice. The hollow points are copies from beyond the edge.](../images/ch08-grid.svg)

Heights come in the same tree as the pictures of Chapter 7. A tile has 256 by 256 cells, which makes
257 by 257 points, and one further row on each side: 259 by 259 whole numbers. The outer rows are
needed for slopes and smooth curves at the edge.

The numbers are multiples of a unit, half a meter for the Earth and the Moon and one meter for Mars,
so that 16 bits are enough. In a file they can be stored in several ways. A tile in which the lowest
and the highest point are close together needs only 8 bits for each point, a smooth sea needs none
at all, and an offset puts a high plateau into the range of small numbers:

```rust
{{#include ../../../crates/orbiter-core/src/elevation.rs:file}}
```

Zero is the mean radius of the planet. This is not quite "sea level", since a real planet is a
little flat at the poles. In Orbiter all planets are balls, and the sea is at zero.

## Between the points

A ship is almost never exactly at one of the points. What is the height in between? The simplest
answer is a straight line. In a cell with the corner heights $h_{00}, h_{10}, h_{01}, h_{11}$ and
the position $(s, t)$ between 0 and 1,

$$
h = (1-t)\left[(1-s)\,h_{00} + s\,h_{10}\right] + t\left[(1-s)\,h_{01} + s\,h_{11}\right].
$$

This has a fault that you would feel in your seat. The height is continuous, but the slope is not.
At every line between two cells, that is every ten meters, a rolling wheel would hit a small bend.

![Linear interpolation has corners at the points. The cubic one is smooth, and it can overshoot.](../images/ch08-interpolation.svg)

A **cubic** curve does better. For the piece between the points $h_1$ and $h_2$ it also looks at
their neighbors $h_0$ and $h_3$. We ask for four things: the curve goes through $h_1$ and $h_2$, and
its slope at each of these points is that of the straight line between the two neighbors of the
point, so $(h_2 - h_0)/2$ at the beginning and $(h_3 - h_1)/2$ at the end. Four conditions, and a
cubic polynomial has four numbers. The solution carries the names of Catmull and Rom:

$$
h(t) = \tfrac12 \left[\, 2h_1 + (h_2 - h_0)\,t + (2h_0 - 5h_1 + 4h_2 - h_3)\,t^2 + (3h_1 - h_0 - 3h_2 + h_3)\,t^3 \right].
$$

The next piece begins with the slope with which this one ends, because both use the same rule. No
bend is left. And the derivative with respect to $t$ comes almost for free:

```rust
{{#include ../../../crates/orbiter-core/src/elevation.rs:spline}}
```

For a surface we do it twice. Four curves run from west to east through sixteen points. They give
four heights at our longitude, and a fifth curve through these runs from south to north:

```rust
{{#include ../../../crates/orbiter-core/src/elevation.rs:at}}
```

The function also returns how the height grows toward the east and toward the north. For the second
slope the curve of the heights is enough. For the first one we send the *slopes* of the four curves
through the same formula.

The price of the cubic curve is that it can be higher than all points around it. At the edge of a
cliff there is a small wave in the ground that no geographer has measured. It has seven percent of
the height of the step, and a smooth ride is worth it.

## The normal of the ground

The landing gear needs the direction that points straight away from the ground, the **normal**. If
the ground rises by $a$ meters for each meter to the east and by $b$ for each meter to the north,
then the vector

$$
\mathbf{n} = (-a,\; 1,\; -b)
$$

in the axes east, up, north is perpendicular to it. You can check it with the two directions in the
ground, $(1, a, 0)$ and $(0, b, 1)$: both products are zero.

```rust
{{#include ../../../crates/orbiter-core/src/elevation.rs:ground}}
```

Here the port differs from the original, and on purpose. The original computes the slope in units of
the table instead of meters. On the Earth and the Moon a unit is half a meter, so its hillsides are
twice as steep for a landing gear as they look. It also takes the mean of the width and the height
of a cell, although a cell far from the equator is narrower than high. In the golden vectors of this
chapter the heights agree to all digits and the slopes do not, and the source says why. Whoever
lands on a slope will notice that ships slide less in the port. The manual lists the difference
(User Manual, Appendix F).

## How fine

The program of this chapter asks for the height of six places, with finer and finer data:

```text
{{#include ../../code/output/ch08_elevation.txt:1:8}}
```

Look at the first line. On level 4 a cell is 78 kilometers high, and Mount Everest is a gentle bump
of 4.7 kilometers. The mountain grows with each level. The files of the Himalayas end at level 10,
with a point every 1.2 kilometers. The true summit has 8849 meters, but it is a small place, and its
surroundings within a kilometer are lower. A table of points cannot show anything that is narrower
than their distance.

At Cape Canaveral the tiles go down to level 17, with a point every ten meters. Somebody has taken
care that the runway is flat: it is four meters above the sea from one end to the other.

Which level should the physics use? The finest one is always right, but a ship that passes over the
Andes in orbit does not need it, and in the time of one step it crosses a tile of level 17
completely. The original's rule asks for the altitude $a$:

$$
\text{level} = \lfloor 32 - \log_2 a \rfloor - 3 .
$$

The first part is the level of a picture that would look sharp from there. The three levels less
come from the sizes: a picture has 512 points, and a net of 32 cells drawn below it is fine enough.
A tile of heights with its 256 cells is good for eight by eight such pictures.

```rust
{{#include ../../../crates/orbiter-core/src/elevation.rs:level}}
```

![The level of the elevation file for the physics. Below about 2 kilometers it is always the finest one.](../images/ch08-level.svg)

```text
{{#include ../../code/output/ch08_elevation.txt:26:32}}
```

If a tile does not exist, that of an ancestor is used. This is not an exception but the rule, as the
table with the brackets has shown:

```rust
{{#include ../../../crates/orbiter-core/src/elevation.rs:tile}}
```

A ship stays on the same tile for a long time. So the last tiles are kept in memory, with the newest
in front, and almost every question finds its answer in the first places of the list. Each one has a
note for which tile somebody has asked. Our first version had none, and looked for the ancestor every
time. For the flight of Volume 4, Chapter 5, this search alone took more than half of the time.

## A walk across the canyon

Now let us use it. The program walks from the south rim of the Grand Canyon to the north rim, and
asks for the height as a ship near the ground would get it, as a ship at 50 kilometers would, and as
one at 5000 kilometers would, if it asked at all:

```text
{{#include ../../code/output/ch08_elevation.txt:10:24}}
```

The river is 1100 meters below the south rim and 1500 below the north rim. Every visitor knows that
the north rim is higher and colder. The slopes of up to 35 degrees are smaller than those that you
see in photographs, where the walls are vertical steps with flat terraces between them. Again it is
the distance of the points that makes the difference.

The columns "height" and "from 50 km" are equal, because there are no finer data here. From far away
there is no canyon at all.

## Ships that float

![What goes wrong if the picture is coarser than the physics. The ship stands correctly on a ground that nobody sees.](../images/ch08-mismatch.svg)

The picture and the physics use the same table, and still they can disagree. The picture draws a net
of triangles whose cells are as large as the distance allows. The physics uses a smooth curve
through the finest points. In the hills the two can differ by many meters. You would see a ship that
hovers above the ground, or that is stuck in it up to the windows.

A ship must not depend on the place of the camera. So it is the picture that has to follow. Our rule
has two parts:

- The physics near the ground always uses the finest level that exists, and never asks who is
  looking.
- The picture is refined until its cells are five meters wide wherever the camera is near, even if
  there are no finer pictures and no finer heights. The points of these small cells lie on the *same*
  cubic surface, computed by the same function.

Between two points of the net the picture is flat, and the surface is curved. If the slope changes
by one percent per meter, which is a rough hillside, the error in the middle of a cell of five
meters is $0.01 \cdot 5^2 / 8 = 0.03$ meters. Three centimeters are less than a tire gives way.

```rust
{{#include ../../../crates/orbiter-view/src/terrain.rs:worth}}
```

This function decides for the tiles of Chapter 7 whether it is worth dividing them. A picture is a
reason, a tile of heights is one, and being near is the third.

## In Orbiter

The original's class `ElevationManager` does the same work, and the numbers in the files of level 17
mean the same there. Three things are worth knowing.

There is a second layer with the name `Elev_mod`. It contains corrections, with a special number
that means "no change here". This is how the runways became flat: somebody has drawn a rectangle of
constant height over the measured data. For our program a correction is one more loop when the tile
is read.

The original's launchpad has a setting with three values for the ground: none, linear and cubic. We
have only the last one, which is also what the original begins with.

And a ship asks only for the height *below* it. If you fly low toward a cliff, no instrument will
warn you. This is not a fault of the simulator. A radar altimeter looks down, too, and many real
accidents happened for exactly this reason.

## In Rust

The heights belong to a body, like its air. When the solar system is read, every body gets its
`Relief` if there is one, and the ships find it through their surroundings:

```rust
{{#include ../../../crates/orbiter-core/src/surroundings.rs:world}}
```

From now on a ship has two altitudes. `altitude` is counted from the mean radius, and `height()`
from the ground below. The instruments show the second one when it is less than ten kilometers. The
letter R behind `ALT` says so: it is what a radar would measure.

There is one trap for the simulation. A `Relief` remembers the last tiles, so asking it a question
changes it, and several systems may ask at the same time. A `Mutex` keeps them apart. Does it make a
difference who comes first? Not for the answer: the height at a place does not depend on what else
is in the memory. This is what we need in order to keep the promise of Volume 1 that the same flight
gives the same numbers.

## At work

```sh
cargo run --release -- --scenario "Delta-glider/DG-S ready for takeoff"
```

The runway is four meters above the sea, and the lower right corner of the picture shows an altitude
of 6.47 meters. The rest is the ship itself: its center of mass is 2.47 meters above the ground,
because it stands on wheels. How it does that is the subject of Chapter 10.

![The runway of the Kennedy Space Center from the camera behind the glider. The number `Alt` in the lower right corner is the altitude of the ship's center above the mean radius of the Earth.](../images/screens/ch08-runway.png)

## How we know

The oracle has a tile with invented heights. Its original function computes forty heights between
the points, and we compare:

```rust
{{#include ../../../crates/orbiter-core/src/elevation.rs:test_golden}}
```

A second test uses a plane, because there everybody knows the answer. Height *and* slope have to be
exact in the cells at the corners, too, where the curve needs the outer rows:

```rust
{{#include ../../../crates/orbiter-core/src/elevation.rs:test_slope}}
```

And the real world is a test: the Dead Sea, whose shore is more than 400 meters below the oceans,
comes out at −415 meters, and Olympus Mons is the highest mountain of the table by far.

## What it leaves out

- The Earth is a ball here. In reality the distance of the sea from the center changes by 21
  kilometers between the equator and the poles.
- There are no overhanging rocks, no caves and no bridges. A table has one height for each place.
- The ground does not give way, and it is as hard on a swamp as on a runway.
- The gravity of a mountain is not computed. The real Himalayas pull a plumb line to the side, by
  about a hundredth of a degree.

## Summary

Heights are stored in the same tree as pictures, as 257 by 257 points with one more row around them.
Between the points a cubic curve with continuous slopes gives the height, and its derivative the
normal of the ground. The physics uses the finest tile when the ship is low, and coarser ones when
it is high. Where a tile is missing, an ancestor answers.

The physics decides where the ground is. The picture has to follow, with cells of five meters
wherever the camera is near.

## Exercises

1. **By hand.** Compute the cubic curve through the heights 0, 0, 10, 10 in the middle of the second
   piece, and at one tenth of it. Does it overshoot?
   *Hint:* Try the pieces before and after, too, with the heights 0, 0, 0, 10 and 0, 10, 10, 10.
2. **The true Everest.** The next finer level would have a point every 611 meters. If the mountain
   were a cone with a slope of 40 degrees, how much too low would the summit be at worst? Compare it
   with the error of 480 meters on level 10.
   *Hint:* The summit is at most half a diagonal away from the nearest point.
3. **Without the outer rows.** What would happen to the slope at the edge of a tile if the two
   further rows did not exist, and one took the last point twice? Predict what a wheel would feel.
   *Hint:* The slope at a point is that between its two neighbors.
4. **In code: a profile.** Change `ch08_elevation` so that it prints the heights along a great
   circle between two places. Fly from Lima to La Paz.
   *Hint:* No spherical triangles are needed. Turn the unit vector of the first place about the axis
   that is perpendicular to both.
5. **In code: warning.** Write a function that looks for the highest ground in the direction of
   flight within the next 30 seconds, and says how many meters the ship has to climb. How many
   places must it ask?
   *Hint:* The cells of the level that belongs to your altitude are a good step.
