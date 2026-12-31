# Autopilots

In Chapter 7 you turned the ship by hand: a tap, a rest, and a tap to the other side. If you hit the
wrong keys, the ship tumbled about three axes at the same time, and it needed a new scenario.
Holding the nose in the direction of flight is not difficult, but it is boring, because this
direction moves by nearly three degrees every minute.

Both are work for a program. The original has seven such programs, and pilots use them all the time.
All of them together are 170 lines long. They have no plan, and all but one have no memory. In every
step, each one looks at the ship and answers one question: how strongly do the thrusters have to
push *now*?

**In this chapter you will learn:**

- how a program turns an error into a command
- why the obvious program never arrives
- what the seven autopilots of the original do, line by line
- why a slow turn can be better than a fast one
- how to keep a controller calm when the time runs fast

## Six directions

An orbit has its own compass. It has nothing to do with north and south, or with the axes of the
ship:

![Six directions that belong to the orbit and not to the ship. The autopilots know four of them, along the path and at a right angle to the orbit.](../images/ch08-directions.svg)

**Prograde** is the direction in which the ship flies, and **retrograde** is backward. **Normal** is
at a right angle to the orbit, and **antinormal** is the other side. If an orbit goes from west to
east like most orbits, normal is roughly north. Outward and inward complete the set.

You know what a push in these directions does. Prograde and retrograde change the size of the orbit,
and that was the subject of the last chapter. Normal and antinormal tilt it, and that will be the
subject of Chapter 12. So most burns begin with a turn to one of these four directions.

As code, they are cross products. Our axes are left-handed, so the order of the factors is not the
one in a textbook:

```rust
{{#include ../../../crates/orbiter-core/src/autopilot.rs:direction}}
```

## The obvious program

The nose has to rise by 30 degrees. What does a program do that knows nothing but this angle? It
pushes toward the goal, strongly if the angle is large and gently if it is small. That sounds
reasonable.

![Three programs that raise the nose of a ShuttlePB by 30 degrees. The first one looks only at the angle that is left.](../images/ch08-overshoot.svg)

It never arrives. At the goal the push is zero, but the ship still turns, at its highest rate even,
and nothing has slowed it down. So it swings to the other side, as far as it came from, and back
again. You have seen this movement before: a mass on a spring does the same. The push grows with the
distance and points to the middle, and nothing takes the energy away.

The program has to look at the *rate* of the turn, too. If it subtracts something for the rate, that
is friction, and the swinging fades (the green curve). With enough friction it disappears.

The original asks the question in a different way, and this makes the answer clearer. It does not
ask, "How strongly shall I push?" It asks, "How fast *should* the ship be turning now?" If 30
degrees are left, 5 degrees per second are fine. If 2 degrees are left, half a degree per second is
enough. And then it pushes as much as it takes to get this rate. The blue curve comes to its goal
and stays there.

## What a program knows

For this, a program must know its ship: how hard it is to turn, and how strong the thrusters are.
All the programs share these numbers:

```rust
{{#include ../../../crates/orbiter-core/src/autopilot.rs:steering}}
```

`reach` is the heart of it. The ship has a spin $w$ and shall have the spin $w'$ at the end of a
step of the length $\Delta t$. The torque for that is

