# Finding the Runway

On September 24, 1929, James Doolittle took off from Mitchel Field near New York, flew a wide loop,
and landed again. He did it under a hood that covered his cockpit. He saw the instruments and
nothing else. A radio beacon on the ground told him where the airfield was. In the cockpit two small
reeds trembled on its signals, and when both trembled equally, he was on the right line.

You come back from orbit without engines, at 26 kilometers, two and a half times as fast as sound.
Florida is somewhere ahead, perhaps under clouds. You have one attempt, and you need three things:
the direction to the runway, the distance, and something that says whether you are too far left or
too high.

**In this chapter you will learn:**

- how to find the shortest way over a globe, and why the formula from school loses its digits
- how a simulator does radio without waves
- what the two needles of a landing system measure
- how a map shows where you will be in an hour, and when the plane of an orbit comes over the launch
  pad
- why a glider comes down seven times as steeply as an airliner
- how to spend the energy of 55 kilometers on the way to a strip of concrete

## The shortest way

Two places on a globe have the latitudes $\phi_1$ and $\phi_2$, and their longitudes differ by
$\Delta\lambda$. The shortest way between them lies in the plane through both places and the center:
it is a piece of a **great circle**. Its length is the radius times the angle $\sigma$ at the
center, and many textbooks have this formula for it:

$$
\cos\sigma = \sin\phi_1 \sin\phi_2 + \cos\phi_1 \cos\phi_2 \cos\Delta\lambda.
$$

It is right, and a program should not use it. Here is what it makes of places at known distances
north of Cape Canaveral, with the 16 digits of an `f64`:

```text
{{#include ../../code/output/ch13_radio.txt:9:14}}
```

Ten centimeters are zero. The reason is the shape of the cosine: near zero it is flat. For two
places a meter apart, $\cos\sigma$ is $1 - 10^{-14}$, and of the difference to 1 only the first two
digits fit into the number. The arc cosine cannot bring back what is not there any more.

The cure is to ask for the sine, too. We stand at the first place, with the axes of its horizon:
east, up and north. In these axes the direction to the second place, as seen from the center, has
three parts. The two horizontal parts together are $\sin\sigma$, and the vertical one is
$\cos\sigma$. The arc tangent takes both, and near zero the sine is as sharp as it can be. The
direction to fly comes for free, because the horizontal parts are the first step of the way:

```rust
{{#include ../../../crates/orbiter-core/src/frames.rs:course}}
```

The way that begins in this direction does not keep it. On a great circle the course changes all the
time:

```text
{{#include ../../code/output/ch13_radio.txt:1:7}}
```

To Baikonur you set out to the north, over Greenland, and you arrive from the northwest. A ship that
always steers the same course needs 1,800 kilometers more. To Habana, which is close, nobody would
notice the difference.

![From Cape Canaveral to Baikonur. The shortest way begins toward the north and is 1800 kilometers shorter than the one with a constant heading.](../images/ch13-great-circle.svg)

## Radio without waves

A real transmitter sends waves, and antennas of a clever shape make them different in each
direction. The receiver compares them and says: 212 degrees. We know where the station is and where
the ship is, and compute the direction. What remains of the radio is a question: does the ship hear
it?

Volume 2, Chapter 9 has the answer for ships that send to each other. The power spreads over a
sphere, so it falls with the square of the distance, and we count it in units of the weakest signal
that the receiver can use:

```rust
{{#include ../../../crates/orbiter-core/src/radio.rs:strength}}
```

On the ground there are three kinds of transmitters. A **VOR** is a beacon for everybody. It says
who it is and where it is, and most of them reach a few hundred kilometers. The name is short for *very
high frequency omnidirectional range*. A pad for vertical landings may have a transmitter, and so
may both ends of a runway. The last one is the **ILS**, the *instrument landing system*:

```rust
{{#include ../../../crates/orbiter-core/src/stations.rs:station}}
```

A runway has its name from its course. The one at Cape Canaveral points to 330 degrees, so from this
side it is runway 33, and from the other side, at 150 degrees, runway 15. The names on the
instruments follow from the numbers in the file, and nobody has to type them.

