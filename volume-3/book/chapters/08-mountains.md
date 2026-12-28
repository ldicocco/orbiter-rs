# Chapter 8 · Mountains

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 7. *Orbiter:* `Src/Orbiter/elevmgr.cpp`, `elevmgr.h`. *Programs:*
> `ch08_elevation`.

For its first sixteen years Orbiter's planets were perfectly smooth. In 2016 they got
mountains, and with them a new kind of accident: ships that had been parked safely for a decade
were suddenly inside a hill.

Height data are simple, a table of numbers. The difficulty is that two parts of the program
read it with different needs. The picture wants a rough answer for a million places. The
landing gear wants a precise one for three places, a hundred times per second, and both should
agree.

**In this chapter you will learn:**

- how the heights of a planet are stored
- how to get the height between the stored points, and the slope
- which level of detail the physics uses, and why it depends on the altitude
- what happens where data are missing
- why ships sometimes float or sink, and how the port avoids it

## A tile of heights

![Two neighbors. A tile has one more point than it has cells, so that the points on the common edge exist twice. The hollow points are copies from beyond the edge.](../images/ch08-grid.svg)

A tile has 256 by 256 cells, which makes 257 by 257 points, and one further row on each side:
259 by 259 whole numbers. The outer rows are needed for slopes and smooth curves at the edge.
The numbers are multiples of a resolution, half a meter for the Earth and the Moon and one
meter for Mars, so that 16 bits are enough. Level 18, the finest that the physics asks for, has
a height about every five meters.

## Between the points

![Linear interpolation has corners at the points. The cubic one is smooth, and it can overshoot.](../images/ch08-interpolation.svg)

In a cell with the corner heights $h _{00}, h _{10}, h _{01}, h _{11}$ and the position $(s, t)$
between 0 and 1,

$$
h = (1-t)\left[(1-s)\thinspace h_{00} + s\thinspace h_{10}\right] + t\left[(1-s)\thinspace h_{01} + s\thinspace h_{11}\right].
$$

The cubic method does the same with four points in each direction (Catmull and Rom). The
derivatives with respect to $s$ and $t$ give the slope, and from it the normal of the ground,
which the landing gear needs.

## How fine

![The level of the elevation file for the physics. Below about 2 kilometers it is always the finest one.](../images/ch08-level.svg)

The original chooses the level from the altitude $a$: $\lfloor 32 - \log_2 a \rfloor$ for the
picture, and three levels less for the elevation file. Above 100 kilometers no terrain is
looked up at all.

![What goes wrong if the picture is coarser than the physics. The ship stands correctly on a ground that nobody sees.](../images/ch08-mismatch.svg)

A ship on the ground must not depend on the camera. So the rule of the port is: the physics
always uses the finest level at the ship's place, and the picture near a landed ship is refined
until it uses the same one.

## In Orbiter

`ElevationManager` keeps the last eight tiles for each ship. If a tile is missing, it takes the
ancestor's and cuts out the right quarter. Corrections live in a second layer, `Elev_mod`, in
which a special value means "no change". The setting for terrain has three values: none, linear
and cubic. The planet's file has the limits (`MinElevation`, `MaxElevation`) and the unit
(`ElevationResolution`).

## At work

`ch08_elevation` prints the height and slope at the runway of Cape Canaveral, on the summit of
Mount Everest and at the Moon's south pole, for all levels, and compares them with golden
vectors from the original.

## Open questions

- The original looks up the terrain only below the ship. Fast, low flight over a cliff needs
  the height ahead (radar altimeter, collision with a slope). Which chapter gets that: this one
  or Chapter 11?
- The files that come with Orbiter 2024 end at level 17, a height every ten meters, and the
  documentation says the same. The code would read level 18, too. Does anybody have such files?
