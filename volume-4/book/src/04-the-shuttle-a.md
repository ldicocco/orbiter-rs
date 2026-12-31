# The Shuttle-A

The Shuttle-A is a truck. It has a cabin in front, engines behind, and between them a skeleton that
carries six containers. It was made for places with little gravity and no air, such as the Moon and
Mars. On Earth it can lift itself, and with every engine that it has, its cargo as well.

It is also the first ship in this book whose *mass* is interesting. With fuel and cargo it weighs
sixteen times as much as without. That changes how fast it can become, where it can start, and, if
we want it to, whether it can fly straight at all.

And it is a test for us. The panels and the cockpit of the last two chapters were written for one
ship. Nobody knows what such a format is worth until a second ship uses it.

**In this chapter you will learn:**

- how to let an engine sit on a part that moves
- where a freighter can lift its cargo, and what the cargo costs in space
- what happens if cargo counts where it hangs
- how a parachute lands a container, and how fast
- how a ball shows the attitude of a ship, and why it needs two poles
- what a second ship teaches you about a format that was made for one

![The panel of a Shuttle-A with six containers, twelve kilometers above the sea. The gray ball shows the attitude. Below it are the dials that choose its frame, and to the left of it are the levers of the engines on their drums.](../images/screens/ch04-panel.png)

## Three jobs for one engine

Besides its main and hover engines, the ship has two *pods* on its sides, with 385 kilonewtons each.
They turn by 180 degrees.

![The pods of the Shuttle-A in three positions. The same two engines brake the ship, lift it, or push it forward.](../images/ch04-pods.svg)

At the angle $\varphi$ the force on the ship is

$$
\mathbf{F} = F\,(0,\ \sin\varphi,\ -\cos\varphi),
$$

in Orbiter's axes: the second is up, the third is forward. Nobody has to write this formula into the
program. The pods are drawn, and to draw them, they are an animation: a part of the mesh that turns
around an axis by half a circle, with a state between 0 and 1 (Volume 2, Chapter 6). An engine that
sits on this part only has to go with it:

```rust
{{#include ../../../crates/orbiter-core/src/engine.rs:moved}}
```

`change` is the motion of the part since the mesh file, the same one that moves the triangles. So
the picture and the force cannot disagree. The design of the ship says which engine sits where, and
which of its parts the pilot can turn:

```rust
{{#include ../../../crates/orbiter-core/src/ships/shuttle_a.rs:mounts}}
```

The numbers 4 and 5 are engines, and the pods are animations. In the simulation, a small system
looks for ships whose animations have changed, and turns their engines before these push:

```rust
{{#include ../../../crates/orbiter-sim/src/pods.rs:swivel}}
```

There is nothing about the Shuttle-A in it. Every ship may have an engine on a part that moves.

A pod turns with 0.2 radians per second, which is a little more than 11 degrees. A pilot who hovers
and wants to fly away must know what happens on the way:

```text
{{#include ../../code/output/ch04_freighter.txt:17:21}}
```

After a third of the way, the pods have lost only an eighth of their lift and already push with half
of their force. After that, the lift goes quickly. If the pods carry the ship alone, it falls before
they point ahead. So the pilot begins to turn them early, and lets the hover engines take over the
weight.

The buttons and switches of the panel do not set the angle itself. They set a wish, and the pod
follows. The wish moves twice as fast as the pod, and a small yellow mark on the panel shows where
it is:

```rust
{{#include ../../../crates/orbiter-sim/src/pods.rs:tilt}}
```

> [!NOTE]
> **Different from the original.** Orbiter turns the engines at the end of a step, after they have
> pushed. Here they turn first. The difference is one step. And the pods have a key in our program:
> `Alt`+`Numpad 0` turns them ahead and `Alt`+`Numpad .` back. In the original, this is possible
> only on the panel.

## How much can it lift?

A ship leaves the ground if its engines push harder than its weight pulls:

$$
F > (m_\text{ship} + m_\text{fuel} + n\,m_\text{container})\,g .
$$

The ship has 87.2 tonnes with full tanks, and each container has 20 more.

![Acceleration of the full Shuttle-A straight up in a vacuum, with zero to six containers of 20 tonnes. It must be larger than gravity.](../images/ch04-lift.svg)

