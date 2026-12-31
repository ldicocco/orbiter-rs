# Answers to the Exercises

Most answers come with a small program. It is in the folder `volume-4/code/examples`, with the name
`appd_answers_N`, and what it prints is in `volume-4/code/output`. If your own answer looks
different and gives the same numbers, it is just as good.

## Chapter 1: The Delta-glider

**1.** From $T_d/T_0 = 1 + 0.2\,M^2$ follows $M = \sqrt{(T_d/T_0 - 1)/0.2}$:

```text
{{#include ../../code/output/appd_answers_1.txt:2:3}}
```

Three hundred kelvins more give the engine less than half a Mach number, because the heat grows with
the square of the speed. In both models the shocks end the ride earlier, at Mach 7.8.

**2.** At Mach 0 the air behind the intake has the temperature of the air in front of it,
$T_d = T_0$. Then $T_e = T_b\,T_0/T_d = T_b$. The gas leaves the nozzle as hot as the burner has
made it, no heat has become speed, and $v_e = 0$. With $v_0 = 0$ nothing is left in the formula for
the thrust. The fire needs a pressure to push against, and only speed gives it one.

**3.** $p_0\,e^{-kt/V} = p$ gives $t = \frac{V}{k}\ln\frac{p_0}{p}$, and here the pressure falls to
a hundredth:

```text
{{#include ../../code/output/appd_answers_1.txt:6:7}}
```

A minute and a half through the valve, or less than a fiftieth of a second through the door. The
original's number for the door is not realistic, by the way. At the speed of sound, a flow of 1000
cubic meters per second needs a hole of five square meters, and that is larger than the whole lock.

**4.** The probability of being whole after the time $t$ is $e^{-\alpha t}$. It is 0.9 for
$t = -\ln(0.9)/\alpha$:

```text
{{#include ../../code/output/appd_answers_1.txt:10}}
```

A third of a second. Ten percent too much pressure is not a warning. It is the end.

**5.** What the engine swallows is proportional to the area of its intake. So it is enough to make
the intake smaller until both numbers fit:

```rust
{{#include ../../code/examples/appd_answers_1.rs:honest}}
```

For the drag, a search finds the angle of attack at which the wings carry 25 tonnes:

```rust
{{#include ../../code/examples/appd_answers_1.rs:drag}}
```

```text
{{#include ../../code/output/appd_answers_1.txt:12:18}}
```

Up to Mach 3 the two engines are the same. At Mach 5 the honest one is only a little stronger than
the drag, and at Mach 6 it is weaker. The ship would stop accelerating at about Mach 5.2, and the
rockets would have to take over there. Going higher does not help, because both the thrust and the
drag fall with the density.

This is a normal result. For real engines of this kind, a thrust that is just larger than the drag
is already a success.

**6.** Give other numbers to `Corridor`, and add up the bill as in `ch01_ascent`:

```text
{{#include ../../code/output/appd_answers_1.txt:21:26}}
```

It hardly matters. All results lie within two percent. A lower pressure means less drag, but less
thrust as well, so the ship stays in the air for longer. A higher pressure brings more of both. If
the rockets stop earlier, the main tank keeps 90 kilograms more, but the ramjets are still weak at
Mach 3, they need more time, and they burn 140 kilograms more. The numbers of the chapter are close
to the best ones, and that is no surprise. We tried a few before we wrote it.

## Chapter 2: Panels

**1.** The mouse needs the inverse, and the button the formula for drawing:

```rust
{{#include ../../code/examples/appd_answers_2.rs:there}}
```

```text
{{#include ../../code/output/appd_answers_2.txt:2:3}}
```

The pointer is over the left display, and the button is the red one that silences the warning.

**2.** The window shows 50 pixels above its middle and 50 below. 15 pixels are 10 meters per second,
so 50 pixels are 33.3:

$$
12 \pm \frac{50 \cdot 10}{15} = 12 \pm 33.3.
$$

You see the tape from −21.3 to 45.3 meters per second.

**3.** They change 15 times. The first change comes at once, when the lever moves. A lamp that
blinks once in a second changes every half second, and 6.7 seconds have room for 13 of these
changes. The last one comes at the end, when the lamps stop blinking. The output of the chapter has
the same 15 lines.

**4.** Before and after, the pointer is over the same point of the panel:

$$
\frac{\mathbf{p}-\mathbf{o}}{s} = \frac{\mathbf{p}-\mathbf{o}'}{s'}
\quad\Rightarrow\quad
\mathbf{o}' = \mathbf{p} - (\mathbf{p}-\mathbf{o})\,\frac{s'}{s}.
$$

That is the line with `zoom.around`. For the pointer of the first exercise and a panel that grows by
a half, the corner goes far to the left and up, and the point under the pointer is the same:

```text
{{#include ../../code/output/appd_answers_2.txt:9:10}}
```

**5.** All places are in the lists of the elements, and the size of an area is the product of its
sides:

```rust
{{#include ../../code/examples/appd_answers_2.rs:list}}
```

```text
{{#include ../../code/output/appd_answers_2.txt:13:18}}
```

30 of the 70 places are buttons of the two displays. The smallest places are those that switch on
the autopilot of Chapter 11, 14 units wide and 14 high. On a window with a width of 1280 points,
that is much smaller than a fingertip on a screen.

**6.** Before every step, the pilot holds the control:

```rust
{{#include ../../code/examples/appd_answers_2.rs:pitch}}
```

```text
{{#include ../../code/output/appd_answers_2.txt:21:22}}
```

It hardly matters whether the thrusters fire. A ship that has begun to turn goes on turning, and
then the horizon and the compass are never still. The two have 120 corners together, and these are
nearly all that change. Compare that with the 699 corners that could.

## Chapter 3: The Virtual Cockpit

**1.** With a field of view of 60°, one radian is $450/\tan 30° = 779$ pixels. The knob covers
$0.02/0.53 = 0.038$ radians. With 20°, one radian is 2552 pixels:

```text
{{#include ../../code/output/appd_answers_3.txt:2:3}}
```

`Z` makes a knob more than three times as large. That is easier than leaning forward by ten
centimeters, which makes it a quarter larger.