$$
T = J\,\frac{w' - w}{\Delta t},
$$

and the level is this torque divided by the strongest one that the thrusters have. We take the
thrusters that fire. The original often takes those on the other side, which makes no difference as
long as both sides are equally strong. If the level is larger than 1, the ship needs more than one
step. In the next step the program looks again.

These are pure functions. They get numbers and return numbers, and there is no ship, no world and no
time in them. The curves in the figures of this chapter come from the same functions.

## Stop turning

The program that every pilot learns first is **kill rotation**, on the key `Num 5`. The wanted spin
is zero:

```rust
{{#include ../../../crates/orbiter-core/src/autopilot.rs:stop}}
```

The second term of the torque comes from Euler's equations (Chapter 2). A body that turns about
several axes changes its spin even if nobody touches it, and the program has to work against that as
well.

The result is divided by ten. Without this, the ship would stand still after the first step in which
the thrusters are strong enough. This sounds perfect, but every small error would be answered with a
hard push in the next step. With it, the last part of the spin fades by a tenth in every step:

![A ShuttlePB with full tanks stops a turn about all three axes. Full thrust at first, and then a soft end.](../images/ch08-killrot.svg)

```text
{{#include ../../code/output/ch08_autopilots.txt:1:8}}
```

When the ship turns more slowly than 0.00001 radians per second, the program ends by itself. The
whole maneuver has cost 24 grams of propellant. By hand you would need three keys at the same time,
and some practice.

> [!NOTE]
> **Different from the original.** In Orbiter, the second term has the wrong sign. The program does
> not fight against Euler's equations, it helps them. Pilots do not notice, because the first term
> is much larger, and because each step corrects the mistakes of the last one. A comparison with
> random numbers shows it (see "How we know").

## Turn to a direction

For the four directions the nose has to turn up or down, and left or right. The third axis is free,
and the original uses it to put the ship into a definite position:

```rust
{{#include ../../../crates/orbiter-core/src/autopilot.rs:toward}}
```

The program turns by a quarter of the angle per second, but not faster than 5 degrees per second.
The small thrusters work with 40 percent of their strength at most. This is a very calm way to turn.
Compare it with the fastest one, which speeds up for half of the way and brakes for the other half:

![Two ways to turn by 90 degrees, as paths in the plane of angle and rate. Both start at the lower right and end at the lower left.](../images/ch08-turn.svg)

The fastest turn is a parabola in this picture. With the angular acceleration $\alpha$, a ship that
has to stop within the angle $\theta$ may turn with

$$
w = \sqrt{2\,\alpha\,\theta}
$$

and not faster. It takes 2.7 seconds, and the calm turn takes half a minute. So why be calm? The
fast turn needs 44 grams of propellant instead of 11. And it needs an exact knowledge of the ship.
If the real torque is 10 percent weaker than expected, the fast ship begins to brake too late and
flies past the goal. The calm one does not even notice.

This is how the four programs do in the orbit of Chapter 7, from a flight with the nose forward:

```text
{{#include ../../code/output/ch08_autopilots.txt:10:15}}
```

Look at the column "to the Earth". A ship that flies prograde does not have the Earth below it. It
lies on its side, with the Earth on the left, and its top looks to the north. New pilots are always
surprised by that. The reason is the line with `up.y` in the code: the program turns the ship until
the vertical is no longer above or below, but at the side. It has an advantage. The top of the ship
points to the normal, both in prograde and in retrograde flight, so a quarter of a turn with the
nose up is all that you need before a burn that tilts the orbit.

The other surprise is the error. After ten minutes the nose is still 0.189 degrees away from the
prograde direction, and it stays there. The direction runs away at 0.047 degrees per second, and the
program only turns if there is an angle left: a quarter of it per second. So it needs an angle of
$0.047 / 0.25 = 0.19$ degrees to follow at all. For normal and antinormal, which do not move, there
is no such error. Exercise 3 teaches the program to look ahead.

> [!NOTE]
> **Different from the original.** In the ShuttlePB, a thruster at the nose works for the pitch and
> for the bank. Our two axes add up their wishes. In Orbiter the bank comes last and replaces the
> level for the pitch, so the axes disturb each other. The ship arrives there just as fast, but in
> our trials it burned between a quarter and a third more propellant.

## Level and altitude

The last two programs are for flights near the ground. **Hold level** brings the nose and the wings
to the horizon, and does not care about the compass direction:

```rust
{{#include ../../../crates/orbiter-core/src/autopilot.rs:level}}
```

Here is the square root from above again. The program plans to brake with 2 percent of the full
torque, so it turns much more slowly than possible, but the speed fits the angle.

**Hold altitude** does not use the small thrusters. It moves the lever of the hover engines:

```rust
{{#include ../../../crates/orbiter-core/src/autopilot.rs:hover}}
```

It has the same shape once more. If 30 meters are missing, the ship should climb with 3 m/s. If it
climbs with 1 m/s, 2 m/s are missing, and one second should be enough for them. But now the program
needs a kind of memory. It cannot know how strongly the Moon pulls, so it measures how much the ship
is accelerating with the lever where it is, and changes only what is missing. This is why the same
program works on every planet.

To try it, we need no window. A scenario puts a ShuttlePB above the Moon, falling with 10 m/s:

```rust
{{#include ../../code/examples/ch08_autopilots.rs:moon}}
```

```text
{{#include ../../code/output/ch08_autopilots.txt:26:35}}
```

After two seconds most of the fall is gone, and after a minute the ship stands still in the sky, 100
meters above the mean radius of the Moon. The lever has found its place at 0.135. You can check this
number: the engine has 15,000 newtons, and the ship weighs $1250 \cdot 1.62 = 2030$ newtons there.

## When time runs fast

An autopilot has a natural enemy, the time warp. At 60 frames per second and a warp of 1000, a step
is nearly 17 seconds long. The program sees the ship, decides, and is blind for 17 seconds. With 5
degrees per second the nose turns by 83 degrees in this time. If only 20 degrees were left, it has
flown far past the goal. In the next step it comes back with the same speed, and so on. With the
original's law, the nose swings to both sides of its goal and never comes to rest.

The solution is one line in `rate`: never turn so fast that more than half of the angle is gone
after the step. At a normal step this is always true, and nothing changes. At a long step the ship
becomes slower, but it arrives:

```text
{{#include ../../code/output/ch08_autopilots.txt:20:24}}
```

The error is larger with long steps, because the prograde direction runs further ahead in one step.
Before you burn, go back to normal time. You would do that anyway.

> [!NOTE]
> **Different from the original.** This limit is ours. With steps shorter than two seconds it has no
> effect, and the two programs do the same.

## In Orbiter

The original keeps the active programs as bits of a number, `navmode`, and calls them *navigation
modes*. All their laws are in `Vessel::UpdateThrustForces`, the function that also burns the
propellant. The code has a rule for the bits. Prograde, retrograde, normal, antinormal and level end
each other. Kill rotation ends all of them except level, and then both work at the same time. (In
our port level waits until the ship stands still, and continues afterwards.) Hold altitude is
independent.

A module can look at the number first, take some of the bits away, and do the work itself. In this
way the authors of ships replace an autopilot that does not suit their ship.

## In Rust

A number with seven bits has 128 values, and most of them are forbidden. "Prograde and retrograde"
is a value like any other, and only the care of all functions keeps it from existing. In Rust the
rule is in the type:

```rust
{{#include ../../../crates/orbiter-sim/src/autopilots.rs:autopilot}}
```

There is one place for the small thrusters, `turn`, and it holds *one* program. Two directions at
once cannot be written down. The one exception, level that waits for kill rotation, is a field of
this one variant and exists nowhere else. The compiler now checks what the original has to remember.

`Program` is the list from the pilot's view, with one name for each key:

```rust
{{#include ../../../crates/orbiter-sim/src/autopilots.rs:program}}
```

## At work

One system brings all this together. It runs after the pilot's commands and before the engines:

```rust
{{#include ../../../crates/orbiter-sim/src/autopilots.rs:steer}}
```

It is mostly translation. It turns the orbit into the axes of the ship, looks up the torques of the
thruster groups, asks the right law, and holds the "keys" of the six groups. (`Without<Playing>`
leaves out the ships that repeat a recorded flight.) An autopilot has no other way to act than a
pilot has. If you press a key while it works, both of you push, and it takes back what you did as
soon as you let go.

These are the keys, the same as in the original:

| Key | Program |
|---|---|
| `Num 5` | kill rotation |
| `[` and `]` | prograde and retrograde |
| `;` and `'` | normal and antinormal |
| `L` | level |
| `A` | hold the altitude of this moment |

A key starts its program, and the same key ends it. The box in the lower right corner shows what is
on. Try the four experiments of Chapter 7 again, with `]` for the turn. It is a different kind of
flying: you decide *where to*, and the ship does the rest.

> [!NOTE]
> **Different from the original.** Orbiter forgets its autopilots when it saves a scenario. We write
> the numbers of the programs into the line `NAVMODE` and the altitude into `HOLDALT`. The original
> skips both lines when it reads such a file.

## How we know

The laws of the original are in the middle of a function of nearly 180 lines, in a file of nearly
12,000. We cannot compile the function without the whole program. So the oracle cuts out the piece
between two comments with `sed`, puts it into a small class that has just the variables that it
needs, and calls it with 220 random ships. What comes out are the numbers of the real code, not of a
copy:

```rust
{{#include ../../../crates/orbiter-core/src/autopilot.rs:test_toward}}
```

For kill rotation the two do not agree. But the difference is not random. It is exactly twice the
second term, in every case, and that is what a wrong sign does. The test states it:

```rust
{{#include ../../../crates/orbiter-core/src/autopilot.rs:test_stop}}
```

Other tests let the whole simulator fly, because a law can be right and still act on the wrong
thruster. This one turns to the normal with steps of 0.02, 1 and 15 seconds:

```rust
{{#include ../../../crates/orbiter-sim/src/autopilots.rs:test_warp}}
```

## What it leaves out

- Outward and inward. The original has no program for them, and Exercise 4 adds one.
- Programs that a ship brings along, such as the ones of the Delta-glider (Volume 4).
- Ships that are docked together. They turn as one body. The line with `bodies.inertia` in `steer`
  asks for the inertia of the whole, and Chapter 15 explains where it comes from.
- Burns. No program here switches the main engine on or off at the right moment. That needs
  instruments first.

## Summary

- A program that looks only at the error swings forever. It has to look at the rate as well.
- The original first decides how fast the ship should be turning, and then pushes to get this rate.
- Kill rotation stops a ship, and the four directions of the orbit are one key each.
- In prograde flight the ship lies on its side, with its top to the normal.
- A program that only reacts to an error follows a moving goal with a constant delay.
- Long steps need a slower turn. Half of the angle in a step is a safe limit.
- Rules between modes belong in types, not into the care of the programmer.

## Exercises

1. How long does it take at least to stop a ShuttlePB that turns with 100 degrees per second about
   its long axis? And a full Delta-glider that turns with 10 degrees per second about each axis?
   *Hint:* divide the strongest torque of the group by the moment of inertia.
2. By what angle does the nose lag behind the prograde direction in an orbit 400 kilometers high?
   *Hint:* how many degrees does the direction turn per second? It goes around once per orbit.
3. Teach the program for prograde to look ahead, so that it does not lag behind. *Hint:* the
   direction turns with a certain spin of its own. What should the spin of the ship be when the
   angle is zero?
4. Add the directions outward and inward. *Hint:* the direction itself is one line. But look at the
   line with `up.y`. Where is the vertical when the nose points outward, and what does the program
   make of it?
5. For how long can a ShuttlePB stand still above the Moon with a full tank? *Hint:* start with the
   first minute, and then remember that the ship becomes lighter. The equation of Chapter 4 helps.
