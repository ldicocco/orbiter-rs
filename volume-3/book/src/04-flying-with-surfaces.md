# Flying with Surfaces

In space, a push on the stick makes a ship turn, and it turns until somebody stops it. In air, a
push on the stick makes the nose rise by a few degrees, and there it stays. Nobody programmed this.
It follows from where the wing is and where the center of mass is.

A well-built airplane flies without its pilot, and a badly built one cannot be flown at all. The
difference can be thirty centimeters.

**In this chapter you will learn:**

- why a ship with its lift behind the center of mass returns to its angle
- what elevator, ailerons, rudder and trim do, and what they do not
- how an airplane exchanges height and speed all by itself, in slow waves
- how to integrate a stiff motion with long steps
- how a computer flies a coordinated turn
- how to pass control from thrusters to surfaces on the way down

## Stable by geometry

Imagine the Delta-glider on a string at its center of mass, in a wind from ahead. The wing pushes a
little behind the string, 0.3 meters. A gust raises the nose. The angle of attack grows, the lift
grows with it, and because it attacks *behind* the center, it lifts the tail and pushes the nose
down again. The ship behaves like a weather vane.

To say it in numbers, take the torque of all forces about the center of mass and divide it by
$q_\infty S c$, where $c$ is the length of the wing in the direction of flight. This is the moment
coefficient $c_M$. A ship is stable in pitch if it falls when the angle of attack grows:

$$
\frac{\partial c_M}{\partial \alpha} < 0.
$$

If the lift attacked ahead of the center, every gust would grow by itself, and the ship would turn
over within a few seconds. Some modern fighters are built like this on purpose, to be nimble, and
only their computers can fly them.

![The pitching moment of the Delta-glider. The elevator does not turn the nose; it chooses the angle at which the nose rests.](../images/ch04-trim.svg)

Where the curve goes through zero, the air does not turn the ship at all. The ship is **trimmed**.
If you leave it alone, it finds this angle and stays there.

Now we can say what the **elevator** does. It is a small wing far behind, seven meters from the
center. When the pilot pulls the stick, it pushes the tail down with a constant force, and the whole
curve in the figure moves up. The nose rises to the new zero and rests there. So the stick does not
command a turn, as in space. It commands an angle of attack.

To find this angle, a program needs only one property of the curve: it is positive before the zero,
and negative after it.

```rust
{{#include ../../code/examples/ch04_trim.rs:trimmed}}
```

```text
{{#include ../../code/output/ch04_trim.txt:1:10}}
```

Read this table as a pilot. With everything neutral, the glider rests at $-0.7$ degrees. The wing
has very little lift there, so the ship dives until it does 370 meters per second. If you pull the **trim**
all the way, it glides with 217 meters per second, and now you can let go of the stick. The trim is
a second, small elevator that stays where you put it. And if you pull the stick as well, the angle
grows and the speed falls.

This is the most surprising lesson for people who begin to fly. *The stick is the speed.* If you
want to fly more slowly, pull. If you want to climb, you need the engine.

## Three axes

![The control surfaces of a Delta-glider, seen from above.](../images/ch04-surfaces.svg)

Each surface is a small wing whose lift you can choose:

$$
\Delta L = \delta\, q_\infty\, S_c\, \Delta c_L, \qquad -1 \leq \delta \leq 1.
$$

The **elevator** turns the ship about its $x$-axis. The two **ailerons** are at the ends of the
wing. One goes up when the other goes down, and the ship rolls. The **rudder** stands at the fin and
turns the nose to the side. Beginners think that it makes a curve. It does not. It only makes the
ship fly sideways, and all that you get is drag. The curve comes from the wing, as we shall see.

You have met the code in Chapter 3: a loop over all surfaces in the method `load`, with the sign
from the axis on which the surface turns. What is missing are the levels $\delta$. They are six
numbers, from $-1$ to $1$:

```rust
{{#include ../../../crates/orbiter-core/src/aerodynamics.rs:controls}}
```