In a vacuum, the figure allows three containers on Earth with the hover engines, and six if the pods
help. But the Earth has air, and air presses against the exhaust. At sea level these engines lose a
tenth of their thrust (Volume 2, Chapter 4). `ch04_freighter` asks our solar system for the gravity
and the pressure at each place:

```rust
{{#include ../../code/examples/ch04_freighter.rs:lift}}
```

```text
{{#include ../../code/output/ch04_freighter.txt:4:12}}
```

With air, two containers are left for the hover engines. With the pods it is still six, and the last
column shows what that means: the engines push with 1.01 times the weight. The ship starts, but
after ten seconds it is not faster than somebody who walks.

Now look at Venus. Gravity is lower than on Earth, and still the ship stays on the ground without
any cargo. The air there has ninety times the pressure of ours. The thrust of an engine in our model
falls in proportion to the pressure, and it reaches zero at eleven times that of the Earth. Real
rocket engines have the same problem: their exhaust has to push the air out of the nozzle first.
Titan is the opposite. Its air is thicker than ours, too, but the moon is small, and six containers
are no problem.

In space, nothing pulls at the ship, and the cargo costs speed instead. The rocket equation needs
only the masses before and after:

```rust
{{#include ../../code/examples/ch04_freighter.rs:speed}}
```

```text
{{#include ../../code/output/ch04_freighter.txt:14:15}}
```

The first container costs more than a third of the speed, and the last one little. This is how
freight works everywhere: the expensive thing is to go at all.

## Cargo is a number

What does the simulator do when a container is attached? In Volume 2, Chapter 16, a load went where
its carrier went, and the carrier did not notice it. For the original that is the rule, and a ship
that wants to feel its cargo has to add the masses itself. The Shuttle-A does that in its own code,
each time when a container comes or goes.

Here, a design says `feels_loads`, and the simulation does the rest:

```rust
{{#include ../../../crates/orbiter-sim/src/cargo.rs:stow}}
```

`Cargo` is a single number, the sum of the masses. It goes into the mass of the ship, and with it
into every acceleration. In the original this number is all there is. Six containers have their
common center far behind the middle of the ship, and the ship flies as if all of them were in its
center.

Is that good enough? We can compute what it hides. The scenario "Shuttle-A Drop" has a ship with six
containers, 12 kilometers above the sea, which hangs on its hover engines. The center of a loaded
ship is the average of the places, and each one counts as much as its mass:

$$
\mathbf{r}_c = \frac{\sum_i m_i \mathbf{r}_i}{\sum_i m_i} .
$$

```rust
{{#include ../../code/examples/ch04_freighter.rs:center}}
```

![The Shuttle-A from the side. The center of ship and cargo is behind the center of the ship. The hover engine in front has the longer arm, and has to push with only three quarters of its force.](../images/ch04-balance.svg)

The center is 1.88 meters behind the middle. One hover engine is 13 meters in front of the middle
and the other one 13 meters behind it, and so the front one has the longer arm. With equal forces,
it lifts the nose. How much is that? 1.49 meganewtons on an arm of 1.88 meters are 2.8 meganewton
meters. The small thrusters have 4500 newtons each, on arms of 15 meters, and can give 0.135. The
autopilot has no chance.

So we have two answers to the question of what a container does, and both are in the program.
`CargoInPlace` decides:

```rust
{{#include ../../../crates/orbiter-sim/src/cargo.rs:cargo}}
```

`Composite` is the type that we wrote for docked ships (Volume 2, Chapter 15). It takes members with
their masses, places and inertias, and gives one body with its own center and its own axes. A ship
with its cargo is nothing else.

The example flies the scenario in both ways:

```text
{{#include ../../code/output/ch04_freighter.txt:23:33}}
```

The first column is the original. The ship keeps its nose where it was. In the second column the
containers count where they hang, and between the third and the fourth second its nose goes through
the vertical and over to the back. There is air at 12 kilometers, and the pods are running, so the
third column removes both to be sure. It is the balance and nothing else.

The last column is the interesting one. The arms are 14.9 and 11.1 meters long, and
$11.1/14.9 = 0.748$. With the lever of the front engine at 74.8 percent, the ship hangs still. This
is why each hover engine of the Shuttle-A has its own lever, side by side with the other. In the
original there is no reason to separate them.

