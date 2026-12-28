# Chapter 12 · Bases

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 8 and 11, Appendix C, and Volume 1, Chapter 10. *Orbiter:*
> `Src/Orbiter/Base.cpp`, `Baseobj.cpp`, `Doc/Orbiter Developer Manual/CONFIG.tex`. *Programs:*
> `ch12_base`.

Brighton Beach is a name, a longitude and a latitude, and below that a list: a hangar here, a
tank there, six landing pads in a row, a monorail. Someone wrote it with a text editor many
years ago. People have built hundreds of bases like that, on all planets, without a line of
code.

Such a file is a small language for places. This chapter reads it, builds the place, and puts
it on the ground.

**In this chapter you will learn:**

- how a base describes its position and its own frame
- which objects the language knows
- why a large base has to be bent
- how to build buildings from boxes and roofs, with textures that repeat
- how landing pads, runway lights and trains work

## A frame on the ground

![Cape Canaveral, from the numbers in its file. The x axis points south, z points east, and y up.](../images/ch12-canaveral.svg)

The center is at the longitude $\lambda_0$ and latitude $\phi_0$ of the entry `Location`. The
axes are unusual, but left-handed like all others of the original: $x$ to the south, $y$ up,
$z$ to the east. For a planet of the radius $R$, an object at $(x, z)$ is at

$$
\phi = \phi_0 - \frac{x}{R}, \qquad \lambda = \lambda_0 + \frac{z}{R\cos\phi_0}.
$$

The rotation of an object is an angle about the vertical axis.

## A plane on a sphere

![How far the round Earth falls below a flat base, and three places of Cape Canaveral.](../images/ch12-curvature.svg)

At the distance $d$ the sphere is $d^2/2R$ below the plane: 2 meters at the launch pads, 22 at
the end of the second runway. With `MapObjectsToSphere = TRUE` the objects follow the sphere.
And since there are mountains, each object has to find its own height: small ones stand on the
ground at their center, and long ones like runways need flat ground. Tile sets solve this with
corrections in the layer `Elev_mod`.

## The words of the language

| Object | What it is |
|---|---|
| `BLOCK`, `HANGAR`, `HANGAR2`, `HANGAR3`, `TANK` | simple bodies with position, size, rotation and textures |
| `RUNWAY`, `RUNWAYLIGHTS`, `BEACONARRAY` | from one end to the other |
| `LPAD1`, `LPAD2`, `LPAD2A` | landing pads, each with a radio frequency |
| `SOLARPLANT`, `TRAIN1`, `TRAIN2` | panels that follow the Sun, and trains that move |
| `MESH` | any mesh file, with shadows and collisions as options |

A second list, `BEGIN_NAVBEACON`, has the radio stations (Chapter 13). The User Manual, Chapter
27, shows how to write a base of your own.

## In Orbiter

`Base::Base` reads the file, and each kind of object is a class that writes vertices into a
common list, sorted by texture. In Bevy an object becomes an entity with a mesh. The many small
ones can share meshes: Cape Canaveral has 123 blocks, which differ only in size and texture.
Textures must be listed in `Config/Base.cfg` before a base can use them. The lights of the
runway are on at night only.

## At work

`ch12_base` reads all bases of an installation and prints how many objects of each kind they
have, and every entry that it does not understand.

## Open questions

- One mesh per base or one entity per object? The first is faster, the second lets a train move
  and a hangar have a door.
- How to handle bases that were made for smooth planets and now lie on a slope?
