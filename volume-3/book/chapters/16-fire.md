# Chapter 16 · Fire

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 6 and 14, and Volume 2, Chapters 5 and 6. *Orbiter:*
> `PARTICLESTREAMSPEC` in `Orbitersdk/include/OrbiterAPI.h`, `Src/Orbiter/Vessel.cpp`
> (`SetDefaultReentryStream`), `GraphicsAPI.h`. *Programs:* `ch16_streams`.

An engine in space is a disappointment. There is a pale, wide veil, hardly visible in front of
a black sky, and no sound. On the ground the same engine makes a white column that can be seen
fifty kilometers away. The difference is the air.

Fire does not change where a ship goes. But it tells the eye that the engine runs, how
strongly, and in which direction. Without it nobody would believe the instruments.

**In this chapter you will learn:**

- how the original describes a stream of particles with a handful of numbers
- how a flame and a contrail differ
- how opacity depends on thrust and on the density of the air
- when a ship starts to glow, and how strongly
- how to draw ten thousand soft discs per frame

## A stream of puffs

![The contrail of a Delta-glider that flies at 200 meters per second, to scale: four puffs per second, 8 meters large at first, growing by 4 meters per second.](../images/ch16-exhaust.svg)

A particle is a flat picture that always faces the camera. It is born at the nozzle with the
speed of the ship plus the speed of the stream, and the air slows it down:

$$
\mathbf{v}(t) = \mathbf{v}_\text{air} + (\mathbf{v}_0 - \mathbf{v}_\text{air})\thinspace  e^{-kt}.
$$

It grows with a constant rate and becomes fainter until its life ends. A file or a ship
describes it with a record of 16 values:

| Value | Contrail | Main engine |
|---|---|---|
| size at the nozzle | 8 m | 2 m |
| particles per second | 4 | 13 |
| speed | 150 m/s | 150 m/s |
| spread | 0.25 | 0.1 |
| life | 3 s | 0.2 s |
| growth | 4 m/s | 16 m/s |
| light | lit by the Sun | glows |

These are the numbers of the Delta-glider.

## How thick

Two rules decide the opacity of a new particle. One maps the thrust: constant, linear, or with
a square root. The other maps the density of the air, linearly or logarithmically between two
limits:

$$
\text{opacity} = \frac{\ln(\varrho/\varrho_\text{min})}{\ln(\varrho_\text{max}/\varrho_\text{min})}.
$$

![The opacity of a contrail for the two rules, between 0.0001 and 1 kilogram per cubic meter. The logarithmic one keeps the trail up to almost 70 kilometers.](../images/ch16-opacity.svg)

A contrail is therefore gone in space without any special case.

## When a ship glows

The power that the air can deliver per square meter is the pressure times the speed:

$$
P = \frac{1}{2}\varrho v^3.
$$

The original draws flames when $P$ is above $P_0 = 60$ megawatts per square meter, with the
strength $\min(1, (P - P_0)/(5P_0))$. A trail of glowing particles begins at 200 megawatts.

![This power during the two entries of Chapter 6, from right to left. The capsule gets flames, but no trail, and the glider gets neither.](../images/ch16-plasma.svg)

The figure is a surprise. A glider that comes home from a low orbit never reaches the limit,
although real ones glow for twenty minutes. A ship from the Moon does, because $11^3$ is almost
three times $7.8^3$.

## In Orbiter

The core describes streams, and the graphics client draws them (`clbkCreateExhaustStream`,
`clbkCreateReentryStream`). An engine also has a simple exhaust flame, two crossed pictures
whose length follows the thrust. Ships may define several streams for each engine; Atlantis
uses this for the white columns of its boosters. A setting switches particles off.

## At work

`ch16_streams` prints the number of living particles for each ship at full thrust, and a table
of $P$ for a list of entries.

## Open questions

- Compute the particles on the graphics card or on the CPU? There are only some thousands, so
  the CPU is enough, and pictures in a test are the same each time.
- Is the limit for flames too high, or does the original rely on ships to set their own (check
  with the Delta-glider and Atlantis)?
- A contrail in reality needs cold, humid air, between 8 and 13 kilometers. As an option?
