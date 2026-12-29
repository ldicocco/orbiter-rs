# Chapter 4 · The Rocket Equation

You sit on a sledge on perfectly smooth ice, with a pile of stones. There is nothing to push
against, but you can throw stones. Each one that flies off backward gives you a little speed
forward. It also makes the sledge lighter, so that the next stone does more. A rocket is that
sledge. Its stones are molecules, and all of space flight suffers from the fact that you have to
carry the stones that you have not thrown yet.

How fast can you get? There is a surprisingly short answer, and in this chapter the simulator learns
to respect it, at every time warp.

**In this chapter you will learn:**

- how to derive the rocket equation from the conservation of momentum
- why the exhaust speed matters more than anything else
- what specific impulse is, and why it comes in two units
- how thrust, flow and mass change during a burn
- how to make a long step as exact as many short ones
- which of Orbiter's ships are possible, and which are not

## Throwing

Let the sledge and everything on it have the mass $m$, and throw a stone with the mass $\Delta m$.
What counts is the speed $v_e$ with which stone and sledge fly *apart*. The two had no momentum
before, seen by somebody who glided along with them. So they have none together afterward, and the
sledge has gained the speed

$$
\Delta v = v_e \frac{\Delta m}{m}.
$$

Only the ratio of two masses appears in it. Now throw the next stone. The speed is the same, but the
sledge is lighter, and the gain is larger. In Rust this is a small loop:

```rust
/// The speed of a sledge, in units of the throwing speed, when `part` of its mass has been
/// thrown away in equal pieces.
fn sledge(part: f64, pieces: u32) -> f64 {
    let piece = part / f64::from(pieces);
    let mut mass = 1.0;
    let mut speed = 0.0;
    for _ in 0..pieces {
        // Sledge and stone fly apart with speed 1, and the momentum of both stays the same.
        speed += piece / mass;
        mass -= piece;
    }
    speed
}
```

Suppose that three fifths of the whole mass are stones. You can throw them all at once, or cut them
into smaller ones and throw them one after the other:

```text
a sledge that throws away 60 % of its mass
     1 pieces  0.6000
     3 pieces  0.7833
    10 pieces  0.8729
   100 pieces  0.9118
  1000 pieces  0.9158
  a rocket     0.9163
```

![Three fifths of the mass is thrown away. The more pieces, the more speed, and a rocket with its stream of tiny pieces is the limit.](../images/ch04-throwing.svg)

Many small stones are better than a large one, because the last stones no longer have to be carried
when they are thrown. But the gain has a limit. A rocket reaches it, because its stones are as small
as stones can be.

To compute the limit, turn the sum over many stones into an integral. Every bit of mass $dm$ adds
$v_e\thinspace dm/m$, and the integral of $1/m$ is the logarithm. From the start mass $m_0$ down to the end
mass $m_1$ this gives

$$
\Delta v = v_e \ln\frac{m_0}{m_1}.
$$

Konstantin Tsiolkovsky, a teacher in the Russian town of Kaluga, published this equation in 1903,
long before anybody could build such a rocket. Look at what is *not* in it: neither the thrust nor
the time. A weak engine reaches the same speed as a strong one, only later.

## The cruel logarithm

The quantity $\Delta v$, pronounced "delta v", is the currency of space flight. Every maneuver has
its price in meters per second. A ship with a full tank has a certain amount of them, and no way of
flying can add to it.

![The speed that a rocket can gain grows with the logarithm of its mass ratio. Ships of the original are marked.](../images/ch04-ratio.svg)

The logarithm is cruel. To gain its own exhaust speed, a rocket needs the mass ratio $e = 2.718$, so
63 percent of it must be propellant. For twice the exhaust speed it is 86 percent, and for three
times the exhaust speed 95 percent. The remaining 5 percent have to be enough for tanks, engines,
and whoever wants to come along.

There are two ways out. You can drop what is empty, and that is why rockets have stages. Exercise 2
shows how much it helps. Or you can find a better engine, because $v_e$ stands in front of the
logarithm: twice the exhaust speed is twice the $\Delta v$.

## Thrust and flow

An engine is described by its thrust and its exhaust speed. The propellant that leaves it each
second is the **flow** $\dot m$, and since each kilogram takes the momentum $v_e$ with it,

