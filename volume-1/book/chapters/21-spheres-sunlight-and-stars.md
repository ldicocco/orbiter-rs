# Chapter 21 · Spheres, Sunlight and Stars

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 20. *Orbiter:* `Src/Orbiter/CelSphereAPI.cpp`, `Star.cpp`.
> *Programs:* `ch21_phases`.

Now we draw. A sphere, a light, some stars: every Bevy tutorial has them on its first page. In
space each of the three is a little different. The light has the strength of raw sunlight, the
shadows are black, a sphere may be an apple or Jupiter, and the stars are not decoration but
instruments, because sailors and astronauts navigate by them.

**In this chapter you will learn:**

- how much light the Sun sends, and what a camera does with it
- why there is no gray in space
- how to texture a sphere with a map of a planet
- how to draw a hundred thousand stars in one call
- why you cannot see the stars and the Earth in the same photograph

## Sunlight

![The brightness of the ground depends on the angle between the vertical and the Sun. Behind the planet lies its shadow.](../images/ch21-light.svg)

At the distance of the Earth the Sun gives 1361 watts per square meter, or about 130,000 lux,
and

$$
E(r) = E_1 \left(\frac{1\ \text{AU}}{r}\right)^2.
$$

At Neptune it is 900 times weaker, and still 500 times brighter than our full Moon. An exposure
that follows the scene, like the eye, makes both visible.

![The Sun as seen from the planets, all at the same scale.](../images/ch21-suns.svg)

## Spheres

The textures of the original are DDS files in tiles. The first level of a planet is a pair of
images for the hemispheres. For small bodies that is all we need, and for the others Volume 3
builds a tree. Watch the left-handed longitude (Chapter 2)!

## Stars

A star is a direction and a magnitude. Five magnitudes are a factor of 100 in brightness:

$$
\frac{I_1}{I_2} = 100^{(m_2 - m_1)/5}.
$$

Orbiter reads them from the Hipparcos catalogue, more than 100,000. We draw them as one mesh of points
at infinite distance, with sizes in pixels.

## No atmosphere yet

Bevy has a physically based atmosphere, and the program's first picture uses it. It also has a
limit that matters here: it colors the light on *every* surface as if that surface were inside
the air. The Moon would turn red. Volume 3, Chapter 14 takes care of it.

## At work

`ch21_phases` computes the phase of the Moon for a date, and the simulator shows it.

## Open questions

- Textures: which of the original's images may we ship? The repository of upstream has small
  ones. The large packs are separate downloads.