**2.** For a mark straight ahead, $\beta = 0$, and it leaves the glass when the eye is as far from
the middle as the edge: 7.5 centimeters. A mark 10° to the right goes through the glass at
$x = e + 30.8 \tan 10° = e + 5.4$ centimeters. It leaves the glass on the left side when $x = -7.5$,
and that is at $e = -12.9$ centimeters. To the right there are only 2.1 centimeters.

**3.** The step of a number between $2^k$ and $2^{k+1}$ is $2^{k-52}$. It is larger than
$10^{-4} \approx 2^{-13.3}$ from $k = 39$ on:

```rust
{{#include ../../code/examples/appd_answers_3.rs:step}}
```

```text
{{#include ../../code/output/appd_answers_3.txt:10}}
```

That is between Mars and Jupiter. The cockpit of a glider at the moons of Jupiter would tremble a
little if we computed it among the planets.

**4.** The arc is $r\varphi = 20 \cdot 0.873 = 17.5$ centimeters long, and the chord
$2r\sin(\varphi/2) = 16.9$. The difference is so small that a flat area is good enough for a hand
that holds a lever.

**5.** The passengers win, and it does not help them:

```rust
{{#include ../../code/examples/appd_answers_3.rs:seats}}
```

```text
{{#include ../../code/output/appd_answers_3.txt:17:21}}
```

From the seats behind, all switches are ahead, but they are far away and look small, and the back of
the pilot's seat is in the way. The pilot has 37 places outside of this circle: above the head and
beside the seat.

**6.** The distance of the center from the ray is the length of a cross product, if the direction is
a unit vector:

```rust
{{#include ../../code/examples/appd_answers_3.rs:ball}}
```

```text
{{#include ../../code/output/appd_answers_3.txt:24:25}}
```

If we looked straight at the square, the ball would cover the part $\pi/4$ of it and miss 21% at the
four corners. But the pilot looks down on the buttons. The square looks lower than it is wide, and
the ball looks round from everywhere. So the ball misses a little less of the square, and reaches
out above and below it.

## Chapter 4: The Shuttle-A

**1.** The engines carry 137.9 tonnes. The ship, six containers and the tank of the small thrusters
have 135.7 of them:

```text
{{#include ../../code/output/appd_answers_4.txt:2:3}}
```

That is 50 seconds, and in the first of them the ship does not even move. The pods are not a luxury.

**2.** $\sin\varphi = mg/F = 87.2 \cdot 1.62/770 = 0.183$. One angle is 10.6°, where the pods brake,
and the other one is 180° minus that:

```text
{{#include ../../code/output/appd_answers_4.txt:6}}
```

Almost all of the force is left for the way ahead. Such a ship does not need its hover engines on
the Moon, except while the pods turn.

**3.** The area has to be larger by the factor $(71.6/5)^2$, which is about 205:

```text
{{#include ../../code/output/appd_answers_4.txt:9:12}}
```

One circle of 104 meters is not a parachute that anybody would like to fold. The two canopies of the
picture would bring the container down with 15 meters per second, like a jump from a height of 11
meters. On Mars, the original's number gives 345 meters per second. That is faster than sound there,
and it is why real landers on Mars use parachutes only for the first part of the way.

**4.** The number of a way has one bit for each clamp:

```rust
{{#include ../../code/examples/appd_answers_4.rs:load}}
```

```text
{{#include ../../code/output/appd_answers_4.txt:15:17}}
```

The four ways are: nothing, all four containers in front and in the middle, and one in front with
the one in the middle on the other side. The six containers of the scenarios are not among them. If
each hover engine has its own lever, it is enough to have as many on the right as on the left. And
for all the others there are the pods. Pointing up, each on its own side and with its own lever,
they have more than twice the torque that the worst loading needs.

**5.** The nose moves on a circle of latitude, which is smaller by the factor $\cos 85° = 0.087$:

```rust
{{#include ../../code/examples/appd_answers_4.rs:zenith}}
```

```text
{{#include ../../code/output/appd_answers_4.txt:20:24}}
```

At 85° the yaw changes by more than 11°, and at 89° by 45. With the poles at the sides, the same
motion is an ordinary degree.

**6.** The autopilot loses:

```rust
{{#include ../../code/examples/appd_answers_4.rs:release}}
```

```text
{{#include ../../code/output/appd_answers_4.txt:27:34}}
```

The container hung on the right side in front. Without it, the common center jumps to the left and
back, and the two levers are wrong at once. The ship goes over its left side and is on its back
after four seconds. If cargo is only a number, nothing jumps: the ship becomes lighter, and HLEVEL
goes on bringing the nose to the horizon.

## Chapter 5: The Space Shuttle Atlantis

**1.** Each step adds `felt` times its length to the sum. The speed has to be the one that an orbit
counts, with the center of the Earth at rest:

```text
{{#include ../../code/output/appd_answers_5.txt:2:4}}
```

A fifth of all that the engines give does not become speed. Most of it goes to gravity. As long as
the shuttle climbs, the engines have to carry it as well, and to carry a ship for a second costs up
to 9.8 meters per second. The rest goes to the drag of the air and to thrust that does not point
along the way. This is why a rocket hurries, and why it lies down early.

**2.** The function `inclination` is given, and its opposite is searched by cutting an interval into
halves:

```text
{{#include ../../code/output/appd_answers_5.txt:7:8}}
```

Two degrees of azimuth are much. An orbit with 50.0 degrees and one with 51.6 cross each other at an
angle of at least 1.6 degrees, and to turn one into the other costs $2v\sin(0.8°) = 215$ meters per
second. The two small engines of the shuttle have less than 500 for the whole flight.

**3.** A part of a rocket is a burden if the others would be faster without it. As long as a booster
alone would accelerate more than the rest, it pushes. After that the rest has to carry it:

```rust
{{#include ../../code/examples/appd_answers_5.rs:burden}}
```

```text
{{#include ../../code/output/appd_answers_5.txt:11}}
```

The original lets them go one second later. The curve of the boosters falls so steeply at the end
that it hardly matters: they are strong, and a few seconds later they are nothing.

**4.** With full thrust, the acceleration is force divided by mass:

```text
{{#include ../../code/output/appd_answers_5.txt:14:15}}
```

It is only six seconds, so the limit costs almost nothing. It is there for the people and for the
structure of the ship.