> [!NOTE]
> **Different from the original.** The rule of the original is the default, because its scenarios
> need it: "Shuttle-A Drop" begins with both levers at the top. With the option `--cargo-in-place`,
> each container counts where it is, for all ships that feel their loads. We thought about binding
> this to the "easy" flight model, but the two have nothing to do with each other. A pilot can want
> simple wings and honest cargo.

## Clamps

A container is held by a clamp. The panel above the head has a button for each of the six, and a
switch that protects them. Nobody wants to lose 20 tonnes because of a clumsy hand.

```rust
{{#include ../../../crates/orbiter-sim/src/cargo.rs:clamps}}
```

The same button takes a container and lets it go. To take one, its hook has to be closer than 0.6
meters. It has to look at the clamp, and its upper side has to be up, both within 26 degrees,
because the cosine has to be larger than 0.9. A container that you want to pick up from the ground
is therefore exactly in its place, or it stays on the ground. The buttons show which clamps are
open, and which ones a hand can open at this moment.

What happens to the speed when 20 tonnes are suddenly part of the ship? In the original, the
container gets the velocity of the ship, and the ship does not notice. If cargo counts where it
hangs, we do it properly. Before and after, ship and container have the same momentum and the same
angular momentum:

```rust
{{#include ../../../crates/orbiter-sim/src/cargo.rs:catch}}
```

`Together` computes these sums, and we know it from the moment when two ships dock.

Letting go is easier. The container keeps the velocity of the place where it hung. If the ship
turns, this is not the velocity of the ship's center, and the container flies off like a stone out
of a sling.

> [!NOTE]
> **Different from the original.** Orbiter takes the first hook that is near enough, in the order in
> which the scenario names the ships. We take the nearest one. Its container also gets the velocity
> of the ship's center, whether the ship turns or not.

## Down by parachute

"Shortly after re-entry, ready to drop the cargo and return to LEO." This is the description of the
scenario, and its idea is a good one: a truck that does not have to land. It brakes until it is slow
enough, drops its containers, and goes back to orbit with much less mass.

A container has two parachutes. It decides by itself when to open them:

```rust
{{#include ../../../crates/orbiter-core/src/parachute.rs:descent}}
```

For eight seconds, nothing happens, so that the lines cannot get into the engines of the ship. Then
the bag waits for the air. The small parachute opens when the dynamic pressure is above 50
kilopascals, and below an altitude of 5 kilometers already above 1. It does not carry much, but it
stops the box from tumbling. Below 3 kilometers the large one opens. When the container touches the
ground, both are gone.

For the physics, a parachute is a wing with much drag and no lift. For the picture, it is a second
mesh. The first container of the scenario falls like this:

```text
{{#include ../../code/output/ch04_freighter.txt:35:41}}
```

![A container on its large parachute, above the runway of Cape Canaveral.](../images/screens/ch04-parachute.png)

On the large parachute, drag and weight are soon in balance. From $mg = \tfrac12\varrho v^2 c_D A$
follows

$$
v = \sqrt{\frac{2mg}{\varrho\,c_D A}} .
$$

The product $c_D A$ is 62.5 square meters here, and at sea level this gives 71.6 meters per second.
The container arrives with 72.5, because it always lags a little behind: the air becomes denser on
the way down, and the speed that belongs to it lower.

72 meters per second are 260 kilometers per hour, and nothing in the container survives that. Look
at the picture: two canopies carry the box, and they are much larger than 62.5 square meters. The
mesh and the number in the code do not fit together. We keep both, because they are those of the
original, and Exercise 3 asks how large the parachute would have to be.

## A ball for the attitude

The Delta-glider has an artificial horizon. It is made for an airplane, and it answers one question:
where is down? In space there are other questions. Does the nose point along the orbit? Am I aligned
with the station? For these, the Shuttle-A has a ball, like the Apollo capsules and the real Space
Shuttle.

The ball carries a grid of all directions. It does not turn with the ship. The ship turns around it,
and what the pilot sees in the middle of the ball is the direction of the nose. The first question
is: a direction measured against what? The pilot chooses with a dial.

