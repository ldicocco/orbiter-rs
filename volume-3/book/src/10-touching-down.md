# Touching Down

A ship of twenty-four tonnes stands on a runway and pushes down with 240 kilonewtons. The runway
pushes back with exactly the same force. How does it know how much? It does not. It gives way, by a
fraction of a millimeter, until the two forces agree.

A simulator does the same thing with more generous numbers. The wheels sink a few centimeters into a
ground that is made of springs, and everything else follows from that: standing, rolling, braking,
bouncing, and lying on the belly when somebody has forgotten the wheels.

**In this chapter you will learn:**

- how three springs and three dampers become a landing gear
- why a hard landing is measured in meters per second and not in tonnes
- how wheels rub, and why brakes work less well than one would think
- why a ship creeps down a slope that it should stand on
- how to compute stiff springs without short frames
- what "landed" means, and how a ship gets into this state and out of it

![A Delta-glider on its wheels. It stands ten centimeters lower than it would without its weight.](../images/screens/ch10-wheels.png)

## Three springs

![The forces on a rolling ship. Each contact point has a normal force, which depends on how deep the point is in the ground, and a friction force against the motion.](../images/ch10-gear.svg)

A ship touches the ground with points, its **feet**. Take one of them. If it is $x$ meters below the
surface, the ground pushes it away with the force

$$
N = k x + c\, \dot x.
$$

The first part is a spring with the stiffness $k$. The second part is a damper: it works against the
motion, and takes away energy as long as something moves. The Delta-glider's three legs have
$k = 10^6$ newtons per meter and $c = 10^5$ newtons per meter per second each. Real landing gears
have pistons with gas and oil in them, but the idea is the same. The gas is the spring, and the oil
is the damper.

In the program, a foot is these two numbers, a place, and two coefficients of friction that we need
later:

```rust
{{#include ../../../crates/orbiter-core/src/contact.rs:foot}}
```

A ship can have as many feet as it wants. The first three of them are the legs on which it stands.
(A freighter in Volume 4 has four, and needs one idea more.) The others are the ends of the wings,
the fins, the nose: everything that should not touch the ground, and sometimes does.

How does it stand? Each leg $i$ sinks in by some depth $x_i$ and carries $k_i x_i$. Nothing moves if
the three together carry the weight, and if their torques cancel each other in both directions,
along the ship and across it:

$$
\sum_i k_i x_i = mg, \qquad \sum_i a_i\, k_i x_i = 0, \qquad \sum_i b_i\, k_i x_i = 0.
$$

$a_i$ and $b_i$ say how far the leg is from the center of mass, ahead and to the side. These are
three linear equations for three lengths, and a matrix solves them in one line. The solution is
proportional to the weight, so we compute it once for one newton and keep it as `softness`. From the
depths follow the height of the center and the attitude:

```rust
{{#include ../../../crates/orbiter-core/src/contact.rs:stance}}
```

And these are the numbers for our two ships. The last two columns belong to the next section.

```text
{{#include ../../code/output/ch10_gear.txt:1:6}}
```

Look at the legs of the glider. Its center of mass is one meter ahead of the main wheels and ten
meters behind the nose wheel. So the nose wheel carries only a tenth of the weight, and sinks in
only a few centimeters. All airplanes with a nose wheel are built like this, and the reason comes at
the end of this chapter: somebody has to lift that nose.

## Coming down

A mass on a spring swings. Its angular frequency is $\omega = \sqrt{k/m}$, with the stiffness of all
legs together, and the damper decides how many swings you see. The measure for it is the damping
ratio

$$
\zeta = \frac{c}{2\sqrt{km}}.
$$

At $\zeta = 0$ the ship bounces forever. At $\zeta = 1$ it returns to its place without passing it.
The full glider has 0.55, and it passes its place once, by a little. The ShuttlePB has 0.17 with
full tanks, and wobbles like a boat.

![A Delta-glider with full tanks touches down with three different speeds and stays level. The dots show the deepest point of each landing.](../images/ch10-bounce.svg)

What makes a landing hard? Not the weight. It is there at every moment, and the springs carry it
easily. The problem is the **sink rate**, the speed at which the ship comes down. The program
`ch10_gear` lets a full glider fall flat onto the runway in Florida. `deepest` is counted from the
height at which it rests in the end:

