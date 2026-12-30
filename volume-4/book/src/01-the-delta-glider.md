# The Delta-glider

The Delta-glider is Orbiter's ship for everything. It takes off from a runway, flies to orbit,
docks, goes to the Moon and hovers down onto a pad. No real ship can do that, because its engines
throw out their gas ten times faster than any chemical rocket. But apart from this one gift it obeys
all the rules, and it has more parts than any other ship in the original: 53 files of C++ with
18,600 lines.

You have flown it for two volumes. It has engines, tanks, wings, wheels and a docking port. What is
missing are the things that make a machine of it: doors that somebody has to open, air that somebody
has to breathe, lamps, and wings that break if the pilot asks too much of them. And its sister ship,
the DG-S, has two engines of a kind that we have not met yet.

This chapter ports all that, but not line by line. Most of the 18,600 lines move switches, and there
is a shorter way to say that. Here we want the machine.

**In this chapter you will learn:**

- how a jet engine without moving parts works, and why it needs speed
- why such an engine has a corridor in the sky, and what it is worth to fly there
- how to describe nine doors, flaps and ladders with one kind of record
- how air leaves a room, and how long an astronaut waits in front of an open valve
- how to let a wing break by chance, so that the frame rate does not matter
- how to divide a complicated ship into small systems that do not know each other

![A DG-S on its ramjets, 22 kilometers above the Atlantic, at five times the speed of sound.](../images/screens/ch01-ramjets.png)

## A ship in numbers

| | Delta-glider | with ramjets (DG-S) |
|---|---|---|
| empty mass | 11,000 kg | 13,000 kg |
| fuel for the main engines | 12,900 kg | 10,400 kg |
| fuel for the ramjets | – | 2,500 kg |
| fuel for the attitude thrusters | 600 kg | 600 kg |
| main engines | 2 × 160 kN | 2 × 160 kN |
| exhaust velocity in a vacuum | 40 km/s | 40 km/s |

With the rocket equation of Volume 2, Chapter 4, the first ship has a $\Delta v$ of 30 km/s. The
best chemical engines, with their 4.4 km/s of exhaust velocity, would give it 3.3. That is the gift.
Everything else in this table is a normal airplane of the size of a fighter jet.

The original has two sets of numbers for this ship, and calls them *flight models*. The "complex"
one is the default and is in the table. With the "easy" one, the main engines push with 200 kN each,
and the ramjets bear more heat. We keep both, because pilots are used to them. A flight model is a
parameter of the function that builds the design, and `--easy` on the command line selects it.

## An engine that breathes

A rocket carries its oxygen along. For a chemical rocket this is most of its mass. A **ramjet**
takes it from the air, as every jet engine does. But a normal jet engine has a compressor, a row of
fans that press the air together before it burns. A ramjet has none. At three times the speed of
sound, the air compresses itself when the intake slows it down.

How much? Moving gas has kinetic energy. If something stops it and no heat gets lost, this energy
becomes heat. A kilogram of gas needs the energy $c_p$ to get one kelvin warmer, so

$$
c_p\,(T_d - T_0) = \tfrac{1}{2} v_0^2.
$$

Here $T_0$ and $v_0$ are the temperature and the speed of the air in front of the ship, and $T_d$ is
the temperature behind the intake. With the Mach number $M$ this becomes simple, because the speed
of sound depends on the temperature, too. The pressure follows from the law for a gas that is
pressed together without heat from outside:

$$
\frac{T_d}{T_0} = 1 + \frac{\gamma-1}{2}\,M^2,
\qquad
\frac{p_d}{p_0} = \left(\frac{T_d}{T_0}\right)^{\gamma/(\gamma-1)}.
$$

For air, $\gamma$ is 1.4. At Mach 6 that is a factor of 8 in temperature and almost 1600 in
pressure. Now fuel burns in this hot, dense air, and the gas gets hotter still. Then it expands
through the nozzle until it has the pressure of the air outside. If you follow the same two laws
backward, its temperature falls by the same factor by which it rose before, and the heat that
disappears is speed again:

$$
v_e = \sqrt{2\,c_p\,(T_b - T_e)}, \qquad T_e = T_b\,\frac{T_0}{T_d}.
$$

$T_b$ is the temperature in the burner and $T_e$ that at the exit. Since $T_b$ is larger than $T_d$,
the gas leaves faster than it came. The thrust is what it has gained in momentum. With $D$ kilograms
of fuel for each kilogram of air,