```rust
{{#include ../../../crates/orbiter-core/src/ball.rs:yardstick}}
```

Each of these frames is three perpendicular directions: right, up and ahead. For most of them we
know only one direction exactly and a second one roughly. The nose of the frame "orbit" is the
velocity. Its upper side is "away from the planet", but on an ellipse this is not perpendicular to
the velocity. Two cross products repair that:

```rust
{{#include ../../../crates/orbiter-core/src/ball.rs:axes}}
```

If the frame is a matrix $\mathbf{R}$ and the ship another one, $\mathbf{S}$, then
$\mathbf{R}^{-1}\mathbf{S}$ is the ship as seen from the frame. Out of these nine numbers we take
three angles, and with the angles we turn the ball:

```rust
{{#include ../../../crates/orbiter-core/src/ball.rs:ball}}
```

Why the detour? The product of the two matrices would be enough to turn the ball. But the pilot
reads the angles as numbers, can add something to each of them, and sees how fast they change. They
have to exist anyway.

Angles have a weakness. On a globe, longitude means nothing at the poles, and near them it changes
wildly when you walk a few steps. A ball has the same two places. With poles above and below, a ship
whose nose goes through the zenith sees its yaw jump by 180 degrees. So there is a second layout,
with the poles at the sides. A ship that turns over its nose, from flying forward to flying
backward, never comes near them. But a ship that turns to the side does. No layout is without poles.
What one can choose is where to have them.

Two red needles lead to a goal: a direction of the frame, a station, or the velocity relative to the
station. They show where the goal would be on the glass if the ball were a window. Fly the needles
into the middle, and the nose points to it. The ball itself takes its time. It turns by at most 3
radians per second, because the one in the original does, and because a ball that jumps cannot be
read.

> [!NOTE]
> **Different from the original.** The marks at the edge of the ball can show how fast the three
> angles change. In Orbiter they jump to the end when a ship passes north, because 359 and 1 are far
> apart as numbers. Ours take the shorter way around. And for the frame "NAV", runways count as
> stations here, too.

## The second ship

Now to the test. The panel of the Delta-glider was a table of elements, and each of them had two
lists: what it shows, and what a hand does there. Can the same types describe a panel that somebody
else has designed?

Here is the part for the angles of the pods, with two needles, three buttons with lamps, and two
switches:

```rust
{{#include ../../../crates/orbiter-sim/src/panels/shuttle_a.rs:pods}}
```

It reads like the table of Chapter 2, and nothing in the code that draws or in the hand had to know
about pods. That is the good news. The rest of the test is a list of what was missing:

| The Shuttle-A has | The format needed |
|---|---|
| a panel without a mesh file | a mesh made in code, `Form::Made` |
| levers on drums that stick out of the panel | `Change::Drum` |
| other tapes, and a ball | `Face::Strip`, `Face::Globe` |
| switches that show a setting and not a device | `Reading::On` |
| buttons that count faster and faster while you hold them | `Act::Repeat` |
| pictures with 16 bits for a pixel | another way to read a file |
| areas and dark letters on a glass | another way to paint |

Seven gaps are not a small number. The format was made for one ship. But look at which kind they
are. Each one is a new variant of an enum or a new function. In the tables of the Delta-glider, only
two places changed: its meshes now say that they come from a file, and its lamps are optional,
because the Shuttle-A has none. The compiler showed every `match` that had to learn something new.
That is what we can expect of a good format: not that it is complete, but that it grows at its
edges.

The first row is the strangest. The original builds this panel in C++: it reserves an array of
corners, and every instrument writes its own into it. We do the same with a small tool:

```rust
{{#include ../../../crates/orbiter-sim/src/panels/workbench.rs:workbench}}
```

An instrument puts its corners on the bench and gets back their numbers, and with these it can say
later which corners are to move. The Delta-glider has the numbers in its table, because somebody
wrote them into a file. Here nobody ever sees them.

The levers are little sculptures. The original draws a handle with ten triangles on a drum that
turns behind the panel, and computes where an eye two thousand pixels in front of it would see each
corner. For an eye at $\mathbf{e}$ and a corner at $\mathbf{p}$, the point on the panel, where
$z = 0$, is