```text
{{#include ../../code/output/ch10_gear.txt:8:14}}
```

With half a meter per second you feel nothing. Good pilots land like this. Airliners must survive
three meters per second, and with this speed we would have more than 4 g for a moment. At 8 meters
per second it is more than 10 g. In the simulator the glider survives even that. It has legs that
cannot break. A real one would have none after this landing.

A sink rate of 8 meters per second does not sound like much. It is a glide path of 2.3 degrees at
200 meters per second, or a fall from a height of three meters. This is why every airplane raises
its nose just above the runway: it trades the last bit of its speed for a slow touch. The maneuver
is called the **flare**, and Chapter 13 will need it.

## Rubbing

A wheel rolls easily to the front and very badly to the side. So each foot needs two directions
along the ground, and a coefficient of friction for each of them. For a wheel that slides, the law
of Coulomb says that friction is $\mu N$, whatever the speed is.

A wheel that stands is a different matter. It is held with *any* force from zero to $\mu N$, namely
with the one that is needed to keep it where it is. For a program this is bad news. The force does
not follow from the state of the ship. If the program only knows the law for sliding, a standing
ship is pushed to the left because it moves to the right by a hair, and in the next step the other
way around. It trembles.

The original makes friction weaker when the motion is slow. Below 10 meters per second, $\mu$ is
multiplied by $\sqrt{0.1\,\lvert v \rvert}$, and at rest nothing is left of it:

![Friction in the original, for the main wheels of the Delta-glider. Below 10 meters per second it becomes weaker, so that nothing trembles.](../images/ch10-friction.svg)

In the code, `rub` is this curve. A brake moves $\mu$ from the coefficient for rolling to the one
for sliding, because a blocked wheel is nothing but a piece of rubber:

```rust
{{#include ../../../crates/orbiter-core/src/contact.rs:rub}}
```

The direction in which wheels roll does not need a number of its own. It goes from the middle
between the main wheels to the nose wheel. You may wonder about `min(FIRMEST)`: for friction, the
spring counts only to a depth of ten centimeters. Without this limit, a crash would stop a ship not
only downward, but also forward, within a few meters.

The square root has an infinite slope at zero, so a very slow foot still feels a strong brake for
its speed. In one step, this force could do more than stop the ship: it could push it back. The
method `load` therefore limits the friction of each foot to what would stop its share of the mass in
a thirtieth of a second:

```rust
{{#include ../../../crates/orbiter-core/src/contact.rs:contact_load}}
```

> [!NOTE]
> **Different from the original.** The original limits the sum of the friction of all feet, with the
> length of the time step in the formula. So a ship brakes differently on a fast and on a slow
> computer. In the port, the limit counts for each foot, and time steps do not appear in it. When a
> ship moves faster than about ten centimeters per second, both give the same forces.

Now let us brake. The glider rolls along the runway with 100 meters per second:

```text
{{#include ../../code/output/ch10_gear.txt:16:21}}
```

Without brakes, only the rolling friction and the air slow it down, and it needs more than half of
the runway. That fits the coefficients: $\mu = 0.1$ and $0.2$ mean a deceleration of nearly
$0.2\,g$, and $v^2/2a$ is about 2.6 kilometers.

With full brakes we would expect $\mu g = 3\,g$, and a way of 170 meters. It is twice as long. The
reason is a torque. The brakes pull at the bottom of the ship, 2.5 meters below its center of mass,
and the ship nods. The nose wheel goes down and takes over weight. But the nose wheel has no brake,
and what it carries is lost for the main wheels. You know this from your bicycle, where it is the
front brake that does the work.

Even so, more than 300 meters from 100 meters per second is far too good. Rubber on dry concrete
reaches a $\mu$ of about 0.8. The number 3 comes from the original, and so does the runway that is
long enough anyway.

## On a slope

The weak friction at low speed has a price. Put a ship on a slope with the angle $\alpha$. Gravity
pulls it down with $mg\sin\alpha$, and the ground pushes with $mg\cos\alpha$. The ship becomes
faster until friction carries the rest:

$$
\mu\sqrt{0.1\,v}\;\cos\alpha = \sin\alpha
\quad\Rightarrow\quad
v = 10\left(\frac{\tan\alpha}{\mu}\right)^2 .
$$

