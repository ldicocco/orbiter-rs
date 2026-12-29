# Between the Planets

In the summer of 2020 three nations sent a probe to Mars, all of them within eleven days. They had
not agreed on it. The planets had. Every 26 months a gate opens, and for a few weeks a ship that
leaves the Earth can reach Mars with little effort. Then the gate closes, and whoever was too late
waits for two years.

In this chapter we find the gates of the next twenty years. For this we need an answer to a question
that is more than 250 years old: which orbit leads from here to there in a given time? With the
answer we draw a map of all flights to Mars, choose the cheapest one, and fly it, from a low orbit
around the Earth to a low orbit around Mars, 300 days later.

**In this chapter you will learn:**

- where the windows come from, and when they open
- how to leave a planet so that the right speed remains
- how to find the orbit between two places for a given time
- how to read a map of all flights, and how to make one
- how to hit a planet after a flight of 300 days

## The window

Seen from the Sun, a flight to Mars looks like a flight to a higher orbit in Chapter 12. Half an
ellipse leads from the orbit of the Earth to that of Mars. It takes 259 days:

![The cheapest flight to Mars, if both orbits were circles in the same plane. At the start Mars must be 44 degrees ahead.](../images/ch18-window.svg)

In this time Mars goes on by 136 degrees. The ship arrives 180 degrees from its start, so at the
start Mars has to be 180° - 136° = 44° ahead of the Earth. This is not often the case. The Earth is
faster and overtakes Mars once in

$$
T_s = \left(\frac{1}{T_1} - \frac{1}{T_2}\right)^{-1},
$$

where $T_1$ and $T_2$ are the years of both planets. This is the race of the two ships in Chapter 13
again: whoever is on the inner orbit catches up. For the Earth and Mars it takes 780 days. The way
back has its windows, too, and they do not fit to those of the way out. Exercise 1 computes how long
the crew has to wait there.

The real windows are not all alike. The orbit of Mars is an ellipse, and it is tilted by 1.85
degrees. In some years Mars is near the Sun when the ship arrives, and in others far away from it.
So the circles tell us roughly when to look. For the exact date, we have to search.

## Leaving

A ship around the Earth cannot simply speed up along the Earth's path around the Sun. It is deep
down in the pull of the Earth, and it has to climb out first. What counts is the speed that is left
when the Earth is far away. This is the *excess speed*, $v_\infty$, and for the ellipse to Mars it
is 2.94 kilometers per second.

The energy of the ship stays the same on the way out, so the squares of the speeds are added. With
the speed of escape $v_\text{esc}$ at the place of the burn,

$$
v^2 = v_\infty^2 + v_\text{esc}^2, \qquad \Delta v = \sqrt{v_\infty^2 + v_\text{esc}^2} - v_\text{circ}.
$$

Put in the numbers for a circle at 400 kilometers. The burn is 3.57 kilometers per second. For the
Moon it was 3.08. So Mars, which is hundreds of times farther away, costs only half a kilometer per
second more! In a low orbit the ship is fast, and there a push is worth more than anywhere else.
This is the Oberth effect of Chapter 12, and exercise 2 plays with it.

![Leaving the Earth for Mars. The burn is far before the direction in which the ship finally flies, because the pull of the Earth still turns its way.](../images/ch18-escape.svg)

The path away from the Earth is a hyperbola. It bends toward a straight line, and this line has to
point in the right direction. So the burn does not take place where the ship already flies in this
direction. It has to be earlier by an angle $\theta$ that follows from the shape of the hyperbola:

$$
\cos\theta = -\frac{1}{e}, \qquad e = 1 + \frac{r v_\infty^2}{\mu}.
$$

Here $r$ is the radius of the circle. Between the place of the burn and the direction of the
flight are 151 degrees, seen from the center of the Earth. And the plane of the low orbit must
contain this direction. As on the way to the Moon, the plane is chosen before the launch.

## Lambert's problem

Now the real planets. For a date of the start and a date of the arrival, the tables of Volume 1 tell
us two places: where the Earth is when we leave, and where Mars is when we come. The flight has to
connect them in the time between both dates. Which orbit does this?

![Four flights between the same two places. The time of flight selects the orbit.](../images/ch18-lambert.svg)

Johann Heinrich Lambert wrote about this in 1761, and the problem has his name. In a chosen sense
around the Sun, there is exactly one orbit that takes less than a revolution. If you are in a hurry,
it is nearly a straight line, and if you have time, a wide arc. There is no formula for it. But all
possible orbits form a family that can be numbered by a single number, and the time of flight grows
with it. Then we can use the simplest method of all: try the middle, look whether the flight takes
too long or not long enough, and go on with the right half.

