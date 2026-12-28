# Integrators That Keep the Energy

Send the Moon around the Earth for a century with the excellent RK4. Every revolution is right to
six digits. But every one is wrong in the *same direction*, and after 1339 of them the Moon is more
than a quarter of an orbit away from where it should be, on an orbit that has shrunk. Now take a
much simpler method, the one that Chapter 1 used by accident. Its steps are worse, and after a
century the Moon's orbit has still the same size.

Being accurate and being faithful are two different things. This chapter is about the second.

**In this chapter you will learn:**

- why some methods keep the energy, and others lose it slowly
- what a symplectic method is, with a picture instead of a definition
- how to build methods of order 4, 6 and 8 from the simplest one
- why such a method loses its magic when the step changes
- how the simulator chooses a method and a number of substeps

## Drift and swing

First the fact. The same orbit, 100 revolutions with 40 steps each, and the energy after every step:

![The error of the energy during 100 revolutions with 40 steps each. The method of order 4 drifts away, the leapfrog swings and returns.](../images/ch09-drift.svg)

RK4 loses a little on every revolution, always the same amount. The other method has order 2 and a
larger error during a revolution. But it *comes back*. After a hundred revolutions, or a million,
the swing is the same.

In Chapter 5 an energy that moves was a sign of a wrong program. What kind of method has an error,
and does not let it grow?

## Kick and drift

The method is called the **leapfrog**. It never changes position and velocity at the same time. It
lets the ship **drift** for half a step, with its velocity, as if there were no gravity. Then it
gives a **kick**: gravity changes the velocity for the whole step, and the position stays. Then the
ship drifts for the other half:

$$
\mathbf{r} \leftarrow \mathbf{r} + \mathbf{v}\,\tfrac{\Delta t}{2}, \qquad
\mathbf{v} \leftarrow \mathbf{v} + \mathbf{a}(\mathbf{r})\,\Delta t, \qquad
\mathbf{r} \leftarrow \mathbf{r} + \mathbf{v}\,\tfrac{\Delta t}{2}.
$$

One look at gravity per step, as cheap as Euler, and order 2.

To see why it is faithful, we need a different kind of picture. Take something simpler than an
orbit, a pendulum. Its state is two numbers, the position and the velocity, so it is a *point in a
plane*, with the position to the right and the velocity upward. This plane is called **phase
space**. As the pendulum swings, the point runs around in a circle.

Now take not one pendulum, but many with slightly different starts, a whole patch of points, and see
what a step does to the patch. A kick changes the velocity by an amount that depends on the position
only. Every vertical line of the patch moves up or down as a whole. That is a **shear**, like
pushing a stack of cards sideways: the shape changes, and the *area* does not. A drift is a shear in
the other direction.

