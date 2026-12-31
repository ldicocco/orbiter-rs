# Climbing to Orbit

An orbit 200 kilometers high needs 7.8 kilometers per second. A rocket that starts at Cape Canaveral
gets 0.4 of them from the turning Earth. Nevertheless, its engines have to be able to do about 9.4.
Where do the missing two go?

Most of them go to gravity. As long as a rocket stands on its flame, the engine works to keep it
from falling, and this work leaves nothing behind. The sooner the rocket leans over, the less it
loses. But down there is the air. Every launch is a compromise between these two, and in this
chapter we look at the bill.

**In this chapter you will learn:**

- where the losses come from, and how large they are
- how a gravity turn bends the path without any steering
- what "max q" is and why engines are throttled for it
- how a second stage aims at an altitude and arrives there without climbing any more
- how a ship with wings climbs, and why it pays in a different currency
- in which direction to launch for a given orbit

## The bill

Let the path of a ship rise with the angle $\gamma$ above the horizon. Its engines push with the
force $F$, and their direction differs from the path by the angle $\alpha$. Along the path, three
things change the speed: the engines, the drag $D$, and the part of the weight that points backward:

$$
\frac{dv}{dt} = \frac{F\cos\alpha}{m} - \frac{D}{m} - g\sin\gamma.
$$

Now write $F\cos\alpha$ as $F - F(1 - \cos\alpha)$ and add up the whole flight. The first term is
$\int F/m\,dt$. This is the $\Delta v$ from Volume 2, Chapter 4, what the propellant is worth. It is
spent on four things:

$$
\Delta v = \underbrace{v}_{\text{speed}} +
\underbrace{\int g\sin\gamma\,dt}_{\text{gravity}} +
\underbrace{\int \frac{D}{m}\,dt}_{\text{air}} +
\underbrace{\int \frac{F}{m}(1-\cos\alpha)\,dt}_{\text{steering}}.
$$

No law of nature calls three of these a *loss*. But only the first one is still there at the end.

Look at the second integral. It grows with the *time* that a ship spends on a steep path. A cannon
would have nearly no gravity loss, and a rocket that hovers over its pad loses everything. So a
rocket should burn fast, and it should fly flat as early as it can.

Here is a rocket of a common size. It has two stages and 300 tonnes at the start, and the Earth
below it does not turn, so that nothing comes for free:

```rust
{{#include ../../code/rocket.rs:rocket}}
```

`ch05_ascent` flies it to 200 kilometers:

```text
{{#include ../../code/output/ch05_ascent.txt:1:20}}
```

![A launch of a rocket with two stages, 300 tonnes at the start, computed without the turning of the Earth.](../images/ch05-ascent.svg)

This rocket pays 1.7 kilometers per second to gravity and only 43 *meters* per second to the air.
For most people this is a surprise. A rocket is long and thin and heavy, and it leaves the dense air
within two minutes. A smaller one of the same shape would pay more for the air, because its mass
shrinks faster than its cross section.

![The same launch: what the engines gave, and where it went, in kilometers per second. The losses to steering and to the air are the thin lines at the top.](../images/ch05-losses.svg)

## A turn for free

How does the rocket get from vertical to horizontal? One could turn it with the engines, but then
they would push across the path, and this has two prices: the loss to steering, and a wind from the
side on a thin tube that is not built for it.

There is a better way. Keep the thrust exactly along the path. Then the only force *across* the path
is a part of the weight, $mg\cos\gamma$, and it bends the path down. The curvature of the Earth
works against it, because the horizon sinks away from a fast ship:

$$
\frac{d\gamma}{dt} = -\left(\frac{g}{v} - \frac{v}{r}\right)\cos\gamma.
$$

This is a **gravity turn**. Read the equation from the start. A vertical rocket has
$\cos\gamma = 0$, and nothing turns it. It would go straight up forever. So a few seconds after the
start it is pushed to the side a little, and from then on gravity does the rest. At first the path
bends fast, because $v$ is small. Later it bends more and more slowly, and when $v^2 = gr$, the
bracket is zero. This is the speed of an orbit, and the rocket falls around the Earth.