$$
F = \dot m\thinspace  v_e.
$$

In the simulator, this is the method `flow` of an `Engine`, turned around. For a ShuttlePB with 30
kilonewtons and 50 kilometers per second, it is 0.6 kilograms per second. That was the 72 kilograms
in two minutes in the last chapter.

Orbiter calls $v_e$ the **specific impulse** and gives it in meters per second. Engineers divide it
by the gravity at the Earth's surface, $g_0 = 9.80665$ m/s², and get seconds. The number has a
meaning: for so many seconds, a kilogram of propellant can carry its own weight. The main engines of
the Shuttle have 453 seconds, which are 4442 meters per second. If you read "Isp" somewhere, look at
the unit first.

![A ShuttlePB burns its whole tank with full thrust. The thrust is constant, and the acceleration grows because the ship gets lighter.](../images/ch04-tank.svg)

During a burn the thrust stays the same and the mass falls. So the acceleration grows, and most of
the speed is gained in the last minutes. The ShuttlePB begins with 24 m/s² and ends with 60. Its
pilot begins with two and a half times their weight and ends with six times.

A pilot asks the questions the other way around. They know the $\Delta v$ that a maneuver costs, and
want to know how much propellant it takes, and how long. Solve the equation for the mass, and divide
it by the flow:

$$
m_0 - m_1 = m_0\left(1 - e^{-\Delta v/v_e}\right),
$$

$$
t = \frac{(m_0 - m_1)\thinspace v_e}{F}.
$$

```rust
/// How much faster a ship becomes that burns from one mass to another, in m/s: the equation
/// of Tsiolkovsky.
pub fn gain(exhaust_speed: f64, before: f64, after: f64) -> f64 {
    exhaust_speed * (before / after).ln()
}

/// The propellant for a change of the velocity, in the unit of the mass `before`.
pub fn propellant(exhaust_speed: f64, before: f64, change: f64) -> f64 {
    before * -(-change / exhaust_speed).exp_m1()
}

/// How long an engine with a thrust in newtons burns for a change of the velocity, in
/// seconds.
pub fn burn_time(thrust: f64, exhaust_speed: f64, before: f64, change: f64) -> f64 {
    propellant(exhaust_speed, before, change) * exhaust_speed / thrust
}
```

The function `exp_m1` computes $e^x - 1$. For small $x$ the first digits of $e^x$ and 1 cancel, and
a simple subtraction would lose them. The original's MFD for aligning planes uses the approximation
$t = m_0\thinspace \Delta v/F$. With a Delta-glider and 90 meters per second, both differ by less than a
hundredth of a second:

```text
Delta-glider, 90 m/s more
  55.1 kg in 6.883 s, with the simple formula 6.891 s
```

## A burn in steps

Now to the simulator. In the last chapter, the system `burn` emptied the tanks and collected the
push. How should it do that when a step is long?

In its function `UpdateThrustForces`, the original makes two simplifications. It divides the force
by the mass that the ship has at the *beginning* of the step. That is a little too much, and the
ship gains too little speed. And if the tank becomes empty within the step, the engine still has its
thrust for the whole step. There, the ship gains too much.

With 60 frames per second and in real time, both do not matter. At a high time warp they do:

```rust
/// The same in the way of the original: every step takes the mass at its beginning, and the
/// last one has the whole thrust.
fn as_the_original(ship: &Design, engine: &Engine, step: f64) -> f64 {
    let mut tank = ship.tanks[0].capacity;
    let mut speed = 0.0;
    while tank > 0.0 {
        speed += engine.thrust / (ship.empty_mass + tank) * step;
        tank -= engine.flow(1.0) * step;
    }
    speed
}
```

```text
ShuttlePB, a full tank: 45814.54 m/s
  step, s     ours   original
      0.1    0.000     +4.200
        1    0.000    -17.995
       16    0.000   +552.277
      100    0.000  +1160.477
```

The table shows by how much the ShuttlePB misses its $\Delta v$ in meters per second, for steps from
a tenth of a second to a hundred seconds. A step of 16 seconds is about one frame at a time warp of 1000.
The last column is the original's way of counting. The errors have no clear trend, because the two
mistakes work against each other, and because it depends on chance how much of the last step is a
gift.

