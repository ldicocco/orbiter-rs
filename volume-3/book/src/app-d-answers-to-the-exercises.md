# Answers to the Exercises

Most answers come with a small program. It is in the folder `volume-3/code/examples`, with the name
`appd_chapter_N`, and what it prints is in `volume-3/code/output`. If your own answer looks
different and gives the same numbers, it is just as good.

## Chapter 1

**1.** $e^{-10/7.98}$ is what is left:

```text
{{#include ../../code/output/appd_chapter_1.txt:2}}
```

The force on the small window is the weight of more than 400 kilograms. The cabin of an airplane is
a pressure vessel, and its corners are round for a good reason.

**2.** From $\frac{1}{2}v^2 = gh$ follows

```text
{{#include ../../code/output/appd_chapter_1.txt:4}}
```

This is one and a half scale heights, and that is no accident. The energy of the molecules comes
from the temperature: $\frac{1}{2}v^2 = \frac{3}{2}RT$ in the mean, so $h = \frac{3}{2}RT/g$. The
atmosphere is as high as its molecules can fly. They push each other up, but they cannot give each
other energy that they do not have.

**3.** The formula of the terminal speed, solved for the area:

```text
{{#include ../../code/output/appd_chapter_1.txt:6:7}}
```

A parachute of 7 meters is what paratroopers have. A parachute of 107 meters does not fit into a
rover. Curiosity's had 16 meters, and the last hundred meters per second were the work of rockets.

**4.** From $p = \varrho R T$:

```text
{{#include ../../code/output/appd_chapter_1.txt:9}}
```

With the right density, Io has a scale height like the Earth.

**5.** At 20 kilometers, 34 percent of the air is left:

```text
{{#include ../../code/output/appd_chapter_1.txt:11}}
```

Two hundred times less than your weight on the Earth. The passengers would notice nothing, but an
accelerometer would show a clean step.

**6.** Titan's air is so dense that the person is at their terminal speed almost from the start. So
you need no integration of the motion at all, only a sum of times:

```rust
{{#include ../../code/examples/appd_chapter_1.rs:titan}}
```

```text
{{#include ../../code/output/appd_chapter_1.txt:13}}
```

At the end, the person falls as fast as somebody who has jumped from a wall of four meters on the
Earth. With a little training they need no parachute.

## Chapter 2

**1.** $101325 \cdot (255.65/288.15)^{5.26}$ gives

```text
{{#include ../../code/output/appd_chapter_2.txt:2}}
```

This is 53 percent of the pressure on the ground. So on Mont Blanc, a little lower, not quite half
of all air is below you. Pressure is weight, and the rest is above.

**2.** The search keeps two altitudes, one with too much air and one with too little, and always
tries the middle:

```rust
{{#include ../../code/examples/appd_chapter_2.rs:bisect}}
```

```text
{{#include ../../code/output/appd_chapter_2.txt:4:6}}
```

**3.** The table has the kilometers that the station would sink in a year, the change of speed that
lifts it again, and the propellant:

```text
{{#include ../../code/output/appd_chapter_2.txt:8:10}}
```

When the Sun is active, a freighter has to bring several tonnes of propellant in a year, only to
keep the station where it is.

**4.** The mean of a year needs a loop over days and hours:

```rust
{{#include ../../code/examples/appd_chapter_2.rs:year}}
```

```text
{{#include ../../code/output/appd_chapter_2.txt:12:15}}
```

The mistakes take a fifth of the drag from the station. Compared with what the Sun does, this is
little: from a quiet to an active Sun, the density changes by a factor of more than seven, as
the third answer shows.

**5.** With the model of Mars from its layers:

```text
{{#include ../../code/output/appd_chapter_2.txt:17:20}}
```

So a little below 120 kilometers. Real probes have done exactly this for months, and saved the
propellant for a large burn. They did not trust any model: after every passage, the drag was
measured, and the next one planned from it.

## Chapter 3

**1.** The dynamic pressure, and the force on 0.012 square meters:

```text
{{#include ../../code/output/appd_chapter_3.txt:2}}
```

That is the weight of half a kilogram, enough to feel it well.

**2.** Ten kilometers times the glide ratio:

```text
{{#include ../../code/output/appd_chapter_3.txt:4:6}}
```

In 2001, an Airbus with empty tanks really glided 120 kilometers over the Atlantic Ocean, from about
11 kilometers, and landed on the Azores.

**3.** The best angle is the same everywhere, 2.9 degrees. The speed is not:

```text
{{#include ../../code/output/appd_chapter_3.txt:8:10}}
```

The thinner the air, the faster the glider must be, and in the same proportion it sinks faster. The
dynamic pressure is the same in all three lines, and so is the glide ratio.

**4.** We look for the smallest value of $c_D/c_L = c_0/c_L + k\,c_L$. Its derivative is
$-c_0/c_L^2 + k$, and it is zero for $c_0 = k\,c_L^2$. So the lift is best when it costs as much as
the wing itself. The best glide ratio is then

$$
\left(\frac{c_L}{c_D}\right)_\text{max} = \frac{1}{2\sqrt{c_0\,k}}.
$$

