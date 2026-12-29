# Coming Home

Every kilogram of a ship in a low orbit carries 32 megajoules, about as much as a kilogram of coal.
To land, the ship has to give all of it away. Engines could do it, with as much fuel as the launch
took. The air does it for nothing, if you let it take the energy slowly.

A ship that comes in too steeply is crushed. A ship that comes in too flat from the Moon flies
through the air and out again. Between the two is a corridor, and without wings it is less than one
degree wide.

**In this chapter you will learn:**

- how large the deceleration becomes, and why it does not depend on the shape of the ship
- why a blunt nose stays cooler than a sharp one
- what lift changes: less load, more time, more heat in total
- how a ship that must keep its nose high steers by leaning to the side
- how to plan the burn that ends an orbit, and how to hit a runway from half a world away
- why a computer that flies must be able to look ahead

## The corridor

We begin with the simplest ship, a capsule without lift. It has a mass, a cross section and a drag
coefficient, and only the combination $\beta = m/(c_D A)$ counts. The larger it is, the less the air
can do to the ship. For ours it is 350 kilograms per square meter:

```rust
{{#include ../../code/entry.rs:capsule}}
```

`ch06_entry` lets it come home from the Moon. It arrives with 11 kilometers per second at 120
kilometers, where we let the air begin. The only choice is the angle:

```text
{{#include ../../code/output/ch06_entry.txt:1:11}}
```

![Three returns from the Moon with 11 kilometers per second, for a capsule without lift. The numbers are the angle at 120 kilometers and the largest deceleration.](../images/ch06-corridor.svg)

At 5.3 degrees the capsule leaves the air again. It is slower than before, so it will come back, but
hours or days later and at some other place. At 7.5 degrees the crew is pressed into their seats
with 25 g. A healthy person who lies on their back can stand about 12 g for a short time. So we ask
for the flattest and for the steepest angle at which the capsule comes down with not more than this:

```text
{{#include ../../code/output/ch06_entry.txt:12:14}}
```

Without lift, the corridor is 0.8 degrees wide. Now look at the second and the third line. If the
capsule gets a little lift, three tenths of its drag, the corridor becomes three times as wide. The
lift works in both directions: a capsule that is too steep points it up, and a capsule that is too
flat points it *down*, to stay in the air. The Apollo capsules did exactly this. Their center of
mass was a little beside the middle, so they flew a little inclined, and this was enough lift.

From a low orbit all this is easier. The ship cannot escape any more, and a flat path is no danger.

## How hard

It is remarkable how much one can say about the load without knowing the ship. Take a capsule that
is so fast and so steep that its path is a straight line, and air whose density becomes smaller by
the factor $e$ over the height $H$. Its speed changes with $dv/dt = -\varrho v^2/2\beta$, and its
altitude with $dh/dt = -v\sin\gamma_E$. Divide the first by the second, and the time disappears:

$$
\frac{dv}{dh} = \frac{\varrho\,v}{2\beta\sin\gamma_E}
\quad\Longrightarrow\quad
v = v_E\, e^{-\varrho H/(2\beta\sin\gamma_E)}.
$$

The speed depends only on the density that the ship has reached. The deceleration
$\varrho v^2/2\beta$ is largest where $\varrho = \beta\sin\gamma_E/H$. Put this into both formulas:

$$
a_\text{max} = \frac{v_E^2 \sin\gamma_E}{2 e H}, \qquad v = \frac{v_E}{\sqrt{e}}.
$$

$\beta$ has disappeared! A heavy ship and a light one feel the same largest load. The heavy one only
feels it deeper in the air. And both have the same speed at this moment, 61 percent of the first
one. H. Julian Allen and Alfred Eggers found this in the 1950s, when the question was how a warhead
comes through the air.

```text
{{#include ../../code/output/ch06_entry.txt:16:24}}
```

![Deceleration of a capsule from a low orbit for three angles, and the values of the formula at the bottom. At 2 degrees the path is not straight, and the formula fails.](../images/ch06-deceleration.svg)

For steep paths, the formula is right to about ten percent, and the rest comes from the real
atmosphere, which becomes thinner a little faster up there. For flat paths it fails. At one degree
it promises 2.8 g, and the capsule feels 8.4. The path does not stay flat: as soon as the capsule is
slower than an orbit, it falls, and in the end it falls steeply. *Every* capsule without lift that
comes from an orbit has to stand about 8 g. No clever angle avoids it.

