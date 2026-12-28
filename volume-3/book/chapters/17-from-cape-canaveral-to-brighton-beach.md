# Chapter 17 · Capstone: From Cape Canaveral to Brighton Beach

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* all chapters of this volume, and Volume 2, Chapters 17 and 19. *Orbiter:* the
> scenarios in `Scenarios/Delta-glider/`. *Programs:* `ch17_journey`, and the simulator.

At the end of Volume 1 you had a solar system, and at the end of Volume 2 a ship that could
dock. Now everything runs at the same time. This chapter is one flight, from a runway at the
sea to a landing pad at the edge of a lunar bay, in one sitting, without a cut.

It is also the test of the whole volume. Each phase leans on other chapters, and between them
there are no seams to hide in: the mass that is left on the Moon is the result of every small
decision since the brakes were released.

**In this chapter you will learn:**

- how to plan a flight backward, from the landing to the fuel at the start
- how the phases hand over: from wheels to wings, from wings to engines, from engines to
  gravity
- how to land without air
- how to find and measure the weak points of a whole simulator
- what is still missing before others can use it

## The way

![The flight to the Moon to scale, with its seven phases. The ellipse is the transfer from a parking orbit at 200 kilometers.](../images/ch17-journey.svg)

| Phase | Chapters | What can go wrong |
|---|---|---|
| runway and takeoff | 10, 12 | too little lift for the mass |
| through the air | 3, 4, 5 | too much pressure, too steep |
| parking orbit | 5 | wrong plane for the Moon |
| injection | Volume 2, Chapter 17 | wrong minute |
| capture | Volume 2, Chapter 12 | wrong side of the Moon |
| descent | 8, 10 | too late |
| landing pad | 12, 13 | too fast |

The Delta-glider can do it because its engines are better than anything real: an exhaust speed
of 40 kilometers per second, nine times that of hydrogen. The $\Delta v$ of about 9.2
kilometers per second to orbit, 3.1 to the Moon, 0.8 to be captured and 1.9 to land costs it
almost a third of its mass.

$$
\frac{m_0}{m_1} = e^{\Delta v/v_e} = e^{15.0/40} = 1.45.
$$

## Down without air

On the Moon there is nothing to glide on. The orbital speed of 1.7 kilometers per second has to
be taken away by the engine, and then the ship falls. The cheapest way to land is to fall as
long as possible and to brake as late as possible: every second on the engine costs $g$ times
one second.

![A vertical fall from 10 kilometers above the Moon and the last moment to brake with the hover engines. Whoever starts later hits the ground.](../images/ch17-descent.svg)

With the braking acceleration $a$ of the engine, the fall from the height $h_0$ must end at the
height

$$
h = \frac{g}{a}\thinspace  h_0,
$$

because then the energies agree: $m g h_0 = m a h$. A pilot keeps a margin, and pays for it.

## Brighton Beach

The base is at 41.1 degrees north and 33.4 degrees west, at the edge of the Sinus Iridum. It
has six landing pads and a radio beacon on 116.30 megahertz. The last two kilometers are flown
with the VOR/VTOL display (User Manual, Chapter 17): a cross that shows the pad and an arrow
that shows where the ship drifts.

## Measuring

The flight is recorded, and the recording is compared with one from the original that used the
same commands. It will not match in every digit: a flight of five days amplifies each
difference. So the chapter ends with an error budget. How much do we land beside the pad if the
air is one percent denser, if the step is twice as long, if the Moon's gravity field has ten
coefficients instead of one?

## At work

`ch17_journey` flies the whole way without a window, with simple autopilots, and prints a log
book with times, speeds and fuel.

## Open questions

- Which scenario is the reference, and who flies the recording for the comparison?
- And the way back? It ends on the runway where it began, and it needs Chapter 6. It could be
  the exercise of all exercises.