The Delta-glider has $c_0 = 0.015$ and $k = 1/(\pi \cdot 1.5 \cdot 0.7) = 0.303$. This gives 7.4.
The program finds 7.1, because the wing has some more drag when it is not parallel to the flow.

**5.** For example this one:

```rust
{{#include ../../code/examples/appd_chapter_3.rs:sailplane}}
```

```text
{{#include ../../code/output/appd_chapter_3.txt:12}}
```

The aspect ratio does nearly all of the work.

**6.** The vertical part of the lift is $L \cos\phi$ with the bank $\phi$, so $L = mg/\cos\phi$. The
slowest speed grows with the square root of the lift:

```text
{{#include ../../code/output/appd_chapter_3.txt:14:16}}
```

Many accidents have happened like this, in the last curve before the runway: slow, low, and with a
steep bank.

## Chapter 4

**1.** $\sqrt{2}\,\pi\,v/g$:

```text
{{#include ../../code/output/appd_chapter_4.txt:2:3}}
```

The pilot of a sailplane sees the wave coming and stops it. In an airliner it takes two minutes, and
you would notice it only on the instruments.

**2.** Each surface pushes with $q_\infty S_c\,\Delta c_L$, and the torque is this force times its
distance from the axis:

```text
{{#include ../../code/output/appd_chapter_4.txt:5}}
```

A car of 1.5 tonnes at the end of a lever of one meter makes 15 kilonewton meters. The elevator is
as strong as 17 of them.

**3.** The air brakes sit far behind and in the middle, so they do not change the angle at which the
nose rests:

```rust
{{#include ../../code/examples/appd_chapter_4.rs:brakes}}
```

```text
{{#include ../../code/output/appd_chapter_4.txt:7:8}}
```

With the same angle of attack, the ship keeps nearly the same speed. The brakes make the glide *steeper*,
not slower. This is what they are good for: a pilot who is too high opens them and still arrives at
the runway with the right speed. The clean ship sinks fast in this moment, too, because it is in one
of its slow waves.

**4.** With the other sign, the equation of the spring is $\ddot\alpha = w^2\alpha$. From rest it
has the solution $\alpha_0\cosh(wt)$, with $w = 2\pi/3.23$ per second. $\cosh(wt) = 60$ gives

```text
{{#include ../../code/output/appd_chapter_4.txt:10}}
```

A human needs a third of a second to react, so perhaps a very attentive pilot could hold this ship.
Nobody could do it for an hour.

**5.** The torque of the thrusters does not depend on the air, so there is one dynamic pressure at
which both are equal:

```rust
{{#include ../../code/examples/appd_chapter_4.rs:equal}}
```

```text
{{#include ../../code/output/appd_chapter_4.txt:12:16}}
```

A ship that comes home from orbit can fly like an airplane from 70 kilometers downward, long before
anybody would call it air.

## Chapter 5

**1.** The rocket stands upright, so $\sin\gamma = 1$, and gravity takes $g\,t$, whether the rocket
moves or not:

```text
{{#include ../../code/output/appd_chapter_5.txt:2}}
```

This is why no rocket waits on the pad with full thrust for longer than it takes to look at its
engines. The last number is the acceleration with which it leaves if nobody holds it: only a third
of a g.

**2.** With $v^2 = 2ah$ the dynamic pressure is $q = \varrho_0 a\,h\,e^{-h/H}$. Its derivative is
$\varrho_0 a\,(1 - h/H)\,e^{-h/H}$, which is zero at $h = H$. The acceleration $a$ is only a factor.
The maximum is $q = \varrho_0 a H/e$:

```text
{{#include ../../code/output/appd_chapter_5.txt:4:7}}
```

The acceleration of the rocket is not constant. It becomes lighter and leans over, so it becomes
fast later and higher than in the calculation. This moves the maximum up, from 7 to 11 kilometers.

**3.** From the first condition follows $b = -2(\dot h + at)/t^2$. In the second one this gives
$h + \dot h t + \tfrac12 at^2 - \tfrac13\dot h t - \tfrac13 at^2 = h_t$, so
$\tfrac16 at^2 = h_t - h - \tfrac23\dot h t$, and this is the law. The acceleration at the end is
$a + bt = -a - 2\dot h/t = -6(h_t - h)/t^2 + 2\dot h/t$. If it is negative, the ship brakes its
climb at the end. This is the usual case: first up, then stop. The rocket does not have to push down
for this. It only has to push up by less than gravity takes.

**4.**

```text
{{#include ../../code/output/appd_chapter_5.txt:9:11}}
```

The ground at Kourou gives only 55 m/s more. The real reason for a launch near the equator is the
last number. A satellite from Cape Canaveral gets an orbit with 28.58 degrees, and the turn to the
equator costs half as much as the whole orbit. Clever paths make the turn far out, where satellites
are slow, and there it is much cheaper.

**5.**

```rust
{{#include ../../code/examples/appd_chapter_5.rs:higher}}
```

```text
{{#include ../../code/output/appd_chapter_5.txt:13:16}}
```

