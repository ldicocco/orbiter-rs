# A Turning Earth

Go outside tonight, find a bright star above a chimney, and come back tomorrow at the same time. The
star is a little farther west. It stood above the chimney four minutes earlier than yesterday, and
tomorrow it will be four minutes earlier again. The Earth needs 23 hours, 56 minutes and 4 seconds
for a turn, and not 24 hours.

For a pilot this is not a curiosity. The launch pad turns with the Earth, the orbit of the space
station does not, and there are two moments per day at which one is below the other. This chapter
lets the planets turn, and at its end we compute these moments to the second.

**In this chapter you will learn:**

- the difference between the two kinds of day
- how Orbiter describes the axis of a planet and its rotation
- why the axis itself turns, once in 26,000 years
- why we see more than half of the Moon
- how to draw the path of a station on the ground
- why a launch to the space station must not be late

## Two kinds of day

While the Earth turns once around its axis, it also moves along its orbit, by about one degree.
After a full turn, a place on the ground points to the same stars as before, but not yet to the Sun.
It takes four more minutes until it is noon again:

![After one full turn the Earth has moved on along its orbit and must turn a little further until the Sun is overhead again. The angle is exaggerated.](../images/ch13-days.svg)

The turn from star to star is the **sidereal day**, the time from noon to noon the **solar day**. In
a year the Earth makes one more turn than there are days. If we count turns per second, we can write
this as

$$
\frac{1}{T_\text{solar}} = \frac{1}{T_\text{sidereal}} - \frac{1}{T_\text{year}}.
$$

A planet that turns backward, like Venus, has a negative period in this formula, and both terms add
up. Our example computes both days for some planets:

```text
{{#include ../../code/output/ch13_ground_track.txt:1:9}}
```

On Mercury, the time from noon to noon is 176 of our days, exactly two of Mercury's years. On Venus
the Sun rises in the west, and noon comes back after 117 days, although a turn takes 243. Our own
24:00:00 looks trivial, but nobody has put it into the program. It is the result of the period in
the Earth's file and of the orbit from Chapter 11.

## The axis

The axis of the Earth is not perpendicular to its orbit. The angle, 23.4 degrees, is called the
**obliquity**, and it makes the seasons. The axis keeps its direction while the Earth goes around
the Sun, but not forever:

![The axis of the Earth is tilted by 23.4 degrees and moves around the pole of the ecliptic, as that of a spinning top does.](../images/ch13-precession.svg)

The Earth is thicker at the equator, and the Sun and the Moon pull at this bulge. They try to put
the axis upright. A top that you push does not fall in the direction of the push, but moves
sideways, and so does the Earth. In 25,770 years the axis goes around a cone. This is the
**precession**. The spring equinox, from which all our longitudes count, moves with it, by one
degree in 72 years. This is why this book always speaks of the equinox *of J2000*.

To say where an axis points, astronomers do not give the axis but the plane of the equator. It
crosses the ecliptic along a line, and one end of this line is the node. This is the same
description as that of an orbit in Chapter 7: a longitude of the node, and an angle between two
planes. But there is a trap. The ascending node of an orbit is where the orbit rises above the
ecliptic. Orbiter's node of an equator is the other end, where the equator goes *below* it. For the
Earth this is the direction of the spring equinox.

## In Orbiter

A configuration file has nine numbers for the rotation of a body. For the Earth they are

```text
SidRotPeriod = 86164.10132     ; [s]
SidRotOffset = 4.88948754      ; [rad]
Obliquity = 0.4090928023       ; [rad]
LAN = 0                        ; [rad]
LAN_MJD = 51544.5              ; [MJD]
PrecessionPeriod = -9413040.4  ; precession period (days) = 25771.5 years
PrecessionObliquity = 0        ; [rad]
PrecessionLAN = 0              ; [rad]
```

and the ninth is the date `Epoch`, if the file has one, for which `SidRotOffset` holds. The first
two are the rotation: a period and the angle at the beginning. The next three are the equator, with
the date for which its node is given. `PrecessionPeriod` is negative, because the node moves
backward, to the west.

The last two are there for bodies like our Moon. The axis of the Earth moves around the pole of the
ecliptic. The axis of the Moon does so, too, but that of Io moves around the pole of *Jupiter*. So
there is another plane between: `PrecessionObliquity` and `PrecessionLAN` tell where the plane is on
which the node moves.

In the original, `UpdatePrecession` and `UpdateRotation` make a matrix from all this. They first
multiply two turns, compute the direction of the axis from the product, get two angles from this
direction with an arc cosine and an arc tangent, build a new matrix from these angles, and find a
correction for the turn that got lost on the way.

## In Rust

We leave out this detour. A plane that is given by a node and an angle is one type, and it is used
for both the equator and the plane of precession:

