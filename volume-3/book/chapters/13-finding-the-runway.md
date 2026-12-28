# Chapter 13 · Finding the Runway

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 12, and Volume 2, Chapter 9. *Orbiter:* `Src/Orbiter/Nav.cpp`,
> `MfdHsi.cpp`, `MfdVtol.cpp`, `Baseobj.cpp` (`RunwayLights`). *Programs:* `ch13_approach`.

You have come back from orbit. The ship is a glider now, at ten kilometers above the sea and at
the speed of sound. Florida is somewhere ahead, under clouds. You have one attempt.

Pilots have solved this problem since the 1930s with radio: a transmitter that says "I am
here", and another one that says "you are too far left". A simulator needs no waves for this.
It needs geometry on a sphere, and instruments that show the result as a needle.

**In this chapter you will learn:**

- how distance and direction are computed on a sphere
- what VOR, VTOL, ILS and transponder signals are, and how far they reach
- what the two needles of the HSI show
- how four lamps tell a pilot the angle of the approach
- why a glider comes down seven times as steeply as an airliner

## The shortest way

For two places with latitudes $\phi_1, \phi_2$ and the difference $\Delta\lambda$ of their
longitudes, the angle $\sigma$ between them and the initial heading $\psi$ are

$$
\cos\sigma = \sin\phi_1 \sin\phi_2 + \cos\phi_1 \cos\phi_2 \cos\Delta\lambda,
$$

$$
\tan\psi = \frac{\sin\Delta\lambda\thinspace \cos\phi_2}{\cos\phi_1 \sin\phi_2 - \sin\phi_1\cos\phi_2\cos\Delta\lambda}.
$$

![From Cape Canaveral to Baikonur. The shortest way begins toward the north and is 1800 kilometers shorter than the one with a constant heading.](../images/ch13-great-circle.svg)

For short distances the first formula loses digits; the finished chapter uses one with the
arctangent.

## Radio

A transmitter has a place, a frequency between 85 and 140 megahertz, and a range. A receiver in
the ship gets the strongest signal on its frequency, with

$$
S = \left(\frac{\text{range}}{\text{distance}}\right)^2.
$$

VOR stations reach 500 kilometers unless their entry says otherwise, landing pads and ILS 30,
docking ports 20.

## Two needles

![The localizer says if you are left or right of the runway's axis, the glide slope if you are too high or too low.](../images/ch13-ils.svg)

An instrument landing system gives two angles. Both needles in the middle mean that you are on
a line that ends at the beginning of the runway. The User Manual, Chapter 16, shows the
instrument.

![Four lamps beside the runway show red or white, depending on the angle at which you see them. These are the angles for the first runway of Cape Canaveral.](../images/ch13-papi.svg)

## Steep and flat

![The approach of a glider like the Space Shuttle, and that of an airplane with engines. The vertical scale is stretched.](../images/ch13-approach.svg)

An airplane with engines comes in at 3 degrees. A ship with a glide ratio of four or five would
lose its speed on this path, so it aims steeply at a point 2 kilometers before the runway,
keeps its speed, and pulls the nose up at the end. In half a minute the path changes from 20
degrees to 1.5. There is no second attempt, and the airbrakes are the only throttle.

## In Orbiter

`Nav.h` has a class for each kind of transmitter. The HSI can show a VOR or an ILS. Its glide
slope is fixed at 4 degrees, whatever the runway is built for: the lamps at Cape Canaveral
expect 20. The numbers for the lamps are in the base file (`PAPI angle aperture offset`), and
so is a second system for the last part, `VASI`. A small trap for people who write bases: the
documentation says that the range of a VOR is in meters, the code reads kilometers.

## At work

`ch13_approach` flies a glider with a simple autopilot from 10 kilometers down to the runway,
and prints both needles and the color of the lamps.

## Open questions

- A glide slope per runway, read from an optional entry in the base file, with 4 degrees if it
  is missing?
- An autopilot for landing is not part of the original. As an example for a script it would be
  welcome (Volume 4, Chapter 10).