Every 100 kilometers of a direct climb cost 350 to 400 m/s, more for gravity than for steering. The
engines have to hold the ship up while it is still slow, and the higher the goal, the more they push
upward instead of forward. The Hohmann transfer to 400 kilometers costs 116 m/s for the whole
difference. So go low first, become fast, and then coast upward. All real launches do this, and the
User Manual, too.

## Chapter 6

**1.** The kinetic energy is $v^2/2$ with 7,784 m/s, and the potential energy is $g R h/(R + h)$:

```text
{{#include ../../code/output/appd_chapter_6.txt:2}}
```

Nearly everything is motion. An orbit is a speed and not a place, and so is the way back.

**2.** Write $x = \varrho H/(\beta\sin\gamma_E)$. Then $v = v_E e^{-x/2}$, and the deceleration is

$$
a = \frac{\varrho v^2}{2\beta} = \frac{v_E^2\sin\gamma_E}{2H}\; x\,e^{-x}.
$$

The function $x e^{-x}$ has its maximum $1/e$ at $x = 1$. This gives
$a_\text{max} = v_E^2\sin\gamma_E/(2eH)$. The speed there is $v_E e^{-1/2}$.

**3.**

```text
{{#include ../../code/output/appd_chapter_6.txt:4:7}}
```

The load does not care that the air of Mars is thin, because $H$ is not very different there. But
the density of the moment does. A light probe is braked high above the ground. A lander with 1500
kg/m² would need 0.028 kg/m³ for its hardest moment, and there is no such air on Mars, not even at
the ground. It arrives there faster than a rifle bullet. This is why it is so hard to land people on
Mars: heavy ships need engines, lift, or something very wide.

**4.**

```text
{{#include ../../code/output/appd_chapter_6.txt:9:12}}
```

The factors are $\sqrt{10}$, $\sqrt{2}$, and $1/8$. A ship that has lost half of its speed has lost
its problem with heat, although a quarter of the energy is still there.

**5.**

```rust
{{#include ../../code/examples/appd_chapter_6.rs:far}}
```

```text
{{#include ../../code/output/appd_chapter_6.txt:14:16}}
```

The Delta-glider can turn to a runway that is more than 5,000 kilometers beside its path. Nearly
8,000 are too many. The burn was planned as if the way were straight, and the turn to the side costs
too much of it. A pilot in this orbit waits: with every turn the Earth carries the runway 23 degrees
closer or farther. The Space Shuttle, with less lift, could reach some 2,000 kilometers to the side,
and so it had to wait more often.

## Chapter 7

**1.** A tile on level 6 is 45 degrees wide. $(151.2 + 180)/45 = 7.36$, so the column is 7.
$(90 + 33.9)/45 = 2.75$ gives the row 2. The parent has half of both, without the remainder:

```text
{{#include ../../code/output/appd_chapter_7.txt:2}}
```

**2.**

```text
{{#include ../../code/output/appd_chapter_7.txt:4}}
```

Most of the Earth has pictures only to level 10. The fine levels exist where somebody wants to land.

**3.** With twice the rows, a pixel is half as wide, so $\tau$ is half as large, too. Every ring of
tiles moves out to twice the distance and has four times the area, so we expect four times as many
tiles:

```text
{{#include ../../code/output/appd_chapter_7.txt:6:7}}
```

It is a little less, because the outer rings of the old window ended at the horizon already, and
there is nothing behind it.

**4.**

```rust
{{#include ../../code/examples/appd_chapter_7.rs:quadkey}}
```

```text
{{#include ../../code/output/appd_chapter_7.txt:9:12}}
```

Neighbors usually begin with the same digits, and the longer this common part is, the closer they
are in the tree. That is useful for a file: if you sort tiles by their keys, neighbors are close to
each other on the disk. But it does not always work. On both sides of a line that divides a large
tile, the keys differ from the first digits on, even if the places are only 200 meters apart.

**5.**

```rust
{{#include ../../code/examples/appd_chapter_7.rs:orbit}}
```

```text
{{#include ../../code/output/appd_chapter_7.txt:14:16}}
```

With 300 tiles, there is hardly more room than for one picture, and a tile that leaves the picture
for a moment is lost. The 700 of our renderer are a good compromise. In the end all 1721 tiles would
fit into 226 megabytes, but the orbit after that one is over other countries.

## Chapter 8

**1.** The lines show the piece before, the middle one, and the one after:

```text
{{#include ../../code/output/appd_chapter_8.txt:2:4}}
```

The middle piece does not overshoot. Its neighbors do, by 0.74 on each side. The curve has to leave
the plain with the slope 5 that it has in the next point, so it takes a run-up. At a steep cliff,
the simulator has a small ditch at the foot and a small wall at the edge.

**2.** The points are the corners of squares, so nothing is farther from a point than half a
diagonal:

```text
{{#include ../../code/output/appd_chapter_8.txt:6:7}}
```

On level 10, the error could be 725 meters. We found 480, so the summit has two thirds of the bad
luck that it could have. One level more would not solve the problem, only halve it.

