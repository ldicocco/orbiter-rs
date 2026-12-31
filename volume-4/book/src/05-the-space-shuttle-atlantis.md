# The Space Shuttle Atlantis

All ships so far had engines from the future. A Delta-glider flies to the Moon with a few tonnes of
fuel, and the Shuttle-A lifts 120 tonnes of cargo and itself. The Space Shuttle is different. It
flew, 135 times, and its numbers are real. Its main engines throw their gas out at 4.4 kilometers
per second, and no chemical engine does this much better. So most of what stands on the pad is there
to be burned.

In Orbiter the shuttle is a ship in four pieces: an orbiter with wings, a tank, and two boosters.
Each is a vessel of its own. They start as one body. On the way the boosters leave, and later the
tank. All that time an autopilot has to balance a stack whose center of mass moves by meters.

The original has this autopilot, and its source is a pleasure to read. We port it here, and then we
do something new in this book: we compare a whole flight with one that the original has recorded.

**In this chapter you will learn:**

- why a rocket for orbit is mostly fuel, with the numbers of a real one
- why engines must push through the center of mass, and how a computer finds it without looking
- how an autopilot flies into orbit from a table with twenty rows
- how several ships become one, and come apart in flight
- how to find the angles of a robot arm by trying
- what a recorded flight can prove, and what it cannot

![The shuttle one minute after its launch, ten kilometers above the coast of Florida. It flies on its back.](../images/screens/ch05-launch.png)

## Two thousand tonnes

`ch05_shuttle` starts the scenario "Atlantis Ascent AP" of the original and weighs what stands on the
pad:

```text
{{#include ../../code/output/ch05_shuttle.txt:1:6}}
```