Most stations come from two lists. The file of a base has its own beacons, and the file of the Earth
has 3,250 of them, with real names, places and frequencies. An entity for each would be a waste,
because they only stand there and wait. So the planet gets one component with all of them, and
whoever tunes a radio looks through the list:

```rust
{{#include ../../../crates/orbiter-sim/src/radio.rs:signal}}
```

If several stations send on one frequency, the strongest wins. On a runway this is more than an
emergency exit. Both ends of the runway at Cape Canaveral use 134.20 MHz:

```text
{{#include ../../code/output/ch13_radio.txt:16:27}}
```

At 35 kilometers there is nothing. At 25 kilometers the receiver hears the near end. Over the middle
of the runway the other end becomes stronger, and the instrument changes to runway 15 by itself.
Whoever comes from the other side hears it the other way around. The pilot always gets the end that
is ahead, without touching the radio. The beacon `KSCX` is heard all the time. At 25 kilometers the
ship is nearly above it, and there it is ten thousand times as strong as the weakest signal.

> [!NOTE]
> **Different from the original.** The original asks the terrain for the height of every antenna.
> For us all of them stand at sea level. This changes the distance by a few meters, and three
> thousand questions less make the start faster.

## Two needles

Distance and direction are enough to find an airport. For a runway you need more. You have to come
in on its axis, and at the right angle.

