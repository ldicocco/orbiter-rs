# Chapter 18 · Time Warp and Stable Orbits

A trip to Mars takes seven months, and nobody wants to sit through it. Orbiter can run a hundred
thousand times faster than real time. At 60 frames per second, one step then covers 28 minutes. The
ISS makes a revolution in 92. How can a program go around the Earth in three and a third steps and
arrive at the right place?

The original answers with a trick from the nineteenth century. When we ported it, we found that it
was switched off, together with a comment that it was not stable. This chapter explains the trick,
finds out what was wrong, and repairs it.

**In this chapter you will learn:**

- what goes wrong when steps get longer, and at which length
- the idea of Encke: solve the large part exactly and integrate only the small one
- when a program should switch from one method to the other
- how to find mistakes in a method whose results look nearly right
- how to jump over a year without computing it

## When steps get too long

Chapter 9 gave every step to the method that suits its length. The longest ones go to RK8, in up to
ten parts. At a warp of 100,000 and 60 frames per second, a part covers three percent of the orbit
of the ISS, which RK8 does well. But who says that the computer reaches 60 frames per second? On a
slow one, or in the moment when a new texture is loaded, there may be ten. Then the step is six
times longer, and one part covers 65 degrees of the orbit.

This is what happens to a low orbit during a day, with steps from almost nothing to two revolutions:

![A day in a low orbit, with a Moon and a bulge of the Earth. The error of three methods depends on the length of the steps. The scale on the left is logarithmic, and errors below two millimeters are drawn as two.](../images/ch18-long-steps.svg)

Look at the red curve first. Up to a third of a revolution per step, the integrator is off by a
meter or two, and the teeth of the saw show how the number of parts goes up by one each time. After
that all ten parts are in use. The parts get longer, and the error climbs, by a factor of ten
thousand until one revolution per step. At two revolutions it has reached the size of the orbit
itself. The ship might be anywhere.

The green line is a different idea. If the ship were alone with a round Earth, Chapters 6 and 7
would tell us its place exactly, after a second or after a century. Let us simply use that. The
result is as good or as bad for every length of step. It cannot explode. It is also off by a
thousand kilometers after a day, because the real Earth is not round.

And the blue line? It never gets above two millimeters. This is all rounding, and so the figure does
not show how much below it is.

## The difference is small

Johann Franz Encke computed the paths of comets in the nineteenth century, by hand. The Sun holds a
comet on an ellipse, and Jupiter disturbs it a little. To integrate the whole motion means to
compute, again and again, the large and boring part that is already known. Encke integrated only the
rest.

Write the place of the ship as the place $\mathbf{r}_K$ on a Kepler ellipse, plus a deviation
$\mathbf{d}$:

$$
\mathbf{r} = \mathbf{r}_K + \mathbf{d}.
$$

