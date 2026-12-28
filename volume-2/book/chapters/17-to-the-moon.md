# Chapter 17 · To the Moon

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 11 and 12, Volume 1, Chapter 14. *Orbiter:*
> `Src/Orbiter/MfdTransfer.cpp`. *Programs:* `ch17_moon`.

Nobody flies *to* the Moon. One flies to the place where the Moon will be in three days, and
at the start there is nothing to see at that place. Then, after one burn of a few minutes, the engine is silent until the Moon has come. The whole art
lies in the direction and the moment of that one burn.

**In this chapter you will learn:**

- how to plan a flight as a chain of two-body problems
- when to leave, how fast, and what a day less costs
- why Apollo flew a figure eight
- how the Transfer MFD predicts a path that no formula knows
- how an innocent change in the order of two lines ruins an integrator

## Two pieces

Inside the Moon's sphere of influence, 66,000 kilometers around it, we count only the Moon,
outside only the Earth. The flight is half an ellipse to the Moon's distance and then a hyperbola
around the Moon. With the burn at 400 kilometers the numbers come out as in Appendix B: 3084
meters per second to leave, five days, 823 to brake into an orbit 100 kilometers above the
Moon.

![A shorter flight costs little at the Earth and much at the Moon.](../images/ch17-days.svg)

Three days cost 23 meters per second more at the start and a hundred more at the arrival.
Apollo flew about that. In two days it is a different matter.

The Moon goes on by 13 degrees per day. The point to aim at lies ahead of it by the time of
flight, about 40 degrees for three days. The burn is done on the opposite side of the
Earth. If the ship's orbit does not contain the Moon at the time of arrival, the difference has
to be paid as a plane change, so the plane is chosen first.

## All at once

![A free return, integrated with the attraction of the Earth and the Moon. Two views of the same flight: the frame that turns with the Moon shows the figure eight.](../images/ch17-return.svg)

The pieces are a good plan and a bad prediction. Near the border both bodies matter. The figure
is a numerical solution. The path passes behind the Moon at an altitude of 250 kilometers and
comes back to the Earth without another burn. The flights of Apollo 8, 10 and 11 were laid out
this way, and Apollo 13 returned to such a path after the explosion.

## The Transfer MFD

The instrument shows the ship's orbit, the target's orbit, and a *hypothetical transfer orbit*,
which the pilot shapes with two numbers: the longitude of the burn and its $\Delta v$. When its
end meets the target, both are right. On request it also integrates the path numerically, in
2000 steps with the attraction of all bodies, and draws it.

## A line in the wrong place

![The error of the position after one revolution on an ellipse. Ten times more steps should reduce it ten thousand times. With the original's order of the lines it is ten times.](../images/ch17-order.svg)

The function `CalcStep` looks like the classic method of Runge and Kutta (Volume 1, Chapter 8).
But it adds the change of the position *before* it computes the last acceleration, which should
be evaluated at the old position plus a step. So one of four slopes is taken a whole step too far
ahead. The picture stays plausible, and the order of the method falls from four to one. The
instrument's path is good enough to aim and not good enough to hit.

We found this by reading, and a test with a known solution would have found it in a second. The
port uses the integrators from `orbiter-core`, and the golden vectors do not cover this function.

## In Orbiter

The step length follows the acceleration, $\Delta t = 10/a$ seconds with $a$ in m/s². At
the Earth's surface that is a second, and halfway to the Moon a quarter of an hour. The display was made
for the Moon and for planets alike: source, target and reference can be chosen. The User Manual,
Chapter 24 flies the whole journey.

## At work

`ch17_moon` searches start time and burn for a given arrival altitude, with the integrator, and
prints the plan. The simulator then flies it with a Delta-glider.

## Open questions

- How does the search start? The two pieces give the first guess, and a few steps of Newton's
  method with numerical derivatives should do the rest.
- The Moon's distance varies by 50,000 kilometers. The original's transfer orbit takes the real
  orbit of the target into account. Ours must too.