**5.** The search is quick, and so we can simply try:

```text
{{#include ../../code/output/appd_answers_5.txt:18:24}}
```

If the direction counts little, the hand reaches the satellite to a millimeter and comes from the
side, or even from below. From there no single joint can turn the hand without moving it away, and
to move it away is expensive. The search is stuck. If the direction counts too much, it is stuck in
the opposite way: the hand looks straight down, 28 centimeters beside the satellite, and does not
dare to move. A better search would turn two joints at the same time.

**6.** The orbit becomes worse with every longer step:

```text
{{#include ../../code/output/appd_answers_5.txt:27:28}}
```

With 0.02 seconds, it was −376 × 351 kilometers. The highest point is always right, because the
autopilot waits for it. But the longer the steps are, the higher and the slower the shuttle arrives,
and the lowest point pays for it. The reason is in `follow`. It learns how the shuttle turns only at
the end of a step, and its answer works only in the next one. If you let go of the stick, all other
ships in this book fly on as they are. The shuttle has to be balanced all the time, like a broom on
a hand, and with your eyes open only ten times per second this is harder.

## Chapter 6: The Launchpad

**1.** Half of the effect is at $z + \frac{1-z}{2} = 0.625$ of the way. The stick that is pushed to
0.3 in both directions is $\sqrt{0.18} = 0.42$ away from the middle. Two separate zones do not know
this:

```text
{{#include ../../code/output/appd_answers_6.txt:3:7}}
```

For them each direction is only a little outside, and the effect is less than half of what the round
zone gives. In the second row the stick is 0.28 away from the middle, outside a round zone, and the
separate ones still say nothing. The third row shows what a pilot feels: a stick that is pushed
almost straight to the right goes exactly to the right with separate zones. This helps with rolling,
where nobody wants to pitch by accident. So the original keeps them apart, and we do, too.

```rust
{{#include ../../code/examples/appd_answers_6.rs:round_zone}}
```

**2.** The last digit is rounded, so the error is at most half of it: $\delta v = 5 \cdot 10^{-5}$
meters per second. Along the orbit it changes the semi-major axis by $\Delta a = 2a\,\delta v/v$,
and in each revolution the ship gains or loses $3\pi\,\Delta a = 6\pi a\,\delta v/v$. A revolution
takes $T = 2\pi a/v$, so this is $3\,\delta v\,T$, and after the time $t$ it is $3\,\delta v\,t$.
For a day we get $3 \cdot 5\cdot 10^{-5} \cdot 86{,}400 = 13$ meters.

It is not much. But a ship that is saved 50 meters in front of a docking port and flies on for a day
is somewhere else, and two flights that should be the same are not. Our files have all digits, and
this costs only a few bytes.

**3.** The file still says `false` in the first case, and `true` in the second:

```text
{{#include ../../code/output/appd_answers_6.txt:10:13}}
```

At the start `damage` was `true` because of the option, and at the end it is `false`. This is a
change that somebody has made, so it goes into the file, where it was `false` anyway. If nobody
touches the switch, the option leaves no trace.

There is one case that this rule cannot see. Somebody starts with `--damage`, likes it, and wants to
keep it. The switch is already on, and switching it off and on again changes nothing either. For
this the option has to go, and then the switch works.

**4.** Whoever is there after the flight, and was not there before, is left behind:

```rust
{{#include ../../code/examples/appd_answers_6.rs:culprit}}
```

```text
{{#include ../../code/output/appd_answers_6.txt:16}}
```

Compare the second flight and not the first. The first one also creates what stays for good reasons.

**5.** The name ends with the number, after the last space. Files without a number are not ours:

```rust
{{#include ../../code/examples/appd_answers_6.rs:rotate}}
```

The list in the program is short, so it keeps only the last two of every flight, and two of its six
files can go. As a number, 3 is smaller than 10. As a text, too, as long as it is written `0003`,
but after 9999 files this ends. Delete old files only when the new one is written, and not before.
If the disk is full, the old ones are the only ones.

**6.** Two letters are exchanged, and this counts as two changes. The distance of two words follows
from the distances between their beginnings. The last letter is either changed, or added, or taken
away, and the best of the three counts:

```rust
{{#include ../../code/examples/appd_answers_6.rs:distance}}
```

```text
{{#include ../../code/output/appd_answers_6.txt:22:24}}
```

The next name has nothing to do with it and is nine changes away. A search that forgives one change
for every four letters would find what was meant and nothing else.

## Chapter 7: Dialogs and Tools

**1.** The glider moves on the circle of its latitude, and this circle is smaller than the equator
by the factor $\cos\varphi$. Two directions from the center of the Earth to two points of this
circle are closer together than the points are apart on the circle. For a turn by the angle
$\alpha$, half of the angle $\beta$ between them follows from

$$
\sin\frac{\beta}{2} = \cos\varphi\,\sin\frac{\alpha}{2} .
$$

```text
{{#include ../../code/output/appd_answers_7.txt:2:5}}
```

Only on the equator are the two angles the same. At the poles nothing moves. For the station the
line with 51.6° is the wrong one: at the moment of the jump it is not at its northernmost point, but
at 44° north, and $\cos 44.13°$ gives the 51.95° of the table.

**2.** At the lowest point the square of the speed is $\mu\,(1+e)/r_p$. From $e = 0$ to $e = 1$ it
doubles, so the speed grows by the factor $\sqrt 2$, at every height and for every planet:

```text
{{#include ../../code/output/appd_answers_7.txt:7:8}}
```

This is the speed of escape. With 3.2 kilometers per second more you leave the Earth for good, and
with a little less you fly to the Moon (Volume 2, Chapter 17).

**3.** A jump costs less than a millisecond, so we can simply try every minute:

```rust
{{#include ../../code/examples/appd_answers_7.rs:next_pass}}
```

```text
{{#include ../../code/output/appd_answers_7.txt:10:12}}
```

At the end the function jumps back, and the world is as it was. This works because along an ellipse
there and back is the same way. With `Way::Vanish` it would not. In a minute the station flies
almost four degrees, so the best moment can be half a minute and two degrees away from the best
minute. Whoever needs it more exactly searches again around it, in steps of a second. And with the
real gravity of the Earth the answer becomes worse from hour to hour, as the table in the chapter
shows.

