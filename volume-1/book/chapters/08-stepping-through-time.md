# Chapter 8 · Stepping Through Time

Kepler's solution is perfect, and it needs a perfect world: two round bodies and nothing else. As
soon as an engine fires, the air drags or a third body pulls, there is no ellipse any more, and
nobody knows a formula for what comes instead. Only the honest way remains, the one of Chapter 1:
ask for the forces, move a small step, and ask again.

That program took steps of one second and was right to a few kilometers. How do we get better? The
obvious answer is smaller steps, ten times as many for a tenth of the error. In this chapter you
will see a way to get a *million* times better without any more work. It is one of the best bargains
in mathematics, and every simulator lives on it.

**In this chapter you will learn:**

- why Euler's method spirals outward
- what the order of a method is, and how to measure it
- how the methods of Runge and Kutta look ahead before they step
- how to write seven methods as one loop and seven tables
- why there is a best step, and why smaller ones are worse

## Euler's mistake

What do we know at the beginning of a step? The position and the velocity, and by asking the planet,
the acceleration. Together these are the *rate* at which the state changes at this moment. The
simplest thing to do is to assume that the rate stays the same during the whole step:

$$
\mathbf{r} \leftarrow \mathbf{r} + \mathbf{v}\thinspace \Delta t, \qquad
\mathbf{v} \leftarrow \mathbf{v} + \mathbf{a}\thinspace \Delta t.
$$

This is **Euler's method**. It goes along the tangent. The real path curves away toward the planet,
so the ship always lands outside:

![Two revolutions with 60 steps each. Euler's method follows the tangent and always ends up outside.](../images/ch08-spiral.svg)

How large is the mistake? In a short time the real ship falls by $\frac12 a\thinspace \Delta t^2$ below its
tangent (that was Chapter 1). Euler forgets this. So the error of one step is proportional to
$\Delta t^2$. Halve the step, and it is four times smaller, but now you need two steps for the same
way. The error at the end of the flight is therefore only halved:

$$
\text{error} \propto \Delta t^1.
$$

The exponent is the **order** of the method. Euler's has order 1, and that means: ten times as exact
is ten times as much work. With steps of one second, a low orbit is wrong by 459 kilometers after
one revolution. To get below one meter would take steps of two microseconds.

## Look before you step

The mistake is to use the rate at the *beginning* for the whole step. The mean of the rates during
the step would be right, and a good estimate of a mean is the value in the *middle*. So make a trial
step to the middle, with Euler's method, look around there, go back, and use what you have seen for
the whole step:

$$
\mathbf{y}_{n+1} = \mathbf{y}_n + \Delta t \cdot \mathbf{f}\left(\mathbf{y}_n + \tfrac12 \Delta t\thinspace \mathbf{f}(\mathbf{y}_n)\right).
$$

Here $\mathbf{y}$ is the whole state, position and velocity, and $\mathbf{f}(\mathbf{y})$ its rate.
This is the **midpoint rule**. The trial step is as crude as Euler's, but it is used only for
looking.

![One long step of three methods, more than fifty degrees of an orbit. Red dots are the places where gravity is asked, the gray dot is the truth, and the blue one the result.](../images/ch08-looks.svg)

It costs two looks instead of one, and it has order 2: the error of one step is proportional to
$\Delta t^3$, that of a flight to $\Delta t^2$. Ten times as many steps, and the error is a hundred
times smaller.

If two looks are good, more are better. Around 1900 Carl Runge and Wilhelm Kutta looked for the best
way to combine several of them. The most famous result looks four times:

$$
\mathbf{y}_{n+1} = \mathbf{y}_n + \frac{\Delta t}{6}\left(\mathbf{k}_1 + 2\mathbf{k}_2 + 2\mathbf{k}_3 + \mathbf{k}_4\right).
$$

$\mathbf{k}_1$ is the rate at the start. $\mathbf{k}_2$ is that in the middle, after a trial step
with $\mathbf{k}_1$. $\mathbf{k}_3$ is again in the middle, but this time the trial step uses
$\mathbf{k}_2$, which is better. With $\mathbf{k}_3$ it goes to the end, and there it finds
$\mathbf{k}_4$. The mean counts the middle four times and the ends once. (You may know these
weights, 1 : 4 : 1. They are Simpson's rule for the area under a curve.) This method has order 4.
Halve the step, and the error is sixteen times smaller.

## What it buys

Theory promises, so let us measure. After one revolution of a circular orbit, a ship must be exactly
where it started. How far away is it?

```rust
/// How far from its start a ship is after one revolution in so many steps, in meters.
/// Kepler's answer is 0.
fn error(orbit: &Orbit, method: Method, steps: u32) -> f64 {
    let period = orbit.period().expect("a closed orbit");
    let step = period / f64::from(steps);
    let gravity = falling(|_, position| pull(-position, orbit.mu));
    let start = orbit.state_at(0.0);
    let end = (0..steps).fold(start, |state, _| method.step(state, step, &gravity));
    end.position.distance(start.position)
}
```

```text
One revolution at 400 km: where the ship is afterward
   step        Euler       Rk2       Rk4       Rk5       Rk6       Rk7       Rk8
     1 s      459 km    31.9 m    1.8 µm    < 1 µm    < 1 µm    < 1 µm    < 1 µm
    10 s     4178 km    3.2 km   17.2 mm   18.6 µm    < 1 µm    < 1 µm    < 1 µm
    30 s    10277 km   29.8 km     1.6 m    3.4 mm  341.9 µm    < 1 µm    < 1 µm
    60 s    16017 km    122 km    29.5 m   41.1 mm   22.5 mm   40.1 µm    1.2 µm
   121 s    22517 km    496 km   602.9 m     5.0 m     1.5 m    5.1 mm  416.4 µm
   241 s    29697 km   1884 km   13.8 km   663.5 m   113.8 m  626.5 mm  133.3 mm
```

Read it line by line. With steps of ten seconds, Euler's ship is on another continent and the
midpoint rule misses by three kilometers. RK4 is right to two *centimeters*, with only twice the
work of the midpoint rule. At one minute per step, RK8 is right to a thousandth of a millimeter. In
that step the ship has flown 460 kilometers.

Then look at the first line. RK5 to RK8 do not get better any more. We will come back to it.

The order can be measured. Halve the steps, compare the errors, and take the logarithm to the base
2:

```rust
/// The order of a method, measured: how the error changes when the steps are halved.
fn measured_order(orbit: &Orbit, method: Method, steps: u32) -> f64 {
    (error(orbit, method, steps) / error(orbit, method, 2 * steps)).log2()
}
```

```text
method   looks per step   measured order   looks for an error below 1 m
Euler                 1             1.00           more than 10 million
Rk2                   2             2.00                          64988
Rk4                   4             4.09                            832
Rk5                   6             4.92                            366
Rk6                   8             6.04                            400
Rk7                  11             6.99                            242
Rk8                  13             8.19                            260
```

All methods keep their promise. (The numbers are not exact integers, because the error also contains
terms of higher order, which have not quite disappeared.) The last column is what we actually pay
for, since asking for the forces is the expensive part of a simulation. For an error of less than a
meter the midpoint rule needs 65,000 looks and RK4 needs 832. The methods of high order need 250.
Beyond order 5 the gain gets small, since every order costs more looks than the one before: RK8 has 13.

![The error after one revolution. The slope of each line is the order of the method. At the bottom, rounding takes over.](../images/ch08-order.svg)

## Too small a step

In the figure the lines go down, reach a floor, and rise again. Below about $10^{-13}$ nothing gets
better.

Every step adds a small number to a large one, and the sum is rounded. A position of 6771 kilometers
has a grain of a nanometer as an `f64`. After a hundred thousand steps the roundings have pushed the
ship around a little, and a small push in the direction of flight changes the period, which
displaces the ship more and more. So there are two errors. The method's shrinks with $\Delta t^p$,
and that of rounding grows when there are more steps. Somewhere they are equal, and there the step
is best. For RK4 in a low orbit that is about two tenths of a second (Exercise 3).

For us this is good news. The floor lies at a micrometer. The unknowns of the real world, the air at
400 kilometers for example, move a ship by kilometers per day. The simulation has six powers of ten
of reserve.

## In Orbiter

`BodyIntegrator.cpp` contains Orbiter's methods. RK2 and RK4 are written out by hand. RK5 to RK8 are
one function, `RKdrv_LinAng`, and tables of numbers, which are the results of long calculations by
several mathematicians. The function does not know which method it is.

The ending `_LinAng` stands for "linear and angular": a step moves the position and the velocity,
and with them the attitude and the rotation. They have to go together, because the push of an engine
depends on where the nose points. We begin with position and velocity. Volume 2 adds the rest.

During a step the planets move too. `GetIntermediateMoments` gets the time of every look as a
fraction of the step and asks for the positions of the planets at that moment. If it did not, a
method of order 8 would become one of order 1 near a moving planet. One wrong look is enough.

The loop allocates its memory in `static` variables. This is fast, and it means that no two ships
can ever be moved at the same time by two threads.

## In Rust

What is needed to step through time? Something that can be moved with a constant rate. That is a
trait with one method:

```rust
/// Something that moves, and how it does so.
pub trait Motion: Copy {
    /// The change per second.
    type Rate: Copy;

    /// The state after `time` seconds with a constant rate.
    fn moved(self, rate: Self::Rate, time: f64) -> Self;
}

/// The change of a [`StateVector`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rate {
    /// The change of the position, in m/s.
    pub velocity: DVec3,
    /// The change of the velocity, in m/s².
    pub acceleration: DVec3,
}

impl Motion for StateVector {
    type Rate = Rate;

    fn moved(self, rate: Rate, time: f64) -> Self {
        Self {
            position: self.position + rate.velocity * time,
            velocity: self.velocity + rate.acceleration * time,
        }
    }
}
```

Everything else follows from it. The integrators will never look inside a state. In Volume 2 a state
with an attitude will implement `Motion`, and all methods will work for it at once.

A Runge–Kutta method is a table: when to look, how to get there from the earlier looks, and how much
every look counts. It becomes a generic `struct`:

```rust
/// A Runge–Kutta method as a table of numbers. The compiler checks its size.
struct Tableau<const STAGES: usize> {
    /// When to look, as fractions of the step.
    nodes: [f64; STAGES],
    /// How to get there: a row of weights for the rates that were seen before.
    coupling: [[f64; STAGES]; STAGES],
    /// What each look counts in the end.
    weights: [f64; STAGES],
}

impl<const STAGES: usize> Tableau<STAGES> {
    fn step<S: Motion>(
        &self,
        start: S,
        step: f64,
        rate: impl Fn(f64, S) -> S::Rate,
    ) -> S {
        let combine = |weights: &[f64], rates: &[S::Rate]| {
            weights
                .iter()
                .zip(rates)
                .fold(start, |state, (weight, &rate)| {
                    state.moved(rate, weight * step)
                })
        };
        let mut rates = [rate(0.0, start); STAGES];
        for stage in 1..STAGES {
            let look = combine(&self.coupling[stage], &rates[..stage]);
            rates[stage] = rate(self.nodes[stage] * step, look);
        }
        combine(&self.weights, &rates)
    }
}
```

`STAGES` is a number and a part of the type. The array of rates has exactly the right size, lives on
the stack, and needs no `static` buffer. If somebody forgets a number in a table, the program does
not compile. The small tables look like this:

```rust
const EULER: Tableau<1> = Tableau {
    nodes: [0.0],
    coupling: [[0.0]],
    weights: [1.0],
};

const RK2: Tableau<2> = Tableau {
    nodes: [0.0, 1.0 / 2.0],
    coupling: [[0.0; 2], [1.0 / 2.0, 0.0]],
    weights: [0.0, 1.0],
};

const RK4: Tableau<4> = Tableau {
    nodes: [0.0, 1.0 / 2.0, 1.0 / 2.0, 1.0],
    coupling: [
        [0.0; 4],
        [1.0 / 2.0, 0.0, 0.0, 0.0],
        [0.0, 1.0 / 2.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ],
    weights: [1.0 / 6.0, 1.0 / 3.0, 1.0 / 3.0, 1.0 / 6.0],
};
```

Read RK4 from the top. The second look is halfway and uses the first one. The third one is halfway
and uses the second. The last is at the end and uses the third. The larger tables have less obvious
numbers. Those of RK5 are fractions such as 19,372/6561, and nobody should type them by hand: ours
were converted from the original's source by a program.

The rate is a function of time and state. For a ship that only falls, there is a helper:

```rust
/// The rate of a ship in a field of acceleration, which may change with time.
pub fn falling(
    acceleration: impl Fn(f64, DVec3) -> DVec3,
) -> impl Fn(f64, StateVector) -> Rate {
    move |time, state| Rate {
        velocity: state.velocity,
        acceleration: acceleration(time, state.position),
    }
}
```

And for somebody who wants to choose a method while the program runs, there is an `enum`:

```rust
/// The integrators of the original, by the names in its settings, and Euler's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "the name is the method and its order")]
pub enum Method {
    Euler,
    Rk2,
    Rk4,
    Rk5,
    Rk6,
    Rk7,
    Rk8,
    Sy2,
    Sy4,
    Sy6,
    Sy8,
}

impl Method {
    /// Moves a state on by `step` seconds.
    ///
    /// `rate` says how a state changes, at a time in seconds since the start of the step.
    pub fn step<S: Kicked>(
        self,
        state: S,
        step: f64,
        rate: impl Fn(f64, S) -> S::Rate,
    ) -> S {
        match self {
            Self::Euler => EULER.step(state, step, rate),
            Self::Rk2 => RK2.step(state, step, rate),
            Self::Rk4 => RK4.step(state, step, rate),
            Self::Rk5 => RK5.step(state, step, rate),
            Self::Rk6 => RK6.step(state, step, rate),
            Self::Rk7 => RK7.step(state, step, rate),
            Self::Rk8 => RK8.step(state, step, rate),
            Self::Sy2 => SY2.step(state, step, rate),
            Self::Sy4 => SY4.step(state, step, rate),
            Self::Sy6 => SY6.step(state, step, rate),
            Self::Sy8 => SY8.step(state, step, rate),
        }
    }

    /// How often a step asks for the rate.
    pub fn looks(self) -> u32 {
        match self {
            Self::Euler | Self::Sy2 => 1,
            Self::Rk2 => 2,
            Self::Sy4 => 3,
            Self::Rk4 => 4,
            Self::Rk5 => 6,
            Self::Sy6 => 7,
            Self::Rk6 => 8,
            Self::Rk7 => 11,
            Self::Rk8 => 13,
            Self::Sy8 => 15,
        }
    }
}
```

The `match` in `step` looks repetitive, but it has a purpose. Every arm is a different type, and the
compiler can optimize each of them for its number of stages. The four methods whose names begin with
`Sy` belong to the next chapter.

## At work

```sh
cargo run -p volume-1 --example ch08_order
```

At the end the program does what all this is made for. An engine pushes a ship in the direction of
flight, for ten minutes:

```rust
/// A ship with an engine that pushes forward: no formula knows its path.
fn with_an_engine(start: StateVector, mu: f64, thrust: f64) {
    let powered = |_: f64, state: StateVector| {
        let mut rate = falling(|_, position| pull(-position, mu))(0.0, state);
        rate.acceleration += state.velocity.normalize() * thrust;
        rate
    };
```

```text
Ten minutes with an engine that gives 2 m/s²
  Rk2  with 60 steps:   115.0 m from the best answer
  Rk4  with 60 steps:    1.2 mm from the best answer
  Rk8  with  6 steps:    2.5 µm from the best answer
  the ship is +1030 m/s faster, not +1200
```

There is no formula for this path. We compare with RK8 in 600 steps, because the measurements above
say how well it can be trusted. The last line would have been hard to guess: the engine gives 1200
meters per second, and the ship becomes only 1030 faster. The rest went into altitude.

## How we know

- **Golden vectors.** The original's ten methods moved a ship around the Earth, with 100 steps of a
  minute each. After 1, 10 and 100 steps our positions and velocities agree with theirs up to
  rounding.
- **The order.** A test measures the order of every method, as above. A wrong number in a table of
  RK8 would hardly be visible in a flight. In its order it is: it falls to 1 or 2.
- **The tables themselves.** The weights of a method must add up to 1, and every row to its node.
  This is easy to check, and it finds most typing mistakes.

## What it leaves out

- **Steps that adapt themselves.** Many programs estimate the error of every step and choose the
  next one accordingly. RK5 even comes from a famous pair of methods by John Dormand and Peter
  Prince that was made for exactly this. Orbiter doesn't do it, because its step is given by the
  picture on the screen. It chooses the method instead, as the next chapter will show. Exercise 5
  shows how an estimate works.
- **Forces that jump.** All methods assume that the rate changes smoothly. If an engine is switched
  on in the middle of a step, or a leg touches the ground, the order is lost for this step. The
  original and we switch engines only between steps.
- **What happens after a long time.** One revolution is a short flight. After a thousand of them, a
  small error per revolution has become a large one, and then it matters not only how large it is,
  but which *kind* it is.

## Summary

- Without a formula, a flight is computed in steps: ask for the rate, move, ask again.
- Euler's method uses the rate at the beginning. The methods of Runge and Kutta make trial steps,
  look around, and use a mean.
- A method has order $p$ if half the step gives an error that is $2^p$ times smaller. High order
  buys enormous exactness for little work, as long as forces are smooth.
- A Runge–Kutta method is a table of numbers, and in Rust the size of the table is part of its type.
- Too small steps are worse than small ones, because every step rounds.

## Exercises

1. The table says that RK4 with steps of 10 seconds is wrong by 17.2 millimeters. What do you expect
   for 30 seconds? For 60? Compare. *Hint:* order 4.
2. Heun's method takes the rate at the beginning, makes a full Euler step, takes the rate there, and
   uses the mean of the two. Write it for every `Motion`, and measure its order. *Hint:* you can use
   `moved` twice, each time with half of the step.
3. Find the best step for RK4 in a low orbit. *Hint:* `error` with 1000 to a million steps.
4. A cup of tea is 70 degrees warmer than the room, and loses its warmth at a rate of $-T/\tau$ with
   $\tau$ = 10 minutes. Implement `Motion` for it. How warm is it after ten minutes, with one, two,
   four and eight steps of Heun's method? *Hint:* the exact answer is $70/e$. `Rate` is an `f64`.
5. How can a program know its error if it doesn't know the truth? Make one step of RK4, and then the
   same way in two halves. Their difference is almost the error. Why must it be multiplied by 16/15?
   *Hint:* let the error of the whole step be $E$. How large is that of the two halves together, for
   a method of order 4 (error per step $\propto \Delta t^5$)?