A real rudder needs a moment to move, and so does this one. The method `follow` moves it by a small
part of its way in each step. In the Delta-glider it takes a second from the middle to the end.

The effect of all surfaces grows with the dynamic pressure. In thin air they are useless, and near
the ground at high speed they are strong enough to break something.

## Who moves what

The same keys turn a ship in space with its thrusters and in air with its rudders. In the original,
a mode decides which of the surfaces listen: none of them, or the elevator alone, or all. The keys
`Alt`+`Numpad /` switch between none and all. The thrusters go on listening as well, unless you
switch them off.

In the simulator the rudders are a component of the ship, next to its wings:

```rust
{{#include ../../../crates/orbiter-sim/src/air.rs:rudders}}
```

There are three layers. `set` is where a rudder stays when nobody touches it. The trim lives there.
`held` is what the keys say during this step, and it is forgotten after the step. `levels` is where
the rudders really are. The system `steer` moves the levels toward the sum of the first two.

It also moves the picture. The Delta-glider has an animation for every surface, and its state
follows from the level, so you can see from outside what the pilot does. The other way around, some
animations have an effect in the air. The landing gear, the nose cone and the air brakes are devices
with a switch:

```rust
{{#include ../../../crates/orbiter-core/src/vessel.rs:switch}}
```

A switch is a speed and a list of places at which the device can rest. The gear and the nose cone
have two. The air brakes have three, so one press of the key opens them halfway, and the second one
completely. Both the drag and the picture depend on the state of the animation, and in this way they
can never disagree. (The other devices, and what `needs` means, are for Volume 4.)

This is the way down of a real ship: high up, the thrusters do everything. At a dynamic pressure of
about 1 kilopascal the surfaces begin to work, and the Space Shuttle switched off its thrusters one
group after the other. In our simulator, you decide when to press the key.

## Two motions

A ship that is not trimmed yet makes two motions at once, a fast one and a slow one.

**The nose swings.** The air pulls the nose back to its angle like a spring, and the swing is braked
by the damping of Chapter 3. For small angles, the torque is proportional to the error. The factor
is the stiffness of the spring. With the moment of inertia $J$, the period is

$$
T = 2\pi \sqrt{\frac{J}{-\partial M/\partial\alpha}}.
$$

`ch04_trim` lets a glider begin with its nose five degrees too high:

```text
{{#include ../../code/output/ch04_trim.txt:12:17}}
```

It swings once, and a little, and after five seconds it is quiet. This is a well-behaved ship.

**The path swings.** Now give the glider the right angle but too much speed. Its lift is larger than
its weight, so it climbs. Climbing costs speed, the lift falls below the weight, it sinks and
becomes faster again. During all this the angle of attack hardly changes.

![A glider that starts too fast. It climbs, becomes slow, sinks, becomes fast, and climbs again.](../images/ch04-phugoid.svg)

Frederick Lanchester described this motion in 1908 and called it **phugoid**. He thought that this
was Greek for flying, but the word means fleeing. Its period follows from a short calculation. If
the speed is $v$ in steady flight, and the ship is lower by the height $h$, it is faster by
$\Delta v = g h/v$. The lift grows with the square of the speed, so there is an additional
acceleration upward of $2 g\,\Delta v/v = 2 g^2 h/v^2$. This is a spring again, whose stiffness per
mass is $2g^2/v^2$, and its period is

$$
T = \sqrt{2}\,\pi\,\frac{v}{g}.
$$

Neither the ship nor the air appears in it. All airplanes with the same speed have the same phugoid:

```text
{{#include ../../code/output/ch04_trim.txt:19:33}}
```

In the simulator it takes 96 seconds from one wave to the next, and the formula says 98. A phugoid
is slow enough for every pilot to stop it without thinking. But an airplane that has lost its
rudders, and there have been a few, flies in these waves until somebody finds another way to steer.

## A stiff problem