**4.** The way back is in the world as long as nobody has changed it. So read first, and change
afterward:

```rust
{{#include ../../code/examples/appd_answers_7.rs:undo}}
```

`Fly`, `Turn` and `Spin` need one change to go back. `Fill` needs as many as there are tanks, for
they can be full to different heights. A ship that stood on the ground, or a port that was opened,
would need more than an `Edit` can say: how it stood on its wheels, who was docked to whom, and with
which speed they parted. For these cases it is simpler to save the scenario before every change, and
to load it again.

**5.** Split the line at the first space, and let `FromStr` read the rest:

```rust
{{#include ../../code/examples/appd_answers_7.rs:console}}
```

```text
{{#include ../../code/output/appd_answers_7.txt:19:23}}
```

A wrong line gives an error and never a wrong command. In Chapter 11 a whole language takes the
place of this enum.

## Chapter 8: Recording a Flight

**1.** The pause is $0.1/n$ with $n = \sqrt{\mu/r^3}$. The error is $r\cdot 0.1^4/384$, and this is
always the same part of the radius, one in 3.84 million:

```text
{{#include ../../code/output/appd_answers_8.txt:1:4}}
```

For the Moon, one point in ten hours would do, and the film would be a hundred meters off. The Moon
has a diameter of 3,476 kilometers, and nobody would see it.

**2.** The engine makes two corners, and each needs a point. There is one difficulty. The recorder
looks at the end of a step and finds that the engine has worked. The corner was at the beginning of
this step. So the extra point needs the state from one step before:

```rust
{{#include ../../code/examples/appd_answers_8.rs:burn}}
```

```text
{{#include ../../code/output/appd_answers_8.txt:6:8}}
```

Between the corners the acceleration is constant. This motion is a polynomial of second degree, and
the curve gives it back exactly. In the end there is only one point more, because after each extra
point the two seconds begin anew. A real recorder would have to remember the last state of each ship
all the time. That is not much, but it is needed only for this.

**3.** The largest angular acceleration of a sway is $A\,\omega^2$ with
$\omega = 2\pi/60\,\text{s}$. Slerp is the straight line of rotations, so the error is at most
$A\,\omega^2 h^2/8$:

```text
{{#include ../../code/output/appd_answers_8.txt:10:14}}
```

For 0.1° the pause may be 3.8 seconds. Twice the pause means four times the error, not sixteen times
as with the places. If the files had the spin of the ship, one could do better, but they do not.

**4.** Reading needs no world at all. A track knows its state at each second, and `over_ground`
takes off the velocity of the ground:

```rust
{{#include ../../code/examples/appd_answers_8.rs:facts}}
```

```text
{{#include ../../code/output/appd_answers_8.txt:16:24}}
```

The flight lasts five and a half minutes. The heights are those above the mean radius of the Earth,
and the desert of Mojave lies several hundred meters above it.

**5.** Two samples, one at each end. Between them the old ones stay as they are:

```rust
{{#include ../../code/examples/appd_answers_8.rs:cut}}
```

```text
{{#include ../../code/output/appd_answers_8.txt:26:28}}
```

A part of a cubic is a cubic, and it has the same states at its ends. So the shorter film is as good
as the long one. The two tenths of a millimeter come from the date. It is a number of about 52,000
days, its last binary digit is worth 0.6 millionths of a second, and in this time the ground moves
by a quarter of a millimeter. For the attitudes, which are missing here, one does the same with
`attitude_at`.

## Chapter 9: Sound

**1.** The way takes $d/c$ seconds. Of the volume, $125/3000$ is left by the distance, which are
27.6 decibels less. The air decides about the rest:

```text
{{#include ../../code/output/appd_answers_9.txt:1:4}}
```

On the Earth and on Venus the air carries everything. That the air of Venus has 90 times the
pressure of ours changes nothing in our simple rule. On Mars the pressure is six percent of that
from which on the air carries everything, and so 24 more decibels are gone. That is quieter than
anything that the program still plays at this distance on the Earth. The carbon dioxide there is
cold and heavy, so the sound is also late.

**2.** The velocity of the ship along the way is $+c/2$ while it comes and $-c/2$ when it has
passed. So the pitch falls by the factor $\frac{1 + M}{1 - M} = 3$. In semitones, which are factors
of $2^{1/12}$, that is $12\log_2 3 = 19$, or an octave and a fifth:

```text
{{#include ../../code/output/appd_answers_9.txt:5:9}}
```

For an octave, $1 + M = 2(1 - M)$, so $M = 1/3$. One can turn this around. Whoever hears by how much
the pitch falls knows how fast an aircraft is, without seeing it.

**3.** A function measures the loudness in the middle:

```rust
{{#include ../../code/examples/appd_answers_9.rs:mix}}
```

```text
{{#include ../../code/output/appd_answers_9.txt:10:12}}
```

Two parts of a tone that swing together are the same sound twice. Their pressures add up, and halves
are exactly right. With $\sqrt{1/2}$ of each the tone gets three decibels louder at every seam. For
a melody neither is good. Its two parts do not swing together, and depending on where one cuts, they
add up or cancel each other. One has to look for a place where the end fits to the beginning.

**4.** The cone touches the ground, and this place moves as fast as the aircraft. If that is slower
than the sound at the ground, the sound runs ahead of the cone, and there is no bang. So the limit
is the ratio of the two speeds of sound:

```rust
{{#include ../../code/examples/appd_answers_9.rs:limit}}
```

```text
{{#include ../../code/output/appd_answers_9.txt:13:17}}
```

At 11 kilometers the air is cold, and an aircraft up to Mach 1.15 is not heard below. The waves are
bent up again before they reach the ground. The boom of our shuttle left it at Mach 1.14 at an
altitude of 7.6 kilometers, where the limit is 1.10. It has arrived in nature, too.

**5.** The part of the direction that points to the right is between −1 and 1. A quarter of a circle
turns it into two volumes whose squares add up to 1:

```rust
{{#include ../../code/examples/appd_answers_9.rs:ears}}
```

```text
{{#include ../../code/output/appd_answers_9.txt:18:22}}
```

