# Answers to the Exercises

Most answers come with a small program. It is in the folder `volume-2/code/examples`, with the name
`appe_chapter_N`, and what it prints is in `volume-2/code/output`. If your own answer looks
different and gives the same numbers, it is just as good.

## Chapter 1

**1.** The right wing points to the south, up is up, and the nose is in the east. In the frame of
the horizon ($x$ east, $y$ up, $z$ north) the columns are $(0, 0, -1)$, $(0, 1, 0)$ and
$(1, 0, 0)$. The program agrees:

```text
{{#include ../../code/output/appe_chapter_1.txt:2:4}}
```

**2.** Bank by 90 degrees to the left. Your back points to the left now, so "nose up" is "nose
left". Pitch up by 90 degrees, and take the bank back:

```rust
{{#include ../../code/examples/appe_chapter_1.rs:left}}
```

Every turn is about an axis of the ship, so each new one stands on the right. Airplanes turn like
this all the time: they bank and pull. And if one kind of thruster fails in space, this is how you
live without it.

**3.** We want $2\arctan(k\,x/2) = x$ with $x = w\,\Delta t$, so
$k = \tan(x/2) / (x/2) \approx 1 + x^2/12$. The next term of the tangent is what remains. It makes
an error of $x^5/120$ in a step, and in a full turn an error with the fourth power of $x$:

```text
{{#include ../../code/output/appe_chapter_1.txt:10:13}}
```

With ten times as many steps, the repaired version gets ten thousand times better.

**4.** From $a\,t = b$ follows $t = a^{-1} b$, and the inverse of a turn is `inverse()`:

```rust
{{#include ../../code/examples/appe_chapter_1.rs:between}}
```

```text
{{#include ../../code/output/appe_chapter_1.txt:16}}
```

It is half a turn about the station's vertical axis. The Shuttle is parked the wrong way around
below the station.

**5.** Longer than you will wait. After ten million steps, two days of flight at 60 frames per
second:

```text
{{#include ../../code/output/appe_chapter_1.txt:19:21}}
```

The errors of rounding are not random here. Every step multiplies with the *same* rounded numbers,
whose length is not quite 1, and so the errors go in one direction and grow with the number of
steps. After a year they would still be small. The reason for dividing by the length is not
rounding. It is the original's step, which leaves the sphere on purpose.

## Chapter 2

**1.** The force points forward and the engine is one meter to the right, so the whole torque is
about $y$:

```rust
{{#include ../../code/examples/appe_chapter_2.rs:engine}}
```

```text
{{#include ../../code/output/appe_chapter_2.txt:2}}
```

With a constant angular acceleration $a$, the angle is $\frac{1}{2}at^2$. You have less than three
seconds to notice that an engine has failed, and to switch off the other one.

**2.** The disturbance grows by the factor $e^{\lambda t}$, so it needs $\ln(100)/\lambda$ to make
up for the factor 100:

```text
{{#include ../../code/output/appe_chapter_2.txt:4:5}}
```

A hundred times more care gives you 48 more seconds. To postpone the flip by another 48 seconds, you
need a hundred times more care again. No nut can be thrown well enough.

**3.** With the same $\mathbf{L}$, the energy $L^2/2J$ is smallest about the axis with the largest
moment. This is $y$, so in the end the glider spins flat, like a frisbee:

```rust
{{#include ../../code/examples/appe_chapter_2.rs:flat}}
```

```text
{{#include ../../code/output/appe_chapter_2.txt:7}}
```

Only a turn about this axis is safe for a body that bends. Explorer 1 was a thin pencil, and it spun
about its long axis, the one with the *smallest* moment. It had four thin antennas that bent, and
within hours it tumbled end over end.

**4.** The original makes ten parts at most:

```text
{{#include ../../code/output/appe_chapter_2.txt:9}}
```

Almost half a turn in one look is far beyond what any integrator can do. Near a planet the original
would not even try: a step of 167 seconds is more than a hundredth of a low orbit, so the ship
follows its ellipse and stops tumbling.

**5.** To point to the Earth all the time, LDEF has to turn with the rate $n$ of its orbit. The
damper brakes this turn with $\frac{3\mu}{r^3} D\, J_x n$, where $D$ is its damping. The Earth can
balance it only if the satellite hangs a little askew, at the angle $\theta$ with
$\frac{3\mu}{r^3}(J_x - J_z)\sin\theta = \frac{3\mu}{r^3} D\, J_x n$. The strength of the tide
cancels:

$$
\theta \approx \frac{D\, n\, J_x}{J_x - J_z}.
$$

```text
{{#include ../../code/output/appe_chapter_2.txt:11}}
```

The simulation at the end of the chapter arrives at the same angle.

## Chapter 3

**1.** Without the line, `Design::body` takes twice the size about $x$ and $y$, and once the
size about $z$:

```text
{{#include ../../code/output/appe_chapter_3.txt:2}}
```

The same torque would turn the station three and a half to five times faster. The guess grows with
the size of a ship, but a moment of inertia per kilogram grows with its *square*, so for a large
ship the guess is far off.

**2.** Thrusters 1, 3 and 6 are left: two that push up and one that pushes down. So one of the first
two has to go. Try both:

```text
{{#include ../../code/output/appe_chapter_3.txt:5:6}}
```

Switch off thruster 3. Then the last two sit on the same side of the ship, one in front and one
behind, and nothing banks. The ship needs twice as long to reach the same spin, because half of the
torque is gone. The propellant for this spin is the same, since every newton still pushes with the
same lever arm.

**3.** The module only has to change the contents of the tank:

```rust
{{#include ../../code/examples/appe_chapter_3.rs:leak}}
```