```rust
{{#include ../../code/rocket.rs:direction}}
```

The whole art lies in the size of the first push. Our rocket leans over by two degrees. Look what
happens with other values:

```text
{{#include ../../code/output/ch05_ascent.txt:22:31}}
```

With one degree the rocket stays too steep. It pays 360 m/s more to gravity, and its tanks are empty
before it is fast enough. With three degrees it is so flat when the first stage is empty that the
weak second stage has to hold it up. This table has a deep valley between them, which is half a
degree wide. With four degrees the second stage flies back into the air and loses four kilometers
per second there, and with five it hits the sea.

So a launch is sensitive to its first minute. A real rocket cannot rely on one push, because no two
days have the same wind. It follows a table of angles during the first stage, which was computed for
this day, and starts to steer by itself above the air.

## The hardest moment

At the start the air is dense, but the rocket is slow. Later the rocket is fast, but the air is
thin. In between, the dynamic pressure $\tfrac12\varrho v^2$ has a maximum. Engineers call it **max
q**.

![The dynamic pressure during the launch. It has its maximum soon after the rocket has passed the speed of sound.](../images/ch05-max-q.svg)

Our rocket meets it after 67 seconds, at eleven kilometers, with 30 kilopascals. This is like a
weight of three tonnes on every square meter. The Space Shuttle had it after about a minute at
eleven kilometers, with 32 kilopascals. This is no accident. Exercise 2 shows that the *altitude* of
max q hardly depends on the rocket.

A structure that stands 30 kilopascals is heavier than one for 25, and it is heavy during the whole
flight. So many rockets reduce their thrust for some seconds. They let the air become thin before
they become fast. The main engines of the Shuttle went down to between 65 and 72 percent. In our
rocket, one number does it. As long as the dynamic pressure is above the limit `hardest`, the first
stage pushes with 70 percent only:

```rust
{{#include ../../code/rocket.rs:step}}
```

```text
{{#include ../../code/output/ch05_ascent.txt:32:36}}
```

The first ten percent cost next to nothing: with a limit of 27 kilopascals, the rocket arrives 5
instead of 4 m/s too slow. For thirty percent the path becomes too flat, and one would have to
choose a smaller push as well. In real life everything depends on everything, and people compute
thousands of launches to find the best one.

## Arriving

A gravity turn arrives somewhere. We want to arrive at 200 kilometers, with the speed of a circular
orbit, and without climbing any more. Above the air the rocket may push across its path, so now it
can aim.

Suppose the burn takes $t$ more seconds. In this time the ship has to climb from $h$ to $h_t$, and
its speed upward has to go from $\dot h$ to zero. These are two conditions, so we need a plan with
two free numbers. The simplest is an acceleration upward that changes evenly, $a + b\tau$. Its
integrals are

$$
\dot h + a t + \tfrac12 b t^2 = 0, \qquad h + \dot h t + \tfrac12 a t^2 + \tfrac16 b t^3 = h_t.
$$

Solve the first for $b$, put it into the second, and you get what the ship must do *now*:

$$
a = \frac{6\,(h_t - h)}{t^2} - \frac{4\,\dot h}{t}.
$$

```rust
{{#include ../../code/rocket.rs:arrive}}
```

We do not need $b$. A tenth of a second later the program asks again, with the new altitude and the
new speed. If the engine is weaker than expected, or if the guess for $t$ was bad, the next answer
corrects it. This is **closed-loop guidance**. The first stage flies *open loop*: it follows its
plan, whatever happens.

The engine has to do a little more than $a$. It has to carry the weight, too, of which the curvature
of the Earth takes away a part:

$$
\frac{F}{m}\sin\theta = a + g - \frac{v^2}{r}.
$$

This gives the angle $\theta$ of the engine above the horizon, and the rest of the push goes into
the speed. Look at the first table again. At 300 seconds the rocket still climbs, but the path
becomes flatter all the time, and from 420 seconds on it is level.

