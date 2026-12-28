# Chapter 10 · Touching Down

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 8, and Volume 2, Chapters 1 and 3. *Orbiter:* `Src/Orbiter/Vessel.cpp`
> (`AddSurfaceForces`), `Doc/Orbiter Technical Reference/dynsurf.tex`. *Programs:* `ch10_gear`.

A ship of twenty tonnes that stands on a runway pushes with 200 kilonewtons, and the runway
pushes back with exactly the same force. How does it know how much? It does not. It gives way,
by a fraction of a millimeter, until the forces agree.

A simulator does the same thing with more generous numbers. The wheels sink a few centimeters
into a ground made of springs, and everything else follows: standing, rolling, bouncing,
tipping over.

**In this chapter you will learn:**

- how springs and dampers become a landing gear
- why a stiff spring needs short steps
- how friction works when a ship slides, and why it is hard when it stands
- what "landed" means, and how a ship gets out of this state
- how the first contact is found between two steps

## Springs

![The forces on a rolling ship. Each contact point has a normal force, which depends on how deep the point is in the ground, and a friction force against the motion.](../images/ch10-gear.svg)

For each point with the depth $x$ below the ground,

$$
N = k x + c\thinspace  \dot x, \qquad N \geq 0.
$$

A ship with the mass $m$ on springs with the total stiffness $k$ swings with
$\omega = \sqrt{k/m}$, and the damping ratio is $\zeta = c/(2\sqrt{km})$. The Delta-glider's
three legs have $10^6$ newtons per meter and $10^5$ newton seconds per meter each. With 20
tonnes this gives $\omega = 12$ per second and $\zeta = 0.61$: one small bounce, and quiet.

![A ship of 20 tonnes touches down with three different speeds. After half a second it rests 6.5 centimeters below the surface.](../images/ch10-bounce.svg)

An explicit method for such a spring is stable only for steps shorter than about $2/\omega$,
and accurate for much shorter ones. This is why ships on the ground cannot be computed with
time warp, and why "landed" must be a state of its own.

## Friction

A sliding wheel is braked with $\mu N$, against its motion. A standing wheel is held with any
force up to $\mu N$. A formula that knows only the first case makes a standing ship tremble,
because the direction of a speed near zero is noise.

![Friction in the original. Below 10 meters per second it becomes weaker, so that nothing trembles.](../images/ch10-friction.svg)

The original reduces friction at low speed with $\sqrt{0.1\thinspace \lvert v \rvert}$ and never lets it
reverse a motion within a step. The price is that a ship on a slope creeps slowly downhill
until it is declared landed.

## Landed

If a ship touches the ground with its engines off and hardly moves for five seconds, the
original stops computing forces and ties it to the planet, with a fixed position and attitude
in the turning frame. The next use of an engine unties it. The change must be exact in both
directions: a ship that is tied and released has to stand as before. For that the original
computes how deep each of three points sinks at rest, from three linear equations: the sum of
the forces and two torques.

## In Orbiter

Vessels call `SetTouchdownPoints` with a list of points, each with a stiffness, a damping and
two friction coefficients, one for rolling and one for sliding. The first three make the plane
on which the ship rests; the others are for the belly and the wing tips. Brakes change the
friction of the points two and three. The code limits the depth to one meter and the turn in
one step to ten degrees, with a comment that calls the first limit a debugging aid. Scenarios
depend on both.

## At work

`ch10_gear` drops ships on flat and sloping ground and prints depth, forces and the moment at
which they are landed. Golden vectors compare each step with the original.

## Open questions

- A smaller step only for the ships that touch the ground, as in Volume 1, Chapter 9: how
  small, and who decides?
- May the port correct the creeping on slopes with a real static friction? As an option,
  probably.