## How hot

Where does the energy go? If all of it went into the ship, the ship would evaporate, because 32
megajoules are many times what is needed to melt and boil a kilogram of iron. Fortunately, nearly
everything goes into the air. The question is what part of it does not.

At these speeds the air cannot step aside. It is compressed in front of the nose and becomes hotter
than the surface of the Sun. This is not friction. It is the same as in a bicycle pump. Between the
hot gas and the ship lies a thin layer through which the heat has to go. It is thicker in front of a
blunt nose, as the air there flows away slowly. Sutton and Graves gave a simple formula for it in
1971:

$$
\dot q = k \sqrt{\frac{\varrho}{r_n}}\; v^3, \qquad k = 1.74 \cdot 10^{-4}
$$

in SI units for the air of the Earth. It is the heat per second and square meter at the foremost
point, and $r_n$ is the radius of the nose:

```rust
{{#include ../../code/entry.rs:heat}}
```

A large radius makes *less* heat. This was against all intuition. Fast things had been pointed until
then, like the rockets in the comics. Allen saw in 1951 that a pointed nose would burn. This is why
the capsules came home with the wide end first.

The formula says one more thing. The heat grows with the third power of the speed, but only with the
square root of the density. So it is hottest early, high up, when the ship is still fast. The load
comes later.