It belongs in the phase `Forces`. The ships are weighed at the end of each step, so the loss of a
step makes the ship lighter from the next step on. (Propellant that burns counts already in its own
step, but for this leak the difference is too small to matter.) We have put it into
`Thrust::Command`, although it commands nothing. The reason is that `burn` changes tanks, too, and
two systems that change the same thing need an order. In the other order, a tank that is nearly
empty would run dry at another moment, and flights would not be repeatable.

```text
{{#include ../../code/output/appe_chapter_3.txt:8}}
```

**4.** Two thrusters with 250 newtons each push at a distance of 12 meters:

```text
{{#include ../../code/output/appe_chapter_3.txt:10:11}}
```

That is a third of a revolution per second, for 51 *milligrams* of propellant. With its strange
exhaust speed, LDEF could do this a million times.

**5.** What every ship has: `Ship`, a place (`State`, and `Orbits` with a `Course`), an `Attitude`,
a `Hull`, a `Mass` and a `Rigid`. The place is that of the old ship, plus the place of the tank
within it, turned by the attitude. The tank keeps the component `Tank`, but it is a part no longer,
so its `PartOf` has to be removed. And there is a trap. The engines of the old ship still have
`FedBy` with this tank. If you leave that as it is, they drink from a tank that flies kilometers
behind them, through a very long and quite invisible hose.

## Chapter 4

**1.** No. The second half of the propellant gives much more than the first:

```text
{{#include ../../code/output/appe_chapter_4.txt:2}}
```

The first half had to push the second one along. A gauge that shows only kilograms is a bad adviser.
From Chapter 12 on we count in $\Delta v$.

**2.** One gain for each stage, and between them the empty shell of the first one falls away:

```rust
{{#include ../../code/examples/appe_chapter_4.rs:stages}}
```

```text
{{#include ../../code/output/appe_chapter_4.txt:4:5}}
```

The single stage reaches an orbit on paper, with a margin of 350 meters per second. A little more
structure, and it does not. The rocket with two stages has the same mass, the same propellant and
the same engines, and it can go on to the Moon.

**3.** The exhaust speed is $316 \cdot 9.80665 = 3099$ meters per second:

```text
{{#include ../../code/output/appe_chapter_4.txt:7}}
```

A fifth of the propellant that Atlantis carries for its work in orbit is needed to come home.
Whoever forgets this stays up there.

**4.** The thrust is equal to the weight, so the acceleration of the engine is $g$ all the time,
and after the time $t$ the engine has spent $\Delta v = g\,t$:

```text
{{#include ../../code/output/appe_chapter_4.txt:9:10}}
```

The ship has not moved at all. This is why a landing should be fast, and why a rocket climbs steeply
at first: each second in which the engine carries the weight costs almost ten meters per second on
the Earth.

**5.** With $x=b/m$, the exact gain is $-v_e\ln(1-x) \approx v_e\left(x + \frac12 x^2\right)$. The
original has $\frac{F}{m}\,t = v_e x$. So $\frac12 v_e x^2$ is missing, and with $v_e x = a\,t$ this
is $\frac{a\,b}{2m}\,t$. The acceleration $a = F/m$ grows by $\frac{a\,b}{m}$ in each step. If we
add up all steps, the sum of these growths is the difference between the last and the first
acceleration, and the error is

$$
\frac{t}{2}\left(a_1 - a_0\right).
$$

```text
{{#include ../../code/output/appe_chapter_4.txt:12}}
```

This is the number in the table for steps of one second, where the tank becomes empty exactly at the
end of a step. In the other lines, the last step adds its gift.

## Chapter 5

**1.** The first tap gives the ship a spin of $2400/2850 \cdot 0.1$ radians per second, and it rises
evenly until the second tap takes the spin away again:

```text
{{#include ../../code/output/appe_chapter_5.txt:2}}
```

The two taps themselves count as one tap at full spin, so you wait for a tenth of a second less than
$90/4.82$ seconds.

**2.** "Nose up" fires the thrusters 1, 3, 6 and 8, and "bank left" fires 1, 5, 4 and 8:

```text
{{#include ../../code/output/appe_chapter_5.txt:4:5}}
```

The first line shows how many wishes each thruster gets. Two of them get two, but they cannot do
more than fire. The other four are in pairs at the same place, and push against each other: 3 and 4
in front on the left, and 5 and 6 behind on the right. They only burn propellant. So the ship turns
about both axes with *half* the torque of a single key. If you want to turn quickly, press one key
after the other.

**3.** While you hold the key, only the retro engines burn, with full thrust. When you let it go,
the main engines burn again with 0.7, because nobody has moved the lever. In `obey`, a key for one
of the two groups holds the other one at $-1$. The level is the lever plus what is held,
$0.7 - 1 = -0.3$, and a level below zero is zero.

**4.** By a third of its way:

```text
{{#include ../../code/output/appe_chapter_5.txt:7}}
```

The lever can stand at 0, at a third, at two thirds and at the end. Whoever wants half thrust goes
back to real time first. This is a good habit for everything that you do by hand.

**5.** This is the part that needs thought:

```rust
{{#include ../../code/examples/appe_chapter_5.rs:stick}}
```

```text
{{#include ../../code/output/appe_chapter_5.txt:9:12}}
```

Around the middle there is a **dead zone** in which the stick says nothing. Behind it, the value
starts again at zero. Without the subtraction, a stick that leaves the zone would begin with a jump
of 0.15. Without the division, it would never reach more than 0.85. The system around it asks each
gamepad for `left_stick()` and for `get(GamepadButton::RightTrigger2)`, and hands the numbers to the
pilot of the ship in `Focus`, just as `fly` does it for the keyboard. It has to run after `fly`,
which takes the hands off everything first.

## Chapter 6

**1.** The edges from the first corner are $(0,0,1)$ and $(0,1,0)$, and their cross product is
$(-1, 0, 0)$. In the axes of the ship, which are those of the original, it points out of the front.
So the front faces the left side, and somebody at $x > 0$ sees nothing there.