So it never stands. It creeps with this speed, in meters per second. Two minutes on a slope of the
Moon look like this:

```text
{{#include ../../code/output/ch10_gear.txt:28:31}}
```

For $\mu = 3$ and 16.3 degrees the formula gives 0.095 meters per second, and this is what the
braked glider in the last line does. Without brakes, it rolls away.

The port keeps this behavior. The scenarios of the original were made with it, and a different law
would be another simulator. But the end of this chapter has an exercise for everybody who wants
their ships to stay where they are.

There is a slope on which the ship stands after all. As we shall see in a moment, the program ties a
ship to the ground if it moves more slowly than three centimeters per second. With the formula
above, you can compute the angle for it.

## Short pieces again

Springs are stiff in the sense of Chapter 4. The glider's swing at 11 radians per second, so
everything interesting happens in less than half a second, and the classical method of fourth order
becomes unstable when a step is longer than about $2.8/\omega$, a quarter of a second. The other
feet are worse. The belly of the glider has springs that are ten times as hard as those of the
wheels, and a foot at the end of a wing can also turn the ship, which makes it swing even faster.

We have the tool for this already. A `Load` tells the integrator how long a piece of the step may
be, and the ground is simply a second load next to the air:

```rust
{{#include ../../../crates/orbiter-core/src/contact.rs:tread}}
```

Most of it is what you would expect. `below` turns the state of the ship into the axes of the planet
and asks for the ground there. `at` computes how deep each foot is, with the height of the ground *under
this foot*, so that a ship can stand with one leg on a hill. If the whole ship is higher than its
longest leg, all this work is skipped.

The method `longest_part` solves a second problem: when does the ship touch the ground? With a time
warp of 100, a step is longer than a second. At the beginning of the step the ship may be 500 meters
high, and at the end one kilometer below the ground. To avoid this, a piece is never longer than
half of the time to the ground, plus one short piece. The ship comes closer with steps that shrink
like those of Achilles behind his tortoise. But because of the short piece, it does arrive.

The time to the ground is the height divided by the speed. But a ship that hangs still in the air,
or that is at the top of a jump, has no speed, and this rule alone gives it a very long time. It
would be wrong, since the ship starts to fall at once. In the time $t$ it falls by
$\tfrac{1}{2}at^2$, and this is half of the height $h$ if $t = \sqrt{h/a}$. So a piece is not longer
than this either. For $a$ we take 30 m/s², three times the gravity of the Earth, because we do not
know what the engines do.

> [!WARNING]
> The first version of this method did not have the second rule, and no test noticed it. A glider
> that hung 20 meters above the ground was allowed a piece of 8 seconds, in which it falls 340
> meters. Springs that are pressed together so far push with a force that has nothing to do with
> physics. In an example of Volume 4, a crash on the Moon threw the ship away with 8,300 km/s. The
> test at the end of this chapter lets 36 gliders crash, and looks for such wonders.

Speed here means the whole speed over the ground and not only the sink rate. In front of a ship that
flies low there may be a mountain.

```rust
{{#include ../../../crates/orbiter-core/src/surroundings.rs:outside}}
```

Air and ground together are the `Outside` of a ship: the forces are added, and the shorter piece
wins.

## At rest

A ship that stands on a runway needs dozens of short pieces per frame, and all that it does is
standing. With ten ships at a base this is a waste, and with a time warp of 100,000 it is
impossible. So there are two kinds of standing. A ship whose springs carry it is still a ship in
motion, one that happens to have the speed zero. A ship with the component `Landed` is different:
nobody computes any forces for it. It has a place and an attitude in the axes of the planet, and
turns with it (Volume 1, Chapter 19).

The way into this state needs patience:

```rust
{{#include ../../../crates/orbiter-sim/src/feet.rs:footing}}
```

A foot must be in the ground, the ship must be slower than 3 centimeters per second, and it must not
turn. All this has to last for five seconds, and no engine may work. Why so long? At the top of a
bounce, the speed is zero for a moment, too.

```rust
{{#include ../../../crates/orbiter-sim/src/feet.rs:rest}}
```

`hold_still` changes nothing about where the ship is. It writes down the place and the attitude that
the ship has, crooked or not. If ships are docked, one of them that stands still is enough, and all
of them stop together. (The filter `Without<Playing>` leaves out ships that repeat a recorded
flight, a subject of Volume 4.)