**3.** At the edge, the slope would be the difference to only one neighbor. The tile on the other
side does the same with *its* neighbor, and gets another slope. The heights still agree, because
both tiles have the point on the edge. But the ground has a kink at every edge of a tile. A wheel
that rolls over it feels a jerk, always in the same places, along straight lines from north to south
and from east to west. And a ship that stands there on three legs would be tilted by a little more
when its center crosses the line.

**4.**

```rust
{{#include ../../code/examples/appd_chapter_8.rs:way}}
```

```text
{{#include ../../code/output/appd_chapter_8.txt:9:29}}
```

Within 100 kilometers, the ground rises from the sea to more than 4000 meters. After that comes the
plateau of the Andes. The two lines with 3815 meters in the end are Lake Titicaca.

**5.**

```rust
{{#include ../../code/examples/appd_chapter_8.rs:warning}}
```

```text
{{#include ../../code/output/appd_chapter_8.txt:31:33}}
```

At 200 meters per second, 30 seconds are six kilometers. Close to the ground, one cell has 4.8
meters, and that makes more than a thousand questions. A real warning system would first ask a
coarse level that keeps the *highest* point of each cell instead of the one in the corner, and look
closer only where this is too high. That is the idea of our quadtree once more.

## Chapter 9

**1.** Both distances are $\sqrt{2Rh}$, one for your eye and one for the summit:

```text
{{#include ../../code/output/appd_chapter_9.txt:2:3}}
```

The air bends the light a little and adds some percent. In practice, haze ends the view much
earlier.

**2.** The Sun is behind you, so its light comes straight down. A face with the slope $\theta$
throws it aside by $2\theta$. At the angle $\gamma$ from the point below you, the light has to go
back to your eye with the angle $\beta$ from the vertical. A flat sea would need $\theta = \beta/2$.
On the ball, the vertical there is inclined by $\gamma$ already, and to the wrong side, so
$\theta = \gamma + \beta/2$. The slope $\sigma = 0.169$ is an angle of 9.6 degrees. With twice this
angle for $\theta$, a few steps of trial and error give

```text
{{#include ../../code/output/appd_chapter_9.txt:5}}
```

The curved Earth makes the spot much smaller, but it is still as wide as the way from Berlin to Rome
and a bit more. The bright spot in the picture of Chapter 7 has this size.

**3.**

```text
{{#include ../../code/output/appd_chapter_9.txt:7}}
```

The horizon of an astronaut is a walk of half an hour away. Of the rim they saw all but the lowest
two meters. But without air and without trees, they could not say whether it was a high wall far
away or a low one nearby. The crews of Apollo misjudged distances again and again.

**4.** The circle in which a mountain can be seen depends on the height of the mountain. So the
function begins with the horizon of a ball, looks for the highest place there, makes the circle
larger for this mountain, and looks again:

```rust
{{#include ../../code/examples/appd_chapter_9.rs:highest}}
```

```text
{{#include ../../code/output/appd_chapter_9.txt:9:12}}
```

In Florida, a third of all tiles near the ground is saved, and in Nepal almost nothing. A few
hundred places are easily answered from the tiles in memory, but the function can miss a sharp
summit between two of them. Our renderer prefers the tiles that it does not need.

**5.**

```rust
{{#include ../../code/examples/appd_chapter_9.rs:net}}
```

```text
{{#include ../../code/output/appd_chapter_9.txt:14:19}}
```

The ball does not matter at all, the mountains do. Each doubling of the cells halves the error and
costs four times the triangles. With 32 cells, every corner has exactly one point of the height
data, because a tile of heights with 256 cells belongs to $8 \times 8$ pictures. With 64 we would
draw curves that nobody measured. So 32 it is. The errors of a few pixels are the worst ones in the
whole landscape, on ridges near the eye.

## Chapter 10

**1.** The depth is proportional to the weight:

```text
{{#include ../../code/output/appd_chapter_10.txt:2:7}}
```

On a planet like that, a full ShuttlePB would sink in by about half a meter, and the ends of its
fins would touch the ground already.

**2.** Let $N_n$ and $N_m$ be the weights on the nose wheel and on the main wheels. The forces give
$N_n + N_m = mg$. The torques about the center of mass give $10\,N_n = 1\,N_m + 2.5\,\mu N_m$.
Together, $N_m = 10\,mg/(11 + 2.5\mu)$, and the ship slows down with $\mu N_m/m$:

```text
{{#include ../../code/output/appd_chapter_10.txt:9:10}}
```

The simulator needed 329 meters. It is longer because friction becomes weak in the end, and because
the wing still carries a part of the ship in the beginning. The second line is for real rubber.

**3.** Solve the formula of the chapter for the angle: $\tan\alpha = \mu\sqrt{0.1 \cdot 0.03}$.

```text
{{#include ../../code/output/appd_chapter_10.txt:12:14}}
```

For the glider without brakes, 0.19 is the mean of its wheels, weighted with what they carry. If you
want to stand in the mountains, turn the ship across the slope. To the side its $\mu$ is 3, and it
needs no brakes.

**4.** To turn over, the ship has to climb over the wheels of one side, until its center is above
them. The first line of the output is the speed with exactly this energy. Then the simulator:

```rust
{{#include ../../code/examples/appd_chapter_10.rs:slide}}
```