**2.** This is a file with everything that `Model::read` needs:

```rust
{{#include ../../code/examples/appe_chapter_6.rs:pyramid}}
```

```text
{{#include ../../code/output/appe_chapter_6.txt:1:4}}
```

The normal at the origin points away from the three axes, as it should. At the other corners it is a
mean of three sides, and the graphics card blends these means over all triangles, as if the pyramid
were a pebble. For sharp edges, each of the four triangles needs three corners of its own, which
makes twelve. Then every corner belongs to one triangle and gets the normal of that triangle.

**3.** Each joint has its middle in the state 0.5, so that it can turn both ways, and turns by a
full circle from 0 to 1:

```rust
{{#include ../../code/examples/appe_chapter_6.rs:arm}}
```

```text
{{#include ../../code/output/appe_chapter_6.txt:5:8}}
```

On paper: the first part goes 4 meters up. The second joint takes the turn back, so the second part
goes 3 meters to the right. The third part goes 1 meter down. The end is at $(3, 3)$. Note that no
joint knows where the others are. `changes` multiplies the movements, one after the other.

**4.** The ground reflects 30 % of 130,000 lux. A sphere that shines evenly looks from outside as if
its light came from its center, and it gets thinner with the square of the distance from there:

```text
{{#include ../../code/output/appe_chapter_6.txt:9}}
```

This is a quarter of the sunlight, and far more than in any office. In photographs of real
spacecraft in low orbits, the dark side is seldom dark. The number is an upper limit: away from the
middle of the day side the ground gets less light, and an ocean without clouds reflects much less
than 30 %.

**5.** The function looks where the gear is going, or, if it stands still, where it is:

```rust
{{#include ../../code/examples/appe_chapter_6.rs:switch}}
```

```text
{{#include ../../code/output/appe_chapter_6.txt:10}}
```

After five seconds somebody changes their mind. The gear turns back from where it is, and it arrives
after another five seconds. The system `run` stops it there.

## Chapter 7

**1.** To escape, the ship needs $\sqrt{2}$ times the circular speed, which is 41 % more:

```text
{{#include ../../code/output/appe_chapter_7.txt:2:3}}
```

This is less than a tenth of the tank. In the program, `High` grows faster and faster during the
burn, and after nearly two minutes a line stands there instead of a number. The formula for the
ideal push is good enough here: in these two minutes the ship rises by only 12 kilometers, so the
whole burn happens in nearly the same place.

**2.** The new orbit has its highest point at 2000 and its lowest at 100 kilometers, so half its
long axis is the mean of the two distances from the center. The equation from Volume 1, Chapter 5,
$v^2 = \mu\,(2/r - 1/a)$, gives the speed at the highest point:

```text
{{#include ../../code/output/appe_chapter_7.txt:5}}
```

Only 19 seconds. It takes little to fall out of a low orbit, but it takes heat shields to survive
it.

**3.** The two orbits touch only where you burned. So you have to wait for one full revolution of
the new orbit, 222 minutes. When you are back at the lowest point, you are as fast as you were right
after the burn, and 1000 m/s *backward* bring back the old orbit. Turn the ship during the long
wait, not in the last minute. If you burn backward anywhere else, you get a third orbit, which has
neither the old height nor the old shape.

**4.** On the way the ship rises, so it has to start with a small push toward the Earth. In the mean
it has to sink by 42 meters in 250 seconds, or 0.17 m/s. The example tries both, with orbits around
the Earth alone:

```text
{{#include ../../code/output/appe_chapter_7.txt:7:8}}
```

The simple estimate is right to about a meter. The ship passes the station by 3 meters in the
direction of flight. In the ShuttlePB, 0.17 m/s are a tap of a quarter of a second on `Num 8`,
because four thrusters push at once. And do not forget the 40 meters to the right. Chapter 13 makes
a method out of this.

**5.** This file is enough:

```text
{{#include ../../code/Config/Vessels/Tug.cfg}}
```

```text
{{#include ../../code/output/appe_chapter_7.txt:10}}
```

The twenty engines are one main and one retro engine and the 18 small ones that Chapter 3 places by
itself. The tug has less than a third of the speed of the ShuttlePB, because its exhaust is slower
and its tank is smaller. But it has a retro engine, and so it can brake before a station without
turning around.

## Chapter 8

**1.** The strongest torque divided by the moment of inertia is the change of the spin in one
second. The example computes it from the designs, about the three axes nose up, nose left and right
wing down:

```text
{{#include ../../code/output/appe_chapter_8.txt:2:3}}
```

The long axis is the last one. A ShuttlePB with 100 degrees per second needs $100/46.4 = 2.2$
seconds with full thrust, and the soft end takes a little longer. The Delta-glider stops all three
axes at the same time, and the slowest one decides: $10/3.2 = 3.1$ seconds. A large ship is a
patient one.

**2.** The direction turns by 360 degrees per orbit. The program turns by a quarter of the angle per
second, so it needs four times this rate as an angle:

```text
{{#include ../../code/output/appe_chapter_8.txt:5:6}}
```

**3.** When the angle is zero, the ship should turn as fast as the direction does, about the axis of
the orbit. The angular momentum divided by the square of the distance is just this spin,
$\mathbf{w} = \mathbf{r} \times \mathbf{v} / r^2$. The program brakes every spin that it did not ask
for. So we subtract the right spin before it looks:

```rust
{{#include ../../code/examples/appe_chapter_8.rs:ahead}}
```

```text
{{#include ../../code/output/appe_chapter_8.txt:8}}
```

There is a plus sign in the code, because the spins of our library turn the other way round than the
cross product of a textbook. If you have a doubt about such a sign, let the ship fly: with the wrong
one, the error doubles.