The time $t$ is the missing speed divided by the acceleration. During the last seconds it would go
to zero, and the formula would divide by it. So the program never lets it become shorter than 25
seconds, and the last meters remain uncorrected. The Saturn V and the Space Shuttle steered with
refined versions of this idea. They let the *angle* change evenly instead of the acceleration, and
they aimed at a whole orbit in space and not only at an altitude.

## The same with wings

The Delta-glider takes off from a runway. It has engines with an exhaust speed that no chemical
rocket has, and wings. In our example it has just left the ground. Below 40 kilometers it follows a
path that becomes flatter with the altitude, and above, it uses the same law as the second stage.
This is all that its pilot knows:

```rust
{{#include ../../code/climb.rs:attitude}}
```

The pilot from Chapter 4 turns the ship there, first with the rudders and later with the thrusters:

```text
{{#include ../../code/output/ch05_ascent.txt:38:51}}
```

Compare this with the rocket. After a minute the glider is at the same altitude, but it is slower,
and it stays in the air for four minutes instead of two. It can afford this, because the wing
carries it. When it leaves the air, the wing stops, and the ship has only 1.6 km/s. That is far too
little. The nose goes up to 42 degrees: now the engines have to carry most of the weight, until the
speed does it.

Its bill is written over the ground this time, because this is where the air is:

```text
{{#include ../../code/output/ch05_ascent.txt:52:60}}
```

There is a new line. An engine that is built for the vacuum loses a part of its thrust against the
pressure of the air (Volume 2, Chapter 4), and here it costs 130 m/s. The line `left` is what the
bill says, and `gained` is what the instruments show. They differ by 5 m/s, and this is not an error
of the program. The ground turns, and what turns throws things outward. It is the centrifugal force,
which helps a little.

Which path is best?

```text
{{#include ../../code/output/ch05_ascent.txt:62:69}}
```

If the path is flat, the glider is in dense air for too long and pays nearly two kilometers per
second for drag. If it is steep, it pays for gravity. Between 30 and 50 degrees it does not matter.
This valley is wide and flat, unlike that of the rocket. A ship with wings forgives its pilot.

The bill of the glider is close to that of the rocket: 9.7 kilometers per second against 9.6. Yet
the rocket is empty at the end, and the glider has used 41 percent of its fuel. The reason is not
the wings. It is an exhaust speed of 40 kilometers per second. Nobody knows how to build such an
engine.

## Which way

An orbit lies in a plane through the center of the Earth. If a ship starts at the latitude $\phi$,
its orbit passes over this latitude, so the inclination cannot be smaller than $\phi$. For a given
inclination $i$ there is one direction to fly. The azimuth $A$, counted from the north to the east,
follows from a triangle on the sphere:

$$
\sin A = \frac{\cos i}{\cos\phi}.
$$

![The direction of an orbit over the launch site. No orbit has a smaller inclination than the latitude of the place from which it is reached directly.](../images/ch05-azimuth.svg)

But this is the direction in space. On the ground, the ship starts with the speed of the ground, at
Cape Canaveral with 408 m/s to the east. It has to add the *difference* between what it wants and
what it has:

```rust
{{#include ../../code/climb.rs:missing}}
```

The method takes the velocity of a ship and gives the velocity that it lacks. The nose points there.
At the start this is the heading for the runway, and later it corrects all errors of the climb,
because the program asks again in each step.

There is a sign to be careful about. An orbit crosses each latitude twice in every turn, once on the
way north and once on the way south, and both have the same $\sin A$. A ship that flies to the east
from Cape Canaveral starts at the northernmost point of its orbit, and a moment later it is on the
way south. The program follows the direction in which the ship already goes.

```text
{{#include ../../code/output/ch05_ascent.txt:71:77}}
```

For the International Space Station, head for 42.8 degrees and not for the 45 that the formula
gives. For a polar orbit you have to fly a little to the *west*, to get rid of the speed of the
ground. It costs half a kilometer per second more than the way to the east. Appendix A has a table
for three launch sites.