The way back is short. An engine works, or the wheels move, and the component is taken away. Only
the space shuttle of Volume 4 stays on its pad until the boosters burn, because bolts hold it there:

```rust
{{#include ../../../crates/orbiter-sim/src/feet.rs:wake}}
```

This works without a jerk only if a ship that is tied down has the same place and attitude as one
that rests on its springs. After five seconds of rest it does. But most ships do not come to their
base by landing there. They come from a scenario, and there is only a longitude, a latitude and a
heading in it. For them we need the three equations from the beginning of the chapter. `stand_up`
puts the ship on its feet, with its springs already compressed and its axes tilted as the ground is.
(`come_down` does the same for a ship at the end of a recorded flight, if its ground was at another
height.)

```rust
{{#include ../../../crates/orbiter-sim/src/feet.rs:stand_up}}
```

And what if somebody uses so much time warp that the pieces of a step run out while the ship is
still bouncing? Then the method `resting` decides that it has bounced enough, and carries it along
with the ground until the end of the step. This is wrong by a few centimeters. The alternative would
be a ship that is wrong by a planet.

## Taking off

Now we have everything for a take-off: air, wings, engines and wheels. The original's manual tells
the pilot of a Delta-glider to give full thrust, to pull the stick at 150 meters per second, and to
raise the wheels once the runway is gone. The computer pilot of Chapter 4 does the same:

```rust
{{#include ../../code/runway.rs:take_off}}
```

```text
{{#include ../../code/output/ch10_gear.txt:23:26}}
```

Read the lines from the bottom up. With nearly empty tanks, the glider is in the air soon after the
pilot has pulled. With full tanks it goes on rolling for more than a kilometer and does not leave
the ground before 207 meters per second.

What holds it? The wing could carry it earlier, but for that it needs an angle, and the nose does
not rise. As long as the main wheels touch the ground, the ship does not turn about its center of
mass. It turns about these wheels. The whole weight attacks one meter ahead of them and presses the
nose down, and the friction of the wheels helps. The elevator has to lift all this. Its force grows
with $v^2$, so it needs a certain speed, and only then does the rest go quickly. Pilots call this
moment **rotation**, and the speed is written on a card in front of them before every take-off.

You see now why the main wheels are so close to the center of mass. Put them two meters behind it
instead of one, and the glider would need a longer runway. Put them ahead of it, and it would sit on
its tail.

## In Orbiter

A ship calls `SetTouchdownPoints` with a list of `TOUCHDOWNVTX`: a place, a stiffness, a damping and
the two coefficients of friction for each foot. The Delta-glider has two such lists, one for each
position of its landing gear, and changes them when the gear is down completely. You can see this in
the program. If you extend the wheels of a glider that lies on its belly, nothing happens for a
while, and at the end of the animation it jumps up. The original does this, and so do we.

`Vessel::AddSurfaceForces` computes the forces. It has some limits that look arbitrary: a spring
counts to a depth of one meter, and a comment next to the number calls it a debugging aid. The
torque must not turn a ship by more than ten degrees per step. The first limit is in the port. The
second one is not needed with short pieces.

A scenario that was saved with a ship on the ground has a line `AROT` with its exact attitude. In
that case we believe the file, and `stand_up` is not called.

> [!NOTE]
> **Different from the original.** A ship from a scenario without `AROT` stands upright there, also
> on a slope, and tilts when it wakes up. In the port it stands as the ground wants it from the
> beginning. And the original uses less exact heights of the ground for ships that are far away from
> the camera, so ships on a mountain can sink in or hang in the air. In the port, a ship on the
> ground always gets the exact height.

## At work

```sh
cargo run --release -- --scenario "Delta-glider/DG-S ready for takeoff"
```

Take off as the manual says: hold `Ctrl`+`Numpad +` until the main engines have full thrust, wait
for 150 meters per second, pull with `Numpad 2`, and press `G` when the runway is below you.

In the head-up display there are three small squares around the mark of the nose. They are the
wheels, and they blink while the gear moves. The wheel brakes are on the keys `,` and `.`, one for
each side, so you can also steer with them. The original's manual recommends them below 150 meters
per second.