The column "ours" is zero everywhere. Did we make the steps shorter? No. We asked the rocket
equation. Within one step, the thrust is constant and the mass falls evenly from $m$ to $m - b$. The
step takes the time $t = b\thinspace v_e/F$, and we know the exact gain. So we look for the constant mass
$\bar m$ that gives the same:

$$
\frac{F}{\bar m}\thinspace t = v_e \ln\frac{m}{m-b}.
$$

Put in the time, and the thrust and the exhaust speed cancel:

$$
\bar m = \frac{b}{\ln\dfrac{m}{m-b}}.
$$

This is the **logarithmic mean** of the two masses. It lies a little below their average.

```rust
/// The mass with which a constant force gives a ship the same speed as if its mass went
/// down from `before` by `burned` during the push.
pub fn mean_mass(before: f64, burned: f64) -> f64 {
    let part = burned / before;
    if part == 0.0 {
        before
    } else {
        burned / -(-part).ln_1p()
    }
}
```

The case $b=0$ has to be treated on its own, because it would divide zero by zero. The function
`ln_1p` is the sister of `exp_m1` and computes $\ln(1+x)$ without losing digits.

For the empty tank there is an even simpler cure. If the engine wants more than there is, it gets
only a part of its force, namely the part of the step for which the propellant lasts. Look at the
listing of `burn` in the last chapter again. The lines with `wanted` and `burned` do exactly this.

Two lines of arithmetic have made a step of a hundred seconds as good as a hundred thousand short
ones. It is worth looking for such formulas before you reach for a smaller step.

> [!NOTE]
> **Different from the original.** The same burn can end with a slightly different speed than in
> Orbiter. In real time the difference is below one meter per second even for a whole tank.

## In air

A nozzle works against the pressure outside. Air that presses on the ship from all sides also
presses on the opening of the nozzle, and there nothing presses back. The original describes it with
one number per engine, the thrust that is lost per pascal of pressure $p$:

$$
F = F_\text{vac}\left(1 - k\thinspace p\right).
$$

The flow stays as it is. A rocket at sea level burns the same amount and gets less for it:

```text
the main engines of the Delta-glider in air
  space   320.0 kN with 8 kg/s
  Mars    319.6 kN with 8 kg/s
  Earth   256.0 kN with 8 kg/s
```

On Mars, the air is so thin that nobody would notice. The authors of ships give a second exhaust
speed for a pressure at which it was measured, and the original computes $k$ from the two. The
Shuttle's main engines have 453 seconds in space and 363 at sea level: they lose a fifth, too.

In this volume all ships fly in empty space, and the system `burn` asks for the force at the
pressure zero. The air of Volume 3 hands in the right number.

## Which ships are possible?

```text
ship                       start   end    ratio  exhaust    gain   time
ShuttlePB                   1250    500    2.50    50000   45815   1250
Delta-glider               24500  11600    2.11    40000   29907   1612
with a Shuttle's engines   24500  11600    2.11     4442    3321    179
```

The masses are in kilograms, the speeds in meters per second, and the times in seconds. A
Delta-glider can gain 30 kilometers per second. With that it can fly from the Earth to the Moon,
land there, come back, and still have some left. Its secret is the exhaust speed of 40 kilometers
per second, nine times as much as the best chemical engines have.

The last line gives the same glider the engines of the Shuttle. Now it has 3.3 kilometers per
second. This is not enough to get from the ground into an orbit, by far, and the simulator would be
a simulator of waiting for tankers.

Is an exhaust speed of 40 kilometers per second possible at all? Yes: ion engines reach it. But they
push with the weight of a few sheets of paper. The Delta-glider has two engines with 160 kilonewtons
each, and the power of a jet is $\frac12 F v_e$. This makes 6.4 gigawatts, as much as several large
nuclear power plants, in a ship that is not much longer than a bus. The Delta-glider is a ship of
the future.

Atlantis is a real ship, and so are its numbers. When it has left its large tank behind, it has just
500 meters per second for everything that it wants to do in orbit. Every flight with it teaches
thrift.

## How we know

The first test of this chapter is the equation itself. A ship that burns 60 kilograms in the
simulated world must gain what Tsiolkovsky promises:

```rust
#[test]
fn a_burn_follows_the_rocket_equation() {
    let (mut app, [ship, stone]) = flight();
    set(&mut app, ship, Group::Main, 1.0);
    // 30 kN with an exhaust of 50 km/s: 0.6 kg per second.
    for _ in 0..1000 {
        advance(app.world_mut(), 0.1);
    }
    assert_close(contents(&app, ship)[0], 690.0, 1e-12);
    assert_close(
        app.world().get::<Mass>(ship).expect("a mass").0,
        1190.0,
        1e-12,
    );
    let speed = seen(&app, ship, stone).velocity.length();
    let expected = orbiter_core::engine::gain(5e4, 1250.0, 1190.0);
    assert!(
        (speed - expected).abs() < 3.0,
        "{speed} instead of {expected}"
    );
}
```

The ship and the stone start together, far away from everything. In the first version of this test
they orbited the Earth, and it failed by five meters per second. That was no mistake in the engine.
After 100 seconds, the ship is 120 kilometers away from the stone, and there the Earth pulls
differently. A good test keeps such things apart.

The second test takes the whole tank of a Delta-glider in a single step:

```rust
#[test]
fn one_long_step_is_as_good_as_many_short_ones() {
    let (before, burned) = (24_500.0, 12_900.0);
    let time = burned / MAIN.flow(1.0);
    let gained = MAIN.thrust / mean_mass(before, burned) * time;
    assert_close(gained, gain(4e4, before, before - burned), 1e-14);
    assert_close(burn_time(1.6e5, 4e4, before, gained), time, 1e-14);
    // Nearly nothing and nothing at all are no special cases.
    assert_close(mean_mass(before, 1e-6), before, 1e-10);
    assert_eq!(mean_mass(before, 0.0), before);
}
```

## What it leaves out

- An engine reaches its thrust at once. Real engines need seconds to start, and most of them cannot
  be turned down to one percent.
- The center of mass does not move when the tanks become empty, and the moments of inertia per
  kilogram stay the same.
- Propellant has one kind. The original can give a tank an "efficiency", but no ship uses it to tell
  hydrogen from kerosene.
- The turn of a ship during a long burn is computed with one torque for the whole step. If an
  autopilot steers, the steps have to be short anyway.

## Summary

- A rocket throws mass backward. What counts is the ratio of its masses:
  $\Delta v = v_e \ln(m_0/m_1)$.
- Neither thrust nor time appears in the equation. Thrust is flow times exhaust speed.
- Specific impulse is the exhaust speed, in meters per second, or divided by $g_0$, in seconds.
- During a burn the thrust is constant, and the acceleration grows.
- The logarithmic mean of the masses makes a burn exact, however long a step is.
- Orbiter's own ships have engines that nobody can build yet. Atlantis has real ones.

## Exercises

1. A ShuttlePB has burned half of its propellant. Has it also spent half of its $\Delta v$? *Hint:*
   compute both halves with `gain`.
2. A rocket has the mass 100 tons and carries a payload of 1 ton. A tenth of the rest is structure,
   and nine tenths are propellant, with an exhaust speed of 4400 m/s. How large is its $\Delta v$?
   Now cut it into two stages: the first has 89 tons and the second 10, again with a tenth of
   structure each. When the first one is empty, it is dropped. How large is the $\Delta v$ now? To
   reach an orbit you need about 9400 m/s. *Hint:* add up the gains of the two stages.
3. Atlantis returns from its orbit with a burn of 90 meters per second against its motion. It has a
   mass of 91,000 kilograms, two engines with 26.7 kilonewtons each, and a specific impulse of 316
   seconds. How much propellant does it need, and how long does the burn take? *Hint:* mind the
   unit.
4. A Delta-glider with full tanks hovers over the surface for one minute, first on the Moon (1.62
   m/s²), then on the Earth (9.81 m/s²). How much propellant does it use, and how much $\Delta v$ is
   that? *Hint:* the thrust is equal to the weight. Compare the $\Delta v$ with gravity times one
   minute.
5. Show that the error of the original's way of counting in one step is about $\frac{a\thinspace b}{2m}\thinspace t$,
   with the acceleration $a$ at the beginning of a step of the length $t$. How large is the sum of
   these errors for the whole tank of a ShuttlePB with steps of one second? Compare with the table. *Hint:*
   expand the logarithm to the second term. In the sum, $ab/m$ is the change of the acceleration.