Straight ahead both ears get 0.71, and not a half. For Kira one number is enough. Its `Panning` goes
from −1 to 1. It takes the roots of the two parts of a straight line instead of sine and cosine,
whose squares add up to 1 as well. In `sound.rs` the direction is that from the ear to the *puff*,
not to the ship. A fast aircraft is heard where it was, and one looks for it at the wrong place in
the sky.

## Chapter 10: Vessels as Plugins

**1.** The weight on the rim is $w^2 r$, so the wheel needs a radius of $g/w^2$. Whoever is 1.8
meters tall has a head on a circle that is smaller by this length. The part that is missing there is
$1.8/r$, whatever the rate:

```text
{{#include ../../code/output/appd_answers_10.txt:1:4}}
```

A wheel for the gravity of the Earth is 450 meters across. This is why so many plans for stations
are content with the gravity of Mars, or turn faster and hope that people get used to it. The
station of the original turns 1.89 times in a minute, if one believes its file. That is just slow
enough.

**2.** This function throws away a third of the interval in each round, always one that cannot have
the summit:

```rust
{{#include ../../code/examples/appd_answers_10.rs:best}}
```

```text
{{#include ../../code/output/appd_answers_10.txt:5:7}}
```

Now with a derivative. The push to the side is $\cos^2\theta\sin\theta$. Its derivative is
$\cos^3\theta - 2\cos\theta\sin^2\theta$, and that is zero for $\tan^2\theta = 1/2$. So the best
tilt is $\arctan\sqrt{1/2}$, which is 35.26°. With one cosine only, as in the original, the push is
$\cos\theta\sin\theta$, or half of $\sin 2\theta$, with its summit at 45°. A pilot who has learned
to sail in the original loses 8 percent with us.

**3.** The pressure in the hole is that outside, but never less than 0.528 of that inside. From it
follow the temperature, the speed and the density of the stream:

```rust
{{#include ../../code/examples/appd_answers_10.rs:jet}}
```

```text
{{#include ../../code/output/appd_answers_10.txt:8:15}}
```

In a vacuum this is the 1.268 of the chapter. Up to 0.528 the push falls exactly by the pressure
outside, because the stream stays the same, and only the air outside presses against it. On the
Earth both pressures are the same, and nothing happens. For the plugin, `leak` needs the pressure of
the air around the ship, and the flow has to end as well when both are equal. Without that the lock
would become empty at sea level.

**4.** A mirror takes twice the momentum of the light:

```text
{{#include ../../code/output/appd_answers_10.txt:16:19}}
```

IKAROS felt 63 percent of what a perfect mirror feels. Its sail was not only a mirror: it had solar
cells, and wrinkles, and it did not always face the Sun. With this push it needs three and a half
years for 400 m/s. It was launched in May 2010 and had them in 2013. The distance from the Sun is
not the same all the time, so do not expect more than this from a single division.

**5.** The engine is one more block in the ship file. It sits below the center and pushes up:

```rust
{{#include ../../code/examples/appd_answers_10.rs:lander}}
```

```text
{{#include ../../code/output/appd_answers_10.txt:20:22}}
```

The center of the engine lies exactly below that of the ship, so it does not turn it. The keys for
the hover engines work at once, because the program asks the design and not the class. To land, the
Cricket still needs feet. They come into the block `[ground]`, and Appendix C of the manual lists
its keys.

## Chapter 11: Scripting with Lua

**1.** One step is as long as the warp times a sixtieth of a second, and it must be shorter than two
seconds. This is the case up to a warp of 120. So 100 works, and 1000 does not. The script can look
at the length of the step in every step. This one takes half of the limit:

```lua
{{#include ../../code/add-on/Script/answers.lua:careful}}
```

`hover` itself did not have to change, because it can work beside another job. The program flies
both scripts:

```text
{{#include ../../code/output/appd_answers_11.txt:1:11}}
```

At a warp of 1000, one step has 17 seconds. `hover` corrects so late that each correction is larger
than the error. The ship swings wider and wider until it hits the Moon, and there it lies on its
back, 999 meters below its goal. The first look of the other script comes too late as well. But
after that it has all the time it needs to come back.

**2.** Take the goal as the zero of the height $h$. The script looks, and then the acceleration
$a = -k_p h - k_d \dot h$ stays the same for a step $\Delta t$:

$$
h' = h + \dot h\,\Delta t + \tfrac12 a\,\Delta t^2, \qquad
\dot h' = \dot h + a\,\Delta t .
$$

If both numbers are multiplied by $z$ in each step, this gives a condition for $z$. With
$p = k_p\,\Delta t^2$ and $d = k_d\,\Delta t$ it is

$$
z^2 + \left(d + \tfrac{p}{2} - 2\right) z + \left(1 - d + \tfrac{p}{2}\right) = 0 .
$$

The motion dies away if both solutions are smaller than one in size. For $z^2 + bz + c$ that means
$c < 1$ and $\lvert b\rvert < 1 + c$. The first condition is $p < 2d$, or $k_p\,\Delta t < 2k_d$.
The second one gives $d < 2$, or $k_d\,\Delta t < 2$. The program has tried it for five pairs:

```text
{{#include ../../code/output/appd_answers_11.txt:13:19}}
```

With critical damping $k_p = k_d^2/4$, and the first condition becomes $k_d\,\Delta t < 8$. So the
damper breaks first, long before the spring. The spring breaks first if the damper is weak. Without
any damper, no step is short enough. This was the first experiment of the chapter.

**3.** It flies three times as high as it should:

```text
{{#include ../../code/output/appd_answers_11.txt:21:36}}
```

1000 missing meters are a wish for 250 m/s², and the engines give what they have. When the damper
finally says stop, the ship is fast, and only the weight brakes it: 1.6 m/s² on the Moon. From 20
m/s this takes $v^2/2g = 123$ meters. A limit for the speed is not enough, because the spring of
`hover` begins to brake only 80 meters before the goal. So the speed has to fall in proportion to
what is missing, but never faster than the weight allows. For a speed $v = s\,h$ the ship has to
brake with $s\,v$, and this is at most half of the weight if $s = g/2v_\text{max}$:

```lua
{{#include ../../code/add-on/Script/answers.lua:far}}
```

