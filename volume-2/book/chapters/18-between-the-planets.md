# Chapter 18 · Between the Planets

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 17. *Orbiter:* `Src/Orbiter/MfdTransfer.cpp`,
> `Src/Plugin/TransX`; for Lambert's problem there is nothing to port. *Programs:* `ch18_mars`.

Every 26 months a gate opens. For a few weeks a ship that leaves the Earth can reach Mars with
little effort, and then the gate closes again for two years. In the
summer of 2020 three nations sent probes to Mars within eleven days. They had not agreed on
it. The planets had.

**In this chapter you will learn:**

- where the windows come from, and how to compute the next one
- how to leave a planet so that the right speed remains
- how to find the orbit between two places for a given time of flight
- how to read a porkchop plot, and how to draw one
- why the same burn is worth more near a planet

## The window

![The cheapest flight to Mars. At the start Mars must be 44 degrees ahead.](../images/ch18-window.svg)

On half an ellipse the flight to Mars takes 259 days. In this time Mars goes on by 136 degrees,
so at the start it must be $180° - 136° = 44°$ ahead. The Earth overtakes Mars once in

$$
T_s = \left(\frac{1}{T_1} - \frac{1}{T_2}\right)^{-1},
$$

which is 780 days, and each time there is one window. The way back has windows too, and one has to
wait for them: a visit with cheap flights takes nearly three years.

## Leaving

![Leaving the Earth for Mars, computed. The burn lies 151 degrees before the direction in which the ship finally flies.](../images/ch18-escape.svg)

The ship needs 2.94 kilometers per second relative to the Earth *when the Earth no longer
pulls*. In a low orbit it already has 7.67, and with the speed of escape,

$$
\Delta v = \sqrt{v_\infty^2 + v_\text{esc}^2} - v_\text{circ},
$$

the burn is 3.57 kilometers per second. The Moon costs 3.08. Mars is only half a kilometer
per second farther. This is the effect that Hermann Oberth described: a push changes the energy by
$v\thinspace \Delta v$, so it is worth most where the ship is fastest.

## Lambert's problem

![Four flights between the same two places. The time of flight selects the orbit.](../images/ch18-lambert.svg)

Given are two places and the time between them. Which orbit connects them? Exactly one that takes
less than a revolution, in a chosen sense around the Sun, and Lambert found in 1761 that the time
depends only on the semi-major axis, the chord, and the sum of the two distances. There is no formula for the
orbit, but one unknown is enough, and the time grows with it, so a search by halving always
works. With universal variables one function serves for ellipses, parabolas and hyperbolas. It
fails only when the places are exactly opposite, because then the plane is not determined.

## A map of all flights

![The burn in km/s for leaving a low orbit (blue) and the speed relative to Mars at the arrival (orange, dashed), for every pair of dates in the window of 2028 and 2029. Computed from mean elements.](../images/ch18-porkchop.svg)

Solve Lambert's problem for each pair of dates, compute the burn, and draw lines of equal cost.
The result looks like a slice of pork, and that is what engineers call it. The two valleys are the
flights with less and with more than half a revolution. The ridge between them comes from the
tilt of Mars's orbit: a flight by exactly half a revolution would have to leave the ecliptic
steeply. The cheapest start of this window is at the beginning of December 2028, with 3.58
kilometers per second and 318 days of flight.

## In Orbiter

The original has the same Transfer MFD for this as for the Moon, and nothing that searches.
Add-ons filled the gap. IMFD became famous, and TransX, a chain of plans from planet to planet
that the pilot adjusts by hand, is now part of the original's sources, in `Src/Plugin/TransX`. It
would be a good test for our plugins (Volume 4, Chapter 10). Lambert's solver is new code, with
published examples as tests.

## At work

`ch18_mars` prints the windows of the next twenty years with dates and costs, and draws the
porkchop plot of one of them.

## Open questions

- Which solver? The figure uses the simplest one that cannot fail. Izzo's method is faster and
  also finds flights with several revolutions.
- Passing by a planet to gain speed (gravity assist) deserves more than a paragraph. Is it a
  section here or an exercise?