$$
\mathbf{e} + \frac{e_z}{e_z - p_z}\,(\mathbf{p} - \mathbf{e}).
$$

This is the whole of perspective in one line, and it is the same division that a graphics card does
for every corner of every ship.

## The cockpit

The virtual cockpit is in the mesh of the ship. It has one seat and a narrow window, and its panels
hang around the pilot: the displays in front, the clamps and doors above the head.

![The virtual cockpit of the Shuttle-A. The instruments between the displays are sheets that the program paints. In the row above the left display, the button HLEVEL is lit.](../images/screens/ch04-cockpit.png)

There is no ball here, and there are no tapes. This cockpit uses an older technique than the panel,
and its instruments work in another way. In the original, they are pictures. When something changes,
a function copies pieces of one bitmap into another one: a needle, a digit, a lit button. For us,
each of them is a sheet, as the texts of Chapter 2 are, and a sheet is a sketch of lines, letters
and areas:

```rust
{{#include ../../../crates/orbiter-sim/src/panels/shuttle_a/room.rs:sheets}}
```

The `piece` says which part of the picture of the mesh the sheet covers, in the pixels of the
original.

> [!NOTE]
> **Different from the original.** The mesh has a switch for the inner door of the airlock, but the
> code of the original has forgotten to connect it. Ours works. Around the displays, a hand has to
> be where the picture shows the button; in the original, the lower half of the last button does
> nothing. The window for the legs says UP and DOWN, where the original writes CLOSED for legs that
> are down. On the flat panel, the buttons beside the right display listen on their whole width, and
> a dial has a left side that turns it back and a right side that turns it on. The window for the
> propellant shows the $\Delta v$ of the rocket equation. The original multiplies the share of the
> fuel by the speed of the exhaust, and says beside it "fix this".

## In Orbiter

The ship is in `Src/Vessel/ShuttleA`. `ShuttleA.cpp` has the flight model, the cargo and the virtual
cockpit, and each instrument of the flat panel has a file of its own. The container is a vessel of
its own in `ShuttleA_PL`. The models of the ship and of the Delta-glider were made by Roger "Frying
Tiger" Long, and the cockpit by Radu Poenaru. Next to the amount of fuel, the code has the remark
"oau !?", which tells you that the numbers of a ship are sometimes a matter of taste.

Our ship is `orbiter-core/src/ships/shuttle_a.rs`. The ball is `ball.rs`, the parachutes are
`parachute.rs`, both in the same crate. `orbiter-sim` has `pods.rs`, `cargo.rs` and `parachutes.rs`,
and in `panels/` the files `shuttle_a.rs`, `workbench.rs` and `ball.rs`.

> [!NOTE]
> **Different from the original.** Our ship stands on all four ends of its skids. The original lets
> every ship stand on its first three points, and leans the Shuttle-A until something wakes it. Its
> first three skids have friction to the side only, and slide ahead as if on ice; ours have friction
> in all directions. The flames of the thrusters that bank the ship point the other way, to where
> their gas goes.

## At work

Start "Shuttle-A/Shuttle-A Drop", press `F8` until you see the panel, and `Ctrl` with the arrow up
for the panel above the head. Turn the switch from SAFE to ARM, and press the buttons of the
containers. `F3` takes you to one of them, and `F1` outside. The keys do the same: `Alt`+`C` for the
safety, and `Alt` with `1` to `6` for the clamps.

Then try the same with honest cargo:

```sh
cargo run --release -- --scenario "Shuttle-A/Shuttle-A Drop" --cargo-in-place
```

You have about two seconds. Pull the lever of the front hover engine down by a quarter of its way,
and drop the containers in pairs, one on the right and one on the left. Begin with the two at the
back. The other four balance each other, and both levers can be at the same height again.

"Shuttle-A/Shuttle-A Launch" has a ship at Habana with six containers. Its description says that you
should just about be able to reach a low orbit before you run out of fuel. The pods have to lift at
first and push later. Now you know when to turn them.

## How we know

**The ship.** The oracle runs the original's own functions for the drag of the hull and of the
parachutes, for the directions of the pods, and for the decision when to open a parachute. Ours
agree, most of them to the last digits.