**4.** `Outward` is `position`, and `Inward` is `-position`. The trouble is the third axis. When the
nose points away from the planet, the vertical is along the nose, and `up.y` is zero however the
ship is banked. The program is content with every position and lets the ship bank as it likes. It
needs another reference, and the prograde direction is a natural one: `velocity.y` instead of `up.y`
for these two directions. Then the wings lie along the path, or at a right angle to it, as you
prefer.

**5.** For the weight, the engine needs $mg/v_e$ kilograms per second:

```text
{{#include ../../code/output/appe_chapter_8.txt:10}}
```

With 2.43 kilograms per minute, 750 kilograms would last for 5.1 hours. But the ship becomes
lighter, and a lighter ship needs less. The time is $\frac{v_e}{g} \ln \frac{m_0}{m_1}$: hovering is
a burn that gives $g$ meters per second each second and gets nowhere. With an engine of today,
with an exhaust ten times slower, the same tank lasts for 47 minutes. This is why landers do not
hover for long.

## Chapter 9

**1.** First $f$, half the number of rows divided by the tangent of half the field of view, and
then $f$ times the tangent of the angle:

```text
{{#include ../../code/output/appe_chapter_9.txt:2:4}}
```

There are 640 columns on each side of the nose. With a field of view of 50 degrees, marks at 10 and
20 degrees are inside, and the one at 60 degrees is far outside. With a telescope of 20 degrees even
20 degrees are too much. With 90 degrees all three are inside, the last one by a few pixels.

**2.** The radius $R$ to the edge, the line of sight and the line from the center to the eye form
a triangle with a right angle at the edge. So the angle below the horizon has the cosine
$R/(R + h)$:

```text
{{#include ../../code/output/appe_chapter_9.txt:7:10}}
```

The bar at −10 degrees lies on the edge from a height of nearly 100 kilometers, where space begins
by the usual definition. From the Space Station the edge is 20 degrees down. The long bar of the
ladder is the horizon of a sailor, not the edge of the picture.

**3.** The place on the ground below you moves to the east, and you see your velocity minus that of
the ground:

```text
{{#include ../../code/output/appe_chapter_9.txt:13:15}}
```

Over the equator both velocities have the same direction. The difference is only in the speed. An
orbit over the poles crosses the equator at a right angle to the motion of the ground, and
$\arctan(494/7673)$ is 3.7 degrees. Away from the equator the ground is slower, and the angle
becomes smaller.

**4.** Both ways work. If you bank first, the ladder stands upright, and from then on each pair of
keys moves the circle in one direction only, along the tape or along the ladder. This is easier for
the eye. If you begin with the nose, you need two keys at the same time, but the bank at the end
turns the ship around its nose, and the nose stays where it is. With bank first, a part of a degree
of bank comes back, because turns about different axes cannot be exchanged (Chapter 1).

**5.** The display is a `Sketch`, and `outline` is public. The function gets the direction to the
Sun, whatever its length:

```rust
{{#include ../../code/examples/appe_chapter_9.rs:sun}}
```

The example calls it twice, for a Sun ahead and for one that is behind the pilot. Only the first one
gets a square:

```text
{{#include ../../code/output/appe_chapter_9.txt:18}}
```

In the simulator, the direction is the position of the Sun minus that of the ship.

## Chapter 10

**1.** The line covers half of a row above and half of a row below its middle:

```text
{{#include ../../code/output/appe_chapter_10.txt:2:4}}
```

At 3.0 the light is divided between the rows 2 and 3, and the line looks two pixels wide and dim. At
3.5 it is exactly on row 3, sharp and bright. At 3.25 it is in between. The sum is the same each
time, apart from the rounding. This is why the designer of a font likes to put horizontal strokes
into the middle of a row.

**2.** The display waits for seven frames of a sixtieth of a second:

```text
{{#include ../../code/output/appe_chapter_10.txt:7}}
```

The number on the screen is up to 7 kilograms old, of 750 in a full tank. For a look at the gauge
this is enough. To stop an engine at the right moment it is not, but at this time warp a finger is
not fast enough either.

**3.** Each channel takes the brighter of the two values:

```text
{{#include ../../code/output/appe_chapter_10.txt:10}}
```

These are the pixels of the red line from top to bottom. The third one is at the crossing. It has
the red of one line and the green of the other, and this is yellow, as with two lamps that shine on
the same spot. If the new color replaced the old one, the crossing would be red, and the order of
drawing would matter. Worse, a line that covers a pixel only a little would darken a bright pixel
below it.

**4.** If there are up to 12 choices, one page. If there are more, every page except the last one
has 11, and the last one has up to 12. So $p$ pages have room for $11p + 1$ choices, and $n$
choices need $(n - 1)/11$ pages, rounded up:

```text
{{#include ../../code/output/appe_chapter_10.txt:13}}
```

**5.** Contents divided by flow. If nothing burns there is no answer, and the type says so:

```rust
{{#include ../../code/examples/appe_chapter_10.rs:lasts}}
```

A full ShuttlePB has 1250 seconds with its main engine, about 21 minutes, and twice as long with the
hover engine, which has half the thrust:

```text
{{#include ../../code/output/appe_chapter_10.txt:16:18}}
```

## Chapter 11

**1.** A push forward leaves the lowest point where the ship is, and lifts the opposite side:

```text
{{#include ../../code/output/appe_chapter_11.txt:2:4}}
```

The main engine gave about 726 m/s in 30 seconds. The table of the burn ends with an apoapsis of
6.756M, and here it is 6.763M. The reason is the display, which rounds the speeds to whole meters
per second. The burn gave 725 and not 726, and one meter per second is worth more than eight
kilometers here. The push backward would be the last one: the periapsis is 783 kilometers below the
ground.

**2.** The width is the cosine of the tilt:

```text
{{#include ../../code/output/appe_chapter_11.txt:7}}
```

At 51.6 degrees it is 62 percent of the length. At 60 degrees it is exactly half, and at 90 degrees
you look at the edge of the orbit and see a straight line.