**4.** Put the $n$ letters in a row, with $k$ marks between them that say where the next star
begins. Behind the last mark are the letters that are left over. That is a row of $n + k$ things,
and $k$ of them are marks, so there are $\binom{n+k}{k}$ ways. The program counts them one by one
for small numbers, and it agrees. For $n = 30$ and $k = 10$ there are 847,660,528.

This is only the search from the first letter. `string.find` then begins again at the second one,
and so on. All of them together are $\binom{n+k+1}{k+1}$, or three billion:

```text
{{#include ../../code/output/appd_answers_11.txt:38:48}}
```

The last lines are the point of the exercise. A loop with ten million rounds is stopped. A search
that tries just as many ways is not, because for the counter of the cage it is a single instruction.

**5.** The second ship gets a wish for its speed: that of the first one, and a bit more for each
meter that is missing:

```lua
{{#include ../../code/add-on/Script/answers.lua:pair}}
```

```text
{{#include ../../code/output/appd_answers_11.txt:50:64}}
```

It is a damper with a moving goal. Without the speed of the leader, the follower would always hang
behind. Only the leader turns its nose into the wind. In our first try both of them did, and the
second one swung more and more: whenever it corrected its course it also turned, and its autopilot
took the turn for a change of speed.

## Chapter 12: Ephemerides from SPICE

**1.** The recurrence gives $T_2 = 2x\cdot x - 1 = 2x^2 - 1$ and
$T_3 = 2x\,(2x^2 - 1) - x = 4x^3 - 3x$. For the sum, go backward from $c_2 = 1$ with $x = 0.5$:

$$
b_2 = 1, \qquad
b_1 = 2x\,b_2 + c_1 = 1 + 2 = 3, \qquad
x\,b_1 - b_2 + c_0 = 1.5 - 1 + 3 = 3.5 .
$$

With the cosines it is $3 + 2\cos 60° + \cos 120° = 3 + 1 - 0.5 = 3.5$.

**2.** With 13 coefficients the last term has degree 12, and that of degree 13 is the first one that
is missing. In half a piece of $d$ days, Titan turns through $\varphi = \pi d / 15.95$, and the term
is $2a\,(\varphi/2)^{13}/13!$. Trying some lengths gives:

```text
{{#include ../../code/output/appd_answers_12.txt:4:9}}
```

So pieces of seven and a half days would be enough, two and a half times as long as those of JPL.
The thirteenth power is why the border is so sharp: one day more, and the error is about five times
as large. JPL has chosen shorter pieces because the estimate is for a circle. Titan's orbit has an
eccentricity of 0.029 and its neighbors pull at it, and both add faster waves.

**3.** `fit` finds the coefficients in the file again, as in `ch12_kernels`. From the end of each
piece, the program leaves out as many as possible while the sum of their sizes stays below a meter:

```rust
{{#include ../../code/examples/appd_answers_12.rs:shorter}}
```

The Moon gets along with 9 instead of 13, and the planets with a few less than they have:

```text
{{#include ../../code/output/appd_answers_12.txt:12:29}}
```

The paths become shorter by not even a third. Whoever wants small files has to make the pieces
longer as well. The lines for Io and Jupiter say something else: their last coefficients are close
to a meter already. Fewer terms would not do.

**4.** In the center of mass, both sides of a seesaw are in balance: the mass of the Earth times its
distance is the mass of the Moon times its own. So the ratio of the masses is the inverse ratio of
the distances, on every day the same:

```text
{{#include ../../code/output/appd_answers_12.txt:31:34}}
```

You have weighed the Moon with a file that has no masses in it. The kernel has them, in a way: the
integration needed them, and this ratio is one of its results. The configuration files of the
original are made from the same numbers.

**5.** On a circle, half the interval makes the error 16 times smaller:

```text
{{#include ../../code/output/appd_answers_12_uranus.txt:1:9}}
```

For Titan this is what happens, until only the grain of the date is left: an `f64` with some 60,000
days has steps of 0.6 microseconds, and in this time Titan moves by three and a half millimeters.
For Uranus the factor is never larger than 6. The last column shows why. The worst place is always
within half a percent of a seam between two pieces. The curve through the samples needs position and
velocity, and these are right there. But the error of a cubic depends on the fourth derivative, and
in a polynomial of degree 15 this one runs away near the ends. The moons shake Uranus so fast that
16 coefficients are not quite enough for its pieces of four days:

```text
{{#include ../../code/output/appd_answers_12_uranus.txt:11:13}}
```

So what the comparison finds is a ripple of some meters in the kernel, and not a mistake of the
cubic. A finer interval follows the ripple more closely, and this is not worth it.

**6.** The Earth moves around the Sun with 30 kilometers per second, and in 1.7 milliseconds it
comes 51 meters far. As seen from the Sun, or from another planet, it is out of place by up to this
distance. A ship in a low orbit is out of place with it, by the same 51 meters, and so nobody on
board can notice. Relative to the Earth the ship does not use the kernel at all. What remains is the
Moon, which is 1.7 meters away from where it should be at its speed of one kilometer per second.

## Chapter 13: Performance

**1.** A frame took 20 milliseconds before and takes 16.7 now. The 3.3 milliseconds that are gone
are half of the part, so it took 6.7. If it disappeared completely, 13.3 milliseconds would be left:

```text
{{#include ../../code/output/appd_answers_13.txt:1:2}}
```

The first step has already brought half of the possible gain. This is *Amdahl's law*, and it says:
when a part has become small, look for another one.

**2.** From the smallest window to the largest one, 8.06 million pixels cost 15.7 milliseconds. That
is 1.95 for each million, and 3.95 are left for a picture without any pixels: the shadows, for
example, do not depend on the window. The two sizes in between lie within 0.3 milliseconds of this
line. A display with 5120 by 2880 has 14.7 million pixels and needs 33 milliseconds. This is 30
pictures per second, on a computer that shows more than 80 in a window of 1280 by 720. On such a
display, do not fill the whole screen.

**3.** The list needs one look at every body, and the pull after it only a few:

```rust
{{#include ../../code/examples/appd_answers_13.rs:strong}}
```

```text
{{#include ../../code/output/appd_answers_13.txt:4:5}}
```

