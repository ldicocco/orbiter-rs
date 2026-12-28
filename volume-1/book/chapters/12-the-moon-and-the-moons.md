# Chapter 12 · The Moon and the Moons

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 11. *Orbiter:* `Src/Celbody/Moon/ELP82.cpp`, `Galsat/Lieske.cpp`, `Satsat/Tass17.cpp`.
> *Programs:* `ch12_moons`.

The Moon is the hardest body of all. The Sun pulls it more than twice as strongly as the Earth
does, and Newton said that no other problem made his head ache like this one. Its position
needs thousands of terms. The large moons of Jupiter are almost as interesting: three of them
hold each other in a rhythm of 1 to 2 to 4 that has lasted for billions of years.

**In this chapter you will learn:**

- why the Moon stays with the Earth although the Sun pulls more
- what evection and variation do to the Moon, and how a pilot notices
- how the moons of Jupiter keep each other in step
- how three different theories hide behind one trait
- what to do with a moon that has no theory

## The Moon

The Sun's pull on the Moon is 2.2 times that of the Earth. But the Sun pulls the Earth with
nearly the same acceleration, and only the *difference* matters. It distorts the ellipse
rhythmically: the largest disturbance after the ellipse itself, the *evection*, amounts to
1.27 degrees, more than twice the Moon's diameter in the sky. ELP2000-82 has the whole sum, and
the original's file `ELP82.dat` contains it.

The month is not constant either. The distance between Earth and Moon varies between about
356,400 and 406,700 kilometers, and the Transfer MFD of Volume 2 must not assume a circle.

## A rhythm

![Seven days of Jupiter's large moons, seen from the side, as Galileo drew them. When Europa has gone around once, Io has gone around twice.](../images/ch12-moons.svg)

For the mean longitudes of Io, Europa and Ganymede, Laplace found

$$
\lambda_1 - 3\lambda_2 + 2\lambda_3 = 180°,
$$

so the three can never line up on one side. Lieske's theory E15 builds on it.

## One trait, many theories

Saturn has TASS 1.7, Mars's moons have their own small series, and some moons only have a
Kepler orbit. Behind the trait of Chapter 11 the simulator need not know. The most important
question to ask of each is: relative to what? To the planet, or to the barycenter of the
planet and its moons?

## In Orbiter

Upstream has a surprise here. Some moons are drawn from old DLLs that exist only for 32-bit
Windows, and since 2026 a 64-bit Orbiter falls back to Kepler orbits for them. We can do the
same and say so.

## At work

`ch12_moons` prints Galileo's notebook for any week, as lines of text with `O` for Jupiter
and `*` for the moons, and compares January 1610 with his drawings.

## Open questions

- The golden vectors cover ELP82, Galsat and TASS17. For Phobos and Deimos we need more.