## In Orbiter

The original has no launch autopilot in its core. Most pilots fly by hand, with a table of angles
beside the keyboard. Their instrument is the **Surface MFD**. Here it is in the left display, 150
seconds after the glider has left the runway:

![A screenshot of the program: the cockpit of a Delta-glider in its climb, 31 kilometers high. The Surface MFD on the left has a horizon and six tapes; the Orbit MFD on the right shows that the path would still end in the Earth.](../images/screens/ch05-climb.png)

In the middle is an artificial horizon, with the heading above it. The tapes beside it show speed,
altitude and vertical speed. Below are the angle of attack and two accelerations. The numbers
between them come from the model of the atmosphere: density, temperature, pressure, Mach number, and
`DNP`, the dynamic pressure of this chapter.

A button chooses which speed the pilot sees. There are four, because "how fast am I?" has four good
answers:

```rust
{{#include ../../../crates/orbiter-core/src/mfd/surface.rs:speed}}
```

Without wind, `GS` and `TAS` are the same. The interesting one is `IAS`, the **indicated airspeed**.
An airplane measures its speed with a small tube that points forward. The air stops in it, and its
pressure rises by something that is close to the dynamic pressure $\tfrac12\varrho v^2$. The
instrument then shows the speed with which one would get the same pressure at sea level. So the
needle does not show the speed at all. It shows the dynamic pressure. This is not a weakness. A wing
carries the same weight at the same indicated speed at every altitude, and it breaks at the same
one, too. In a climb to orbit, the indicated speed rises, falls, and is nearly zero when the ship is
fastest.

Atlantis has an autopilot of its own, `AscentAP.cpp`. We shall port it together with the ship, in
Volume 4, but now you can read it already. It contains a table of 20 pitch angles, from 90 degrees
at the start over 51.8 after one minute to −5 after 530 seconds. Between 42 and 70 seconds, the main
engines run with 67 percent. This is max q. The engines stop when the apoapsis has the right
altitude, and two burns of the small engines make an orbit out of it, as in Volume 2, Chapter 12.

This flight is open loop from the start to the end. It works because the Shuttle of the simulator
has the same mass every time, and there is no wind.

## In Rust

A pilot is a function: it looks at the ship and says where the nose shall point. So `Flight` has a
method that accepts one:

```rust,ignore
pub fn fly_as(
    &mut self,
    seconds: f64,
    mut target: impl FnMut(&mut Self) -> Option<DQuat>,
)
```

(This block is only the signature.) `FnMut` allows the closure to change what it has captured, and
ours does. It counts the ticks and writes the bill. The `Option` lets the pilot say "I have
arrived". Then the method returns early. The caller needs neither a flag nor a loop of its own.

The rocket is an *iterator*. `iter::successors` takes a first value and a function that makes the
next one, or `None`:

```rust
{{#include ../../code/examples/ch05_ascent.rs:launch}}
```

What a caller wants from a flight differs from time to time: the last moment, the hardest one, every
sixtieth second, a curve for a figure. With an iterator, the flight does not have to know. The
figures of this chapter are drawn from the same `launch`.

## At work

You can take over in the middle of the climb. With a second argument, `ch05_ascent` writes the
flight after 150 seconds into a scenario, and the simulator loads it:

```sh
cargo run -p volume-3 --example ch05_ascent -- data climb.scn
cargo run --release -- --scenario climb.scn --cockpit
```

The engines run, and nobody steers. Now it is your turn:

- Raise the nose with `Numpad 2` until the horizon stands 40 degrees below it, and stop the turn
  with `Numpad 5`.
- Look at `VS` in the Surface MFD. Keep it at a few hundred meters per second. When it grows, lower
  the nose. You will need less and less pitch.
- Bring `VS` to zero when you come near to 200 kilometers.
- Stop the engines with `Numpad *` when the Orbit MFD shows a periapsis (`PeR`) above 6.52 million
  meters. In the last seconds it moves very fast.