These are the Earth, the Moon and the Sun. A pull then takes a sixth of the time. The error is this
small because the Earth falls together with the ship: what counts is only the *difference* between
the pulls of Venus or Jupiter on both. The original renews its list once in a minute, so the list
costs nothing. Is it worth it? For three ships the step gets a microsecond shorter, and the list
must be right after every jump through time and space. We did without.

**4.** Put the ships on top of each other, all with nearly the same $x$. Then each interval on this
axis meets all the others, nobody can stop early, and the function looks at every pair:

```text
{{#include ../../code/output/appd_answers_13.txt:7:9}}
```

The repair is to sort by the axis along which the boxes are spread most:

```rust
{{#include ../../code/examples/appd_answers_13.rs:looks}}
```

Ships at a base stand on a plane and can be spread along two axes, and one of them is good enough.
Somebody who has thousands of ships in a cube needs a grid of cells instead of a line.

**5.** Ten days are 51.8 million steps of a sixtieth of a second, and before, each of them asked the
theory. Now there are eleven pieces, and each asks 14 times:

```text
{{#include ../../code/output/appd_answers_13.txt:11:13}}
```

Why eleven? The pieces lie at fixed dates, and a flight that begins in the middle of a day ends in
the middle of another one. With a warp of 100,000, a step is 28 minutes long. There are only 518 of
them, so the curves save little. If a step becomes longer than a fourteenth of a piece, they even
cost more than they save, but then there are few steps.

**6.** Cut the list into pieces of a fixed size, for example 64 numbers. Threads may share the
pieces as they like. In the end, one thread adds the sums of the pieces, always in the same order:

```rust
{{#include ../../code/examples/appd_answers_13.rs:sum}}
```

```text
{{#include ../../code/output/appd_answers_13.txt:15}}
```

The result is not the same as that of a simple loop. But it is the same on every computer, and this
is what counts.

## Chapter 14: macOS, Linux and Windows

**1.** The checksums do not help, because they are on the same page. Whoever can replace the package
can replace its checksum, too. They only show that a download was damaged on its way, or that a copy
from another place is the same. A signature with a name helps, if you or your system look at the
name: the burglar can sign another program, but not with a certificate that belongs to us. The weak
point is then the place where we keep our key.

**2.** The first one is allowed, because we can choose MIT. The second one is not, because we would
have to fulfill both. The third one is allowed: `either` calls `both` for each side of an `OR`, and
`both` collects everything that is joined by `AND`. So `AND` binds more strongly, as `*` does before
`+`, and the expression means `MIT OR (Zlib AND GPL-3.0-only)`. The standard for these expressions,
SPDX, wants it this way.

**3.** Eight bytes say what it is. Then every file has a head, with its name in the first 16 bytes
and its size at place 48:

```rust
{{#include ../../code/examples/appd_answers_14.rs:archive}}
```

```text
{{#include ../../code/output/appd_answers_14.txt:1:4}}
```

The question marks matter. An archive comes from somewhere else, and may be cut off or be something
quite different. `split_at_checked` answers `None` then, where a slice would stop the program.

**4.** A text is compared letter by letter, and 4 comes after 3 and after 1:

```text
{{#include ../../code/output/appd_answers_14.txt:6}}
```

The package would ask for version 2.4, every system would have it, and the program would not start
on the older ones. This mistake is common, and it sleeps until a number gets a second digit.

**5.** The series is $x - x^3/3! + x^5/5! - \dots$ Between two terms lies a factor of
$-x^2/(n(n-1))$, so one can begin with the last term and work toward the first:

```rust
{{#include ../../code/examples/appd_answers_14.rs:sine}}
```

The small terms are added first, and $x$ itself at the very end. So nearly all roundings happen to
small numbers, and only the last one to the result:

```text
{{#include ../../code/output/appd_answers_14.txt:8:9}}
```

That is as good as the sine of a Mac. For other angles one has to subtract multiples of a quarter
turn first, and for large ones this is the hard part: the digits of π must reach far enough.

## Chapter 15: Keeping Up with Orbiter

**1.** In 27.3 days the Moon covers an angle of $2\pi$, so $\omega = 2.66\cdot 10^{-6}$ per second,
and

$$
\ddot r = 0.055\cdot(2.66\cdot 10^{-6})^2\cdot 3.844\cdot 10^{8}\,\text{m} = 1.5\cdot 10^{-4}\,\text{m/s}^2 .
$$

Half of it, times 71 seconds, is 0.005 meters per second. The table says 0.006. The Moon has no
fixed eccentricity, because the Sun changes it all the time, and on that day it was a little larger.
The other error is $\tfrac{5}{24}\theta^2 v$ with $\theta = 1.9\cdot 10^{-4}$, which is less than a
hundredth of a millimeter per second.

**2.** The two velocities at the ends have the length $v$, with the angle $\theta$ between them.
Their mean points in the right direction, but it is shorter:

$$
v\cos\frac{\theta}{2} \approx v\left(1 - \frac{\theta^2}{8}\right) .
$$

This is what the function says. Now what it does. The point on the chord crosses the middle with
$\frac{2r}{\Delta t}\sin\frac{\theta}{2}$, at a right angle to the direction from the planet. The
correction moves it outward, from the distance $r\cos\frac{\theta}{2}$ to $r$, and this makes its
speed larger by the same factor:

$$
\frac{2r}{\Delta t}\tan\frac{\theta}{2} \approx \frac{r\theta}{\Delta t}\left(1 + \frac{\theta^2}{12}\right)
= v\left(1 + \frac{\theta^2}{12}\right) .
$$

The curve is faster than the moon, and it says that it is slower. The difference is
$\left(\frac{1}{8} + \frac{1}{12}\right)\theta^2 v = \frac{5}{24}\,\theta^2 v$. For Io this is six
centimeters per second.

Without the correction of the distance, by the way, the curve would have the constant velocity of
the chord, and it would be wrong by up to $\frac{1}{2}\theta v$. For Io that is 36 meters per
second. The author knew what the second step was for.

**3.** There are ten. For example:

- *Fix phantom vessel drag* is an error in ported code. Port it, with a test in which a ship without
  `CW` falls through the air as fast as through nothing.
- *Fixed up copyright notice dates* means nothing for us. Only the year in `LICENSE-ORBITER` should
  be the same.