$$
F = \dot m_\text{air}\,\bigl[(1 + D)\,v_e - v_0\bigr].
$$

That is the whole engine. It has an intake, a place where fuel burns, and a nozzle.

### Three limits

The formulas also show why nobody flies to orbit with it.

**Too slow.** At rest, nothing presses the air together, and a fire in an open tube only makes it
warm. A ramjet needs another engine that brings it to its working speed.

**Too fast.** The faster the ship, the hotter the air is before any fuel burns. The burner of the
DG-S can bear 3200 kelvins. When the air alone brings that much, there is no room left for the fuel.
In the stratosphere that happens a little above Mach 8.

**Shocks.** A real intake does not slow the air down without losses. Supersonic air does not slow
down smoothly. It does so in shock waves, and in each of them pressure gets lost for good. In the
original's model, the part of the pressure that survives is

$$
1 - 0.075\,(M - 1)^{1.35},
$$

and that is zero at Mach 7.8. So for the DG-S, the shocks end the ride before the heat does.

The way out is not to slow the air down so far. Then it stays colder and loses less in shocks, but
the fuel has to burn in a supersonic wind, in about a millisecond. Such an engine is a **scramjet**,
a *supersonic combustion ramjet*. People compare it with lighting a match in a hurricane. Two of
them have flown for more than a moment. NASA's X-43A burned hydrogen for about ten seconds in
November 2004 and reached Mach 9.6. The X-51A of the US Air Force burned kerosene for 210 seconds in
May 2013, at Mach 5.1.

The original calls the engine of the DG-S a scramjet, too. Its formulas slow the air down completely
before it burns, and so they describe a ramjet. We take the formulas as they are, and name the thing
for what it does.

## The engine in Rust

An engine consists of four numbers, and one more for the picture:

```rust
{{#include ../../../crates/orbiter-core/src/ramjet.rs:ramjet}}
```

`run` follows the text above from the intake to the nozzle:

```rust
{{#include ../../../crates/orbiter-core/src/ramjet.rs:run}}
```

The mixture is computed backward. The pilot's throttle does not say how much fuel flows. It says how
close to its limit the burner gets, and the fuel follows from that. If the pump cannot deliver so
much, the burner stays colder.

Besides the thrust, the function returns *why* there is not more of it. The original does not have
this, and it costs nothing, because the program knows the reason at that moment anyway. It makes a
table readable:

```text
{{#include ../../code/output/ch01_ramjet.txt:1:14}}
```

Follow the rows. At Mach 1 the engine gives two kilonewtons, about as much as the propeller of a
small sports plane. At Mach 3 it begins to be useful. At Mach 5 the pump is at its limit, and each
engine has 279 kN. One of the big rocket engines has 160. At Mach 7.9 the last bit of pressure is
gone.

One thing in this table is not right, and you find it in the second and the third column. The intake
has an area of one square meter. The column *front* says how much air flies toward this square meter
in a second. The column *swallowed* says how much goes into the engine. From Mach 4 on, more goes in
than there is. At Mach 6 it is five times as much. The original does not compute the flow from the
speed. It takes it as proportional to the pressure behind the intake, and next to this line stands
the other one, with `rho * v0`, as a comment. We do not know why it was replaced, but Exercise 5
finds a good reason: with the honest line, the DG-S would have less thrust than drag from Mach 6 on.
So we keep what the pilots know, and tell you.