![The masses of the Space Shuttle at launch, as in the original's source. Of 2028 tonnes, 91 are the orbiter.](../images/ch05-masses.svg)

The orbiter of this scenario carries a satellite of five tonnes, which the figure leaves out. Of the
2033 tonnes on the pad, 1746 are propellant. That is 86 percent. When the main engines stop, eight
minutes later, only 153 tonnes are left.

At launch, the two boosters and the three main engines push with 28.4 meganewtons, and the boosters
give 82 percent of it. The thrust is 1.43 times the weight. That does not sound like much, and it
does not have to be. In every second the shuttle burns eleven tonnes, and with the same thrust it
becomes faster and faster.

The boosters are solid rockets. Nobody can throttle them. How they burn was decided when their
propellant was poured, and it is a table:

```rust
{{#include ../../../crates/orbiter-core/src/ascent.rs:thrust}}
```

`read` draws straight lines between the rows. Between 22 and 50 seconds the boosters lose a quarter
of their thrust, and the main engines go down to two thirds from 42 to 70 seconds. Both do it for
the same reason. The shuttle is now so fast, and the air still so dense, that the pressure of the
wind is at its highest. The propellant was given a shape that burns more slowly just then.

![The acceleration that the crew feels during the ascent. The engines are throttled twice: once to protect the ship from the air, and at the end to protect the crew.](../images/ch05-acceleration.svg)

At the end, there is another limit. The tank is almost empty. The three engines that had to push
almost 700 tonnes after the boosters were gone now push 200. The people inside, and much of the
ship, are made for 3 g. So the autopilot measures how the speed grows and pulls the levers back:

```rust
{{#include ../../../crates/orbiter-core/src/ascent.rs:limiter}}
```

The first term looks at the error: too much acceleration, less thrust. The second one looks at how
the acceleration changes, and calms the first one down. We know this pair from the autopilots of
Volume 2, and we will meet it twice more in this chapter.

It is not exactly 3 g that the crew feels. The limiter knows only the speed over the ground, and
29.5 m/s² are a round number for it. An accelerometer shows 3.15 g, because the engines carry a part
of the weight as well.

## Four ships in one

The boosters hang on the tank, and the tank hangs on the orbiter. They use docking ports, like a
station and its visitors, and from Volume 2, Chapter 15, we have all the physics: docked ships are
one rigid body with the mass and the inertia of all.

What is new is that their *roles* change. The orbiter knows how far the flight is:

```rust
{{#include ../../../crates/orbiter-sim/src/stack.rs:stages}}
```

Almost everything follows from the stage. As long as there is a tank, the lever for the main engines
moves the three large ones, and they drink from the tank of another ship. After that the same lever
moves the two small ones beside the fin, which have their own tank. The small thrusters work only in
space, the rudders only in air, and the wheels stay inside as long as the tank hangs in front of
them. A single function, `arrange`, sets all of this whenever a stage begins, and it does the same
when a scenario begins in the middle of a flight.

For an engine that drinks from another ship, we need one component. `FedBy(tank)` holds an entity,
and the system that burns propellant does not ask to whom this tank belongs.

After 126 seconds the boosters leave:

```rust
{{#include ../../../crates/orbiter-sim/src/stack.rs:boosters}}
```

To separate them means to undock them. But two boosters that are just let go stay beside the tank,
and both still burn a little. So in each of them a charge of three meganewtons goes off for half a
second, and pushes it to the side and away from the orbiter. Then its nozzle turns, too. The charge
burns the propellant of the booster with an invented exhaust speed of 10,000 kilometers per second.
It has to come from somewhere, and in this way the booster loses only 150 grams.

The order in this function matters. A charge on a booster that is still docked would push the whole
stack. And the engines may get their new angles only after the boosters are gone, because the center
of mass has jumped.

> [!NOTE]
> **Different from the original.** The key `J` throws away what the shuttle needs least. Orbiter
> remembers it on the pad and drops the boosters when they burn; here nothing happens there. The
> small engines work until the landing, also in a flight that begins in the air. On the pad, bolts
> hold the shuttle until the boosters burn; the original has none. And a charge that burns for half
> a second counts for half a second, however long the step is.

A scenario may name only the orbiter. `complete` adds the tank and the boosters that belong to its
stage, because every shuttle on a pad has them.

## Pushing through the center of mass

The main engines sit at the tail of the orbiter. The tank with all their propellant hangs below its
belly, and when it is full it is eight times as heavy as the orbiter. If the engines pushed along
the orbiter, the whole stack would turn head over heels. So they are tilted, until the line of their
thrust goes through the common center of mass.

![The orbiter with its tank after the boosters have left, seen from the side. As the tank empties, the center of mass moves toward the orbiter, and the engines follow it.](../images/ch05-balance.svg)

The condition is that all torques cancel:

$$
\sum_i \mathbf{F}_i \times (\mathbf{r}_i - \mathbf{r}_c) = \mathbf{0} .
$$

We can compute it. The parts of the shuttle are designs, and each design knows its engines, its
ports and its masses:

```rust
{{#include ../../code/stack.rs:torque}}
```

```text
{{#include ../../code/output/ch05_balance.txt}}
```

At liftoff, three degrees are enough. The boosters give most of the thrust, and they push almost
through the center anyway. Without them it is 17 degrees, and when the tank is empty, 9. The last
column shows why this cannot wait: with engines that push straight ahead, the nose would fall by 13
degrees in a single second.

Does the program look into this table? No. It does not even know where the center of mass is. It
only looks at how the shuttle turns:

```rust
{{#include ../../../crates/orbiter-core/src/gimbal.rs:follow}}
```

If the nose rises and should not, the engines turn a little in one direction, and as long as it goes
on, they turn further. This is the same pair of terms again: the error, and how fast it changes.
Because the angles are *added* in each step, the engines stop turning only when there is no error
left, and then the thrust goes through the center. Let us see if they find the right place. This is
the log of our flight, and the column `tilt` is what the computer has set:

```text
{{#include ../../code/output/ch05_shuttle.txt:9:27}}
```

After 140 seconds, when the tank is still three quarters full, the engines are at 17.2 degrees. The
table says 17.3. Nobody has told them.

The log hides one thing. After about 290 seconds the engines begin to tremble: in one step they turn
by a third of a degree, in the next one back. Look at the line for `pitch` in the function. It turns
the engines by a part of the angular acceleration in *each step*, and never asks how long a step is.
As long as the stack is heavy, this is a gentle correction. The same angle turns a lighter stack
faster, and at some moment the correction is larger than the error, so that the next step has to
correct the correction. `FASTEST` keeps it small, and the nose does not notice. The original has the
same formula. In our log you see the mean of two steps.

Yaw and roll work in the same way. For a roll, the engine on one side points up and the one on the
other side down.

> [!NOTE]
> **Different from the original.** In the function above, the angles for yaw and roll grow by a
> fixed part of the error. The original adds this part in every frame. On a computer that draws 120
> frames per second, its engines turn twice as fast as on one with 60. Ours never turn faster than
> the original's with 60. And before the first step, Orbiter writes the sine of 2.3 degrees into a
> variable for an angle. The engines correct this in a moment, and here it is an angle.

## Flying from a table

Now to the way. A shuttle cannot fly to orbit as a Delta-glider does, with a pilot who watches and
corrects. It has fuel for one way only. This way was computed before, and the autopilot flies it
from a table: the time, and the angle of the nose above the horizon.

```rust
{{#include ../../../crates/orbiter-core/src/ascent.rs:aim}}
```

The table looks strange if you read it together with the last section. After 340 seconds the nose
points two degrees above the horizon, and yet the shuttle still climbs. The reason is the tilt. The
shuttle flies on its back, with the tank above it. The engines push toward the tank, and so the
thrust points 16 degrees higher than the nose.

![The altitude of the shuttle during the ascent. For two minutes it hardly climbs: its speed grows, and that is what an orbit needs.](../images/ch05-ascent.svg)

After 345 seconds it turns around, and at the end it flies with its head up. The thrust now points
16 degrees *lower* than the nose, and to fly the same way as before, the nose has to go up by twice
the tilt. `TILT` in the function does this. The original's constant is 15.1 degrees. It is not
exactly right at any moment, but the table is made for it.

Which way is "ahead"? You choose the azimuth of the launch, and that decides the plane of the orbit.
From a pad at the latitude $\varphi$ with the course $\beta$ follows

$$
\cos i = \cos\varphi\,\sin\beta ,
$$

where $i$ is the inclination. The factor $\sin\beta$ is never larger than one, so no launch from
Florida leads to an orbit with less than 28.6 degrees, the latitude of the pad. But the course is
not the azimuth of the launch. The pad already moves to the east with 408 meters per second, and
this counts, too:

```rust
{{#include ../../../crates/orbiter-core/src/ascent.rs:inclination}}
```

During the flight the course changes. A great circle that begins to the east bends to the south. The
autopilot keeps the circle, not the course:

```rust
{{#include ../../../crates/orbiter-core/src/ascent.rs:plane}}
```

Now we know where the nose shall point. One function is left: how fast shall the shuttle turn to get
there?

```rust
{{#include ../../../crates/orbiter-core/src/ascent.rs:rates}}
```

For five seconds nothing turns, because the tower is near. Then the shuttle rolls until its back
looks to where the flight goes, and the nose sinks over the back. So from now on it flies upside
down. Until 35 seconds only the roll keeps the direction. After that the yaw does it, and the roll
keeps the back down.

So the autopilot has three floors. The table says where to point. `rates` makes a spin out of it.
And `follow` turns the engines until the shuttle has this spin. Each of them knows only the one
below. You can replace the table, and the other two need not know it.

There is one trap. The computer sees how the shuttle turns only once in a step, and it compares this
with the last step. If a step is long, its answer comes late. Whoever lets the time run ten times
faster on a computer with 60 frames per second gets steps of a sixth of a second, and the shuttle
misses its orbit. We cut such a frame into shorter steps:

```rust
{{#include ../../../crates/orbiter-sim/src/stack.rs:short}}
```

The other ships so far are content with longer steps. While a shuttle climbs, the whole world takes
the short ones with it. Exercise 6 shows what longer steps do to the orbit.

## Into orbit

This is the rest of the log:

```text
{{#include ../../code/output/ch05_shuttle.txt:9}}
{{#include ../../code/output/ch05_shuttle.txt:28:40}}

{{#include ../../code/output/ch05_shuttle.txt:42:48}}
```

Look at the last column, the lowest and the highest point of the orbit. For almost eight minutes,
the lowest point is thousands of kilometers inside the Earth. This is normal. A stone that you throw
has such an orbit, too.

Watch what happens between 440 and 494 seconds. The highest point jumps from 122 to 350 kilometers,
and then the engines stop, because 350 was the goal. There are still 27 tonnes in the tank. The
lowest point is 376 kilometers below the ground, and this is on purpose. Ten seconds later the tank
leaves, and it stays on this orbit. It comes back into the air on the other side of the world and
burns up.

The orbiter would do the same. It has a quarter of an hour until it reaches the highest point, and
there its two small engines lift the lowest one. This takes 400 seconds and costs seven tonnes of
propellant, for a $\Delta v$ of 230 meters per second.

The orbit does not become quite round. The best place for this burn is the highest point, half of it
before and half of it after. But the autopilot begins only 70 seconds earlier, and most of the burn
comes too late. It stops when the orbit would begin to become longer again. We have kept this.

Of 2029 tonnes that left the pad, 89 are in orbit. Of these, five are the satellite.

> [!NOTE]
> **Different from the original.** The plane of the flight always goes through the pad. The original
> computes it when somebody opens the display of the autopilot, and if that happens in flight, it
> goes through the place where the shuttle is.

## The front seats

![The commander's seat during the ascent. The left display belongs to the autopilot. In front of the window is a glass for the head-up display.](../images/screens/ch05-cockpit.png)

The cockpit has three places: for the commander, for the pilot, and for whoever works with the
payload. It uses the format of Chapter 3, and again the format had to learn something.

A *glass* belongs to a chair now. In the Delta-glider only the pilot has one. Here both seats in
front have their own, and a head-up display must be drawn on the one through which you look. The
person at the back has none and looks the other way, so a chair has a direction as well.

There are ten displays with only five buttons each, and a sixth one that shows the next five
functions. The display of a Delta-glider has twelve. We wrote our displays with a list of functions
and a list of buttons (Volume 2, Chapter 10), and nothing in them had to change. Only the list of
all functions shows keys where it would show buttons.

One of the displays is new. `AscentAP` belongs to the shuttle, and a Delta-glider does not have it.
Every kind of display can say for which ships it is made. On the pad you choose the azimuth and the
altitude, and it shows the inclination that follows. In flight it compares what is with what should
be.

> [!NOTE]
> **Different from the original.** In Orbiter each seat has buttons only for the displays in front
> of it. Here you can reach whatever you see. The original writes "ACT" in black on a white field;
> our displays are made of light, and it is white in a frame. The time never shows 60 seconds. The
> page with the angles of the engines turns the right booster round in both directions, because it
> hangs on the tank the other way round. The brightness of the displays cannot be changed.

## A panel with eleven switches

![The view from the back of the cockpit through the window into the payload bay. The satellite Carina is in its cradle.](../images/screens/ch05-bay.png)

The doors of the payload bay have to be open in space. The radiators on their inner sides are the
only way for the ship to get rid of its heat. They are operated from the panel R13L, on the right
side behind the pilot. The original has built it from the real one, and it does not make it easy.

Two switches enable the two motors of the doors, and only if both are on, a third one opens them. In
the same way, two systems with power have to agree about the latches of the radiators and about the
radiators themselves. A single switch in the wrong position stops everything. Somebody who bumps
against the panel cannot start anything.

What can hit what is another question, and it is part of the ship:

```rust
{{#include ../../../crates/orbiter-core/src/ships/atlantis.rs:switches}}
```

The doors do not move as long as the antenna or a radiator is outside. The antenna and the radiators
need open doors. A radiator can leave its door only if the latches are open, and it can always go
back. These rules hold for the panel and for the keys, because both end in the same function.

## The arm

In the bay, on the left side, lies an arm of 16 meters. Robert Conley wrote it for the original, and
the astronaut of the next section as well. It has six joints, and each one carries the rest:

```rust
{{#include ../../../crates/orbiter-core/src/ships/atlantis.rs:arm}}
```

For us it is an animation with parents, like the wheels of a Delta-glider. The hand is a point where
something can be attached (Volume 2, Chapter 16), and this point has to go with the last part. We
have solved the same problem for the pods of the Shuttle-A.

You move one joint after the other, and slowly. To know where the hand is for six angles is easy.
The program does it for every picture. The opposite is what you need: *I want the hand there, which
angles do I need?* This is called *inverse kinematics*. For some arms there is a formula. Here is a
way that works for every arm, and that needs only the easy direction:

```rust
{{#include ../../code/arm.rs:search}}
```

It does what you would do at the controls. Turn a joint a little. Better? Leave it. Worse? Try the
other direction. If no joint makes it better, use smaller steps.

The number `per_radian` needs an explanation. The hand has to be at the right place, and it has to
come from above. These are two wishes, in meters and in radians, and to compare them we need a rate
of exchange. With a small one, the search runs into a trap: the hand is in the right place and comes
from the side, and every single joint makes it worse. With four meters per radian it finds the way
(Exercise 5).

![The arm from the side, folded and with its hand at the satellite.](../images/ch05-arm.svg)

`ch05_arm` searches the angles for the satellite in the bay, and then turns the joints in the
simulator, one after the other:

```text
{{#include ../../code/output/ch05_arm.txt:9:21}}
```

Four minutes for a few meters. A joint covers half a percent of its range in a second. Nobody wants
to swing a telescope of eleven tonnes quickly.

When the hand closes, the clamp in the bay opens first, so that the satellite never hangs on two
places. When it opens and the satellite is close to its place in the bay, the clamp takes it. In
between, the satellite is a load of the shuttle, and its mass counts.

![The arm has lifted the satellite Carina out of the payload bay.](../images/screens/ch05-arm.png)

## A walk

With the key `E`, an astronaut leaves the shuttle. This is a new ship in the middle of the flight,
and we wrote what it needs when we loaded scenarios: the class `Nasa_MMU` is read, a vessel appears
at the upper docking port, and the keys belong to it from now on. If the astronaut docks at the port
again and presses `E`, the ship disappears.

The *Manned Maneuvering Unit* was an armchair with 24 jets of cold nitrogen. Six of them sit in each
corner:

```rust
{{#include ../../../crates/orbiter-core/src/ships/mmu.rs:jets}}
```

Each jet has 1.5 newtons. Four of them give an astronaut in a suit and with the chair, together 212
kilograms, about three centimeters per second in every second. Be patient, and think early about how
to stop.

> [!NOTE]
> **Different from the original.** In Orbiter, two jets of the last corner are four centimeters too
> low. Whoever flies to the right begins to roll.

## In Orbiter

The shuttle is in `Src/Vessel/Atlantis`, with a folder for each of the three parts. `Atlantis.cpp`
has 2,400 lines, and the autopilot with its display is in `AscentAP.cpp`. The curve of the boosters
comes from the report about the accident of Columbia, as a comment says. The astronaut is in
`Src/Vessel/MMU`.

One file, `Common.cpp`, says "All rights reserved", and not "MIT license" like the others. It
contains the numbers of the smoke behind the boosters. We did not copy them. Ours are chosen by eye.

In our program, the ship is in `orbiter-core/src/ships/atlantis.rs`, the autopilot in `ascent.rs`,
and the angles of the engines are in `gimbal.rs`. In `orbiter-sim`, `stack.rs` knows the stages,
`ascent.rs` flies, `arm.rs` moves the arm, `bay.rs` has the panel with the switches, and
`panels/atlantis.rs` is the cockpit.

## At work

Start "Demo/Atlantis Ascent AP". You sit on your back on the pad, and the left display shows the
plan of the flight. `Left Shift`+`L` is the button "Launch", and four seconds later the boosters
burn. With `F1` you see it from outside, and `T` lets the time run faster. When the boosters or the
tank leave, the clock goes back to normal, and you can watch them.

After nine minutes you are alone. Open the doors with `K`. For the arm and the satellite, start
"Space Shuttle Atlantis/Atlantis cockpit" and press `Ctrl`+`Down` for the place at the back.

"2026 Edition/Space Shuttle to ISS" is a flight that the original has recorded, with texts that
explain every step. Our program will play it in Chapter 8. Today, the shuttle of this scenario
stands on its pad and waits for you.

## How we know

**The formulas.** The oracle runs the original's autopilot: its two tables, the limiter with a tank
that becomes empty, the plane, the inclination, and the angles of all engines through 200 steps.
Ours agree to at least nine digits. The test of the limiter is a small flight of its own:

```rust
{{#include ../../../crates/orbiter-core/src/ascent.rs:test_limiter}}
```

**The parts.** A shuttle in empty space loses its boosters, and both fly away to the side and never
touch the tank. The charge gives a full booster 2.546 meters per second, in short and in long steps.
A flight that is saved while the boosters burn goes on from the file and arrives.

**The whole flight.** All this proves that the pieces are right. Do they fly together as in the
original? For most things in this book we could not ask. Here we can. "Space Shuttle to ISS"
contains files with the place and the attitude of the shuttle, second by second, as Orbiter flew it.
Our shuttle starts from the same pad with the same load, a module for the space station:

```text
{{#include ../../code/output/ch05_recording.txt:1:15}}
```

The heading is a good sign. Both flights go to the southeast, follow the same circle to a tenth of a
degree after the first minute, and turn around at the same time. The nose follows the same table.
But the speed is wrong from the beginning. After 40 seconds, theirs is faster by a seventh.

It would be easy to look for a mistake now, and to "correct" the thrust until the numbers fit. First
look at what else is in the recording:

```text
{{#include ../../code/output/ch05_recording.txt:17:38}}
```

A line appears whenever an engine changes. The recorded shuttle goes to full thrust and has no other
line until the end. It does not spare itself in dense air, and it does not know the limit of 3 g.
The source that we port does both. The engines also run too long. The 728.7 tonnes in the tank last
497 seconds if three engines burn 1466 kilograms per second, and theirs burn for 511. So this must
have been an older shuttle, with other engines and another autopilot. The date in the files is from
the year 2010.

What does the comparison prove? The order of all events agrees, and their times: the boosters after
126 seconds, the tank ten seconds after the engines, and a first burn of the small engines twenty
seconds after that, which our source asks for, too, if the tank runs dry too early. The circle over
the ground agrees. The speeds cannot agree, and they do not. We leave the engines as they are,
because they are those of the source, and the test with the oracle is the stricter one.

## What it leaves out

- **The air around a shuttle that comes back.** The heat and its glow are missing, as in Chapter 1.
- **Two windows.** The original has one for the autopilot, one for the panel R13L and one for the
  arm. The window for the arm comes in Chapter 7. For the others there are a key and the panel
  itself.
- **An arm that hits something.** It goes through the doors, and through the satellite.
- **Failures.** The real shuttle had plans for an engine that stops on the way. Here, nothing
  breaks.
- **An autopilot for the way back.** You can fly it by hand, as a glider (Volume 3, Chapter 13).

## Summary

- Of 2029 tonnes on the pad, 89 reach the orbit. The rest is propellant and what it was in.
- The engines are throttled twice: in dense air because of the pressure, and with an empty tank
  because of the acceleration.
- Engines have to push through the center of mass. A computer that only looks at how the ship turns
  finds the angle by itself.
- The ascent is a table with angles, a rule that makes a spin out of an angle, and a rule that turns
  the engines. Each knows only the one below it.
- A shuttle does not fly to where its nose points. The thrust is 16 degrees beside it.
- Parts that leave are ships that undock. What an engine or a lever does then follows from the
  stage.
- If you can compute where a hand is, you can search the angles for a place where it should be.
- A recording proves only what was recorded. Look at its version before you correct your program.

## Exercises

1. Add up the acceleration that the crew feels, from the launch until the tank leaves. The speed
   grows by less, if you count the speed of the pad. How much is lost, and to what? *Hint:* Use
   `Launch` from the examples. `felt` contains all forces but gravity.
2. The space station flies with an inclination of 51.6°. Which azimuth do you need from the pad, at
   28.6° north, if the orbit is flown with 7697 m/s and the pad moves with 408? What do you get if
   you forget the turning Earth? *Hint:* `inclination` does one direction. Cut an interval into
   halves for the other one.
3. The boosters burn for 135 seconds, but they are dropped after 126. When do they become a burden?
   *Hint:* Compare the acceleration that a booster would have alone with that of the others without
   it.
4. How large would the acceleration be at the end without the limit? How much earlier would the
   engines stop? *Hint:* The engines give 6.51 MN and burn 1466 kg in a second. The log has the
   masses.
5. Programming: change the number `per_radian` in the search for the arm. With which values does the
   hand come from above? What happens if it is too large? *Hint:* Two wishes with a rate of
   exchange.
6. Programming: let the shuttle climb with steps of 0.05 and of 0.1 seconds. What happens to the
   orbit, and why is it worse than for any other ship? *Hint:* `Launch::new` takes the step. Look at
   what `follow` knows.