- *Fix crashes in Orbiter's log code* repairs lines of C that write more letters into a text than it
  has room for. In Rust a `String` grows, so we have nothing to port. It is still worth a look:
  which long texts did they meet? They belong in our tests.
- *Mesh colliders* is a new ability of 4,299 lines. This is not a line in a list but a decision, and
  a chapter.

**4.** The script names `MfdTransfer.cpp` with the first of our modules "and 3 more": the forecast
in `orbiter-core`, the instrument in `orbiter-core` and in `orbiter-sim`, and the predictions. The
oracle says nothing, because it does not contain `CalcStep`. We never ported this function, and so
there was nothing to compare. Our forecast moves its ship with the integrator of the simulation, and
that would stay as it is. What has to change is the text. The note in Volume 2, Chapter 17 and the
figure about the wrong order of the lines would no longer speak about the original, but about its
past. This happens to books. It is another reason to say at the beginning which version a book is
about.

**5.** Here is one that would do:

```text
Transfer MFD: the numerical trajectory of a planned burn starts at the wrong time

Version:  2026 (df8e7281)
File:     Src/Orbiter/MfdTransfer.cpp, InitNumTrajectory

What happens:   The path begins at the place of the planned burn, but its clock
                begins now (step_t = td.SimT0). If the burn is 15 minutes away, the
                Moon is taken 15 minutes too early all the way.
What should
happen:         The clock begins at the time of the burn.
How to see it:  Plan a transfer to the Moon some time before the burn, and update the
                numerical trajectory every few minutes. Its end moves, although
                nobody has touched the plan. It stops moving at the burn.
How much:       In 15 minutes the Moon flies 900 km.
```

Before you send something like it, try the third point yourself. A description of what *should* be
seen is a guess, even if it is a good one.

## Chapter 16: The Verdict

**1.** Here are five. A header repeats what the `.cpp` file says, and Rust has no headers. A file
counts as ported if one function of it is, and nobody has counted the rest of it. Bevy, `egui`,
`serde` and the standard library do things that a program from the year 2000 had to do itself, such
as lists that grow, or a window with a slider. Two or three ships with nearly the same code have
become one table. And the longest files of the original contain comments with a history of 20 years,
which ours do not have yet.

None of this says that the C++ is bad. It says that the count compares two different things.

**2.** The program of this exercise prints:

```text
{{#include ../../code/output/appd_answers_16.txt:1:4}}
```

A step that is a hundred times as long changes ten centimeters. If the error of our steps were the
reason, the difference would grow by a large factor. This is the trick from Volume 1, Chapter 8: you
need not know the exact answer in order to see that the steps are short enough.

One change alone could deceive you. Between 10 seconds and 1 second nothing changes, but perhaps
both are far from the truth, for another reason, or because the program ignores your number. Only
when it changes at 100 seconds, even if by a little, do you know that the setting does something.
For such long steps our simulation divides each step by itself (Volume 1, Chapter 18), so it is less
than one would fear.

**3.** The program changes the first velocity in its own direction:

```rust
        state.velocity += trial.push * state.velocity.normalize();
```

```text
{{#include ../../code/output/appd_answers_16.txt:6:12}}
```

From −1 to −0.5 the difference shrinks by 973 meters, so a whole millimeter per second is worth 1.95
kilometers. The estimate said two. The best value lies between 0.5 and 0.7. But the difference does
not become zero. More than 300 meters of it have another direction, and there a change of speed does
not help. To remove these, too, one would have to turn the first velocity a little. This is what a
correction on the way to the Moon does (Volume 2, Chapter 17).

**4.** With $R = 6371$ km, $a = 6743$ km and $n = \sqrt{\mu/a^3} = 1.140\cdot 10^{-3}$ per second,

$$
\dot\Omega = -\tfrac{3}{2}\cdot 1.0826\cdot 10^{-3}\cdot 0.8927\cdot 1.140\cdot 10^{-3}\cdot 0.621
= -1.03\cdot 10^{-6}\,\text{per second}.
$$

In 7.96 hours, or 28,656 seconds, this is 0.0294, or 1.69 degrees. At the equator it is a way of 198
kilometers, but a station whose orbit is inclined by $i$ leaves its old plane only by $\sin i$ of
that, 155 kilometers.

This is not the whole difference. We can compute it without the simulator, with one function and an
integrator:

```rust
{{#include ../../code/examples/appd_answers_16.rs:bulge}}
```

```text
{{#include ../../code/output/appd_answers_16.txt:15:18}}
```

The formula was right about the plane. But the station is also 202 kilometers away along its orbit,
because the bulge pulls it more strongly on the average, and so its time for a revolution changes.
Together it is 255 kilometers, as in the table. This is a second check of the simulator by a program
that shares only the formula of the bulge with it.

**5.** The height of something over the horizon is the angle between the line to it and the ground.
The up direction is the one from the center of the Earth to you:

```rust
{{#include ../../code/examples/appd_answers_16.rs:seen}}
```

The shadow is a cylinder here. The true one is a cone with a soft edge (Volume 3, Chapter 15), but a
station crosses this edge in a few seconds. Then the program lets a day pass and remembers the
highest point of each pass:

```rust
{{#include ../../code/examples/appd_answers_16.rs:passes}}
```

```text
{{#include ../../code/output/appd_answers_16.txt:20:27}}
```

This is Greenwich on 14 March 2001. The station comes six times, always some 95 minutes later. In
the first two passes it is night for the station, too. In the last three the Sun has risen. At five
in the morning everything fits, and it passes nearly through the zenith. This pattern is always the
same: you see a station in the hours after sunset or before sunrise.

For tonight you need the orbit of tonight. The bulge of the Earth and the thin air change it all the
time, and now and then the station burns its engines. NASA and others publish new elements every
day. They refer to the equator, and the line `ELEMENTS` of a scenario refers to the ecliptic. So
compute a position and a velocity from them first, turn both (Volume 1, Chapter 7), and write them
into the lines `RPOS` and `RVEL`.

**6.** There is no answer here. But there is a way. Write down what the number means, and its unit.
Estimate it with one digit. Then compute it with a formula from a book that we did not write. If
your number is different, ask first whether you mean the same thing. Most errors that we thought we
had found were of this kind. The others were worth it.
