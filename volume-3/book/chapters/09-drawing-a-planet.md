# Chapter 9 · Drawing a Planet

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 7 and 8, and Volume 1, Chapters 20 and 21. *Orbiter:* only the data
> (`Textures/`, Appendix C) and the interface `Orbitersdk/include/GraphicsAPI.h`. *Programs:*
> `ch09_mesh`, and the simulator.

We have tiles, and we know which ones we want. What remains is to put them on the screen, and
three things go wrong at once. The numbers are too large for the graphics card. Neighbors with
different detail do not fit together. And most of what we could draw is behind the horizon.

This chapter is about our own renderer. The original leaves the drawing to its graphics
clients.

**In this chapter you will learn:**

- how to give each tile an origin of its own, so that 32 bits are enough
- how fine the mesh of a tile has to be
- how to hide the seams between levels
- how to skip what lies behind the horizon, but not the mountains that look over it
- how water, night lights and small structure get into one material

## An origin for each tile

A vertex of the Earth, measured from the center of the planet in 32 bits, can be at one place
or half a meter beside it, and nothing between. At level 19 a tile is only 600 meters wide. The
solution is that of Volume 1, Chapter 20, one level deeper: vertices are measured from the
center of their tile. The CPU computes the position of this center relative to the camera in 64
bits, once per frame.

![Two kinds of error for each level: how far a mesh of 32 by 32 flat cells cuts below the sphere, and the steps of 32-bit numbers.](../images/ch09-errors.svg)

The blue line says something else, too. A flat cell of the width $s$ lies

$$
\delta = \frac{s^2}{8 R}
$$

below the sphere in its middle. At level 4 that is several kilometers; from level 11 on the
sphere itself is no problem, and only the terrain needs the points.

## Seams

![The edges of two neighbors with different detail do not meet. Skirts, strips that hang down from each edge, close the gaps.](../images/ch09-skirts.svg)

The honest solution changes the edges of the finer tile so that they fit, for each combination
of neighbors. The practical one is a **skirt**: each tile gets a small curtain around it. It is
not correct anywhere, but the error is smaller than a pixel if the tiles were chosen well.

## Behind the horizon

![The line of sight touches the ground at the horizon. A mountain behind it is visible if it is high enough.](../images/ch09-horizon.svg)

From the height $h$ the horizon is $\sqrt{2Rh}$ away: 5 kilometers for a person on the beach,
2300 for the ISS. A point with the height $H$ is visible up to the distance

$$
d \approx \sqrt{2Rh} + \sqrt{2RH}.
$$

With the largest height of a tile (`emax` in its file) this decides if the tile is drawn.

## One material

Each surface tile comes with a mask. Its alpha channel says where water is, which gets a sharp
reflection of the Sun and small waves. Its colors are the lights of the cities, shown where the
Sun is down. Close to the ground a repeated texture adds structure that no satellite picture
has.

## In Orbiter

The classes in the core end at `oapi::GraphicsClient`. The planet file has the parameters:
`MaxPatchResolution`, `HorizonExcess`, `SpecularRipple` and others. We read them, and use those
that mean something to our renderer.

## At work

`ch09_mesh` prints the number of triangles and the largest error for a flight from 400
kilometers down to the runway. The simulator shows the wire frame with a key.

## Open questions

- Heights in the vertex shader from a texture, or in the mesh from the CPU? The first saves
  memory, the second can use the interpolation of the physics.
- Blending between levels, or hard changes? Hard changes are visible in a slow approach.