**3.** The pull of the Earth is $m_E/r^2$, and that of the Sun is $m_S/d^2$. Both are the same at
$r = d\sqrt{m_E/m_S}$:

```text
{{#include ../../code/output/appe_chapter_11.txt:10}}
```

This is where the curves in the figure cross, two thirds of the way to the Moon.

**4.** The time to the periapsis is negative after it, because an open orbit never comes back there:

```text
{{#include ../../code/output/appe_chapter_11.txt:13:17}}
```

The first line has the eccentricity and the speed far away. The energy
$\frac{v^2}{2} - \frac{\mu}{r}$ is $-\frac{\mu}{2a}$ everywhere on the orbit, and far away the
second term is zero. So $v^2 = -\frac{\mu}{a}$, and for an open orbit $a$ is negative.

**5.** The Sun pulls the ship and the Earth, and only the difference changes the orbit around the
Earth:

```text
{{#include ../../code/output/appe_chapter_11.txt:20:21}}
```

The difference is 190 times smaller than the pull itself, and only 1.2 percent of what the Earth
does. That is enough to change the periapsis by up to 70 kilometers per day, and too little to break
the ellipse. It is the same small difference that makes the tides of the oceans.

## Chapter 12

**1.** The type of the chapter has the answer:

```text
{{#include ../../code/output/appe_chapter_12.txt:2}}
```

Together this is 3.9 kilometers per second. The way to the low orbit is a little more than half of
the climb, if you count the energy. The rest is still to come.

**2.** From $v^2 = \mu(2/r - 1/a)$ with a fixed $r$, a small change of $v$ gives
$2v\,\Delta v = \mu\,\Delta a/a^2$. On a circle $a = r$ and $\mu = v^2 r$, so
$\Delta a = 2r\,\Delta v/v$. The length of the orbit is $2a$, and one end of it stays where the
ship is. So the other end moves by $2\,\Delta a = 4r\,\Delta v/v$. The program compares an orbit
computed from the changed velocity with the rule:

```text
{{#include ../../code/output/appe_chapter_12.txt:5:6}}
```

Around the Moon the orbit is much smaller, but the speed is smaller still.

**3.** Leaving costs $(\sqrt 2 - 1)v$, and turning costs $2v\sin(i/2)$. The speed cancels out, and
the angle is the same for every circle around every body:

```text
{{#include ../../code/output/appe_chapter_12.txt:9:12}}
```

The columns are the sudden push, the pilot's way and their ratio, 400 kilometers above the Earth.
For the angles that a pilot turns, the difference does not matter. A turn by 90 degrees costs
$\sqrt 2$ times the whole speed of the ship: it has to lose all of its old motion and gain the new
one.

**4.** The price is proportional to the speed, so take the node at the highest point:

```text
{{#include ../../code/output/appe_chapter_12.txt:15:16}}
```

It saves 210 m/s, nearly a third.

**5.** The burns follow each other at the lowest point, and between them the tug goes around once
without its engine:

```rust
{{#include ../../code/examples/appe_chapter_12.rs:parts}}
```

```text
{{#include ../../code/output/appe_chapter_12.txt:19:21}}
```

One long burn wastes 42 m/s, and four short ones waste only 2. The price is time: three more
revolutions, about five hours. Real probes that leave the Earth in this way take weeks for it.

## Chapter 13

**1.** The burn, the height of the opposite side and the time:

```text
{{#include ../../code/output/appe_chapter_13.txt:2:5}}
```

The first line is the way of the chapter. To let the station come around costs nearly seven times as
much with the same number of revolutions, and 15 revolutions still cost more than twice as much and
last a whole day. If you are ahead by only 20 degrees, a push forward is right. One revolution is
enough, because upward there is room.

**2.** Kepler's third law says $T \propto a^{3/2}$, so $\Delta T/T = \frac{3}{2}\,\Delta a/a$. In
the time $\Delta T$ the station flies the distance $v\,\Delta T$, and with $vT = 2\pi a$ this is

$$
\Delta s = v\,\Delta T = 2\pi a \cdot \frac{3}{2}\,\frac{\Delta a}{a} = 3\pi\,\Delta a.
$$

```text
{{#include ../../code/output/appe_chapter_13.txt:8}}
```

**3.** The forward velocity is $(4\cos\tau - 3)\,u_0$, with $\tau = nt$. It is zero when
$\cos\tau = \frac{3}{4}$:

```text
{{#include ../../code/output/appe_chapter_13.txt:11}}
```

So a push of one meter per second gets you 422 meters nearer, and not a meter more. The pilot in the
figure pushed with a quarter of this. One such push is good for 106 meters, and the station was 500
meters away.

**4.** The program lets the ship fly on after it has reached the goal, as if the engine did not
start:

```rust
{{#include ../../code/examples/appe_chapter_13.rs:safe}}
```

```text
{{#include ../../code/output/appe_chapter_13.txt:14:17}}
```

The push backward is five times cheaper, but the ship does not stop. In the next revolution it goes
past the station, and comes as near as 73 meters. A little error in the first burn, and it hits.
After a push toward the Earth the ship makes a loop that is closed. It never comes nearer than the
100 meters, and half a revolution later it is back where it started.

**5.** At a right angle to the plane the ship swings with the amplitude $r \cdot i$, and it goes
through the plane with the speed $v \cdot i$:

```text
{{#include ../../code/output/appe_chapter_13.txt:20:21}}
```

At one degree, the ship can miss the station by 118 kilometers, although `DTmin` is zero. And to
stop the swing costs 134 m/s, more than the whole race. The best place to stop it is the node, so
the plane comes first.

## Chapter 14

**1.** The ports are at the same place, so the centers are twice as far apart as a center from its
own port, a bit more than 20 meters. The other ship looks at you, and up is up for both. Then its
right side must be your left side, as with somebody who stands in front of you:

```text
{{#include ../../code/output/appe_chapter_14.txt:2:5}}
```

The port of the Delta-glider is 49 centimeters below its center. But this is so on both sides, and
therefore the centers have the same height.

**2.** If $\dot{s} = -s/100$, then $s = s_0\,e^{-t/100}$, with the time in seconds. The way from
$s_0$ to five meters takes $100 \ln(s_0/5)$ seconds. The last five meters at five centimeters per
second take another hundred:

```text
{{#include ../../code/output/appe_chapter_14.txt:8:9}}
```

Four times the distance costs only 139 seconds more, because far away the ship is fast. The program
needed 518 seconds instead of 491. At the beginning it stood still, had to turn, and went forward
only when it was in the corridor.

**3.** The program puts a ship 20 meters before a port, moves it by the offset, and then turns it:

```rust
{{#include ../../code/examples/appe_chapter_14.rs:late}}
```

```text
{{#include ../../code/output/appe_chapter_14.txt:12:16}}
```

The offset is the same as before, only on the other side. When you turn the nose by three degrees,
the port moves by $10.08 \cdot \sin 3° = 0.53$ meters. The first movement was for nothing.

**4.** The transponder. Its range is 50 times as large, so at the same distance its signal is
$50^2 = 2500$ times as strong as that of the beam:

```text
{{#include ../../code/output/appe_chapter_14.txt:19:22}}
```

This does not depend on the distance, so it never changes. The display shows `XPDR` and no port,
even right before it. Two transmitters on one channel are a mistake of the person who planned the
station. The five bars of the `COM/NAV` display do not help you to find it, because they show only
the strength of what the receiver hears.

**5.** Between two looks the ship flies the distance $v\,\Delta t$. If this is less than half a
meter, one of the looks falls into the half meter before the port, and another one into the half
meter behind it. If it is more than one meter, the two looks can never both be within half a meter
of the port:

```text
{{#include ../../code/output/appe_chapter_14.txt:25:29}}
```

Between these limits it is luck. In the table of the chapter the ships flew 75 centimeters per step,
and one in three was caught. At a time warp of 1000 even an approach by the rule of thumb is too
fast at the end.

## Chapter 15

**1.** The momentum of the small ship moves 451 tons afterward:

```text
{{#include ../../code/output/appe_chapter_15.txt:2:3}}
```

A quarter of a millimeter per second. The part of the energy that remains is $m/(m + M)$, less than
three thousandths. Nearly everything has to go into the dampers of the port. This is why the speed
matters even if the ship is small, and why it matters with its square.

**2.** Let the points on the $y$ axis be at $\pm b$ and those on the $z$ axis at $\pm c$. The
two points on the $x$ axis lie on the axis of the turn and do not count. With a sixth of the mass
for each point, the moment per kilogram is

$$
J_x = \frac{1}{6}\left(2b^2 + 2c^2\right) = \frac{b^2 + c^2}{3}.
$$

With $b^2 = \frac{3}{2}(J_x + J_z - J_y)$ and $c^2 = \frac{3}{2}(J_x + J_y - J_z)$ the sum is
$3 J_x$, and this is right. The other two follow in the same way. The formula needs
$J_y + J_z \ge J_x$, and every real body has this property.

**3.** The ships share the speed so that their momenta are equal, and the push acts at the port:

```rust
{{#include ../../code/examples/appe_chapter_15.rs:spring}}
```

```text
{{#include ../../code/output/appe_chapter_15.txt:6:8}}
```

The port of the ShuttlePB is one meter behind its center, and the ship is light, so it gets nearly
five degrees per second. The angular momentum of both together is zero, as it was before the push.
In the simulator it is not, because there the ships do not get these spins.

**4.** The center of the pair is below the main engines, so they push the nose down:

```text
{{#include ../../code/output/appe_chapter_15.txt:11:12}}
```

The small thrusters must fire with 83 percent of their strength all the time, and they have only 600
kilograms of fuel. It is better to use less thrust. With a fifth of the thrust of the main engines,
a fifth of the correction is enough.

**5.** The right velocity after the docking is the common one. The original keeps the old velocity
of the pair:

```text
{{#include ../../code/output/appe_chapter_15.txt:15:16}}
```

After one revolution a push $u$ along the orbit has moved a ship by $3uT$ (Chapter 13). Five
centimeters per second look harmless, and they are 800 meters.

## Chapter 16

**1.** Two degrees per second are 0.035 radians per second, and four meters away from the center
this is a speed of 14 centimeters per second. One revolution at this altitude takes 5545 seconds. A
push along the orbit moves something by $3uT$ in this time:

```text
{{#include ../../code/output/appe_chapter_16.txt:2:3}}
```

If the swing went forward, the load is behind the ship, and if it went backward, it is ahead.

**2.** The capsule has four fifths of the mass, so the common center is near to it, four fifths of
the way from the center of the ship to that of the capsule:

```text
{{#include ../../code/output/appe_chapter_16.txt:5:6}}
```

The engines push along a line that is two and a half meters below this center. The torque about the
$x$ axis is positive, and this turns the nose up. The ship would fly a loop instead of a straight
line. A real ship with such a load needs an engine that can be tilted, so that its thrust goes
through the common center, or a load that is not on its back.

**3.** For a place that is too far away, $s$ is greater than $2L$. The arc cosine of a number
above 1 does not exist, and `acos` returns `NaN`, "not a number". There is no error message. The
angles are `NaN`, then the place of the hand, and then the place of everything that hangs on it.
With an `Option` the caller has to think about it:

```rust
{{#include ../../code/examples/appe_chapter_16.rs:joints}}
```

```text
{{#include ../../code/output/appe_chapter_16.txt:8:11}}
```