```rust
{{#include ../../../crates/orbiter-core/src/rotation.rs:equator}}
```

`turn` is the function from Chapter 2, with Orbiter's signs. The axis of the Earth leans to the side
that is a quarter turn ahead of the node, and therefore the second turn has a minus sign.

The attitude of a planet is the product of three such turns. Read it from right to left, from the
ground to the sky: turn the planet around its axis, tilt its equator, and put the plane of
precession in its place.

```rust
{{#include ../../../crates/orbiter-core/src/rotation.rs:spin}}
```

One detail in `angle_at` is easy to overlook. `SidRotPeriod` is the time for a turn among the
*stars*. But the angle on the equator counts from the node, and the node moves, too. For the Earth
this makes 50 arcseconds per year. The part of this motion that lies in the equator is multiplied by
the cosine of the obliquity and subtracted.

`turns.fract()` throws away the whole turns. They would not change the result, but a sine of 60,000
radians has five digits less than one of 0.6.

`Spin` was already read from the file in Chapter 10, together with the rest of `CelestialBody`. This
chapter only adds methods, in another file. Rust allows a type to have several `impl` blocks, and it
is a good way to keep reading, turning and falling apart.

## The face of the Moon

Everybody knows that the Moon always shows us the same side. Its rotation takes as long as its
revolution. But it turns evenly, while on its ellipse it moves faster near the perigee and slower
near the apogee (Chapter 6). So the two are not always in step, and we can sometimes see a little
around its edge. The Moon seems to shake its head slowly. This is called **libration**:

![The place on the Moon from which the Earth is overhead. The blue line is one month, the gray one a year. If the Moon always showed exactly the same face, the line would be a point.](../images/ch13-libration.svg)

It nods, too, because its equator is tilted against its orbit by 6.7 degrees. In total, 59 percent
of the Moon can be seen from the Earth.

This is an excellent test for our program. We ask for the place on the Moon that has the Earth above
it, and everything from the last chapters must be right at the same time: the theory of the Moon,
the frames, the file, and its rotation. A mistake in one sign, and the Moon would show us its back.

```text
{{#include ../../code/output/ch13_ground_track.txt:11:13}}
```

Astronomers give 7.9 degrees for the longitude and 6.8 for the latitude.

## At work: is Greenwich in the right place?

For the angle between the equinox and Greenwich, astronomers have a formula. It is called Greenwich
Mean Sidereal Time, and `angle_at` computes the same thing in Orbiter's way:

```rust
{{#include ../../code/examples/ch13_ground_track.rs:greenwich}}
```

```text
{{#include ../../code/output/ch13_ground_track.txt:15:20}}
```

They agree within 14 kilometers. Why is there a difference at all, and why does it grow? The Earth
is a bad clock. It has been slowing down for billions of years, and in our century irregularly. UTC
gets leap seconds to follow it (Chapter 3). Orbiter's Earth follows TT and turns evenly. The period
in its file is 2.4 milliseconds longer than the one that astronomers give for a turn among the
stars. Around 1975 this just made up for the slowing Earth, and since then it has been too much. In
2026 Orbiter's Greenwich is 13.6 kilometers too far west, which means it is 29 seconds late.

In the simulator nobody notices, because the ship, the airport and the map all turn together. But if
you want to see the shadow of an eclipse on your own town, remember these 14 kilometers.

## The path on the ground

A space station flies in a plane that stays where it is, or almost (Chapter 15). The Earth turns
below it. To find the place on the ground, we need the position of the station in the axes of the
*Earth*. Then its latitude and longitude follow from the conversion that we wrote in Chapter 2:

$$
\sin\phi = \frac{y}{r}, \qquad \lambda = \operatorname{atan2}(z, x)
$$

```rust
{{#include ../../code/examples/ch13_ground_track.rs:track}}
```

`inverse()` is the turn from the sky to the ground. We take the station from the scenario
`Today.scn`, with the reader of Chapter 10:

```text
{{#include ../../code/output/ch13_ground_track.txt:22:34}}
```

(It is not where the real station is. The scenario was written in 2001, and we follow a pure ellipse
from there.)

After a little more than 90 minutes the station is back at the same latitude, but the Earth has
turned by 23 degrees:

![Three revolutions of a station at 420 kilometers. The Earth turns below it, so that each revolution crosses the equator farther west.](../images/ch13-ground-track.svg)

On a flat map the path is a wave. It never goes farther north than 51.6 degrees, and this number is
the angle between the orbit and the equator, the **inclination** as pilots use it. In the scenario
file, the same orbit has an inclination of 74.5 degrees! There it is measured against the ecliptic,
as everything in Orbiter's files. To get the pilot's value, we need the axis of the Earth: it is the
angle between the two poles.