![The localizer says if you are left or right of the runway's axis, the glide slope if you are too high or too low.](../images/ch13-ils.svg)

Imagine a line through the station with the course of the runway. The direction to the station is
the *bearing*. If it equals the course, the ship is on the line. If it is larger by an angle
$\delta$, the station is farther to the right than it should be, and so is the line. This angle
moves the first needle, the **localizer**:

$$
\delta = \text{bearing} - \text{course}.
$$

The needle reaches its end at ten degrees, and it works like a magnifying glass. The nearer you are,
the fewer meters make a degree. At 20 kilometers it is 350 meters, at 2 kilometers 35.

The second needle, the **glide slope**, is the angle of the ship above the horizon, seen from the
beginning of the runway. Only the distance along the runway counts for it. If you are beside the
axis, the distance $d$ to the station is longer than that:

$$
\tan\gamma = \frac{h}{d\cos\delta}.
$$

```rust
{{#include ../../../crates/orbiter-core/src/stations.rs:fix}}
```

`deviation` has two more cases, because the line has no beginning and no end. Behind the station the
bearing points backward, and $\delta$ is near 180 degrees. The line is where it was, so the angle is
folded back into a quarter of a turn. Whether the course leads to the station or away from it is
another question, and `leg` answers it with `TO` and `FROM`.

The instrument for all of this is the **HSI**, the *horizontal situation indicator*. It has two
dials with a compass card that turns with the ship. The arrow is the course. Its middle part is the
needle, and it moves to the side where the line is. A yellow bar shows the glide slope. In a cockpit
the rule is: fly toward the needle.

```rust
{{#include ../../../crates/orbiter-core/src/mfd/hsi.rs:needles}}
```

![2.7 kilometers before runway 15. The left display is the map, the right one the HSI. On its right dial the needle is in the middle. The bar says that the ship is too high for 4 degrees. The four lamps on each side of the axis say that it is just right for 20.](../images/screens/ch13-approach.png)

The bar expects 4 degrees at every runway of every planet. This is a good angle for an airplane with
engines. For a ship without engines it is far too flat, as we will see, and the bar stays at its
lower end as long as the path is steep. The original does it in the same way.

## Lamps

Doolittle's successors got help for the eye, too. Beside the runway there are four lamps in a row.
Each has a filter: seen from above it is white, from below it is red, and the border has another
angle for each lamp. The name is **PAPI**, *precision approach path indicator*.

![Four lamps beside the runway show red or white, depending on the angle at which you see them. These are the angles for the first runway of Cape Canaveral.](../images/ch13-papi.svg)

Two red and two white mean that the angle is right. The program needs no filters. It knows the angle
and counts:

```rust
{{#include ../../../crates/orbiter-core/src/base/lights.rs:papi}}
```

At an airport for airliners the angle in the middle is about 3 degrees. The base file of Cape
Canaveral says `PAPI 20.0 3.0 -2000`: 20 degrees, 3 degrees from lamp to lamp, and a place 2,000
meters *before* the runway. These lamps are not for airliners. They are for the Space Shuttle.

For the last part there is a second aid, called `VASI` in the file: a red bar, and before it three
white lamps on high posts. When the lamps are in line with the bar, the ship is on a path of 1.5
degrees.

## A map of the next hour

The **Map** display shows the ground below a ship, with coasts from a file, bases and beacons. Its
most interesting line does not exist yet. It is the way over the ground during nearly two
revolutions.

The orbit itself stays where it is among the stars. The Earth turns below it. A low orbit takes
about an hour and a half, and in this time the ground moves on by 23 degrees. So each pass is 23
degrees farther to the west than the last one. In the program this is one line:

```rust
{{#include ../../../crates/orbiter-core/src/ground_track.rs:track}}
```

The points are five degrees apart on the orbit, and not some seconds apart. An ellipse has its fast
part near the ground, and there the points have to come more often. Kepler's second law gives the
time for five degrees: the area per second is constant, so $\dot\theta = L/r^2$, with the angular
momentum $L$ of one kilogram. If the orbit goes into the ground, the line ends there. Before a
landing without air, this is the most useful point on the map.

Around the ship there is a circle: the horizon. From everywhere inside, somebody on the ground can
see the ship, and a station there could talk to it. From the center of the Earth, the ship and its
horizon are the angle $\alpha$ apart, with

$$
\cos\alpha = \frac{R}{R + h}.
$$

At 400 kilometers these are 20 degrees, or 2,200 kilometers. The border between day and night is a
circle, too, with 90 degrees around the place where the Sun is in the zenith.

A display is a small window, and zoomed in it shows a small part of these lines. We cut every line
at the edge of the screen. A line that leaves the map at 180 degrees east comes back at 180 degrees
west, so each one is drawn once more, a whole map farther to the side.

## The right minute

The turning Earth has another effect. A ship on its launch pad is carried around the pole once a
day. The plane of the space station stands still. A ship should start into the plane of its target
(Chapter 5), so it has to wait until the pad passes through it.

The distance of the pad from the plane is a wave: a constant, plus a cosine of the angle by which
the Earth has turned. It is zero twice a day:

```rust
{{#include ../../../crates/orbiter-core/src/maneuvers.rs:ground}}
```

`ch13_clock` asks this function for pads at six latitudes and for a plane with the inclination of
the space station:

```text
{{#include ../../code/output/ch13_clock.txt}}
```

From Florida there is one chance to the northeast, with a course of 45 degrees, and 8 and a half
hours later one to the southeast. This is the formula for the azimuth from Chapter 5, now with a
clock. The farther north the pad is, the closer together are both chances. At 51.6 degrees they are
the same moment, and north of it there is none. Then the display shows the moment when the plane is
closest.

> [!NOTE]
> **Different from the original.** A node is ascending if the ship crosses the plane to the north.
> The original tells the two apart by the time between them, and this gives them the wrong names
> south of the equator.

The Align Planes display (Volume 2, Chapter 12) has this clock now. On the ground it counts the time
to the launch. During the climb it shows how well the plane fits, and in orbit it goes back to its
old work. It changes the mode by itself, or with the button `MOD`.

## Steep and flat

An airliner comes in at 3 degrees, and its engines run. What happens to a glider on such a path?
Along the path two forces act: a part of the weight pulls it forward, the drag pulls it back. With
the drag $D$ and the weight $W$ its acceleration is

$$
a = g \left(\sin\gamma - \frac{D}{W}\right).
$$

A Delta-glider at its best has a drag of a fifth of its weight (Chapter 4). At 3 degrees the sine is
0.05, so the ship loses 1.4 meters per second in each second. After a minute it is too slow to fly.
At 11 degrees both are equal, but only at the best speed, with nothing in reserve. A ship that comes
in steeper than that is fast, and speed is the only thing it can use to correct a mistake.

This is how the Space Shuttle did it. It came down at up to 19 degrees, which NASA described as
seven times steeper than an airliner, and aimed at a point *before* the runway. Then it pulled the
nose up and used its speed for a flat path of 1.5 degrees. The Delta-glider can do the same:

![The approach of a glider like the Space Shuttle, and that of an airplane with engines. The vertical scale is stretched.](../images/ch13-approach.svg)

## Energy is distance

A long way before the runway there is another question: how far can the ship get? Height can be
changed into speed and back, so neither of them is a good measure. Their sum is. The **energy
height** is the height that the ship would reach if it gave all its speed for it:

$$
e = h + \frac{v^2}{2g}.
$$

At 26 kilometers and 750 m/s it is 55 kilometers, and more than half of it is speed. The air takes
from it. On a way $s$ the drag does the work $D\,s$, so the energy height falls by $s\,D/W$. For a
glider with $W/D = 2.4$, a meter of energy is 2.4 meters of way.

This turns the whole flight into book-keeping. The way to the runway has a length. The length needs
an energy. If there is more, the air brakes open. If there is less, they close.

But what is the length of the way? The ship comes from somewhere and has to end on the axis, with
the right course. The shortest way like this is a straight line and a curve. The Shuttle did it with
a circle, too, and it was called the *heading alignment circle*. The line has to touch the circle,
and this is a right triangle. The radius $r$ is opposite to the angle between the middle of the
circle and the line:

$$
\sin\beta = \frac{r}{d}.
$$

```rust
{{#include ../../code/approach.rs:way}}
```

`Spot` is the place of the ship seen from the runway: how far ahead, how far aside. Everything comes
from the distance and the bearing of a radio station.

## In Orbiter

`Nav.h` has a class for each kind of transmitter, `MfdHsi.cpp`, `MfdMap.cpp` and `MfdLanding.cpp`
have the displays, and `Orthodome` in `Astro.cpp` is the great circle, with the arc cosine. A few
things are different in our program:

- The original's list of targets for the map is a menu with submenus. Ours is one list with bases,
  ships and moons, and the nearest is first.
- The map of the original keeps the past track of a ship. Ours shows what this display has watched.
- The **VOR/VTOL** display is for a landing on legs. It shows the pad as a cross in circles that
  grow by factors of ten, and beside them how fast the ship sinks. In the original a cross that is
  too far away runs over the other instruments. Ours stops at the edge of the largest circle.
- Under the compass of the head-up display, a mark shows the direction to the base that is the
  target of the map.

## At work

`approach.rs` is a pilot. It belongs to the programs of this volume and not to the simulator, where
you are the pilot. It uses the stations, the state of the ship and the rudders, as you could do it,
and it flies in four parts. The first one ends when the curve is done:

```rust
{{#include ../../code/approach.rs:curve}}
```

Two loops work here. The brakes look after the energy. The nose looks after the pressure of the air
at the wings, so that the speed is always one at which the ship glides well: `height_for` finds the
height that belongs to the present energy and this pressure. A ship that is too high dives, and
becomes faster.

Then it goes down along the axis. The path is a function of the place, with a steep line, a flat
line, and a parabola between them:

```rust
{{#include ../../code/approach.rs:profile}}
```

```rust
{{#include ../../code/approach.rs:glide}}
```

The slope a second ahead tells how strongly the path will bend, and the ship pulls before the bend
is there. Pilots do the same. Whoever waits until the height is wrong is too late. In the last 15
meters the rule is simple: the lower the ship, the more slowly it sinks.

`ch13_approach` begins where the entry of Chapter 6 has ended, 90 kilometers southwest of the
runway:

```sh
cargo run --release -p volume-3 --example ch13_approach -- data
```

```text
{{#include ../../code/output/ch13_approach.txt:1:33}}
```

![The way to the runway from above. The dashed line is the plan at the first moment, the dots are the ship, every 30 seconds, with its height.](../images/ch13-way.svg)

The columns `side` and `slope` are what the two needles show, and `slope` counts from the 4 degrees
that the HSI expects. It is far too high all the way, and the lamps say `RRWW`: just right. The ship
begins to pull up three kilometers before the runway. On the flat path it loses two meters per
second in each second, and it touches the concrete 520 meters behind the beginning with 63 m/s,
which is 230 km/h.

![Its height and its energy height. The speed is the distance between both lines.](../images/ch13-energy.svg)

More than half of the energy is gone after two minutes, at heights where the ship is still far from
everything. This is how it should be. Energy can be thrown away at any time, but never be bought
back.

One landing could be luck. So the program tries four directions, each with nearly empty and with
full tanks:

```text
{{#include ../../code/output/ch13_approach.txt:35:44}}
```

The pilot chooses the end of the runway and the side of the curve that fit best to the energy. A
heavy ship has to fly faster for the same lift, by the root of the ratio of the masses. It comes in
with more than twice the speed of the light one, because it is still faster than it has to be when
it touches the ground. It needs three kilometers of concrete. The runway of Cape Canaveral has five.

## How we know

- **Golden vectors.** The original's `Orthodome` and the colors of its lamps are compared with ours,
  at many places and angles.
- **The needle.** Four places around a station show that the needle points to the line on both
  sides, before and behind it:

  ```rust
  {{#include ../../../crates/orbiter-core/src/stations.rs:test_needle}}
  ```

- **The way.** A test walks along the plan in steps of one meter, from four places and with both
  curves, and has to arrive on the axis at the gate, with the right course.
- **The clock.** The time until the launch is put into a formula for the place of the pad. At this
  moment the pad has to be less than 50 meters away from the plane.
- **The eye.** The picture above is the same flight, ten seconds after the line with 380 s. The
  displays of the simulator agree with the table: the needle is in the middle, and on each side
  there are two red lamps and two white ones.

## What it leaves out

- **The horizon.** Waves of such a high frequency go straight ahead, and the Earth is in their way.
  Exercise 1 shows what this would mean.
- **Mistakes.** A real localizer trembles when a truck drives past its antenna, and above a VOR
  there is a cone in which the needle turns in circles. Our signals are perfect until they end.
- **Wind.** The path over the ground is the path through the air. With a crosswind the nose would
  have to point beside the runway, and the last second would be the hardest one.
- **A glide slope for each runway.** The base file has the angle of the lamps, but the HSI does not
  read it. Exercise 3 repairs this.
- **Marks on the map.** The original can show lists of cities and landing sites from the folder
  `Marker`. Our map has coasts, craters, bases and beacons.

## Summary

- The shortest way over a globe is a great circle. The arc tangent of the horizontal and the
  vertical part keeps all digits.
- A signal has a strength of (range/distance)². From 1 on it can be heard, and the strongest one
  wins.
- The localizer is the difference of bearing and course. The glide slope is the angle above the
  horizon, seen from the runway.
- An orbit stands still, and the ground moves away below it. This makes the track on the map, and
  the two chances for a launch each day.
- A glider needs a slope that is steeper than its drag divided by its weight, and speed for the
  pull-up.
- Height and speed together are the energy height. Each meter of it is good for a certain number of
  meters ahead, and the air brakes are the only throttle.

## Exercises

1. A station on a smooth globe can only be heard above its horizon. How high does a ship have to be
   to hear a beacon at a distance of 500 kilometers, and one at 30? How far could you hear a beacon
   at 10 kilometers? *Hint:* the formula with $\cos\alpha$ is all you need.
2. What name does our program give to a runway with a course of 2 degrees, and what should it be?
   Write a function that gives the right name, and find out how many runways in the files of the
   bases need it. *Hint:* there are 36 names, from 01 to 36.
3. Give the HSI a glide slope that fits the lamps. What should it measure, so that the bar is in the
   middle on the steep path? Print it for the flight of this chapter. *Hint:* the steep path does
   not lead to the beginning of the runway.
4. Your radio has two receivers and hears two beacons, but the instruments show only the bearings,
   rounded to whole degrees. Where are you? Compute it for a ship between Florida and Cuba, with the
   beacons `KSCX` and `UHA`. *Hint:* each bearing is a plane through the center of the Earth, and
   two planes meet in a line. But the bearing is measured at the ship, whose place you do not know.
   Guess, and correct.
5. The space station passes over Florida from the southwest to the northeast, and 8 and a half hours
   later its plane comes over the pad again. Why does the Shuttle's launch window last only a few
   minutes and not hours? Compute how many degrees the plane is away if you start ten minutes late,
   and what it costs to correct it at 7.7 km/s. *Hint:* a small turn by the angle $\theta$ costs
   $v\theta$.
6. How much can the pilot do? Start the flight of this chapter closer to the runway and farther
   away, on the same line, and find out where it can still land. *Hint:* `Approach::surplus` says
   how much energy is left over.