![Encke's method. The ellipse is solved exactly, and only the small deviation from it is integrated.](../images/ch18-encke.svg)

How does $\mathbf{d}$ change? The ship feels the pull of the planet and everything else, which we
call $\mathbf{a} _\text{rest}$:

$$
\ddot{\mathbf{r}} = -\mu\frac{\mathbf{r}}{r^3} + \mathbf{a}_\text{rest}.
$$

An imaginary ship on the ellipse feels only the planet:

$$
\ddot{\mathbf{r}}_K = -\mu\frac{\mathbf{r}_K}{r_K^3}.
$$

Subtract the second equation from the first:

$$
\ddot{\mathbf{d}} = \mathbf{a}_\text{rest} + \mu\left(\frac{\mathbf{r}_K}{r_K^3} - \frac{\mathbf{r}}{r^3}\right).
$$

There are two reasons for a deviation. The first is that something disturbs the ship. The second is
easy to forget: once the ship *is* beside the ellipse, the planet pulls it differently than on the
ellipse. If it is a bit higher, it is pulled a bit less.

We have seen this difference before. It is the pull at one place minus the pull at another place
nearby, and in Chapter 14 this was called a tide. Sit on the imaginary ship and look around: the
planet stands at $-\mathbf{r}_K$, and the real ship at $\mathbf{d}$. The second term is the tide of
the planet. So we do not need any new formula, and we inherit the careful subtraction of
`Source::tide`, which loses no digits when $\mathbf{d}$ is small:

```rust
/// The flight at the end of the step, by Encke's method.
// DIVERGES: the original's version forgets a term, does not subtract the pull of the
// others at the central body, and loses the last column of its table. See Volume 1,
// Chapter 18.
pub fn around_ellipse(self, field: &Field) -> Self {
    /// Thirty steps per revolution keep the error below a millimeter per day.
    const PARTS_PER_REVOLUTION: f64 = 30.0;
    const MOST_PARTS: f64 = 100.0;

    let mu = field.bodies[self.center].mu;
    let parts = self.part_of_revolution(field.step) * PARTS_PER_REVOLUTION;
    let parts = parts.ceil().clamp(1.0, MOST_PARTS);
    let part = field.step / parts;
    let state = (0..parts as u32).fold(self.state, |state, number| {
        let begin = f64::from(number) * part;
        // A new ellipse for each part, so the deviation begins at zero.
        let ellipse = Orbit::from_state(state, mu);
        let rate = falling(|time, deviation: DVec3| {
            let expected = ellipse.state_at(time).position;
            let place = expected + deviation;
            // The planet, as seen from the place on the ellipse.
            let planet = Source {
                position: -expected,
                mu,
            };
            planet.tide(deviation)
                + field.disturbance(self.center, begin + time, place)
        });
        let deviation = Method::Rk8.step(StateVector::default(), part, rate);
        ellipse.state_at(part) + deviation
    });
    Self { state, ..self }
}
```

At the start of a part, `Orbit::from_state` lays an ellipse through the state of the ship. It is
called the **osculating** ellipse, the kissing one, because it touches the path and has the same
speed there. The deviation begins with zero, and so does its speed. RK8 integrates it. Then the part
ends, the sum of both becomes the new state, and the next part gets a new ellipse. This is known as **rectification**.
It keeps the deviation small, which was the purpose.

In what sense is this better than integrating everything? The deviation is about a thousand times
smaller than the change of the whole path, so the same relative error is a thousand times smaller,
too. And the function is a calm one. RK8 needs 30 parts per revolution to keep the error of a day
below a millimeter, however long the frames are.

The price is the work inside. Kepler's equation has to be solved for each of the 13 stages of RK8.
On the Mac of this book, the longest step costs 117 microseconds instead of 85. That is one third
more, and nobody will notice it.

## In Orbiter

`RigidBody::Update` measures how long the step is, as a part of the orbit. It takes the orbit for a
circle:

```cpp
ostep = cvel.length()*td.SimDT / (Pi2 * cpos.length());
```

If a step covers more than one percent of a revolution, and one body provides more than 95 percent
of the gravity, the original changes from the integrators to a *stabilized* update. Both limits, and
the whole thing, can be changed in the configuration (`StabiliseSLimit`, `StabilisePLimit` and
`StabiliseOrbits`). We keep the decision:

```rust
/// The part of a revolution that the ship covers in a step, if its orbit were a circle.
/// C++: `RigidBody::ostep`.
pub fn part_of_revolution(&self, step: f64) -> f64 {
    self.state.velocity.length() * step / (TAU * self.state.position.length())
}

/// Whether the ship should follow an ellipse during this step: the step is long, nearly
/// all gravity comes from one body, and the ship does not just fall straight down.
pub fn is_long(&self, field: &Field) -> bool {
    const LONGEST_PART: f64 = 0.01;
    const LARGEST_DISTURBANCE: f64 = 0.05;
    // The height of the conic above its focus, which is zero for a straight line.
    let parameter = self.state.angular_momentum().length_squared()
        / field.bodies[self.center].mu;
    parameter > 1e-6 * self.state.position.length()
        && self.part_of_revolution(field.step) > LONGEST_PART
        && field.share(self.center, self.state.position) > 1.0 - LARGEST_DISTURBANCE
}

/// The flight at the end of the step, with a method that suits its length.
/// C++: `RigidBody::Update`.
pub fn after_any(self, field: &Field, long_steps: LongSteps) -> Self {
    if !self.is_long(field) {
        return self.after(field);
    }
    match long_steps {
        LongSteps::Integrate => self.after(field),
        LongSteps::Ellipse => {
            self.along_ellipse(field.bodies[self.center].mu, field.step)
        }
        LongSteps::Encke => self.around_ellipse(field),
    }
}
```

The additional condition is for a ship that falls straight down. Its ellipse is a line, and our
`Orbit` cannot describe a line.

The stabilized update calls a function with the name `Encke`. It contains the ellipse, and a
Runge–Kutta method with the 13 stages of Fehlberg for the deviation. But the function that should
deliver the disturbances begins like this:

```cpp
// Note: Encke's method in the current implementation doesn't seem
// very stable. Therefore we simply disable gravitational perturbations
// altogether to revert to a simple 2-body solution
#define NO_GRAV_PERT
#ifdef NO_GRAV_PERT
	acc.Set (0,0,0);
```

So it integrates zeros. What is left is the green line of the figure: at high warp, the ISS of
Orbiter flies on a perfect ellipse. Its plane does not turn, and the Moon does not pull.

## What was wrong

We could leave it there. But "doesn't seem very stable" is a description of a symptom, and Encke's
method has a good reputation. So let us take the code as it was before somebody switched it off, and
look at what it does. `ch18_encke` contains a copy with three switches:

```rust
/// What has been repaired in the original's version.
#[derive(Clone, Copy, Debug, Default)]
struct Repairs {
    /// Of the others, only the tide counts, not the pull.
    tides: bool,
    /// The last number of every row is used, too.
    table: bool,
    /// The central body pulls differently beside the ellipse than on it.
    term: bool,
}
```

The Earth is round in this experiment, and the disturbances come from the Sun, the Moon and the
planets. The first line of each table is the original's version:

```text
The orbit of the ISS around a round Earth: how wrong is it, in meters?

At a warp of 10000
                              after a step     after a day
as it is                           52.0707     460722.7591
+ tides instead of pulls            0.0221        277.0442
+ the complete table                0.0001          1.8188
+ the forgotten term                0.0000          0.0000
only the ellipse                    0.0138         59.5189

At a warp of 100000
                              after a step     after a day
as it is                         5206.4496     888511.1122
+ tides instead of pulls            1.4071       1937.8851
+ the complete table                0.1910        903.7742
+ the forgotten term                0.0140         42.7615
only the ellipse                    0.8212         60.5195
```

Fifty-two meters wrong after the first step, and hundreds of kilometers after a day. When it was
switched off and only the ellipse remained, the error went down by a factor of nearly eight
thousand. That was a sensible decision. Now to the three mistakes.

**First: pulls instead of tides.** The function for the disturbances adds the pulls of all other
bodies at the place of the ship. But the ellipse is described relative to the Earth, and the Earth
falls toward the Sun as well. Only the difference counts, as we know since Chapter 14. The program
let the Sun pull the ship and not the Earth. The Sun's pull is 6 millimeters per second squared, and
during a step of 167 seconds this would make 82 meters. That we see only 52 is the work of the
second mistake.

**Second: the table.** Here is the loop that computes the place of the ship at stage `k`:

```cpp
for (k = 1; k < 13; k++) {
	kk = k-1;
	for (i = 0; i < neq; i++) {
		temp = 0.0;
		for (j = 0; j < kk; j++) {
			temp += beta[k][j] * f[i][j];
		}
		x[i] = xwrk[i] + dt*temp;
	}
```

Stage 1 needs one number of the table, stage 2 needs two, and stage `k` needs `k` of them. The loop
stops one earlier. It looks like the translation of a program in Fortran, where arrays begin with 1
and a loop includes its last number. There, `KK = K-1` and `DO J = 1, KK` is right. In C++, the last
number of every row is never read.

This mistake is hard to see, because the results are only a little wrong. One experiment makes it
visible. If a ship is pushed by a constant acceleration $a$ for a time $t$, it is $\frac{1}{2}at^2$
ahead of the ellipse. Any Runge–Kutta method does that exactly. We asked the original's own code, in
our oracle (Chapter 4), to push a ship:

```rust
#[test]
fn the_original_moves_a_pushed_ship_backward() {
    let golden = &section("dynamics", "encke_push");
    let [_, push, _] = numbers(&golden["push"]);
    for case in cases(&golden["cases"]) {
        let step = number(&case["simdt"]);
        let [_, faster, _] = numbers(&case["faster"]);
        let [_, away, _] = numbers(&case["away"]);
        assert_close(faster, push * step, 1e-9);
        // It should be 0.5.
        assert_close(away / (push * step * step), -0.306_273_81, 1e-7);
    }
}
```

The velocity is right and the place is not. The factor is not $0.5$ but $-0.306$. *The ship moves
backward.* Exercise 2 finds the number with the table alone.

**Third: the term that is easy to forget.** The original does not have it. The planet pulls at the
ship as if it were still on the ellipse. During one step of three minutes this makes no difference.
In a step of 28 minutes it does.

The last column of the experiment shows that all three matter. Only the first one is terrible. That
is what makes such cases difficult: you repair the terrible mistake, the method is still worse than
the ellipse alone, and you conclude that it is bad. With all three repairs, the first table has
zeros. In the second table a single part covers a third of a revolution, which is too much for RK8,
and our version divides it.

## Engines at high warp

The second mistake is not just history. The disturbances of gravity are switched off, but
`Vessel::GetIntermediateMoments_pert` adds the push of the engines after that, and it goes through
the same table. Whoever lets an engine run at a warp of 10,000 in the original gains the right speed
at a wrong place. With an acceleration of one meter per second squared, a step of 167 seconds should
move the ship by 14 kilometers. It goes 8.5 kilometers in the other direction.

There is a rule among Orbiter's pilots that one does not thrust at high time warp. The rule is good
even without the mistake. A program that is asked 60 times per second when the engine should stop
can only stop it at the end of a frame, and at this warp 167 seconds are one frame.

## Which one do we use?

The port has all three ways:

```rust
/// What happens to a ship when a step covers a large part of its orbit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LongSteps {
    /// Nothing special: the integrators do what they can.
    /// C++: `StabiliseOrbits = FALSE`.
    Integrate,
    /// The ship follows its ellipse, and everything that disturbs it is forgotten. This is
    /// what the original does.
    #[default]
    Ellipse,
    /// The ship follows its ellipse, and the integrators compute how far it gets away from
    /// there.
    Encke,
}
```

`ch18_warp` lets the ISS fly for ten days and compares:

```rust
let fly = |fields: &[Field], method: &dyn Fn(Flight, &Field) -> Flight| {
    let end = fields.iter().fold(start, method);
    end.state.position
};
let truth = fly(fine, &carefully);
println!("{title}: kilometers from the truth after ten days");
println!(
    "   warp  frames/s  revolutions/step   integrated    ellipse       Encke"
);
for ((warp, frames), fields) in WARPS.into_iter().zip(warped) {
    let errors = [LongSteps::Integrate, LongSteps::Ellipse, LongSteps::Encke]
        .map(|mode| {
            let end =
                fly(fields, &|flight, field| flight.after_any(field, mode));
            (end - truth).length() / 1e3
        });
    let [integrated, ellipse, encke] = errors;
    let part = warp / frames / revolution;
    println!(
        "{warp:>7}{frames:>10}{part:>18.3}{integrated:>13.6}{ellipse:>11.3}{encke:>12.6}"
    );
}
```

```text
A round Earth: kilometers from the truth after ten days
   warp  frames/s  revolutions/step   integrated    ellipse       Encke
   1000        60             0.003     0.000005      0.000    0.000005
  10000        60             0.030     0.044836      0.890    0.000000
 100000        60             0.301     0.115783      0.890    0.000000
 100000        10             1.803  1383.695317      0.890    0.000000

The real Earth: kilometers from the truth after ten days
   warp  frames/s  revolutions/step   integrated    ellipse       Encke
   1000        60             0.003     0.000005      0.000    0.000005
  10000        60             0.030     0.045123   5558.679    0.000017
 100000        60             0.301     0.116526   5558.679    0.000018
 100000        10             1.803   361.532384   5558.679    0.000039
```

With a round Earth, the ellipse is good. What remains is the tide of the Moon and the Sun, one
kilometer in ten days. With the real Earth, it is wrong by 5,559 kilometers. We know the reason from
Chapter 15: the plane of the orbit should turn by five degrees per day, and it stands still. After
ten days the station flies over different countries.

Encke's method is off by a few centimeters. The first line is the same for all three, because at a
warp of 1000 the step is shorter than one percent of a revolution, and then everybody uses the
integrator.

Nevertheless `Ellipse` is the default. Our first goal is that a flight in the port is a flight in
the original, and a scenario that was made at high warp should end where it ended. `Encke` is an
option, a resource in the world:

```rust
/// How ships are moved when a step covers a large part of their orbit.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Integration(pub LongSteps);
```

If you want to see your station where it really would be, change it. This is one of the few places
where the port offers more than the original had.

## Jumping

If one can go around half an orbit in one step, why not go around ten thousand? The scenario editor
of the original can set the date. The planets have theories for every date, so for them it is no
work at all. The clock jumps as in Chapter 3. And the ships?

```rust
/// Moves the world to a date, forward or back.
///
/// The bodies are where their theories say. A ship moves along its ellipse, if this
/// ellipse does not touch the ground. If it does, or if the ship has landed, it stays
/// at the same place above the ground.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
pub fn jump_to(world: &mut World, date: f64) {
    jump(world, date, Moves::default());
}

/// The same, with a choice of what happens to the ships that fly.
/// C++: `PlanetarySystem::Timejump`.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
pub fn jump(world: &mut World, date: f64, moves: Moves) {
    note_jump(world, date);
    noises::forget(world);
    let mut clock = world.resource_mut::<Clock>();
    let leap = Leap {
        dates: [clock.date(), date],
        seconds: clock.jump_to(date),
        moves,
    };
    for (body, state) in places_at(world, date) {
        // `insert` also sets the state at the end of the step.
        if let Ok(mut body) = world.get_entity_mut(body) {
            body.insert(state);
        }
    }
    // Ships that belong together stay together.
    let mut leads = world.query_filtered::<Entity, Lead>();
    let leads: Vec<_> = leads.iter(world).collect();
    for lead in leads {
        let company = company_of(world, lead);
        if leap.travel(world, lead).is_none() {
            let everybody = company.iter().flat_map(|ship| with_loads(world, *ship));
            for (ship, _) in everybody.collect::<Vec<_>>() {
                destroy(world, ship);
            }
            continue;
        }
        for ship in company {
            carry(world, ship);
        }
    }
    world.resource_mut::<Collisions>().forget();
    look_around(world);
}
```

First come the bodies, and then the ships. `travel` moves a ship. If its orbit does not touch the
ground, it moves along its ellipse. A ship whose ellipse touches the ground cannot do that, because
it would have crashed long before. It might stand on a runway, or be on its way up. The original's
editor suggests leaving it above the same place of the planet, and we do that. The turn of the
planet between the two dates does it. `Moves` holds these two choices, and in Volume 4 the pilot can
make others.

The rest belongs to later volumes. The first two lines tell the recorder and the listener for sounds
that the world jumps (Volume 4). Ships that are docked to each other travel as one, and so do ships
and their cargo (Volume 2). The last two lines are about the ground and the air: ships that were far
apart before the jump cannot have bumped into each other on the way, and the air around a ship is
another one now (Volume 3).

A jump is not a flight. It forgets all that disturbs, and for a low orbit around the Earth the plane
is wrong by five degrees for every day of the jump. For a ship on its way to Mars, or for planets,
moons and eclipses, it is just what you want.

## At work

```sh
cargo run --release -p volume-1 --example ch18_encke -- data
cargo run --release -p volume-1 --example ch18_warp -- data
```

Both need the original's files for the places of the planets. The first program is worth reading. It
contains the 13 rows of the table and the original's loop, and you can switch each mistake on and
off alone.

## How we know

- **The original's stabilized step.** Our oracle ran the original's code for several orbits and
  steps, and the port follows it to ten digits:

  ```rust
  #[test]
  fn the_ellipse_is_the_originals_stabilized_step() {
      let golden = &section("dynamics", "encke");
      for case in cases(golden) {
          let step = number(&case["simdt"]);
          let mu = number(&case["mu_body"]);
          let mut flight = Flight {
              center: 0,
              state: StateVector {
                  position: numbers(&case["pos0"]).into(),
                  velocity: numbers(&case["vel0"]).into(),
              },
          };
          for golden in cases(&case["states"]) {
              flight = flight.along_ellipse(mu, step);
              assert_near(flight.state.position, numbers(&golden["pos"]), 1e-10);
              assert_near(flight.state.velocity, numbers(&golden["vel"]), 1e-10);
          }
      }
  }
  ```

- **No disturbance, no deviation.** Without other bodies, Encke's method gives the ellipse itself.
- **Long steps and short ones.** This test makes the Moon a thousand times heavier, so that the
  disturbance cannot be overlooked. After a day, steps of 27 minutes agree with steps of ten seconds
  within a tenth of a millimeter, while the ellipse alone is more than ten kilometers away:

  ```rust
  #[test]
  fn long_steps_and_short_ones_agree() {
      // A day, with a Moon that is a thousand times too heavy.
      let fly = |step: f64, method: fn(Flight, &Field) -> Flight| {
          let start = Flight {
              center: 0,
              state: low(),
          };
          let steps = (86_400.0 / step) as u32;
          (0..steps).fold(start, |flight, number| {
              let begin = f64::from(number) * step;
              method(flight, &field(begin, step, 1000.0 * MOON))
          })
      };
      let truth = fly(10.0, Flight::around_ellipse).state.position;
      let error = |step: f64, method: fn(Flight, &Field) -> Flight| {
          (fly(step, method).state.position - truth).length()
      };
      let direct = error(10.0, Flight::after);
      let long = error(1600.0, Flight::around_ellipse);
      let alone = error(1600.0, |flight, field| {
          flight.along_ellipse(EARTH, field.step)
      });
      assert!(direct < 1e-4 && long < 1e-4, "{direct} {long}");
      // The ellipse alone is far off.
      assert!(alone > 1e4, "{alone}");
  }
  ```

- **Two different methods agree.** The integrator with steps of ten seconds knows nothing about
  ellipses. In the same test, it arrives at the same place.
- **The jump.** After a flight of ten hours and after a jump over ten hours, the ship is nearly at
  the same place, and the moon of the test exactly.

## What it leaves out

- **The ground.** An ellipse knows nothing about the surface of a planet. In 28 minutes a falling
  ship can go down on one side of the Earth and come up on the other. Chapter 19 lets ships stop.
- **The change of the center.** Within a step, the ship refers to one body. A ship that flies past
  the Moon in a single step does not get its bend right. The limit of 95 percent sends such cases to
  the integrators, and at 28 minutes per step the Moon is not passed so quickly.
- **Turning ships.** The original also turns the ship in its stabilized step, with a simplified
  equation. Volume 2 comes back to this.
- **Better jumps.** One could let the plane turn with the mean rate of Chapter 15. Exercise 4 shows
  that this is only half of the way.

## Summary

- The integrator with its ten parts is good up to a third of a revolution per step. After that the
  error grows without limit.
- Encke's method solves the ellipse exactly and integrates only the deviation. The deviation is
  small and calm, so steps can be long.
- The deviation grows because others disturb the ship, and because the planet pulls differently
  beside the ellipse. The second reason has the form of a tide.
- The original switches to this method when a step is longer than one percent of a revolution. Its
  version had three mistakes, and somebody switched it off. The pure ellipse remained.
- The port keeps the ellipse as the default and has a repaired method as an option.
- A jump in time moves the planets by their theories and the ships along their ellipses.

## Exercises

1. At 60 frames per second, from which warp on is a step longer than one percent of a revolution?
   Compute it for the ISS, for a geostationary satellite, for a ship 100 kilometers above the Moon,
   and for a ship that goes around the Sun like Mars. *Hint:* you need only the period.
2. Find the factor $-0.306$ without the oracle. If the acceleration is constant, the speed at each
   stage is the sum of its row of the table, and the weights add these up. *Hint:* a complete row
   adds up to the time of its stage. Which stages have a weight?
3. How far can a ship be from the Earth until the Earth has less than 95 percent of all pulls? What
   does the original do with a ship at 100,000 kilometers at the highest warp? *Hint:* the function
   `Field::share` counts the full pull of the Sun, and not its tide.
4. Improve the jump. After jumping by ten days, turn the plane of the orbit with the mean rate of
   Chapter 15. Compare with a flight of ten days around an Earth with a bulge. Why is the ship still
   in the wrong place? *Hint:* measure how long a real revolution takes.
5. Are 30 parts per revolution a good number? Write the loop of `around_ellipse` yourself, with a
   number that you can choose, and look at the error after a day. *Hint:* at some point more parts
   do not help any more. What is left then?