You will not be as good as the program, but the ship has fuel for two attempts. There is also a
mission from the runway to a higher orbit (User Manual, Chapter 21), with another path. The steep
part is steeper and the flat part is lower, and the last kilometers are left to a second burn.

## How we know

- The bill is computed in two ways. The rocket adds up every loss during its flight, and the rocket
  equation knows from the masses what the engines have given. A test compares them:

```rust
{{#include ../../code/rocket.rs:test_bill}}
```

- The bill of the glider includes the forces of the simulator, with rudders, thrusters and an Earth
  that turns. What the losses leave over agrees with the measured speed to 5 of 7,219 m/s.
- The law of arrival is tested alone. A body that obeys it is a tenth of a second before the end
  within one meter of its goal.
- The inclinations in the last table are measured in the simulator, after ten minutes of flight, and
  differ from the wish by not more than 0.02 degrees.
- The altitude and the pressure of max q agree with those of the Space Shuttle to a few percent. Our
  rocket is not a model of the Shuttle, so do not expect more from this comparison than the right
  size.

## What it leaves out

The rocket is a point in still air. It has one coefficient of drag for all speeds, although drag
doubles near the speed of sound (Chapter 3). Its engines do not lose thrust at sea level. It cannot
break and it cannot tip over. A real rocket is unstable, because its fins, if it has some, are small
and its engines are behind the center of mass. It balances on its flame, like a broom on your hand,
by turning its engines a little to the side several times per second.

Real guidance also cares for what we have not mentioned: where the empty stage falls down, whether
the radar can see the ship, how many g the crew can stand, and what to do if an engine fails.

## Summary

- The propellant pays for speed, gravity, air and steering. A rocket loses about 1.7 km/s to gravity
  and hardly anything to the air.
- In a gravity turn the thrust points along the path, and gravity bends it. One small push at the
  start decides about the whole flight.
- The dynamic pressure is largest at about 11 km. Less thrust for some seconds makes the maximum
  lower and costs little.
- Closed-loop guidance computes again and again what is needed to arrive. Two conditions need a plan
  with two free numbers.
- An indicated airspeed is a dynamic pressure in disguise. The Surface MFD can show it.
- Wings carry a ship in the air and brake it there. A path of 30 to 50 degrees is best for the
  Delta-glider.
- The direction of the launch follows from the inclination and the latitude, minus the speed of the
  ground.

## Exercises

**1.** After the ignition the rocket is held on the pad for ten seconds, while its first stage burns
with full thrust. How much $\Delta v$ and how much propellant does it lose?
*Hint:* What is $\sin\gamma$ for a rocket that stands?

**2.** A rocket climbs vertically with constant acceleration $a$ through air with the density
$\varrho_0 e^{-h/H}$. Show that max q is at the altitude $h = H$, whatever $a$ is. How large is it
there, for $H = 7.2$ km and $a$ = 3.5, 5 and 10 m/s²? Why does our rocket meet it higher?
*Hint:* After climbing by $h$, the speed is $v = \sqrt{2ah}$.

**3.** Do the calculation for the law of arrival yourself. Then show that the acceleration at the
end of the burn is $-6(h_t - h)/t^2 + 2\dot h/t$ according to the plan. What does it mean if this is
negative?
*Hint:* The acceleration at the end is $a + bt$.

**4.** Satellites for television stand above the equator. Compare a launch from Kourou at 5.24
degrees north with one from Cape Canaveral at 28.58 degrees. What does the ground give in each case?
What would it cost to turn the plane of a low orbit from 28.58 degrees to zero?
*Hint:* A turn by the angle $\Delta i$ costs $2v\sin(\Delta i/2)$ (Volume 2, Chapter 12).

**5.** Let the glider climb directly to 300 and to 400 kilometers. Compare this with a climb to 200
kilometers and a Hohmann transfer from there. Which loss makes the difference?
*Hint:* `ch05_ascent.rs` calls `Climb::fly`; the plan has a field for the altitude.