```text
{{#include ../../code/output/appd_chapter_10.txt:16:23}}
```

It needs much more than 6 meters per second. The estimate assumes that the wheels are nailed to the
runway, and that the whole energy goes into the climb. In fact most of it becomes heat, because the
ship slides. With 20 meters per second it leans on the end of its wing and falls back. With 30 it
lies on its back. With 50 it goes all the way around and stands on its wheels again, which looks
better than it is.

**5.**

```rust
{{#include ../../code/examples/appd_chapter_10.rs:memory}}
```

```text
{{#include ../../code/output/appd_chapter_10.txt:25:27}}
```

With a memory, the block moves by half a centimeter, until the spring is long enough, and stands
there forever. If the grip is too small, the block slides like any other, here down half a mountain.
Many simulators of cars and robots do it this way. The price is that the state of a ship gets
longer: every foot has to remember a place, also in the saved scenario.

## Chapter 11

**1.** Seen from the common center, all energy of two bodies is $\frac{1}{2}\,m\,v^2$ with the
closing speed $v$ and the reduced mass $m = m_1 m_2/(m_1 + m_2)$. The masses do not change, and the
speed becomes $ev$. So $e^2 = 4$ percent are left, for every pair of masses:

```text
{{#include ../../code/output/appd_chapter_11.txt:2:3}}
```

What changes is who gets the energy. In the second line a heavy body hits a light one, which had
been at rest. It throws it away with $1 + e$ times its own speed and hardly slows down. This is how
a tennis racket works.

**2.** An impulse $J$ at the distance $s$ ahead of the center gives the ship the velocity $J/m$ and
the spin $Js/(mk^2)$, where $k^2$ is the moment of inertia per kilogram. A point at the distance $x$
behind the center gets $J/m\cdot(1 - sx/k^2)$. This is zero for $s = k^2/x$. For a thin rod of the
length $L$, $k^2 = L^2/12$ and $x = L/2$, so $s = L/6$. For the tail of the glider, ten meters
behind the center:

```rust
{{#include ../../code/examples/appd_chapter_11.rs:percussion}}
```

```text
{{#include ../../code/output/appd_chapter_11.txt:5:8}}
```

A glider is not a rod. Its engines and tanks are near the center, so $k^2$ is small, and the point
is only one and a half meters ahead.

**3.** The motion across the plane of the orbit is a pendulum with the period of the orbit
(Volume 2, Chapter 13). The capsule comes back to the plane after half a revolution, with the same
0.1 m/s in the other direction. There is the lorry:

```rust
{{#include ../../code/examples/appd_chapter_11.rs:return}}
```

```text
{{#include ../../code/output/appd_chapter_11.txt:10:14}}
```

They touch when the centers are three meters apart, as at the beginning. That is a little before
half of the 97 minutes. In a world of ghosts the capsule flies through the lorry at this moment, and
comes back to its place at the end. With collisions the bump changes its orbit a little, and that is
enough to carry it away along the orbit. Next time, push forward.

**4.** A polygon grows where a new corner is farther out than its nearest side:

```rust
{{#include ../../code/examples/appd_chapter_11.rs:polygon}}
```

```text
{{#include ../../code/output/appd_chapter_11.txt:16:18}}
```

This function does not need GJK at all. It begins with a polygon of two corners, whose two sides lie
on each other, and the origin may be outside of it. If the nearest side is final and has a negative
distance, the origin is beyond it, and the bodies are apart. In space one could do the same. GJK is
faster, because it stops as soon as it knows the answer.

**5.** Both have about 7.7 kilometers per second, and they overlap while their centers are less than
ten meters apart, on the one side or the other. That is a way of 20 meters:

```text
{{#include ../../code/output/appd_chapter_11.txt:20:20}}
```

This is the reason to sweep.

## Chapter 12

**1.** The fall is $h = d^2/2R$, so $d = \sqrt{2Rh}$:

```text
{{#include ../../code/output/appd_chapter_12.txt:2:5}}
```

The formula says 149 meters for Phobos, and it is right for a ball of that radius. But Phobos is no
ball. It is a potato of 27 by 22 by 19 kilometers, and its craters are deeper than that. Whoever
builds there needs the terrain and not the radius.

**2.** With $v = v_0 + g s$ a zone takes $\ln(v_1/v_0)/g$, where $g$ is the difference of the speeds
divided by the length of the zone, here 190 meters. The cabin stops ten meters before the end of the
rail:

```rust
{{#include ../../code/examples/appd_chapter_12.rs:ride}}
```

```text
{{#include ../../code/output/appd_chapter_12.txt:7:10}}
```

At 50 m/s all the way, the 1,240 meters between the stops would take less than 25 seconds. So the
slow zones cost nearly half of the trip. Every time the slowest speed becomes ten times smaller,
each zone takes 8.5 seconds longer. For a train that really stops, this goes on forever.

**3.** The program knows the corners in the axes of the base. The picture needs those of the
building, so we turn them back:

```rust
{{#include ../../code/examples/appd_chapter_12.rs:paint}}
```