As this number, one can take

$$
z = \pm(\Delta E)^2,
$$

the square of the angle that the eccentric anomaly goes through during the flight. For a parabola it
is zero, and for a hyperbola we use the negative sign. So one number leads from the fastest
hyperbola through the parabola to the longest ellipse, without any gap. This is called a *universal
variable*. The formulas are in Appendix A. They use two functions, $C(z)$ and $S(z)$, that are made
of a cosine and a sine for ellipses, and of their hyperbolic sisters for hyperbolas. One function of
the program is enough for all cases.

When $z$ is found, the velocity follows with a nice idea. The orbit lies in a plane, and in this
plane every vector is a combination of two others. So the place at the end must be a combination of
the place and the velocity at the start:

$$
\mathbf{r}_2 = f\,\mathbf{r}_1 + g\,\mathbf{v}_1.
$$

The numbers $f$ and $g$ follow from $z$. Solve this for $\mathbf{v}_1$, and you know how fast
and in which direction you have to go.

There is one case without an answer. If both places are exactly on opposite sides of the Sun, the
line between them goes through the Sun, and every plane that contains this line is possible. Then
$g$ is zero, and we divide by zero. This is not a weakness of the method. The question itself has
no single answer.

## A map of all flights

With Lambert's problem solved, we can try *every* flight. Take all dates for the start and all dates
for the arrival. For each pair, compute the orbit, the excess speed, and the burn. Then draw lines
of the same price, as on a map of mountains:

![The burn in km/s that leaves a low orbit (blue) and the speed relative to Mars at the arrival (orange, dashed), for every pair of dates in the window of 2028 and 2029. The dot is the cheapest start. Computed from mean elements.](../images/ch18-porkchop.svg)

Engineers call this a *porkchop plot*, because it looks like a slice of meat. A point on it is a
flight. Go to the right, and you start later. Go up, and you arrive later. Lines from the lower left
to the upper right have the same time of flight.

There are two valleys, and between them is a steep ridge. In the lower valley are the flights that
take less than half a revolution around the Sun, the engineers call them *type I*. In the upper one
are those that take more, *type II*. On the ridge both places are almost opposite. The orbit of Mars
is tilted, so the goal lies a little above or below the plane in which the Earth flies. The plane of
the flight has to contain the start, the Sun and this goal, and if they lie almost on a line, it
must be very steep (exercise 6). That is terribly expensive, because the ship brings along the speed
of the Earth, 30 kilometers per second, and all of it has to be turned.

In a world of circles the cheapest flight is exactly half a revolution. In the real world, it is
just the one that nobody can fly.

## In Orbiter

The original has nothing that searches for a flight. But the Transfer MFD of Chapter 17 works
between planets as well. Press `REF` and choose the Sun, press `SRC` and choose the Earth, and then
take Mars as the target. Now the green line on the map is the Earth, with your ship on board. The
planned burn is a change of the Earth's own velocity, and `Dv` is the excess speed.

![The plan in the cockpit, on November 23, 2028. The left display plans a flight from the Earth to Mars. RInc is red, because the orbits are tilted by 1.85 degrees.](../images/screens/ch18-plan.png)

In the picture the burn is planned ten days from now, with 2700 meters per second. Both `TLi` agree
up to a tenth of a degree, and the yellow path reaches the orbit of Mars. For so long a path the
steps have to be longer, and `STP` has been pressed three times. But look at `Min`. The ship passes
Mars at a distance of three million kilometers.

If the source is a planet, the path begins in its center, and the pull of this planet is switched
off, as in the original. So far the plan is a good one. But three million kilometers are the limit
of the instrument. It can only make the Earth's velocity longer or shorter. For the tilted orbit of
Mars you need a part of the push upward or downward as well, and the display has no button for this.
A pilot of the original leaves with this plan and then corrects the rest on the way. It works, but
it costs. Other people have written better tools. *TransX*, with which you build a chain of plans
from planet to planet, is now part of the original's sources. It is a plugin, and these are a topic
of Volume 4.

> [!NOTE]
> **Different from the original.** A scenario can say that the path is on the screen. In the line
> `NUMERIC 3`, the number says how often `STP` has been pressed. The original forgets both.

## In Rust

Lambert's problem gets a module of its own in `orbiter-core`. The function returns both velocities,
because we need one at each planet:

```rust
{{#include ../../../crates/orbiter-core/src/lambert.rs:passage}}
```

Go through it with the text above. `size` and `duration` are the formulas of Appendix A. The first
loop looks for a lower limit, because a very fast flight has a very negative `z`. The second one
halves the interval 80 times. This is more than needed, and it still takes only a few microseconds.
There are faster methods, and they need a good first guess and a plan for the case that they fail.
This one cannot fail, and that is worth more to us.

