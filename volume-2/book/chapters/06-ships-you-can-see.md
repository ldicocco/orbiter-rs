# Chapter 6 · Ships You Can See

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Volume 1, Chapters 20 and 21. *Orbiter:* `Src/Orbiter/Mesh.cpp`
> (`operator>>`), `Vessel.cpp` (animations), `Meshes/*.msh`. *Programs:* `ch06_mesh`.

The meshes of Orbiter are text files. You can open one, read "GROUPS 7" and then 56 lines with
eight numbers each, and if you have patience you can draw the ship on paper. In a
quarter of a century people have made thousands of them. If we read this format, all of these
ships can fly in Bevy.

**In this chapter you will learn:**

- how the `.msh` format works, with its habits and exceptions
- what happens to triangles when the world is mirrored
- how old materials become materials of a modern renderer
- how a flap, a landing gear or a robot arm moves
- how to test a loader with every mesh of the original

## A file

![The mesh of the ShuttlePB: seven groups and 160 triangles.](../images/ch06-mesh.svg)

After the word `MSHX1` and the number of groups, each group has some optional lines, then
`GEOM` with the numbers of corners and triangles, the corners with position, normal and texture
coordinates, and the triangles. Materials and textures follow at the end.

| Line | Meaning |
|---|---|
| `LABEL name` | a name for the group |
| `MATERIAL i`, `TEXTURE i` | an index that starts at 1; 0 is none; without the line, the one of the previous group |
| `NONORMAL` | the normals are missing |
| `FLIP` | exchange corners 2 and 3 of every triangle |
| `TEXWRAP`, `ZBIAS`, `FLAG` | repeat the texture, draw over others, bits for special uses |

A corner may leave out its last numbers. Missing normals are computed from the triangles. The
index of a corner has 16 bits, so a group has at most 65,535 corners.

The writer in `Mesh.cpp` has a small error: it writes the index of the texture without
adding the 1 that the reader subtracts. A file that Orbiter has read and saved shows the wrong
textures, and our tests must not trust such a file.

## The mirror

![A mirror exchanges clockwise and counterclockwise. Exchanging two corners repairs it.](../images/ch06-winding.svg)

Orbiter's space is left-handed and its triangles are clockwise when seen from the front. Bevy is
right-handed and expects them counterclockwise. The mirror of Volume 1, Chapter 20 changes the
sign of one coordinate and thereby turns every triangle around *as an image*. Whether the corners
then have to be exchanged as well depends on both rules together, and one test with one
triangle answers it for all ships. Animations go through the same mirror: axes are vectors
that have to be reflected, and angles change their sign.

## Materials

The original's materials are those of the 1990s: diffuse, ambient, specular with an exponent,
emissive. Bevy's have a base color, a roughness and a metallic part. The base color is the
diffuse color. The roughness follows from the exponent $s$, for example by

$$
\text{roughness} = \left(\frac{2}{s+2}\right)^{1/4}.
$$

There are several such formulas in use, and the chapter compares them by eye (check). Textures
are DDS files with block compression. Newer add-ons also bring normal maps and
other maps for modern graphics clients. We begin without them.

## Moving parts

![The elevator of the ShuttlePB is an animation with a state between 0 and 1. In the middle the flaps are level.](../images/ch06-flaps.svg)

An animation has a state between 0 and 1 and a list of components. Each component says: while the
state goes from $s_0$ to $s_1$, turn (or move, or scale) these groups about this axis by this
angle. Components can hang on others, as a hand on an arm. A module only changes the state.

In the original, the corners of the groups are transformed step by step. In the port every
animated group gets an entity with a `Transform`, computed from the state each time, so
that no rounding errors collect.

## In Orbiter

The simulator core reads the files. Drawing is the business of a graphics client, and the
clients transform and draw the groups. Module code refers to groups by number, which is why the
loader must keep empty groups.

## At work

`ch06_mesh` loads every `.msh` file of the installation and prints a table: groups, triangles,
textures that were not found, and lines that nobody understood. The simulator then shows any of
them on a turntable.

## Open questions

- Should we convert meshes to glTF once, or always read the original files? Reading is simpler
  and keeps add-ons working. The mesh of Atlantis will show whether it is fast enough.