## When to launch

A ship that wants to meet the station should fly in the same plane. To change the plane in orbit is
very expensive. So the launch pad must be *in* this plane when the ship takes off, and the Earth
carries it there twice per day:

![How far Cape Canaveral is from the plane of the station's orbit, during a day. It passes the plane twice.](../images/ch13-window.svg)

The first time, a ship must fly to the northeast to stay in the plane, and the second time to the
southeast. From Cape Canaveral ships for the station fly to the northeast, because in the southeast
there are islands with people on them.

The program looks for the moments at which the angle between the pad and the plane changes its sign:

```rust
{{#include ../../code/examples/ch13_ground_track.rs:window}}
```

```text
{{#include ../../code/output/ch13_ground_track.txt:36:43}}
```

Compare the times of two days. The window opens 3 minutes and 56 seconds earlier every day, like the
star above the chimney.

And if there is a cloud above the pad, and the launch is a few minutes late? The pad moves on, at
408 meters per second:

```text
{{#include ../../code/output/ch13_ground_track.txt:45:50}}
```

With ten minutes of delay the plane is 171 kilometers away. To turn the orbit into the right plane
then takes 206 meters per second. Visiting ships carry fuel for only a few hundred meters per second
in all. Real rockets can steer sideways a little while they climb, when it is cheaper, but not much.
This is why a countdown for the station has a window of a few minutes, or of one second.

## How we know

- **Against the original.** The oracle runs `UpdatePrecession` and `UpdateRotation` for twelve
  bodies on four dates between 1900 and 2100. Among them are Venus and Uranus, which turn backward,
  and Triton, whose node moves in the other direction. All attitudes agree to nine digits.
- **Against astronomy.** The solar day has 24 hours, the libration of the Moon has the right size,
  and Greenwich is within 14 kilometers of its place. The first of these tests costs nothing and
  would have found nearly every mistake.
- **In itself.** A unit test compares the velocity of the ground with the difference of two
  attitudes.

## What it leaves out

- **Nutation.** The axis of the real Earth nods on its way, by up to 9 arcseconds in 18.6 years,
  because the orbit of the Moon turns. In Orbiter the precession is even. The pole is wrong by up to
  300 meters.
- **A slower Earth.** Tides make our day longer by about 2 milliseconds in a century.
- **Hyperion.** The real one tumbles without any period (its file says so, in a comment).
- **Jupiter as it is.** Its file in the original says 3.75 hours, and behind it is the comment "NOT
  9.92425 hours. Note refers to lower cloud layer." The clouds of the real Jupiter need ten hours.
  We read the file as it is, since the original does the same. Exercise 5 shows what this means for
  a visitor.

## Summary

- A sidereal day is a turn among the stars, a solar day the time from noon to noon:
  $1/T_\text{solar} = 1/T_\text{sidereal} - 1/T_\text{year}$.
- The attitude of a planet is a product of three steps: the plane of precession, the equator on it,
  and the turn around the axis.
- The axis of the Earth moves around the pole of the ecliptic in 25,770 years, and the equinox with
  it.
- A position in the axes of the planet gives latitude and longitude. The path of a satellite on the
  ground moves west with every revolution, and its largest latitude is the inclination.
- A launch pad passes through the plane of an orbit twice in 23 hours and 56 minutes. Ten minutes of
  delay cost 200 meters per second.

## Exercises

1. Imagine that the Earth turns backward with the same sidereal period. How long is a solar day, and
   how many days has a year? *Hint:* only one sign changes.
2. Polaris is near the pole of the sky today. Which star was there when the pyramids were built, and
   which will be there in the year 13,700? Compute the angles between the Earth's axis and Polaris
   (right ascension 37.95°, declination 89.26°), Vega (279.23°, 38.78°) and Thuban (211.10°,
   64.38°). *Hint:* both numbers are longitude and latitude on the equator of J2000, which is
   `equator_at(MJD_J2000)`.
3. A rocket that starts to the east gets the speed of the ground for free. How much is it in Kourou
   (5.2° north), Cape Canaveral (28.6°) and Baikonur (45.9°)? *Hint:* `velocity_of_ground`.
4. When does the Sun rise and set in Greenwich on 28 December 2026? The latitude is 51.48°. *Hint:*
   put the Sun into the axes of the Earth, and then into the frame `horizon()` of Chapter 2. We see
   the first ray when the center of the Sun is still 0.83° below the horizon, because the air bends
   the light.
5. How fast does the ground at Jupiter's equator move with the period in its file, and how fast with
   the real one, 35,729.685 seconds? Which acceleration does a balloon in the clouds need to stay on
   its circle, and how large is Jupiter's gravity? *Hint:* $v^2/r$, and $GM/r^2$.