**The ball.** The oracle has 16 attitudes, in four frames and both layouts, and the test compares
the angles and the places of the needles on the glass. A second test does not need the original.
Wherever a ship points, the place of the ball that belongs to this direction has to be in front of
the pilot, and the ball may be turned but never mirrored:

```rust
{{#include ../../../crates/orbiter-core/src/ball.rs:test_ball}}
```

**The cargo.** A ship with three containers loses one, and has 20 tonnes less. A single container on
the left turns the ship to the left when the main engines burn. And a container that is caught while
it moves and turns leaves the sum of all momenta as it was.

**The hand.** The buttons for the ball count faster and faster. A test holds one and measures the
pauses:

```rust
{{#include ../../../crates/orbiter-sim/src/panels/shuttle_a/tests.rs:test_repeat}}
```

Another test sits in the cockpit, looks at each switch, and makes sure that no other one is in front
of it and that an arm is long enough. It also knows what is on the flat panel and not in the
cockpit, so that nothing can get lost without somebody noticing.

## What it leaves out

- **Other cargo.** A container has 20 tonnes, whatever is in it. A scenario cannot say anything
  else, and neither can the original.
- **The inertia of cargo that is only a number.** It grows in proportion to the mass, as if the
  cargo were spread over the whole ship like its steel. With honest cargo, a full ship with six
  containers is by a third easier to turn over its nose.
- **A landing that the cargo survives.**
- **An autopilot that knows its cargo.** With honest containers, a program could set both levers of
  the hover engines, and Exercise 4 has all that it needs. With Chapter 11, you can write it as a
  script.
- **The layout of the ball on the panel.** There is no switch for it, in the original either. A
  scenario can choose it.

## Summary

- An engine can sit on a part that moves. The motion that turns the triangles turns the force, too.
- A ship can start if its thrust is larger than its weight. In air, the thrust falls with the
  pressure; on Venus, these engines give nothing.
- In space, cargo costs $\Delta v$. The first container costs the most.
- In the original, cargo is a number that is added to the mass. If it counts where it hangs, the
  center of mass moves, and equal engines turn the ship over. The lever of the front one has to be
  at 75 percent.
- Drag and weight in balance give the speed on a parachute. It falls with the square root of the
  area.
- Three angles always have two poles, where one of them means nothing. A second layout moves the
  poles somewhere else.
- A format proves itself with the second user. Seven things were missing, and they changed the first
  tables in two places only.

## Exercises

1. On Earth, the hover engines alone cannot lift six containers and a full tank. With how much fuel
   in the main tank could they? For how many seconds would it last? *Hint:* The 2.7 tonnes in the
   tank of the small thrusters stay. At sea level the engines have 1355 kilonewtons, and they burn
   $F/v$ with their force and their speed of exhaust in a vacuum, 1490 kN and 33 km/s.
2. A full Shuttle-A without cargo hovers above the Moon on its pods, at full power. At which angle
   do they carry exactly its weight, and how fast does the ship accelerate ahead? *Hint:*
   $F\sin\varphi = mg$, and there are two such angles.
3. How large would $c_D A$ have to be for a landing with 5 m/s? A real parachute has a drag
   coefficient of about 1.5; how wide would it be? How fast would the container be on the two
   canopies of the picture, which are 25 m wide? And how fast is it on Mars, where the air has
   0.0200 kg/m³? *Hint:* The area grows with $1/v^2$.
4. Programming: there are 64 ways to load the six clamps of a full ship. With how many of them can
   the small thrusters keep the ship level while both hover levers are at the top? With how many, if
   each hover engine has its own lever? *Hint:* The number of a way, written in binary, says which
   clamps are loaded. Two thrusters with 4500 N on arms of 15 m control the pitch, and two on arms
   of 6 m the bank.
5. The nose of a ship points 85° up. It moves to the side by 1°. How much does the yaw change with
   the poles above and below, and how much with the poles at the sides? *Hint:* A step to the side
   is $\cos\theta$ times the step in longitude.
6. Programming: a ship with honest cargo hovers without air, its front lever at 74.8 percent, with
   the autopilot HLEVEL on. One second later, the first container falls. Can the autopilot hold the
   ship? Predict it, and then try it. *Hint:* `switch_clamp` lets it go, and `System::without_air`
   takes the air away.