```text
{{#include ../../code/output/appd_chapter_12.txt:12:18}}
```

The seven corners of the back wall begin on the lower left side of the picture, go up along the
arch, and end on the lower right side. In the library, `front` could do the same while it makes the
corners. It already gets the place on the picture for each of them.

**4.** The ground at the four corners, compared with the ground at the center:

```rust
{{#include ../../code/examples/appd_chapter_12.rs:gap}}
```

```text
{{#include ../../code/output/appd_chapter_12.txt:20:25}}
```

The three worst buildings are the ones at the far end of the monorail of Brighton Beach. They were
built when the Moon was smooth, and now one end of a hall is as high in the air as a house with
three floors. Few others have this problem.

**5.** A base on the highest mountain of the Earth, with two typing errors:

```text
{{#include ../../code/output/appd_chapter_12.txt:27:30}}
```

The tank is there, with its usual number of sides, and so is the second pad. Only the pad with the
wrong name is missing. The pad that is left gets the number 1, because the reader counts what it
knows.

## Chapter 13

**1.** The ship is above the horizon of the beacon if $\cos(d/R) = R/(R+h)$, so
$h = R/\cos(d/R) - R$:

```text
{{#include ../../code/output/appd_chapter_13.txt:1:6}}
```

An airliner at 10 kilometers hears nothing beyond 357 kilometers, however strong the beacon is. In
Orbiter it would hear `KSCX` at 500. For a runway the difference does not matter: 71 meters are
enough at the end of its range.

**2.** Our program writes `ILS Rwy 00`, like the original. In the real world this runway is number
36:

```rust
{{#include ../../code/examples/appd_chapter_13.rs:name}}
```

```text
{{#include ../../code/output/appd_chapter_13.txt:8:10}}
```

None of the 14 runways with a transmitter points to the north, and so nobody has noticed. The `% 36`
is there for courses between 355 and 360 degrees, which are 36 already.

**3.** The steep path leads to the lamps, 2,000 meters before the runway. The bar has to measure the
angle from there:

```rust
{{#include ../../code/examples/appd_chapter_13.rs:beam}}
```

```text
{{#include ../../code/output/appd_chapter_13.txt:12:16}}
```

With such a bar, the pilot of this chapter would have had it exactly in the middle. Behind the lamps
it has to change to the flat path, with 1.5 degrees and the other place.

**4.** We begin with a guess, look how wrong both bearings are there, and find out with two small
steps how the errors change. For a small area this is a system of two linear equations with two
unknowns. Its solution is a better guess. This is Newton's method (Volume 1, Chapter 6) with two
numbers instead of one:

```rust
{{#include ../../code/examples/appd_chapter_13.rs:guess}}
```

```text
{{#include ../../code/output/appd_chapter_13.txt:18:21}}
```

With exact bearings the place is exact, too. Half a degree of rounding makes a few kilometers, and
18 kilometers for the last ship. It is nearly on the line between both beacons, where both bearings
say the same, and the place on this line remains open. Navigators look for two stations that are
seen at a right angle.

**5.** The Earth turns by a quarter of a degree per minute. A plane with the same inclination, but
turned by the angle $\Delta\Omega$ around the pole, is the angle $\theta$ away, with
$\cos\theta = \cos^2 i + \sin^2 i\cos\Delta\Omega$:

```rust
{{#include ../../code/examples/appd_chapter_13.rs:late}}
```

```text
{{#include ../../code/output/appd_chapter_13.txt:23:27}}
```

Ten minutes cost as much as going from a low orbit to one that is 470 kilometers higher. After an
hour no ship could pay for it. This is why rockets to a space station start at a second and not at
an hour.

**6.** The pilot can do a lot:

```text
{{#include ../../code/output/appd_chapter_13.txt:29:38}}
```

Even ten kilometers from the base, at a height of 26, the ship gets rid of its energy: it dives into
dense air with open brakes. On the other side, a negative surplus does not mean that all is lost.
The plan counts with half-open brakes. Closed ones make the glider much better, and up to 180
kilometers it still arrives. At 190 kilometers this is not enough any more, and it lands almost five
kilometers before the runway, in the marsh.

## Chapter 14

**1.** The distance is $\ln 50 / \beta$, and $\beta$ counts everything that is lost, in the gas and
in the haze:

```text
{{#include ../../code/output/appd_chapter_14.txt:1:5}}
```

In pure air you would see mountains in red light at 800 kilometers, if the Earth were flat. The haze
makes 116 kilometers of 341 in green, and with ten times as much of it 17 are left, for all colors
alike. Then the view is not blue any more but white.

**2.** At the sea it is deep orange, with almost no blue left. The other two have most of the air
below them:

```text
{{#include ../../code/output/appd_chapter_14.txt:6:9}}
```

**3.** The lowest point of the ray rises by 2.5 kilometers per second:

```text
{{#include ../../code/output/appd_chapter_14.txt:10:17}}
```

After 4 seconds the light is deep red, after 12 it is pink, and after 20 it is nearly white.
Look at the line for 20 kilometers. There is more blue than green in it: this ray goes through the
layer of ozone, which swallows green and red light but hardly any blue. In our model such a ray is
purple.

