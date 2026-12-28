# A Million Kilometers in f32

> [!NOTE]
> **Sketch.** This chapter is planned, not written. The module exists.
> *Builds on:* Chapters 2 and 16. *Orbiter:* none; this is the job of its graphics clients.
> *Programs:* `ch20_precision`.

Graphics cards calculate with `f32`, 24 bits of precision, about seven digits. That is enough for
a room, a city, a country. Now put the origin into the Sun, where Orbiter has it, and look at
your ship near the Earth. Its left and right wing tips are the same number. The ship is not
drawn badly. It is not drawn at all.

**In this chapter you will learn:**

- how the grid of `f32` numbers grows with distance
- why the camera must be the origin of the picture
- how one module guards the border between `f64` and `f32`
- what reverse depth and an infinite far plane are for
- how to draw a planet and a bolt in the same picture

## The grid

![The distance between two neighboring f32 numbers. At the distance of the Sun it is 16 kilometers.](../images/ch20-precision.svg)

An `f32` near $x$ is exact to about $x \cdot 6 \cdot 10^{-8}$. Around the Moon that is 16 to 32
meters. A ship at that distance from the origin would jump from one grid point to the next.

## The eye is the origin

![Both positions are long, but their difference is short. It is computed in f64 and only then rounded.](../images/ch20-eye.svg)

```rust
{{#include ../../../crates/orbiter-view/src/frame.rs:frame}}
```

Errors now grow with the distance from the *camera*, and so does the size of a pixel. The two
cancel: a point 150 million kilometers away is wrong by 16 kilometers, and a pixel there is
100,000 kilometers wide.

## The mirror

![The same scene in both frames. The z axis points the other way, and everything else stays.](../images/ch20-mirror.svg)

The function also turns the z axis around (Chapter 2). It is the only place that does.

## Depth

The depth buffer has the same problem in another dress. Bevy stores $z = n/d$, large near the
camera and 0 at infinity, so that the many `f32` numbers near zero cover the far distance. With
a near plane of 10 centimeters this separates surfaces that are 1 meter apart at several
hundred kilometers (check with numbers).

## At work

`ch20_precision` counts how many different positions the corners of a ship have, seen from the
Sun and from the camera. The view exists already in `orbiter-view`.

## Open questions

- Meshes of planets are up to 70,000 kilometers large *themselves*. Their vertices relative to
  the center have the grid of the figure. Volume 3, Chapter 9 draws them in tiles, each with an
  origin of its own.