The program of this chapter is `ch10_gear`. The numbers in the text come from it, on the real runway
in Florida and the real mountains of the Moon.

## How we know

The oracle calls the original's `AddSurfaceForces` for both ships, at random heights, with random
speeds, spins and brakes. Our function `presses` must give the same forces to six digits. The limits
of the original are added in the test, because they depend on its time step:

```rust
{{#include ../../../crates/orbiter-core/src/contact.rs:test_golden}}
```

This says that single forces are right. Whether a ship stands is another question. A test drops a
glider from three heights, with a single step of ten seconds, and expects it exactly where the three
equations say:

```rust
{{#include ../../../crates/orbiter-core/src/contact.rs:test_drop}}
```

Not every ship comes down on its wheels. The next test throws gliders to the ground, on their noses,
their sides and their backs, with up to 740 km/h. What becomes of them is hard to say, and the test
does not try. But it knows one thing: a crash costs energy. No ship may have more of it afterwards
than before.

```rust
{{#include ../../../crates/orbiter-core/src/contact.rs:test_crash}}
```

And one test tells the whole story, in the simulator: a ship sleeps, hops with its hover engines,
comes down, and sleeps again at the same height.

```rust
{{#include ../../../crates/orbiter-sim/src/feet.rs:test_hop}}
```

## What it leaves out

- Nothing breaks. No leg has a largest load, and a glider that has come down with 10 g stands there
  as if nothing had happened. The original's Delta-glider can take damage in the air, but not on its
  legs.
- The ground can pull. If a foot leaves it faster than its spring can follow, $kx + c\dot x$ becomes
  negative, and the port copies this from the original. It lasts for a few hundredths of a second.
- The ground is the same everywhere. Dust on the Moon, a wet runway and a frozen lake have the same
  friction, and there is no water: a glider that lands on the ocean stands on it.
- The nose wheel does not steer. In the source of the original there is a beginning of it, switched
  off.
- Two ships still pass through each other. This is the next chapter.

## Summary

- A foot is a spring and a damper: $N = kx + c\dot x$. A ship at rest sinks in until three springs
  carry its weight without a torque.
- The sink rate decides how hard a landing is. A gear with $\zeta \approx 0.5$ comes to rest after
  one swing.
- Friction needs two directions, and a law that is quiet at rest. The original makes it weak at low
  speed, and its ships creep on slopes with $v = 10\,(\tan\alpha/\mu)^2$.
- Brakes press the nose down, and take weight away from the wheels that brake.
- The ground is a `Load` like the air. It cuts a step into pieces so short that the springs can be
  followed, and never longer than half of the way down.
- After five quiet seconds, a ship is tied to the planet and costs nothing. An engine unties it.

## Exercises

1. How deep do the legs of a full Delta-glider sink in on the Moon ($g = 1.62$ m/s²), and how deep
   on a planet with Jupiter's 24.8 m/s²? How deep do those of a ShuttlePB? *Hint:*
   `Gear::compression`.
2. Compute the way of the glider with full brakes from 100 m/s, without the simulator. *Hint:* the
   brakes pull with $\mu N_m$ at a lever of 2.5 meters. The nose wheel is 10 meters ahead of the
   center, the main wheels are one meter behind it. Write down the sum of the forces and the sum of
   the torques, and solve for the weight $N_m$ on the main wheels.
3. On which slopes does a ship come to rest for good? Compute the largest angle for the Delta-glider
   with and without brakes and for the ShuttlePB, whose feet all have $\mu = 1$ in the direction of
   its nose. *Hint:* the limit is 0.03 m/s.
4. A glider slides over the runway sideways. At which speed does it turn over? First estimate it:
   the ship has to rise over the wheels of one side. Then try it with the simulator. *Hint:* `Start`
   begins a flight with a heading, and `Flight::turn` turns the nose away from the path.
5. Write a friction law that can stand. Give the foot a memory: the place where it touched the
   ground first. As long as the foot stands, a spring pulls it back to this place, and when the
   spring would have to pull harder than $\mu N$, the place slides along. Let a block with this foot
   and a block with the law of this chapter stand on a slope of 16.3 degrees on the Moon for two
   minutes, with $\mu = 3$. *Hint:* one dimension is enough. Do not forget a damper.
