# Chapter 8 · Stepping Through Time

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 5 and 7. *Orbiter:* `Src/Orbiter/BodyIntegrator.cpp` (`RK2_LinAng` to `RK8_LinAng`).
> *Programs:* `ch08_order`.

Kepler's solution needs exactly two bodies and nothing else. As soon as an engine fires, air
drags or a third body pulls, it is gone, and only the honest way remains: small steps. The
cannon of Chapter 1 took steps of one second and was right to a few kilometers. The question
of this chapter is what you can buy with a better method. The answer is surprising: a better
method is not twice as good, it is a million times as good.

**In this chapter you will learn:**

- what the order of a method means and how to measure it
- why Euler's method spirals outward
- how the methods of Runge and Kutta look ahead
- why there is a best step, and smaller ones are worse
- how the original writes RK5 to RK8 with one function and tables

## Euler's mistake

![Two revolutions with 60 steps each. Euler's method follows the tangent and always ends up outside.](../images/ch08-spiral.svg)

Euler assumes that the velocity at the start holds for the whole step. The error of one step
is proportional to $\Delta t^2$, there are $1/\Delta t$ steps, and the total error is
proportional to $\Delta t$: *order 1*.

## Looking ahead

Take a trial step to the middle, ask for the acceleration there, and use it for the whole
step. That is the midpoint rule, order 2, and Orbiter's `RK2`. The classic method of order 4
asks four times:

$$
\mathbf{y}_{n+1} = \mathbf{y}_n + \frac{\Delta t}{6}\left(\mathbf{k}_1 + 2\mathbf{k}_2 + 2\mathbf{k}_3 + \mathbf{k}_4\right).
$$

![The error after one revolution. The slope of each line is the order of the method. At the lower right, rounding takes over.](../images/ch08-order.svg)

## Tables

A Runge–Kutta method is a table of numbers: where to look ($\alpha$), how to combine what was
seen ($\beta$), and how to weigh the results ($\gamma$). `RKdrv_LinAng` is one loop that works
for every table, and `RK5` to `RK8` are tables. In Rust a table becomes a `const` value of a
generic struct, `Tableau<const STAGES: usize>`, and the compiler checks its size.

## In Orbiter

The integrators move position, velocity, attitude and angular velocity together
(`_LinAng`), because the forces on a ship depend on where its nose points. Inside a step the
planets move, too: `GetIntermediateMoments` takes the fraction of the step and interpolates.

## At work

`ch08_order` measures the order of every method on an orbit with a known answer.

## Open questions

- The rotation part belongs to Volume 2, Chapter 2. The code should be generic over the state
  from the beginning, so that Volume 2 only adds one.