A computer has more trouble with the fast swing than a pilot has with the slow one. The original
computes the force of the air once per step and lets it act until the end of the step. Let us try
this with the nose that is five degrees too high:

```rust
{{#include ../../code/examples/ch04_trim.rs:once}}
```

The left half of this table shows how wrong the angle is after 4 and after 20 seconds, for steps
from a fiftieth of a second to two seconds:

```text
{{#include ../../code/output/ch04_trim.txt:35:44}}
```

At 60 frames per second all is well. At half a second, the nose goes on swinging and never comes to
rest. At one second it swings more and more, and at two seconds the ship turns over in the air. At
the start of the step the spring says "back!", and it goes on saying so for two seconds, when the
nose has long been on the other side. The original knows this. A comment in its source warns that
this "may cause catastrophic instabilities at high time acceleration".

Such a motion is called **stiff**: something fast that nobody is interested in dictates the length
of the steps for something slow. There are clever methods for it. We choose the simple one. A `Load`
says how long a piece of the step may be:

$$
\Delta t \leq \frac{0.3}{w}, \qquad w = \sqrt{\frac{-\partial M/\partial\alpha}{J}},
$$

or, if the damping is faster than the spring, the rate of the damping instead of $w$. Then the
integrator cuts the step into such pieces, and asks again after each of them:

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:follow}}
```

A step of two seconds in dense air becomes some forty pieces, and the same step in space stays a
single one. The right half of the table is the simulator. It has no errors that we could print. If
somebody flies through dense air with a time warp of 1000, the pieces run out at 4000. Then the ship
keeps its attitude until the end of the step. This is wrong, but it is not chaos.

> [!NOTE]
> **Different from the original.** With short steps, both give the same flight. With long steps the
> original trembles, and the port does not. You can use time warp in the air.

## A computer at the stick

Now let somebody fly who never gets tired. Later chapters need such a pilot, for a climb into orbit
and for the way back. The original has none in its core. The Delta-glider brings a script for it.
Ours is a program outside of the simulator. It sees the instruments and moves the controls, like a
human.

What should it be told? A heading and a pitch would do for a flight in the clouds, but not for an
entry from orbit. What the air sees is the angle of attack, and what makes a curve is the bank. So
we give it these two:

```rust
{{#include ../../code/steering.rs:wish}}
```

From the wish follows an attitude: the nose along the path, then rolled about the path, then raised
by the angle of attack. The program has to turn the ship there. First it asks which torque it needs:

```rust
{{#include ../../code/steering.rs:torques}}
```

The function `wanted` thinks in two stages. The error of the attitude should shrink within a second
or two, and that gives a spin. The difference between this spin and the present one should disappear
within 0.4 seconds, and that gives a torque. `load_of_air` asks the wing of Chapter 3 what the air
is doing at this moment. The rest is division:

```rust
{{#include ../../code/steering.rs:hold}}
```

The air is asked twice, once with straight rudders and once with one rudder pulled all the way. The
difference is what this rudder can do now. Near the ground this is a lot, and a small movement is
enough. High up it is nearly nothing, so the program pulls the rudder to its end and gives the rest
of the task to the thrusters. Nobody has to say when the air is thick enough. The change from
thrusters to surfaces happens by itself, as a matter of arithmetic.

The best use of this program is a **coordinated turn**. A ship that is banked by the angle $\phi$
has its lift tilted. The vertical part must carry the weight, and the rest pulls the ship around the
curve:

$$
L\cos\phi = mg, \qquad L\sin\phi = m\,v\,\dot\psi \quad\Rightarrow\quad \dot\psi = \frac{g\tan\phi}{v}.
$$

$\dot\psi$ is the rate at which the course changes. The program chooses the angle of attack from the
lift that is needed:

```rust
{{#include ../../code/examples/ch04_trim.rs:turn}}
```

```text
{{#include ../../code/output/ch04_trim.txt:46:51}}
```

The turns agree with the formula to a few percent. The engines push a little into the curve as well,
and nobody asked them. With 60 degrees of bank, the pilot has twice their weight, because
$1/\cos 60° = 2$. At 184 meters per second, the circle has a diameter of four kilometers. The radius
grows with the square of the speed, so at 2000 meters per second it would be nearly 500 kilometers.
This is why ships do not fly curves in space, and only wide ones on their way home.

## In Orbiter

`CreateControlSurface` takes the kind of a surface, its area, its change of $c_L$, a place and the
axis on which it turns. The Delta-glider's elevator has 1.4 square meters and $\Delta c_L = 1.7$.
Its ailerons have 0.3 square meters each, 7.5 meters from the middle, and the trim has 0.3 square
meters.

The mode is a number with one bit for each surface, and a scenario has it in the line `AFCMODE`. It
is 0 by default: a ship comes into the world without a connection between its stick and its rudders.
If your glider does not listen in the air, look there first. The same line exists in our scenarios,
and a line `TRIM` of the Delta-glider, too.

The Delta-glider's autopilot for the atmosphere is a script, `Script/DG/aap.lua`. It holds an
altitude, a speed or a heading with exactly these surfaces. Chapter 11 of Volume 4 lets it fly.

## How we know

The surfaces are a part of the sixty golden cases of Chapter 3, each of them in several positions.
The way from a key to a rudder has a test of its own:

```rust
{{#include ../../../crates/orbiter-sim/src/air.rs:test_rudders}}
```

And the pieces of a step have one. A flight in a thousand short steps and a flight in ten long ones
must arrive at the same altitude, to half a meter. The two formulas of this chapter, for the spring
and for the phugoid, are more than decoration. They were derived without looking at the code, and
the simulator agrees with both within a few percent.

## What it leaves out

- The program at the stick sees the exact state of the ship. A real autopilot has gyroscopes and
  pressure probes, with noise and delays.
- An elevator that is pulled at the stall still works. In reality it stands in the turbulent wake of
  the wing.
- The flaps of a real wing change its whole curve, and slats move the stall. The enum has an entry
  `Flap`, but no ship of the original uses it.
- Nothing breaks. The original's Delta-glider can lose a wing if the load becomes too high. The port
  does not have this damage yet.

## Summary

- If the lift attacks behind the center of mass, the ship returns to its angle by itself.
- The elevator and the trim choose the angle of attack at which the ship rests. In a glide, the
  angle decides the speed.
- The nose swings within seconds and is damped. The path swings with $T = \sqrt{2}\pi v/g$, without
  help from the pilot.
- The swing of the nose is stiff. The integrator cuts long steps into pieces that are short enough
  for it.
- A curve needs a bank. Its rate is $g\tan\phi/v$.
- A program can compute how much each rudder can do at the moment, and give the rest to the
  thrusters.

## Exercises

1. How long are the waves of a phugoid for a sailplane with 25 m/s, and for an airliner with 250
   m/s?
   *Hint:* one formula.
2. How large is the torque of the Delta-glider's elevator at 5 kilometers and 200 m/s, and that of
   both ailerons together? Compare with the weight of a car at the end of a lever of one meter. *Hint:*
   the places are in this chapter.
3. Trim a Delta-glider for 217 m/s and open its air brakes completely. Where is it after a minute,
   and what has happened to its speed? *Hint:* the function `operate` of the simulator opens a
   device, and the air brakes need two commands.
4. A ship has its lift *ahead* of its center of mass, and its torque per degree is as large as that
   of the Delta-glider in this chapter. How long does it take until an error of one degree has
   become 60 degrees? *Hint:* the equation of the spring with the other sign has the solution
   $\cosh(wt)$, and the period of the spring was 3.23 seconds.
5. At which dynamic pressure is the elevator of a Delta-glider as strong as its thrusters for the
   pitch? At which altitude is that with 200, 1000, 3000 and 7500 m/s? *Hint:* the design of the
   ship has the group `PitchUp`, and `Engine::torque` computes the torque of each thruster.