![A patch of states after a kick and a drift. Both are shears, and the area stays the same. Euler's step changes both numbers at once, and the patch grows.](../images/ch09-shears.svg)

So the leapfrog keeps all areas in phase space, however long its steps are. Euler's method uses the
old position *and* the old velocity at once. It turns the patch and stretches it. Its area grows in
every step.

![The same patch of pendulums, drawn after every five steps. With Euler's method it grows and spirals outward. With the leapfrog it is deformed, and its area stays the same.](../images/ch09-patches.svg)

And that is the point. **A method that keeps areas cannot spiral.** If all orbits moved outward, a
patch that fills the inside of an orbit would have to grow, and it can't. If they moved inward, it
would have to shrink. Methods with this property are called **symplectic**, from a Greek word for
"woven together", because position and velocity are.

Real nature has this property too. A theorem of Joseph Liouville says that the exact motion under
gravity keeps areas in phase space. The leapfrog respects a law of mechanics that Runge and Kutta do
not know.

There is an even stronger statement. A symplectic method does not follow the right orbit
approximately. It follows a slightly *wrong* orbit exactly (or so nearly that nobody has to care):
that of a universe whose energy formula differs a little from ours, by terms with $\Delta t^2$. That
other energy is what stays constant. Ours swings around it.

### The accident of Chapter 1

The loop of Chapter 1 first changed the velocity and then moved with the new one. That is a kick and
a drift, two shears, and so it is symplectic. Its order is only 1. But it is a leapfrog that has
slipped by half a step, and all it does wrong is to call the velocities by the wrong time (Exercise
2). With the two lines exchanged it is Euler's method. Such a great difference, from the order of
two lines!

## Higher orders

Can we have both, faithfulness and a high order? The error of one leapfrog step has the form
$c\,\Delta t^3$, plus terms with higher odd powers. Now make three steps, the first with
$w_1\Delta t$, the second with $w_0\Delta t$, the third again with $w_1\Delta t$. Together they
should be one step, and their errors should cancel:

$$
2w_1 + w_0 = 1, \qquad 2w_1^3 + w_0^3 = 0.
$$

The second equation says that $w_0 = -\sqrt[3]{2}\;w_1$. One of the steps goes *backward*! Put it
into the first one:

$$
w_1 = \frac{1}{2 - \sqrt[3]{2}} \approx 1.351, \qquad w_0 \approx -1.702.
$$

So go forward by more than a whole step, back by almost two, and forward again. It looks absurd, and
it has order 4. A chain of symplectic steps is again symplectic. Several people discovered this
around 1990. One of them, Haruo Yoshida, also found chains of 7 and 15 leapfrogs with the orders 6
and 8, whose weights have to be computed numerically. These are `SY4`, `SY6` and `SY8` in Orbiter.

## A century of the Moon

Here are six methods with the Moon's orbit, as it would be without the Sun. All get the same amount
of work, 390 looks at gravity per revolution:

```text
{{#include ../../code/output/ch09_century.txt:1:8}}
```

Look at the energy first. After one revolution RK4 is a little better than SY4. After a century it
is worse by a factor of 600. The errors of the symplectic methods are *the same* after 1 and after
1339 revolutions, to two digits. Those of the others have grown by a factor between 400 and 1300.

Now the last column, and it is a warning. Although the energy is right, the leapfrog's Moon is 45
degrees behind. Since its orbit is slightly wrong, its period is slightly wrong too, and over a
century that adds up. A symplectic method keeps the shape and the size of an orbit. It doesn't keep
the time. For the time, order is what counts, and here RK8 is the best of all.

So which is the best method? For the question "Will the solar system stay together for a billion
years?" only a symplectic one will do, because a drift of the energy would tear it apart in the
computer. For the question "Where is my ship in an hour?" take the one with the smallest error, RK8,
and do not worry about a drift that is in the tenth digit.

## In Orbiter

Orbiter has to answer the second question, for steps that are sometimes 0.01 seconds and sometimes
half an hour. In every step, `RigidBody::SetPropagator` in `Rigidbody.cpp` looks at two things: the
length of the step, and the angle by which the ship turns during it. Then it goes through a list of
four stages. The defaults are:

| method | for steps up to | and turns up to | substeps aim at |
|---|---:|---:|---:|
| RK2 | 0.5 s | 1° | 0.1 s, 0.2° |
| RK4 | 10 s | 4° | 2 s, 2° |
| RK6 | 100 s | 10° | 20 s, 5° |
| RK8 | any | any | 200 s, 20° |

It takes the first stage that covers both, and divides the step into so many parts that each is
about as long as the last column says, but never more than ten. That is the last line of defense of
the frame rate. In our program it is a table and a function:

```rust
{{#include ../../../crates/orbiter-core/src/integrators.rs:choose}}
```

At 60 pictures per second this means:

```text
{{#include ../../code/output/ch09_century.txt:17:24}}
```

At normal speed the ship is moved by the humble midpoint rule, once per picture. That is enough,
because a step of a sixtieth of a second is tiny. At the highest warp a step is 28 minutes, and RK8
with nine substeps takes over.

Why not the symplectic methods? A player can choose them in the settings. But their magic has a
condition that is easy to overlook, and Orbiter does not meet it:

```text
{{#include ../../code/output/ch09_century.txt:10:15}}
```

Both columns are leapfrogs, with the same number of steps. In the first one all steps are equal, and
nothing grows. In the second the step follows the distance, long steps far away and short ones near
the planet, which seems reasonable. The energy now drifts, by ten times as much in ten times as many
revolutions. A step whose length depends on the *position* is not a shear any more. And in a
simulator, the length of a step depends on how fast the computer has drawn the last picture.

## In Rust

A state that can be split has two more methods than one that can be moved:

```rust
{{#include ../../../crates/orbiter-core/src/integrators.rs:symplectic}}
```

`Kicked: Motion` says that everything that can be kicked can also be moved, so that all methods work
for it. The chain joins neighboring drifts: between two kicks there is the second half of one
leapfrog and the first half of the next, and both are a drift. That saves some work.

The chains themselves are lists of numbers again. Since they are the same forward and backward and
add up to 1, half of the list is enough, and the compiler computes the rest:

```rust
{{#include ../../../crates/orbiter-core/src/integrators.rs:chains}}
```

`const fn` runs while the program is being compiled. In such a function neither iterators nor `for`
loops are allowed so far, which is why there is a `while` with a counter.

## At work

```sh
cargo run -p volume-1 --example ch09_century
```

```rust
{{#include ../../code/examples/ch09_century.rs:fly}}
```

The function is generous in one respect: it lets every method use the same number of looks, not of
steps. Otherwise SY8, with its fifteen looks per step, would win every comparison and cost fifteen
times as much.

## How we know

- **Golden vectors.** All four `SY` methods agree with the original's up to rounding, for 1, 10 and
  100 steps.
- **The choice.** The original's `SetPropagator` was asked in 72 cases: for steps from a hundredth
  of a second to almost three hours, and for ships that turn slowly and quickly. Our `Plan::choose`
  gives the same method and the same number of substeps every time.
- **The invariant.** That the error of the energy is the same after 1339 revolutions as after one is
  a test in itself. A wrong weight in the chain of SY8 would not change the areas, but the order,
  and Chapter 8's test measures it.

## What it leaves out

- **Chaos.** We kept the Moon away from the Sun, because then we have Kepler's answer to compare
  with. With three bodies, small differences may grow faster and faster, and no method can help
  (Chapter 14).
- **Steps larger than an orbit.** At a warp of 100,000 a low orbit gets thirty substeps per
  revolution, which RK8 can take. With a body that orbits faster, or on a slower computer, there are
  not enough. Then Orbiter gives up on integrating the orbit and uses Kepler's solution, with the
  small pulls as corrections. That is Encke's method, and it waits in Chapter 18.
- **Rotation.** Beside its symplectic code for the attitude, the original has the comment "the
  propagation of angular state is guesswork". Volume 2, Chapter 2 is about that.

## Summary

- The energy error of Runge–Kutta methods drifts. That of symplectic methods swings and returns.
- A drift changes only the position, a kick only the velocity. Both are shears of phase space, and
  shears keep areas. A method that keeps areas cannot spiral.
- Three leapfrogs, the middle one backward, make a method of order 4. Longer chains give 6 and 8.
- Symplectic methods keep the size of an orbit and not the time. And they need steps of equal
  length.
- Orbiter's steps vary, and so it uses RK2, RK4, RK6 and RK8, depending on the step, with at most
  ten substeps.

## Exercises

1. A small swing of a pendulum obeys $\dot x = v$ and $\dot v = -x$. Write a kick, a drift, and one
   step of Euler's method as 2×2 matrices. What are their determinants? How much does the area grow
   in one turn, with 60 steps of Euler's method? *Hint:* the determinant is the factor by which a
   matrix changes areas (Appendix D).
2. Show that Chapter 1's loop produces the same positions as the leapfrog, if the leapfrog starts
   with a different velocity. *Hint:* write three steps of both in a row, and join neighboring half
   drifts.
3. Real motion can run backward. Fly 1000 steps forward and then 1000 steps with $-\Delta t$. Which
   methods return to the start? *Hint:* read a leapfrog step from right to left.
4. How far is a ship at 400 kilometers from its right place after one revolution, at the warps 100,
   1000, 10,000 and 100,000? *Hint:* `Plan::choose`, and Kepler's answer for the time after the last
   step.
5. Find $w_1$ and $w_0$ with a calculator, and check both equations. Why can a method of order 4 not
   be built from three leapfrogs that all go forward? *Hint:* the sum of the cubes of positive
   numbers.
