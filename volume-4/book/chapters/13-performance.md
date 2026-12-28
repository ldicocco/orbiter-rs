# Chapter 13 · Performance

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* the whole program. *Orbiter:* `Src/Orbiter/Rigidbody.cpp`,
> `Src/Orbiter/PinesGrav.cpp`, the `Framerate` plugin. *Programs:* `ch13_many_ships`.

A screen shows 60 pictures in a second, or 120. In between there is time for everything: planets,
forces, ships, instruments, terrain, sound. If it is not enough, the picture stutters, and nobody
cares how exact the orbits are.

Most programmers have an idea of what is slow in their program. Most of these ideas are wrong. So
this chapter begins with a clock, not with an optimization.

**In this chapter you will learn:**

- what a frame may cost, and how to divide it
- how to read a profile, and how to lie with one
- where a space simulator does its work
- when parallel code is worth its trouble

## A budget

![A budget for one frame at 120 frames per second. It is a goal that we set ourselves, not a measurement.](../images/ch13-budget.svg)

A budget turns "fast" into a number that a test can check. Think in milliseconds, not in frames
per second: going from 60 to 55 frames costs 1.5 milliseconds, and from 200 to 195 only 0.13.
And look at the worst frames, not at the average. A hundred frames of 5 milliseconds and one of
100 have a wonderful average and a visible jerk.

## Two processors

The CPU prepares a frame, the GPU draws it, and both work at the same time on different frames.
The slower one decides. The first question is therefore always which of the two it is. The
simple test: make the window small. If the program gets faster, it was the GPU.

## Where the time goes

`Tracy` is a profiler that shows every system in every frame on a time line. Bevy can send it
its data, and the original does it too since its recent versions: `Orbiter.cpp` marks its
frames. So we can compare the two programs with the same tool, on the same scenario.

For the physics, one number explains most of the work: how often are the forces computed?

![Evaluations of all forces in one frame, for different methods of integration. The original goes to higher orders when the time warp grows.](../images/ch13-forces.svg)

With $N$ ships, $s$ stages of the method, $k$ substeps and $b$ bodies that attract, there are

$$
N \cdot s \cdot k \cdot b
$$

evaluations of gravity in a frame. For a hundred ships, 13 stages and 20 bodies that is 26,000.
A point mass costs a few nanoseconds (check, by measuring), so it is nothing. A gravity field
with a hundred degrees costs about $100^2/2$ terms, each time. One ship in a low orbit with the
full field of the Earth can be more expensive than all other ships together.

## What to do

In this order:

1. **Do not do it.** Is the field of degree 100 noticeable at this altitude? A term of degree $n$
   falls with $(R/r)^n$, and far away only the first few matter.
2. **Do it less often.** An MFD with ten pictures per second looks the same as with 120.
3. **Do it elsewhere.** Terrain can load in the background. The picture waits for nothing.
4. **Do it faster.** Data that lies together in memory, no allocation in a step, vector
   instructions.
5. **Do it in parallel.** Ships do not influence each other, only docked ones. But handing a task to
   another core takes microseconds, so a few ships are faster on one.

Rule 5 has a trap. If the order of additions depends on which core is faster, the result changes
in the last digit, and the same flight does not end the same way twice. We parallelize *across*
ships and never *within* a sum.

## In Orbiter

The original computes its physics on one thread. Its tables for the Runge–Kutta methods are the
ones we know from Volume 1, Chapter 8, and its rules for choosing one of them are settings
(Appendix C). They trade time for precision, so a profile tells whether we can afford the better
method earlier.

## At work

`ch13_many_ships` flies 1, 10, 100 and 1000 ships without a window and prints the time per step.
The numbers go into the book with the name of the computer.

## Open questions

- Does the test on the server compare times? Machines there are shared and noisy. Counting
  instructions is more stable than measuring time.
- Bevy draws one frame behind the simulation, to work in parallel. Does a pilot feel it when
  landing?