The parameter `normal` decides between the two ways around the Sun. We do not ask for "less or more
than 180 degrees", because a caller does not know this. It knows on which side the angular momentum
of all planets is.

The two functions of Karl Stumpff need care near zero. There $1 - \cos\sqrt z$ is the difference of
two nearly equal numbers, and most digits would be lost. Series have no such problem:

```rust
{{#include ../../../crates/orbiter-core/src/lambert.rs:stumpff}}
```

`scan` is an iterator with a memory. It keeps the last term, and makes the next one from it.

The way out of a planet is a small type in the module `maneuvers`, next to `Hohmann` and `Leap`:

```rust
{{#include ../../../crates/orbiter-core/src/maneuvers.rs:escape}}
```

The search for a window is not part of the simulator, so it lives in the library of this volume. An
`Offer` is a flight with its price. To make one, look up the planets on both dates, solve Lambert's
problem, and subtract the velocities of the planets:

```rust
{{#include ../../code/crossing.rs:offer}}
```

And `cheapest` finds the best offer of a window. It begins with a coarse net over the whole map,
with a point every four days. From the best point it walks downhill:

```rust
{{#include ../../code/crossing.rs:cheapest}}
```

The price is a parameter, a function from an offer to a number. One customer wants the lowest burn
at the Earth, another one the lowest sum. A third one is in a hurry, and exercise 4 is about this
person.

## At work

The program `ch18_mars` first prints the windows of twenty years. The price is the sum of both
burns, from a circle at 400 kilometers above the Earth into one at 300 kilometers above Mars:

```text
{{#include ../../code/output/ch18_mars.txt:1:12}}
```

Look at the first column. The windows are about 26 months apart, but not exactly. And they have
different prices. The years 2035 and 2041 are good ones, because the ship arrives with a low speed.
In 2030 one has to pay half a kilometer per second more.

The second part is the map of the window of 2028, drawn with digits. A 0 means that the first burn
is less than 3.6 kilometers per second, a 1 less than 3.7, and so on:

```text
{{#include ../../code/output/ch18_mars.txt:14:41}}
```

You can see both valleys and the ridge between them. This is the same picture as above, from a very
short program.

### Three hundred days

Now we fly. In the scenario `to-mars.scn` a Delta-glider is in a low orbit, 15 minutes before the
burn. The plane of its orbit contains the direction in which it has to leave, and it is the plane of
a launch from Florida to the east. The start is almost the same as on the way to the Moon. Only the
goal of the burn is new, the semi-major axis of a hyperbola, which is negative:

```rust
{{#include ../../code/examples/ch18_mars.rs:fly}}
```

A plan with points for planets cannot be exact. The ship does not start in the center of the Earth,
and not at once with the excess speed. So the way needs corrections, and for them we use Lambert's
problem a second time. It says which velocity the ship *should* have, to be at the goal on the day
of the arrival. The difference to its real velocity is the push:

```rust
{{#include ../../code/crossing.rs:steer}}
```

There is a trick in this loop. Lambert's answer counts only the pull of the Sun, so it is wrong. The
forecast of Chapter 17 knows all bodies, and says by how much. Now do what an archer does in the
wind: if the arrow lands a meter too far to the left, aim a meter to the right. After a few rounds
the forecast ends at the goal, although every single answer of Lambert was wrong.

The goal is not the center of Mars, but a place beside it. How far beside? At the lowest point the
distance times the speed is as large as far away, so

$$
b = r\,\frac{\sqrt{v_\infty^2 + v_\text{esc}^2}}{v_\infty}.
$$

To pass at 300 kilometers above the ground, which is 3690 kilometers from the center, we have to aim
7034 kilometers beside the center. The pull of Mars does the rest.

This is the flight:

```rust
{{#include ../../code/examples/ch18_mars.rs:flight}}
```

```text
{{#include ../../code/output/ch18_mars.txt:43:49}}
```

The distances are in gigameters, which are millions of kilometers. Without any correction, the ship
would pass Mars at a distance of 186,000 kilometers. On the third day it pushes with 64 meters per
second, and from then on the forecast ends close to the planet. The next two corrections are a third
of a meter per second each. Two days before the arrival, 500,000 kilometers away, the last one
counts the pull of Mars, too. It uses the secant method, and is worth 4.55 meters per second.

At the lowest point the engine fires backward, as at the Moon:

```text
{{#include ../../code/output/ch18_mars.txt:51:51}}
```

![The Delta-glider above Mars, 300 days after its start.](../images/screens/ch18-mars.png)

You can begin here, too. The scenario `around-mars.scn` has the ship in its orbit.