**4.** With five times as much air the sky is brighter and still blue. With twenty times as much it
is white with a touch of green:

```text
{{#include ../../code/output/appd_chapter_14.txt:18:21}}
```

Blue light is scattered so often that most of it goes back into space or is lost on the way down.
Red light is scattered for the first time, and now it arrives.

**5.** Without ozone the sky above you would be pale, almost white with a touch of green:

```text
{{#include ../../code/output/appd_chapter_14.txt:22:24}}
```

The sky of the day is blue because of the molecules. The blue of the late evening is mostly the work
of ozone. The light comes from the side then, through hundreds of kilometers of the ozone layer, and
loses its green and orange there.

## Chapter 15

**1.** If one disk is completely in front of the other, the part that it covers is the square of the
ratio of their radii. A Moon that is far away looks 7 percent smaller than the Sun, and a ring of 13
percent of the light remains. That is an annular eclipse. On Mars there is never anything else:

```text
{{#include ../../code/output/appd_chapter_15.txt:1:5}}
```

**2.** The place has to move until the Sun has changed by its whole diameter, 0.53 degrees. At the
height $h$ this is $2\alpha_s h$:

```text
{{#include ../../code/output/appd_chapter_15.txt:6:12}}
```

On the runway the shadow is sharp, and at 200 meters its edge is two meters wide. At 2,000 meters
nobody on the ground sees the whole Sun behind the wing. There is no black shadow any more, only a
place that is a little less bright.

**3.** The faster the ship goes around, the shorter it is:

```rust
{{#include ../../code/examples/appd_chapter_15.rs:edge}}
```

```text
{{#include ../../code/output/appd_chapter_15.txt:13:19}}
```

For a television satellite it takes two minutes, and for the Moon an hour. Note the nights. A low
ship is in the dark for more than a third of its time, and a television satellite for 5 percent of
it, and only on the days when its orbit passes through the shadow at all.

**4.** The Earth's clouds in the file move with a gale, and those of Venus faster than any
hurricane. The real clouds of Venus are as fast as that:

```text
{{#include ../../code/output/appd_chapter_15.txt:20:23}}
```

**5.** Let the Sun be at the angle $\eta$ over the rings, and let $\varphi$ be the angle on the
circle, counted from the point opposite the Sun. For a circle with the radius $r$, in radii of the
planet, the condition is $r^2(1-\cos^2\varphi\cos^2\eta) < 1$. So the piece is in the dark as long
as

$$
\cos\varphi > \frac{\sqrt{1-1/r^2}}{\cos\eta}.
$$

```rust
{{#include ../../code/examples/appd_chapter_15.rs:dark}}
```

```text
{{#include ../../code/output/appd_chapter_15.txt:24:30}}
```

If the right side is larger than 1, there is no such angle. That is the case for the outer edge as
soon as $\sin\eta > 1/r$, and for $r = 2.407$ this means 24.5 degrees. In May 2017 the Sun was
higher than that. The shadow, a cylinder with the radius of the planet, cuts the plane of the rings
in an ellipse, and its far end was only $1/\sin\eta = 2.2$ radii away.

**6.** The function is `ember` with one more factor:

```rust
{{#include ../../code/examples/appd_chapter_15.rs:above}}
```

```text
{{#include ../../code/output/appd_chapter_15.txt:31:37}}
```

Clouds up to 4 kilometers make the middle of the shadow black, because only the lowest rays are bent
that far. In reality some rays find a gap, and some light is scattered into the shadow. So the color
and the brightness of an eclipse tell what the weather was like along the edge of the Earth. After
large eruptions of volcanoes, with dust at 20 kilometers, the Moon has almost disappeared.

## Chapter 16

**1.** The density falls by the factor $e$ every 7.2 kilometers, so the altitude is
$7.2 \ln(1.225/0.0001)$:

```text
{{#include ../../code/output/appd_chapter_16.txt:1:2}}
```

It is almost the altitude in the table, although the real air is not the same everywhere.

**2.** After a long time $e^{-kt}$ is zero, and $v_0/k$ remains. Half of the way is done when
$e^{-kt}$ is one half:

```text
{{#include ../../code/output/appd_chapter_16.txt:4:5}}
```

The slowdown does not change how far the puff flies in the first moments, only when it stops. At
three seconds it stands still in the air, and only the ship moves away from it.

**3.** Each of $n$ puffs has $1 - 0.3^{1/n}$:

```text
{{#include ../../code/output/appd_chapter_16.txt:7:11}}
```

The result is the same, and forty puffs would even look smoother. But every point of the picture
that the trail covers must be painted forty times instead of four times. For smoke this is the real
price. The number of the puffs hardly counts, but their area does.

**4.** Solve the power for the speed:

```rust
{{#include ../../code/examples/appd_chapter_16.rs:speed}}
```

```text
{{#include ../../code/output/appd_chapter_16.txt:13:18}}
```

At 90 kilometers even a satellite is not fast enough. So every entry from a low orbit begins to glow
between 80 and 90 kilometers, however steep it is. A ship from the Moon, with 11 kilometers per
second, starts some kilometers higher. At 60 kilometers the second condition decides, because 1,862
meters per second are less than two kilometers per second.

