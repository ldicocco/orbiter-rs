# Chapter 13 · Slow Down to Catch Up

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 12. *Orbiter:* `Src/Orbiter/MfdSync.cpp`. *Programs:* `ch13_rendezvous`.

In June 1965 James McDivitt tried to fly his Gemini capsule to the burnt-out stage of his own
rocket, a few hundred meters away. He pointed at it and pushed. The stage moved away and
sank. He pushed again, and it got worse. When half of the propellant was gone, the attempt was
called off. Nobody had done anything wrong, except that they had expected space to behave like
a parking lot.

**In this chapter you will learn:**

- why a ship that pushes forward falls behind
- how to choose an orbit that arrives at the right time
- what motion looks like from a window of the station
- how to come closer in the last kilometers, and what each way costs
- how the Sync Orbit MFD finds the meeting

## The race around the planet

![The station is 40 degrees ahead. The ship brakes, takes a shorter orbit, and is back after one revolution at the same time as the station.](../images/ch13-phasing.svg)

A push forward makes the orbit larger, and a larger orbit takes longer. After one revolution the
ship is back at the same place, later. To catch up with something that is ahead by the angle
$\theta$, brake, so that the new period is

$$
T' = T\left(1 - \frac{\theta}{2\pi k}\right)
$$

for a meeting after $k$ revolutions. Then undo the burn. For small differences of the height, a
ship that is lower by $\Delta a$ gains

$$
\Delta s = 3\pi\thinspace \Delta a
$$

per revolution, nearly ten times the difference in height.

## Seen from the station

![Where a ship goes in one revolution if it leaves the station with 1 m/s in four directions. The dots are a quarter of a revolution apart.](../images/ch13-pushes.svg)

Close to the station we can use its own frame, with $x$ forward along the orbit and $y$ outward.
Gravity, the centrifugal and the Coriolis acceleration leave two simple equations, which
George Hill used for the Moon and Clohessy and Wiltshire for rendezvous:

$$
\ddot x = -2 n \dot y, \qquad \ddot y = 3 n^2 y + 2 n \dot x,
$$

with $n = 2\pi/T$. At right angles to the plane the ship swings like a pendulum,
$\ddot z = -n^2 z$. The solution is in Appendix A. It says that a push of 1 m/s forward puts
the ship 16.6 kilometers *behind* after one revolution, and that a push inward or outward brings
it back by itself.

## Three ways to come closer

![Three ways from 3 km behind the station to the station. The faster, the more expensive.](../images/ch13-approaches.svg)

- **Push backward.** The ship sinks, overtakes from below and comes up. It takes one revolution
  and costs a third of a meter per second.
- **Push inward.** Half a revolution and about five times the price. If the engine fails, the
  ship swings back to its start, which makes this way safe.
- **Fly straight.** A quarter of an hour, but the engine has to hold the ship on the line all the
  way, and that costs more than ten meters per second. Within a hundred meters this is the
  normal way to fly.

## In Orbiter

The Sync Orbit MFD compares the times at which ship and target will pass a common point, for
the next five revolutions, and prints the smallest difference as `DTmin`. The point may be an
intersection of the orbits, a periapsis or an apoapsis, or any angle. The pilot burns at this
point, forward or backward, until one pair of times agrees. The planes must agree
before, and a relative inclination above one degree is shown in red.

The loop that brings a time into the range of one period adds the period in both of its
branches, where the second should subtract it. The branch is nearly never reached. We write
`rem_euclid` and have no branch.

## At work

`ch13_rendezvous` starts 40 degrees behind the ISS, chooses the number of revolutions, flies the
burns and prints the distance after each step. Then it repeats McDivitt's attempt.

## Open questions

- A display of the relative motion like the second figure would explain more than the numbers
  of the Sync MFD. The original has none. It would be a good example for an MFD as a plugin.