## How we know

**The books.** Lambert's problem is in every textbook about orbits, and the textbooks have examples
with numbers. The test takes four of them, two from textbooks and two from a paper with difficult
cases. The velocities at the start agree up to the last digit that is printed.

**Kepler.** For six directions and four times of flight, from three weeks to two and a half years,
the ship starts with the velocity that Lambert's solution has. The functions of Volume 1 move it,
and after the given time it is at its goal, with an error of less than 100 meters.

**NASA.** For people who plan flights to Mars, NASA has published a handbook with tables for the
windows from 2026 to 2045. This is the best test that we can get, because other people have computed
the same thing with another program and other tables of the planets:

```rust
{{#include ../../code/crossing.rs:test_nasa}}
```

The first comparison was a surprise. The speeds at Mars agreed within two meters per second for all
flights, and those at the Earth did not. They were wrong by up to 12 meters per second, sometimes
too fast and sometimes too slow. Which body wobbles with 12 meters per second? The Earth does,
because the Moon pulls it around. NASA counts the start from the common center of mass of both, and
we from the center of the Earth. With the same center, all 27 flights agree.

For the windows of 2035, 2037 and 2039, the tables of the handbook have dates that are two to three
months earlier than ours, with the same energies and the same times of flight. But the plots in the
same handbook have their valleys where we find them. So we have left out these three years, and
trust the plots.

**The flight itself.** The ship flies through the simulator with all bodies and real engines. It
arrives where the plan says, on the day that the plan says.

## What it leaves out

- **More than one revolution.** If the ship may go around the Sun once before it arrives, there are
  more orbits, two for each additional revolution. Faster methods, such as the one by Dario Izzo,
  find them as well.
- **A better start.** Our plan needs 64 meters per second on the third day. It would be better to
  put this into the first burn. For this one repeats the trick of the archer before the start, with
  the forecast from the low orbit.
- **Swinging by.** A ship can pass a planet on its way to another one and take some speed from it.
  This is how Voyager 2 has reached Neptune. Exercise 5 computes the effect at Jupiter.
- **Braking with air.** Real probes do not carry 2.25 kilometers per second for Mars. They brake in
  its thin atmosphere. This needs the aerodynamics of Volume 3.
- **Weak engines that push for months.** Their paths are spirals, and Lambert's problem does not
  help there.

## Summary

- The Earth and Mars are in the right position once in 780 days. The real windows differ, because
  the orbit of Mars is an ellipse and tilted.
- Leaving a planet, the squares of the speeds are added: $v^2 = v_\infty^2 + v_\text{esc}^2$. From a
  low orbit, Mars costs only half a kilometer per second more than the Moon.
- Lambert's problem asks for the orbit between two places in a given time. One unknown number is
  enough, and halving an interval finds it.
- A map of all flights has two valleys, with less and with more than half a revolution. Between them
  is a ridge, because the orbits are tilted.
- Correct early, and use a wrong but quick model together with a slow but right one: aim beside the
  goal by as much as the forecast misses it.
- Compare with other people's numbers. If they differ, look for the reason, and it may be the Moon.

## Exercises

1. A crew flies to Mars and back, and both flights are the cheapest ones on half an ellipse. How
   long does it have to stay? How long is it away in all? What would it be for Venus and for
   Jupiter? *Hint: at the start of the way back, the Earth must be at the right angle to the planet,
   ahead of it or behind it. Count angles in revolutions.*
2. Is it a good idea to climb to a higher orbit first, and to leave from there? Compare the sum of
   all burns for circles at 400, 2000 and 35,793 kilometers, and at the distance of the Moon. *Hint:
   `Hohmann` and `Escape`.*
3. Do the first correction on another day. When is it the cheapest? On day 1 and on day 30 the
   function `steer` finds nothing. Print the angle between the ship and its goal, seen from the Sun,
   and explain it.
4. Somebody is afraid of 300 days in a small ship, and wants to be there after 120. What does this
   cost in the window of 2028? *Hint: a price can be infinite.*
5. A ship comes to Jupiter on half an ellipse and passes it at 1.1, 2, 5, 10 or 30 radii from the
   center. How fast is it afterward, relative to the Sun, and how far does it get? *Hint: relative
   to Jupiter only the direction changes. The angle between the way in and the way out is
   $2\theta - 180°$.*
6. The goal is one degree above the plane of the Earth's orbit. By how much must the plane of the
   flight be tilted if the goal is 90, 150, 170, 175 or 178 degrees farther around the Sun? How
   large is the sideways part of the burn then? *Hint: in a tilted orbit, the height above the plane
   is largest after 90 degrees and zero again after 180: $\sin b = \sin i \sin u$.*