![Thrust of one ramjet of the Delta-glider at four altitudes, computed with the original's formulas. Each curve begins slowly, because the engine needs speed, and all of them end at Mach 7.8.](../images/ch01-scramjet.svg)

### What it is worth

Volume 2, Chapter 4 measured the quality of an engine by its *specific impulse*: how many seconds a
kilogram of fuel can push with its own weight on Earth.

```text
{{#include ../../code/output/ch01_ramjet.txt:27:35}}
```

The ramjets are twice as good as the main engines, although their exhaust is much slower. The reason
is that they do not have to carry what they throw out. They take hold of the air, as an airplane
does.

And a tenth of the throttle is better than all of it. A small amount of energy, given to much air,
makes more momentum than the same energy in less air, because energy grows with the square of the
speed. That is why modern airliners have such large fans.

How good is this fuel? A kilogram of it delivers $2\cdot 10^8$ joules in the complex model. Hydrogen
delivers $1.2\cdot 10^8$ and kerosene $4.3\cdot 10^7$. So this is another small gift, but a modest
one.

## A corridor in the sky

More air means more thrust. It also means more force on the wings. What the wings feel is the
dynamic pressure $q_\infty = \tfrac{1}{2}\varrho v^2$ of Volume 3, Chapter 3. What the engine gets
depends on the speed and the density as well. So a ramjet has a corridor. Above it, the air is too
thin to push the ship. Below it, the air is too hard.

![Where the ramjets work. Along each upper curve an engine still gives the thrust written on it. In the shaded area below, the dynamic pressure damages the ship. The dashed line is the climb of this chapter.](../images/ch01-corridor.svg)

How does a pilot stay in it? By flying at a constant dynamic pressure. If it is too high, pull the
nose up. The ship climbs, the air gets thinner, the pressure falls. If it is too low, push the nose
down. An autopilot for that needs a few lines:

```rust
{{#include ../../../volume-4/code/corridor.rs:corridor}}
```

The rockets bring the ship to Mach 2. Then both kinds of engines push, and from Mach 3.5 the ramjets
do it alone. Below the speed of sound, the pilot wants much less pressure than above, because around
Mach 1 the drag has its peak. The first version of this program wanted 50 kilopascals there, and the
ship never got through.

```text
{{#include ../../code/output/ch01_ascent.txt:1:28}}
```

For two minutes, the main tank stays at 9057 kilograms. In this time the ship gets from Mach 3.5 to
Mach 7 and eleven kilometers higher, with half a tonne of fuel. Then the rockets take over again.

Was it worth it? The same autopilot can fly to the same orbit on rockets alone, and so can the plain
Delta-glider:

```text
{{#include ../../code/output/ch01_ascent.txt:30:34}}
```

The ramjets save 380 kilograms, seven percent of the fuel. But they weigh two tonnes. The plain
glider does not have to lift these, and it needs even less. This is the sad story of air-breathing
engines on the way to space, told in three lines. A rocket spends only a few minutes in the air, and
most of its speed comes later. The ramjets work for less than three of the twelve minutes, and for
the rest they are dead weight.

For a different job the result is different. If you want to fly from Florida to Australia *through*
the air, the DG-S is the better ship.

## Doors

A gear, a nose cone, an airlock, a radiator: all of them are a number between 0 and 1, a speed, and
a list of places where the thing stays when it arrives. In the original each has its own class with
its own methods, and they are almost the same. For us one record is enough:

```rust
{{#include ../../../crates/orbiter-core/src/ships/glider.rs:glider_switches}}
```

```text
{{#include ../../code/output/ch01_doors.txt:1:11}}
```

The air brake rests in the middle, too. The ladder sits behind the nose cone, so it `needs` it: it
moves only if the nose cone is open, and if somebody closes the nose cone, the ladder folds first.
This rule is a field in a table and not an `if` in a function.

The number exists once. The picture turns the door with it (Volume 2, Chapter 6), the drag grows
with it (Volume 3, Chapter 4), the lamp on the panel will blink with it (Chapter 2), and one more
thing depends on it. The retro engines sit behind two small doors in the leading edge of the wings.
They get fuel only if these are quite open:

```rust
{{#include ../../../crates/orbiter-sim/src/ramjets.rs:doors}}
```

So from now on, whoever wants to brake with the retro engines has to open the doors first, with
`Ctrl`+`K`. It is easy to forget. Two programs of Volume 3 braked with these engines, and both had
to learn it.

## Orders

Who opens a door? In Volume 2 it was the keyboard. In the next chapters it is also a mouse on a
panel, a switch in the virtual cockpit, a script and a recorded flight. It would be a mistake to
give each of them its own way into the ship. So there is one list of things that anybody can ask of
a ship:

```rust
{{#include ../../../crates/orbiter-sim/src/orders.rs:order}}
```

An order does not say who gave it. It cannot fail either. A ship without a landing gear ignores the
order to lower it, and that is what a pilot expects of a key.

## Air to breathe

The DG-S has a cabin of 24 cubic meters for the pilot and four passengers, and an airlock of 4 cubic
meters behind the nose cone. There are three doors, five valves and bottles with fresh air. How fast
does the air flow?

The original's rule is simple. A valve lets $k$ cubic meters per second through, and what drives the
flow is the difference of the pressures. For a room with the volume $V$ that leads into space:

$$
\frac{dp}{dt} = -\frac{k}{V}\,p, \qquad p(t) = p_0\,e^{-kt/V}.
$$

An exponential function again. The original takes one step along the slope in each frame, and stops
where the pressures are equal. If the steps are long, the result depends on their length. We know
the solution, and so we use it. Each passage gets its exact exponential for a tenth of a second, one
after the other, and it does not matter whether a frame lasts a millisecond or a second.

Here somebody goes for a walk in space:

```text
{{#include ../../code/output/ch01_doors.txt:13:25}}
```

The valve lets 0.2 cubic meters per second through, and the lock has 4. So after every 20 seconds,
the pressure is down to $1/e$, 37 percent. After 100 seconds, 0.7 percent is left, and now the outer
door can open without a bang. On the way back the bottles push with four times the pressure that the
cabin has, so this is faster, and the supply stops by itself at 100 kilopascals.

The hatch in the roof is another matter. It has no lock. This is what happens if it opens in space:

```text
{{#include ../../code/output/ch01_doors.txt:27:36}}
```

Half of the air is gone before the hatch is open for a quarter. The first tenths of a second are
slow, because the gap is small. Can this be true? Air cannot leave through a hole faster than sound
permits, and that is about 200 cubic meters per second for each square meter of the hole. The
original lets 100 through an open hatch, so the hatch has half a square meter. That is just enough
for an astronaut, and the numbers are good. Nobody dies in this simulator, though. The passengers
stay in their seats and look at the instruments.

## Breaking

The wings of the glider bear a load of 16 kilopascals from below and 10 from above, and a dynamic
pressure of 300. What happens above that? A simple rule would be that the wing breaks as soon as the
number is too large. But real things do not work like this. A wing that was built for 300
kilopascals does not know the number. It has small faults that nobody has found, and the more one
asks of it, the sooner one of them grows.

So the original rolls dice. From the overload it computes a *rate* $\alpha$, which says how often
something breaks in a second, on average:

```rust
{{#include ../../../crates/orbiter-core/src/damage.rs:strength}}
```

```text
{{#include ../../code/output/ch01_breaking.txt:1:8}}
```

At 310 kilopascals a wing is safe for some seconds. At 360, half of the ships are broken after 1.2
seconds. This is the law of radioactive decay. Every nucleus of an unstable element has the same
chance to decay in the next second, however old it is, and so after a half-life half of them are
gone.

Why not simply say that a ship breaks with a probability of one percent in each frame? Because then
the danger belongs to the computer and not to the ship. Here are 10,000 gliders that fly for two
seconds at 350 kilopascals, on computers of different speeds:

```rust
{{#include ../../code/examples/ch01_breaking.rs:frames}}
```

```text
{{#include ../../code/output/ch01_breaking.txt:10:15}}
```

With the formula $1 - e^{-\alpha\,\Delta t}$, always about 63 percent are lost. With "one percent",
it is 2 percent on a slow machine and 95 percent on a fast one. Whoever buys a better graphics card
loses more wings. The formula works because probabilities for *staying whole* multiply:
$e^{-\alpha\,\Delta t}$ in each of $n$ frames gives $e^{-\alpha\, n\,\Delta t}$, and $n\,\Delta t$
is the time.

What breaks is decided by dice, too. Half of the time an aileron falls off, otherwise a wing loses a
part of its lift. Here is a pilot who wants to know it exactly:

```text
{{#include ../../code/output/ch01_breaking.txt:17:33}}
```

The danger begins after about 21 seconds, and for five more seconds nothing happens. Then the first
aileron goes, and nobody in the cabin would notice, because the autopilot flies straight on. At the
end one wing has a quarter of its lift, the other has 60 percent, and there is no aileron left to
fight the roll. The bank is still zero, but only because the thrusters hold it.

The dice of this program are not real dice. They are a formula that makes numbers which look like
chance, and a flight with the same steps has the same accidents every time. The recorder of Chapter
8 depends on that.

As in the original, damage is off until you ask for it. The option is `--damage`.

## Lights

A ship at night has two kinds of lights. **Beacons** are there to be seen: red at the left wing tip,
green at the right one, white at the tail, two slow red flashes on the hull and two quick white ones
at the tips. Sailors invented the colors. If you see red and green, the ship is coming toward you.
If you see only red, it crosses your way from right to left.

A beacon has a trick that you need for every light in a picture. It is 60 centimeters large. From
ten kilometers away, that is less than a tenth of a pixel, and it would disappear. Real eyes and
cameras see it all the same, because it is so bright that it blinds a larger spot. So it shrinks
more slowly than other things do:

```rust
{{#include ../../../crates/orbiter-core/src/lamps.rs:beacon}}
```

The other kind is there to light something: a lamp at the docking port, a search light for docking,
one for the runway, and the fire of the engines. Volume 3, Chapter 16 said that the flames do not
light the ground. Now they do.

![A DG-S on the runway after sunset, with its landing light, the lamp at the docking port and a red light at the wing tip.](../images/screens/ch01-lights.png)

Every surface in a picture asks how much light it gets from the Sun and from the sky. For a lamp it
asks once more. A small buffer on the graphics card holds the 16 nearest lights. For each of them,
the shader computes the distance, the angle at which the light falls onto the surface, and whether
the place is inside the cone. That is the same for the ground, for ships and for buildings, and so
the function exists once and both shaders call it.

How bright is a lamp compared with the Sun? The numbers of the original only say how it becomes
weaker: like $1/(a + b\,d + c\,d^2)$ over the distance $d$. For the landing light this is 1 at two
kilometers and much more at a hundred meters. We say that 1 is the light of a sunny day, and that
nothing gets brighter than that. No real lamp does this. But the camera of our pictures is set for
daylight, and a real landing light would be invisible in them.

## Small systems

The original divides the ship into fifteen *subsystems* for gear, docking, lights, cooling and so
on. Each is an object with its own state, its switches and its part of the scenario file. That is
good design, and an entity component system asks for the same, but the cut goes in another
direction. In the original a subsystem belongs to the Delta-glider. A `Shuttle-A` that wants an
airlock writes one of its own. Here a system belongs to a *kind of part*. The system for cabins
knows cabins and nothing about gliders, and any ship that has a cabin gets it for free.

![The parts of the ship as components. Systems change them, the physics and the picture read them.](../images/ch01-subsystems.svg)

So the ship itself becomes data. When it is built, each entry of its design turns into a component:

```rust
{{#include ../../../crates/orbiter-sim/src/vessels.rs:furnish}}
```

The function also removes what is not in the design, because a ship can get a new design while it
flies. And then the systems do their work without knowing each other. This one is responsible for
the ramjets:

```rust
{{#include ../../../crates/orbiter-sim/src/ramjets.rs:breathe}}
```

It runs after the throttles have moved and before the engines burn fuel. When it is done, a ramjet
is a thruster like any other, whose full thrust happens to be a different number in each step. The
system that burns fuel, the one that adds up the forces and the one that draws flames did not have
to change.

All parts of the Delta-glider together, with its hull, its wings and its animations, are 945 lines
in `ships/glider.rs`. The rules for ramjets, cabins, lamps and damage are another 790 in
`orbiter-core` and 750 in `orbiter-sim`, tests included, and they will serve the next ships, too.

## In Orbiter

Look into `Src/Vessel/DeltaGlider`. `DeltaGlider.cpp` has the hull and the damage. `ScramSubsys.cpp`
is the ramjet, `PressureSubsys.cpp` the cabin, `LightSubsys.cpp` the lamps, and the two ships differ
in one line of their configuration files, `Scramjet = TRUE`.

> [!NOTE]
> **Different from the original.** Each exhaust flame belongs to its own ramjet. In the original
> both belong to the left one, which nobody sees, since both always have the same thrust. The air in
> the cabin follows the exact solution, so that long steps are as good as short ones. When the left
> aileron breaks, the left one is gone. In the original it is the right one that loses its force.
> Accidents can be repeated. And lamps have a brightness compared with the Sun.

## At work

Four programs belong to this chapter. `ch01_ramjet` prints what the engine does, `ch01_ascent` flies
along the corridor, `ch01_doors` lets the air out and `ch01_breaking` breaks wings.

In the simulator, load a scenario with a Delta-glider and try the new keys. `O` opens the outer door
of the airlock and `Ctrl`+`O` the inner one, `U` the hatch in the roof, `D` the radiator, `Ctrl`+`K`
the doors of the retro engines, and `Alt`+`K` the ladder. `Ctrl`+`L` turns on the beacons, and
`Alt`+`L` goes from one search light to the next. The throttle of the ramjets is `Alt`+`+` and
`Alt`+`-` on the number pad.

Then start with `--damage` and fly low.

## How we know

**The ramjet.** The oracle runs the original's `Scramjet::Thrust` for many speeds, altitudes and
throttles in both flight models. Our thrust and our fuel agree with it to twelve digits.

**The fuel.** A test flies the DG-S 25 kilometers high, once slowly with 100 meters per second and
once with 1.5 kilometers per second. In the first case the lever does nothing. In the second both
engines push equally, and the fuel comes out of their own tank and not out of that of the main
engines.

**The cabin.** The open valve empties the lock like $e^{-t/20}$, and one step of five seconds gives
the same pressure as a thousand small ones. When two ships dock and a lock opens into the empty
tunnel between them, the air of four cubic meters fills six, and the pressure falls to two thirds.

**The dice.** 10,000 ships are a measurement, and measurements scatter. The expected share is
$1-e^{-1} = 63.2\,\%$. The scatter of such a count is
$\sqrt{10{,}000 \cdot 0.632 \cdot 0.368} \approx 48$ ships. The four results between 6243 and 6438
are up to 2.4 times this away, so there is no reason to distrust the formula.

## What it leaves out

- **Heat in the ship.** The original computes 13 temperatures in the hull and in the cabin, and a
  loop of coolant that brings the heat to the radiator. Our radiator opens, but it has nothing to
  do.
- **A hatch in the wind.** In the original, the hatch jams if it opens in dense air, and then the
  wind tears it off.
- **A jet of air** that leaves an open hatch and pushes the ship a little.
- **Heating by the air.** At Mach 7 the nose would glow. The engine is limited by heat here, the
  ship is not.
- **The honest intake.** The ramjets swallow more air than they meet, as described above.
- **People.** The passengers have a mass of 85 kilograms each, and no lungs.

## Summary

- A ramjet lets its own speed compress the air. It needs neither a compressor nor oxygen, but it
  needs at least Mach 2 or 3.
- The faster it is, the hotter the air gets before it burns. That ends every ramjet, and for the
  DG-S the shocks in the intake end it at Mach 7.8.
- Too high there is no thrust, and too low the air breaks the wings. A pilot follows the corridor by
  keeping the dynamic pressure constant.
- On the way to orbit, an engine that breathes saves fuel, but not enough to pay for its own mass.
- Everything that opens is a number between 0 and 1 with a speed. It exists once, and the picture,
  the drag, the air and the engines read it.
- Something that happens with the rate $\alpha$ happens in a step with the probability
  $1-e^{-\alpha\,\Delta t}$. Then the frame rate does not matter.
- A system belongs to a kind of part, not to a ship. The ship is data.

## Exercises

1. At which Mach number does the air behind the intake reach 3200 kelvins, if it had 217 kelvins
   before? And 3500 kelvins, the limit of the easy model? *Hint:* Solve the formula for $T_d/T_0$
   for $M$.
2. A ramjet stands on a runway with its throttle open. Show with the formulas that its thrust is
   zero, however hot the fire is. *Hint:* What is $T_e$ if $M$ is zero?
3. The lock of 4 cubic meters shall be empty down to one kilopascal. How long does it take? What if
   the valve were as large as the door, 1000 cubic meters per second? *Hint:* Solve $p(t)$ for $t$.
4. How long does the DG-S survive at 330 kilopascals with a probability of 90 percent? *Hint:* The
   rate is in the table.
5. Programming: write the honest intake. Give `Inflow` and the area of the intake to a function that
   returns the air in front of it, limit what the engine swallows to that, and print the thrust at
   20 kilometers from Mach 3 to 7. Is it still more than the drag? *Hint:* What the engine swallows
   is proportional to the area of its intake, so a smaller intake does the job. For the drag, look
   for the angle of attack at which the wings carry 25 tonnes.
6. Programming: find a better corridor. How much fuel does the climb need in total with 40, 70 and
   100 kilopascals, and with the handover at Mach 3 instead of 3.5? *Hint:* `Corridor` has only five
   numbers, and `ch01_ascent` shows how to add up the bill.
