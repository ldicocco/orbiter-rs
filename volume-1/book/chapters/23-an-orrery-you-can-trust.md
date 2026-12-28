# Chapter 23 · Capstone: An Orrery You Can Trust

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* all of Volume 1. *Orbiter:* none; the original has no such view.
> *Programs:* `orbiter-app`.

An orrery is a machine with brass planets on arms. Turn the crank, and they move at the right
relative speeds. This last chapter builds one from everything in this volume: real
positions, real sizes on demand, a clock that you can turn forward and back, and a camera that
flies from Mercury to Neptune. Then we do what an instrument maker does at the end. We check it
against the sky.

**In this chapter you will learn:**

- how to put the parts of the volume together into a program
- how to show things that are too small to see, without lying
- how to label and select bodies on the screen
- how to validate a simulator against observations
- what the program can do now, and what is still missing for a flight

## The program

![The outer planets at J2000. The orbits are to scale, the planets are not.](../images/ch23-outer-planets.svg)

- **Date and warp** in a small bar: play, pause, faster, slower, a date to jump to.
- **Bodies** as spheres in true size, with a marker when they are smaller than a pixel.
- **Orbits** as lines, brighter behind the planet, so that the direction shows.
- **Grids**: ecliptic, equator, constellations, as in the original's planetarium mode.

If planets were drawn in true size and place on a poster, the poster would be white. The
markers are the honest solution: they say "here" and not "this large".

## Trust

The chapter tests the program with events that everyone can look up:

- the total solar eclipse of 12 August 2026 over Spain, to the minute
- the great conjunction of Jupiter and Saturn on 21 December 2020, 6 arcminutes apart
- the transit of Venus on 6 June 2012
- an ISS pass over your home (with an orbit from a public catalogue)

An eclipse is a strict judge. The Moon's shadow is about 300 kilometers wide in this one, and it
moves with several thousand kilometers per hour. A mistake of a minute in time, a wrong sign in
the rotation of the Earth or a frame in the wrong hand would put it on another continent.

## At work

The capstone is `orbiter-app` itself. From here on it grows, and it will never again be as small
as now.

## What is missing

Everything that flies. In Volume 2 a ship appears, and somebody has to steer it.

## Open questions

- With the first public version, the orrery is what people download. It needs a build for all
  three systems (Volume 4, Chapter 14 comes early in this respect).
