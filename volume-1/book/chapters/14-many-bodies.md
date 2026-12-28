# Chapter 14 · Many Bodies

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 5 and 11. *Orbiter:* `Src/Orbiter/Psys.cpp` (`ScanGFieldSources`, `Gacc`, `GaccRel`).
> *Programs:* `ch14_lagrange`.

Every body in the universe pulls on your ship. How many of them do you have to ask? In a low
orbit around the Earth, the Moon is ten million times weaker than the Earth, and Neptune is
hopeless. Near the Moon it is different. And there are five places where the pulls of two
bodies and the rotation of the whole system cancel, and a ship can park between worlds.

**In this chapter you will learn:**

- how the original keeps a short list of bodies that matter
- what a sphere of influence is, and what it is not
- why three bodies are harder than two, and what one can still say
- the five points of Lagrange and which of them hold a ship
- why the reference body of an instrument changes in flight

## Who matters?

The acceleration of a ship is a sum over all bodies,

$$
\mathbf{a} = \sum_k \frac{\mu_k}{\lvert \mathbf{r}_k - \mathbf{r} \rvert^3}\thinspace (\mathbf{r}_k - \mathbf{r}).
$$

Orbiter keeps a list for every ship. A body whose share is less than a millionth of the total is
dropped, and one more candidate is tested from time to time. It costs a list per ship and saves
nearly all of the work.

## Spheres of influence

Close to the Moon it is better to describe the path as an orbit around the Moon that the Earth
disturbs. Laplace asked where the two descriptions are equally good, and found

$$
r_\text{SOI} \approx a\left(\frac{m}{M}\right)^{2/5}.
$$

![Radii of the bodies (gray) and of their spheres of influence (blue). The scale is logarithmic.](../images/ch14-influence.svg)

The sphere of influence is a way of *describing*, not a wall. Orbiter never switches gravity on
or off there, unlike some games.

## Three bodies

![The Earth and the Moon in a frame that turns with them. The lines are walls that a ship with a given energy cannot cross.](../images/ch14-lagrange.svg)

In the turning frame one quantity still never changes, Jacobi's constant. Its contour lines are
the walls of the figure. At L4 and L5 a ship stays, held by the Coriolis force, although they
are *hills* of the potential. At the other three it needs a little fuel.

## In Orbiter

`GaccRel` computes gravity relative to a body, as a disturbance, by subtracting nearly equal
numbers. The chapter shows how to rewrite it so that no digits are lost.

## At work

`ch14_lagrange` puts five ships at the five points and lets them go for a year.

## Open questions

- With an ECS the list of sources could be a component of the ship or a relation between
  entities. The first is simpler and probably faster. Measure.