![Heating of a falling capsule and of a glider that stays high. The glider's nose stays cooler, but it is hot for twenty minutes.](../images/ch06-heating.svg)

The figure compares a capsule, whose nose has a radius of 3 meters, with a glider, whose nose has
one of 1 meter. The glider has a lower peak, but five times as much heat in all. This decides what
the ship is made of. A capsule can use a shield that burns away slowly and takes the heat with it.
The Space Shuttle flew again and again, so it needed tiles that stay as they are, glow, and send the
heat back into space.

## Flying on nothing

A glider stays high, where the air just carries it. At which altitude is this? The lift and the
curvature of the Earth together have to hold the weight:

$$
\frac{1}{2}\varrho v^2\, c_L S \cos\varphi = m\left(g - \frac{v^2}{r}\right).
$$

At the speed of an orbit the right side is zero. The slower the ship becomes, the more it weighs,
and the deeper it must fly. So each speed has its altitude. This is called **equilibrium glide**,
and the ship follows it nearly by itself.

The angle $\varphi$ is the bank. A ship that comes from orbit has to keep its nose at 40 degrees,
whatever it wants, because only its belly has the tiles for the heat. It cannot use the angle of
attack to change its lift. What it can do is lean to the side:

![A ship that must keep its nose high cannot use the angle of attack to choose its lift. It leans to the side.](../images/ch06-bank.svg)

Only $L\cos\varphi$ carries the ship. If it leans more, it needs denser air for the same lift. There
the drag is larger, and it comes less far. Banking is a throttle that works without an engine. The
example asks for the range of a Delta-glider:

```rust
{{#include ../../code/examples/ch06_entry.rs:ranges}}
```

```text
{{#include ../../code/output/ch06_entry.txt:28:34}}
```

The Delta-glider has marvelous wings. It can choose any place between 6,000 and 17,000 kilometers
ahead. For comparison, a third of the way around the Earth is 13,000.

There is a price. The other part of the lift, $L\sin\varphi$, pulls the ship to the side, and after
some minutes it flies in the wrong direction. So it leans to the other side, and later back again.
The Space Shuttle came home in such long S-turns.

## The plan

Let us bring a Delta-glider home, from an orbit at 370 kilometers to the runway in Florida, without
engines after the first burn. The program has three parts.

**The forecast.** The most important question of a pilot without an engine is "where will I end?"
There is no formula for it. But we have a computer that can fly the rest of the way in its head. It
uses a simpler world: the ship is a point, it always goes straight ahead, and the Earth is a ball
whose ground moves with a constant speed. The wings, however, are the real ones:

```rust
{{#include ../../code/homecoming.rs:push}}
```

The flight ends when the ship has only 750 meters per second. Then it is about 25 kilometers high,
and the approach to the runway begins (Chapter 13).

**The burn.** To leave an orbit, a ship does not have to fall from it. A hundred meters per second
against the motion lower the other side of the orbit into the air. From 370 kilometers the ship
arrives there with an angle of 1.4 degrees. The only question is *when*. The program computes how
far the ship would come if it slowed down now. This is a little less than around the world. Then it
waits until the runway is so far ahead.

It plans the forecast with a bank of 50 degrees, in the middle of what is possible. If the ship
comes too far later, it can lean more, and if it comes too short, it can lean less. A plan at the
edge of the possible would leave no room for mistakes.

**The entry.** Every 20 seconds, the program asks for the bank with which the ship arrives:

```rust
{{#include ../../code/homecoming.rs:range}}
```

It is the bisection of Volume 1 again. Who leans more comes less far, so ten tries give the angle to
a tenth of a degree. This method has the name *predictor–corrector*. It does not matter that the
forecast is a little wrong, because the next one starts from the real place. The closer the ship
comes, the less can go wrong.

## Not too firmly

If you hold the bank constant, the ship does not glide calmly. It comes from space with 200 meters
per second downward, falls too deep, is thrown up again, and bounces along the air like a flat stone
on a lake. This is the phugoid from Chapter 4, with periods of several minutes. Somebody has to damp
it.

In equilibrium glide the ship sinks slowly. With the drag $D$ and the lift $L$ the formula above
gives, after some lines, a vertical speed of

$$
\dot h = -\frac{2 g H}{v}\,\frac{D}{L\cos\varphi},
$$

some 20 meters per second. The program compares this with the real vertical speed. If the ship sinks
faster, it leans less, and if it climbs, it leans more:

```rust
{{#include ../../code/homecoming.rs:lean}}
```

It matters that the forecast uses the *same* function. A forecast must know how the pilot will
behave, or it predicts the flight of somebody else.

Which side the ship leans to is decided by the direction to the runway. If the runway is more than
17 degrees to the right of the path, it leans to the right, until the runway is 17 degrees to the
left:

```rust
{{#include ../../code/homecoming.rs:wish}}
```

The result goes to the pilot from Chapter 4, who has only learned to hold an angle of attack and a
bank. The function `attack` says which angle:

```rust
{{#include ../../code/homecoming.rs:attack}}
```

The jump at 5.8 kilometers per second was not in the first plan. I wanted to keep the nose at 40
degrees much longer, but the glider did not do it. At 3.8 kilopascals its nose fell to 17 degrees,
although the elevator was up as far as it goes. This table shows why:

```text
{{#include ../../code/output/ch06_entry.txt:36:38}}
```

The lift attacks 0.3 meters behind the center of mass (Chapter 4). Above twelve degrees it turns the
nose down more strongly than the elevator can turn it up. At 40 degrees 8.8 kilonewton meters are
missing for every kilopascal, and only the thrusters can give them. They can do this in thin air,
but not for long. And once the nose begins to fall, it meets larger and larger torques, down to 20
degrees. So the ship has to change to a low nose before the air does it, and it is better to do this
on purpose.

## At work

```text
{{#include ../../code/output/ch06_entry.txt:40:63}}
```

Read this like a logbook. For six minutes after the edge of the air, nothing happens. At 75
kilometers the wings catch the ship, and for a quarter of an hour it glides at nearly the same
altitude, with a fifth of its weight on the wings, and the orbit still carries the rest. At 5.8
kilometers per second the nose comes down. Now it flies like an airplane, but at Mach 17. It becomes
slower and heavier, changes the side nine times, and never feels more than 2 g. After 54 minutes and
15,700 kilometers it is one kilometer from the place where it should be.

The capsule had 8 g and three minutes. The glider has 2 g and most of an hour, but its nose had to
stand 998 megajoules per square meter. You cannot have both.

Is this luck? Three other orbits lead to the same runway from other directions:

```text
{{#include ../../code/output/ch06_entry.txt:65:69}}
```

The errors are between two and seven kilometers. A glider that is 25 kilometers high has no problem
with that.

With a second argument, the example writes the flight in its hottest phase into a scenario. Then you
can look at it, or fly the rest yourself:

```sh
cargo run -p volume-3 --example ch06_entry -- data entry.scn
cargo run --release -- --scenario entry.scn --cockpit
```

## In Orbiter

The original computes the forces of an entry, but no temperatures. A ship that comes in too fast
glows (Chapter 16), and nothing breaks, unless the ship itself checks this. The Delta-glider of the
original does, if damage is switched on in the Launchpad: a dynamic pressure above 300 kilopascals
or too much load on the wings damages it. In our flight the pressure was 10 kilopascals.

No instrument of the original predicts where an entry ends. The Map MFD shows the track of the orbit
over the ground, and pilots learn from tables how far before the runway they have to burn
(User Manual, Chapter 25). The port does it in the same way. A forecast like that of this chapter
would be a good MFD, but it is not a part of Orbiter, and so it belongs into a plugin
(Volume 4, Chapter 10).

The pilot of this chapter uses nothing that the simulator does not offer to everybody: it looks at
`Surroundings`, asks the airframe of its own ship for its forces, and moves rudders and levers.

## How we know

- The formula of Allen and Eggers is tested against a flight in the air for which it was made. The
  load agrees to 3 percent and the speed to one:

```rust
{{#include ../../code/entry.rs:test_formula}}
```

- The flights of the capsule use the standard atmosphere of Chapter 1, and those of the glider in
  the simulator use the airframe of Chapter 3, which is compared with the original's C++ code.
- The forecast is checked by the flight itself. Four orbits end within seven kilometers of the goal
  after more than 15,000. If the forecast were wrong by one percent all the way, this would be a
  hundred.
- The formula for the heat is not tested. Nothing in the simulator depends on it.

## What it leaves out

Our ships do not become hot. A real glider has to choose its bank for the *heat* in the first
minutes, and only then for the range. Its nose and the edges of its wings limit how deep it may
dive.

The air is still and always the same. In reality its density at 80 kilometers can differ by tens of
percent from the standard, and nobody knows it before. The corrections of the program would cope
with this, because they do not ask why the ship is not where it should be.

At more than about 3 kilometers per second, the molecules of the air break apart, and the gas in
front of the nose conducts electricity. No radio wave comes through. The coefficients of a wing
change, too. The Delta-glider of Orbiter has the same ones at Mach 5 and at Mach 25.

## Summary

- The largest load on a steep path is $v_E^2\sin\gamma_E/2eH$. It does not depend on mass and shape.
- From the Moon there is a corridor. Without lift it is less than a degree wide, and a little lift
  makes it three times as wide.
- From a low orbit, a capsule without lift feels about 8 g, a glider hardly 2. The glider gets less
  heat per second and more in all.
- Heat grows with $v^3\sqrt{\varrho/r_n}$. A blunt nose is a cool nose.
- A ship with a fixed angle of attack steers by its bank. It chooses the range with the size of the
  angle, and the direction with its sign.
- A forecast that is repeated often may be simple. It must know how the pilot will behave.

## Exercises

**1.** Compute the kinetic and the potential energy of one kilogram in an orbit at 200 kilometers.
How many kilograms of water of 20 degrees could it turn into steam?
*Hint:* To warm a kilogram by one degree takes 4.19 kilojoules, and to evaporate it 2,260.

**2.** Derive the two formulas of Allen and Eggers from
$v = v_E\,e^{-\varrho H/(2\beta\sin\gamma_E)}$.
*Hint:* The deceleration is a function of $\varrho$ alone. Where is its derivative zero?

**3.** A probe reaches Mars with 5.6 kilometers per second and an angle of 12 degrees. The height
$H$ is about 11 kilometers there. How large is the load? At which density does it occur for $\beta$
= 100, 350 and 1500 kg/m²? Compare this with the air at the ground, 0.02 kg/m³. What does this mean
for heavy landers?
*Hint:* $\varrho = \beta\sin\gamma_E/H$.

**4.** By how much does the heating at the nose change if its radius is ten times smaller? If the
density is doubled? If the speed is halved?
*Hint:* You need no computer, but `heat` is there if you want to be sure.

**5.** Start above the longitudes −60, −30 and 0 degrees instead. How far is the runway beside the
path when the ship begins its entry? Does it always arrive?
*Hint:* `Homecoming::bearing` gives a distance and a direction. The angle between path and direction
tells the rest.