**5.** The air of Mars is thin on the ground, but it becomes thinner more slowly than ours:

```text
{{#include ../../code/output/appd_chapter_16.txt:20:27}}
```

The glow begins between 70 and 60 kilometers, and at 30 kilometers it would be as strong as it can
get. By then a real ship has lost a part of its speed.

**6.** The field is `life` in `pb_jets`, in the file `ships.rs`:

```text
{{#include ../../code/output/appd_chapter_16.txt:29:33}}
```

Up to some seconds only the number of puffs grows. Then the limit of 900 stops it, and the distance
grows. With thirty seconds the puffs are farther apart than they are large at the beginning. The
trail has holes near the ship, and older puffs, which have grown, close them.

## Chapter 17

**1.** The rocket equation gives the ratio, and the empty ship the rest:

```text
{{#include ../../code/output/appd_chapter_17.txt:2:4}}
```

The first line is the glider of this chapter. The others are no gliders any more. Apollo did not
carry its whole ship to the end. The Saturn V threw away each stage when it was empty, the ship for
the way home stayed in the orbit around the Moon, and only the small lunar module went down. Even
its landing engine and its legs did not come back. The price for this was a rocket of almost 3,000
tonnes, for a lunar module that stood on the Moon with about 7.

**2.** With $v = v_c(1 - t/T)$ the weight that is left is

$$
g(t) = g\left(1 - \left(1 - \frac{t}{T}\right)^2\right) = g\left(\frac{2t}{T} - \frac{t^2}{T^2}\right).
$$

Integrate once for the speed and once more for the way, both from $0$ to $T$:

$$
u = g\left(T - \frac{T}{3}\right) = \tfrac{2}{3}gT, \qquad
s = g\left(\frac{T^2}{3} - \frac{T^2}{12}\right) = \tfrac{1}{4}gT^2 .
$$

The small thrusters add $\frac{1}{2}at^2$ and $at$, with 5,000 newtons for 17.2 tonnes:

```text
{{#include ../../code/output/appd_chapter_17.txt:7:8}}
```

The braking begins 17.5 kilometers above the pad. After 98 seconds the ship is 5.3 kilometers lower,
so it is 12.2 kilometers high and sinks with 135 m/s. After 127 seconds it is 8.6 kilometers high.
The table says 12.5 and 9.0. Our ship does not brake to zero but to 50 m/s, and it begins to brake a
little below the speed of the circular orbit.

**3.** First the ground, and then the flights:

```rust
{{#include ../../code/examples/appd_chapter_17.rs:lower}}
```

```text
{{#include ../../code/output/appd_chapter_17.txt:11:16}}
```

A ship that is lower at the beginning has less to fall, so it may brake harder and hangs on its
engines for a shorter time. The best line saves 195 m/s, about 80 kilograms of fuel. But the
altitudes are measured from the mean radius. At an altitude of zero the ship flies one kilometer
above the highest ground on its way, with 1.7 km/s, and the autopilot does not look out of the
window. Fifteen kilometers were not a waste of fuel. They were the distance to the mountains that
nobody had measured exactly.

**4.** Ask for the next morning again and again:

```rust
{{#include ../../code/examples/appd_chapter_17.rs:mornings}}
```

```text
{{#include ../../code/output/appd_chapter_17.txt:19:24}}
```

The first column is the morning, the others are the two starts of a day. From one morning to the
next it takes 29.5 days. The Moon goes around the Earth in 27.3 days, but meanwhile the Earth has
moved on around the Sun, and the Sun stands in another direction. The Moon needs two more days to
catch up. For the same reason there are 29.5 days from one full Moon to the next.

**5.** The angle is $v/r$. The orbit after the burn follows from the log book, which says how high
and how fast the ship was when its engine stopped:

```rust
{{#include ../../code/examples/appd_chapter_17.rs:slant}}
```

```text
{{#include ../../code/output/appd_chapter_17.txt:27:29}}
```

The ship flies the same program one second later, but it burns at the old time. So it is behind on
its orbit by the way of a second. A small part comes back, because the runway has moved on with the
Earth in this second. At the distance of the Moon, 406 kilometers are left. But they are measured
along the Moon's orbit, and the ship does not cross this orbit at a right angle. The Moon itself
moves faster than the ship, so seen from the Moon the ship comes in at a slant of 35 degrees. What
counts is how far its line has moved to the side, and that is less. The table says 255. An estimate
with two flat orbits cannot do much better.

**6.** Take the numbers of the way out, and give the mass at the end of each burn to the next one:

```rust
{{#include ../../code/examples/appd_chapter_17.rs:back}}
```

```text
{{#include ../../code/output/appd_chapter_17.txt:32:37}}
```

The start from the Moon is a guess, a little cheaper than the landing. It is enough, and almost
three tonnes are left for the landing in Florida, where the wings do the work. The burn into the
orbit of the Earth is the largest one. A ship that enters the air directly, as Apollo did, saves it,
but it arrives with 11 km/s. The program is yours. Everything it needs is in this volume.