The places are given as the distance in front of the shoulder and above it. For the first one the
arm is straight, and its angles are 90 and 0 degrees. The second is the place from the chapter. For
the third the arm has to be folded, and the shoulder would have to turn 85 degrees *down*. The arm
of the example cannot do this, because its shoulder turns only up, from 0 to 180 degrees. With the
elbow on the other side the elbow would have to turn backward, and it cannot do that either.

**4.** Both momenta have the same size, so each gets a share of the speed that belongs to the mass
of the other, as in `undock`:

```text
{{#include ../../code/output/appe_chapter_16.txt:13:14}}
```

It is the ship that flies away, not the capsule. In `release` you need the masses of both and a
second call of `accelerate`, with the opposite direction. Take care if the program of the ship has
added the mass of the load to its own: then it has to subtract it first.

**5.** The bottom of the ship is about one meter below its center, and the capsule needs 1.75 meters
of space. This line works:

```text
C 0 -2.9 -0.8  0 -1 0  0 0 1  X
```

It is the second hold, and the second one has the number 1. So the second capsule gets the line
`ATTACHED 0:1,PB-01`. It hangs upside down:

```text
{{#include ../../code/output/appe_chapter_16.txt:16:17}}
```

The hook looks to the capsule's own "down", and it must look against the hold. The hold looks down,
so the hook looks up, and the top of the capsule is below.

## Chapter 17

**1.** From now until the intercept, the display shows `DTi` = 252.8 thousand seconds, which are
2.93 days. The Moon moves by 32.56 - 353.94 + 360 = 38.6 degrees in this time, or 13.2 degrees per
day. A whole revolution in 27.32 days gives an average of 13.18. But the speed changes along the
way:

```text
{{#include ../../code/output/appe_chapter_17.txt:1}}
```

The Moon is on its way to the lowest point of its orbit, and it gets faster. Between its slowest and
its fastest day, the difference is about three degrees.

**2.** It would pass farther away than that. Far from the Moon the ship has 1112 meters per second.
Without any pull it would fly along a straight line, and the angular momentum divided by the speed
is the distance between this line and the center of the Moon:

```text
{{#include ../../code/output/appe_chapter_17.txt:3:4}}
```

The line moves by 297 kilometers in one second, and the lowest point by 219. The pull of the Moon
draws the paths together. It also means that the Moon catches ships from a circle that is much
larger than itself. Everything that comes nearer than about 4100 kilometers to the center hits the
ground, although the Moon has a radius of only 1738.

**3.** The burn has to begin 28 seconds earlier, so that the ship crosses the orbit of the Moon
later than the Moon:

```text
{{#include ../../code/output/appe_chapter_17.txt:6:7}}
```

This sounds wrong: whoever starts earlier comes too late. But with the burn farther back on the
circle, the whole ellipse is turned back, and the ship reaches the orbit of the Moon at a place
where the Moon has already been. Braking costs nearly the same. But a ship that does not brake is
pulled forward by the Moon. It comes back only to 270,000 kilometers, and it needs its engine to get
home.

**4.** The difference is one variable, the base of the fourth look:

```rust
{{#include ../../code/examples/appe_chapter_17.rs:step}}
```

```text
{{#include ../../code/output/appe_chapter_17.txt:9:12}}
```

With half the step, the error of the wrong order is half as large. This is a method of the first
order. The right order is so good that rounding hides the rest: with ten meters per second per step,
it is 40 centimeters away after 370,000 kilometers.

**5.** Both ends are bad. Far out there is no Oberth effect (Chapter 12), and the ship has to brake
away nearly all of its 1112 meters per second. And a low circle lies deep in the pull of the Moon.
There even a ship that comes with the speed of escape has to lose 41 percent of the speed of the
circle, and this speed is higher the lower the circle is. The best place is between them:

```rust
{{#include ../../code/examples/appe_chapter_17.rs:circles}}
```

```text
{{#include ../../code/output/appe_chapter_17.txt:14:19}}
```

The derivative is zero at $r = 2\mu/v^2$. At this distance the speed of escape is the same as the
speed far away. For a landing the high circle is no advantage, because the way down has to be paid
later.

**6.** The Moon flies about one kilometer per second. In 15 minutes, or 900 seconds, this is 900
kilometers, half of its radius. The orbit at 265 kilometers takes 5380 seconds, so at the beginning
of the last revolution the Moon in the forecast is 5400 kilometers away from the right place, three
times its radius. A plan that looks perfect on the screen would miss the Moon.

## Chapter 18

**1.** On the way out the ship needs 259 days, and the Earth goes through 0.709 revolutions in this
time, but Mars and the ship arrive only half a revolution from the start. So the Earth is 0.209
revolutions, or 75 degrees, ahead of Mars at the arrival. On the way back the ship needs 259 days
again, and it has to meet the Earth half a revolution later. For this the Earth must be 0.209
revolutions *behind* Mars when the ship starts. The Earth is faster, so its lead grows from 0.209 to
a whole revolution less 0.209. This is 0.582 of the 780 days:

```rust
{{#include ../../code/examples/appe_chapter_18.rs:visits}}
```

```text
{{#include ../../code/output/appe_chapter_18.txt:1:4}}
```

A visit to Mars takes 972 days, more than two and a half years, and the crew spends almost half of
it waiting. For Venus the flights are shorter, but the crew has to wait even longer. And Jupiter is
a matter of six years.

**2.** It is not:

```text
{{#include ../../code/output/appe_chapter_18.txt:6:10}}
```

From a high circle the last burn is smaller, because the ship has climbed already. But the climb
costs more than it saves, and the ship arrives at a place where it is slow. In a low orbit the same
fuel does more work. Do everything at once, and as low as possible.

**3.** This is the table:

```text
{{#include ../../code/output/appe_chapter_18.txt:19:29}}
```

The third day is a good one. A correction gets more expensive the longer you wait, because the error
has less time to be repaired. But on the first day the trick of the archer fails. The ship is still
so near that the Earth bends its way strongly, and Lambert's answer, which knows only the Sun, is
too far from the truth. On day 30, the ship and its goal are 179.8 degrees apart. This is the ridge
of the map, seen from the ship. A small error above or below the plane would need a very large push.
The days before and after it suffer, too. Real flights avoid corrections of this kind at such a
time.

**4.** A price that is infinite for long flights:

```rust
{{#include ../../code/examples/appe_chapter_18.rs:limit}}
```

```text
{{#include ../../code/output/appe_chapter_18.txt:12:17}}
```

For 120 days one has to pay more than twice as much. Most of the difference is due at Mars, where
the ship arrives like a bullet. With 12.6 kilometers per second the Delta-glider could still do it.
A rocket of today could not.

**5.** Seen from Jupiter, the ship arrives with the difference between Jupiter's speed and its own.
It leaves with the same speed, but in another direction:

```rust
{{#include ../../code/examples/appe_chapter_18.rs:swing}}
```

```text
{{#include ../../code/output/appe_chapter_18.txt:31:38}}
```

The ship was slower than Jupiter, so it came from the front, as seen from the planet. It is turned
around, and then it flies in the direction in which Jupiter flies. The two speeds, which were
subtracted before, are now nearly added. From 7.4 kilometers per second it goes up to 18.4, without
any fuel. This is almost the speed at which one leaves the solar system. Jupiter has paid for it,
but nobody will ever measure how much slower it has become.

**6.** The height of the goal is $\sin b = \sin i\,\sin u$, and so the tilt $i$ follows from the
angle $u$:

```rust
{{#include ../../code/examples/appe_chapter_18.rs:ridge}}
```

```text
{{#include ../../code/output/appe_chapter_18.txt:40:45}}
```

After a quarter of a revolution, a degree is a degree. But two degrees before the opposite point,
the plane must be tilted by 30 degrees to be one degree high there. The table takes a ship that has
the speed of the Earth and turns it, as in Chapter 12. This is the ridge between the two valleys.

## Chapter 19

**1.** While the ship climbs, it goes around by 180 degrees and the station by 176. So the ship has
to begin the climb when it is 4 degrees behind, and everything before that is waiting:

```rust
{{#include ../../code/examples/appe_chapter_19.rs:waiting}}
```

```text
{{#include ../../code/output/appe_chapter_19.txt:1:6}}
```

In the ellipse, the ship is on average only half as far below the station as in the circle, so it
gains just half as much. For 60 degrees it needs seven revolutions of 90 minutes, about ten and a
half hours instead of five. But nobody has to compute an angle: the Sync Orbit MFD counts the
revolutions, and the first burn can be corrected at every passage. Nearly seven is a good number
here, because a small change of the ellipse makes seven out of it.

With 350 degrees the ship waits for more than a day. The station is then ten degrees *behind* it,
and going around the Earth is the long way. Above the station the ship would be slower, and the
station would come to it. This is why the start of a real mission is chosen with care: the angle
costs no fuel, but it costs time.

**2.** The two velocities before and after the burn have an angle of 0.7 degrees between them, and
the burn is the third side of the triangle:

```rust
{{#include ../../code/examples/appe_chapter_19.rs:combined}}
```

```text
{{#include ../../code/output/appe_chapter_19.txt:8:9}}
```

Together they cost 110 m/s instead of 154, because one diagonal is shorter than two sides. The first
burn must then be half a revolution before a node, so that the second one is at the node. With the
10 kilometers of the net, the program would have to wait until the time and the node fit together.
For a ship with little fuel this is worth the work. (The burn is 59 m/s here and not 56, because
this climb goes all the way up to the station.)

**3.** The program that prints the table flies the whole mission eight times:

```rust
{{#include ../../code/examples/appe_chapter_19.rs:mistakes}}
```

```text
{{#include ../../code/output/appe_chapter_19.txt:11:19}}
```

Below the zero, all flights take the same time, and the price rises quickly. Above it, the price
rises slowly, and the time grows.

If the burn aims 40 kilometers too low, the ship is fast and passes the station while it is being
repaired. In the log, `forward` is 140 kilometers then, with a plus sign. The program does not look
at the sign. It has waited long enough, says its formula, and so it flies back to the place behind
the station with the small thrusters. This works, but it takes an hour and costs 170 m/s. The
missing rule is: if you are ahead, go *above* the station. Ten kilometers above it, the ship falls
behind by 94 kilometers per revolution. The climb from ten kilometers below costs about eleven
meters per second, and so does the way back. Then begin the last part anew.

**4.** Over the equator, where the ring of the bulge is near, the Earth pulls differently than over
the north. The plane that follows from the place and the velocity of a moment therefore wobbles, by
some hundredths of a degree in every revolution. The planes of the ship and of the station wobble
differently, because the ships are at different places. The program turns the tilt to zero at one
node, and half a revolution later it is 0.04 degrees again. After three tries it gives up. No burn
can make the tilt smaller than this wobble, and nobody has to: at the distance of a few kilometers
both ships are at the same place, so they wobble together. A limit must not be stricter than the
world.

**5.** There is no list of answers here, but one hint. The easy finds are signs that cancel: a
mistake in a formula that is multiplied by zero in all our flights, as in the last line of the table
in the chapter. Look for quantities that are always zero, always one, or always the same in the
tests. If you find a change that no test notices, write the test.

**6.** The plane and the two burns of the climb can be made with one burn less (Exercise 2). This
saves 44 m/s. In the last kilometer, the program spends 10 m/s, because it is in a hurry. The single
push at the end of Chapter 13 covers 500 meters with 0.14 m/s, so one kilometer needs 0.3 m/s and as
much again to stop, if you have 46 minutes for it. This is true for the whole mission: whoever has
time needs less fuel.
