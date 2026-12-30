# Docking

On October 26, 1968, Georgy Beregovoy flew his Soyuz to another one, which had been launched without
a crew. The automatic system brought the ships to within 200 meters. Then he took over. It was dark,
and of the target he saw little more than its lights. He came closer, to a few dozen meters, but the
ships did not want to fit together. When most of the propellant for the small thrusters was gone, he
had to give up.

What was wrong was not the distance, and not the speed. One of the two ships was upside down.

After Chapter 13 you are where he was: one hundred meters away, and nearly at rest. Orbital
mechanics has no more surprises for you. What is left is a matter of six numbers that must all
become zero at the same time, three for the place and three for the attitude. He had forgotten one
of them.

**In this chapter you will learn:**

- how a docking port is described by a point and two directions
- how to compute the six errors that a pilot has to correct
- how one small screen shows ten centimeters and a kilometer
- how a radio finds the right port
- when two ports catch each other, at every speed of the clock
- how a program flies the last 250 meters

## Two ports

![Two ports before docking. The approach directions point at each other, and the up directions are parallel.](../images/ch14-ports.svg)

A port has a place on its ship, a direction $\mathbf{d}$ that points out of the ship, and a
direction $\mathbf{u}$ at a right angle to it that says which side is up. When two ships are docked,
the places are the same, the $\mathbf{d}$ are opposite, and the $\mathbf{u}$ are parallel. This
fixes one ship on the other completely. It is also the reason why Beregovoy could not dock: a port
without a $\mathbf{u}$ would not have cared.

So where is the center of the other ship then, and how is it turned? In Volume 1 we had a tool for
such questions, the `Frame`: a set of axes with a place and a rotation. A port is one. Its $z$ axis
is $\mathbf{d}$, its $y$ axis is $\mathbf{u}$, and $x$ points to the right.

Now go from the center of the own ship to the center of the other one, in three steps. The first
frame leads to the own port. There, turn around by half a circle about the up direction, because the
other port looks at you. The third step leads from the other port back to the center of its ship:

```rust
{{#include ../../../crates/orbiter-core/src/docking.rs:mated}}
```

Three frames, one line. The original writes out all nine elements of the rotation matrix for this,
in twenty-seven lines.

## The six errors

Before that, the ports are apart, and the pilot has to know what is wrong. Everything is measured in
the axes of the own port, because this is where the pilot looks and where the thrusters push.

![The errors of a ship before a port, seen from above. The path is the line that the port sends out, straight ahead. The offset is the way to it, and the aim is the angle to its direction.](../images/ch14-errors.svg)

The **way** is the vector from port to port. Its length is the distance. But a pilot who flies along
this vector comes to the port from the side. The right line is the **path**, which leaves the other
port straight ahead, along its $\mathbf{d}$. The ship flies it in the opposite direction. So the
pilot wants to know where the path is: how far beside the own port, and how far above or below it.
This is the **offset**, two numbers.

The next two numbers are the **aim**. By how much must the nose turn to the right, and by how much
up, to look along the path? And the last one is the **roll**, the angle between the two up
directions.

With the velocities it is the same, but there is a trap. If the station turns, its port moves, and
the path moves like the hand of a clock. A ship that wants to stay on it has to fly along the
circle. So the velocity that a pilot needs is not the difference of the velocities of the two ships.
It is the velocity as seen by somebody who sits on the station and turns with it. The method
`velocity_at` gives the velocity that the place of the own port would have if it belonged to the
station, and this is what we subtract. (A `Site` is a port somewhere in space: its `Frame`, its
velocity and the spin of its ship.)

```rust
{{#include ../../../crates/orbiter-core/src/docking.rs:approach}}
```

`path.x.atan2(path.z)` is the angle to the right of the $z$ axis, and the arcsine of `path.y` is the
angle above the plane of $x$ and $z$. If the nose turns to the right by the first angle and then up
by the second one, it looks along the path.

> [!NOTE]
> **Different from the original.** The original writes down where the other port is, as seen from
> the ship, and half a second later again, and takes the difference for the velocity. But when you
> turn the nose, this place changes as well, even if the ship does not move at all. The display
> shows a velocity that does not exist. Our program computes it from the velocities.

## Four powers of ten on a small screen

An approach begins at a kilometer and ends at ten centimeters. If a screen had to show both on the
same scale, the last meter would be a tenth of a pixel. The solution is a scale on which every step
is ten times as large as the last one:

![The Docking MFD 62 meters before the port. The cross marks the path, the X marks the direction of the path, the arrow in the middle the motion to the side, and the triangle at the edge the roll.](../images/ch14-screen.svg)

The four circles stand for 1, 10, 100 and 1000 meters, and the center for ten centimeters or less. A
distance $s$ is drawn at the radius

$$
\frac{R}{4}\left(\log_{10} s + 1\right),
$$

where $R$ is the radius of the outer circle. The button `SCL` makes everything ten times finer. For
velocities the same circles stand for 0.1, 1, 10 and 100 meters per second, and for the angles they
are an ordinary scale up to 20 degrees.

```rust
{{#include ../../../crates/orbiter-core/src/mfd/docking.rs:aim}}
```

Now you can read the picture. The path is 2.5 meters to the right and 84 centimeters below, so the
cross stands there. The X says that the nose has to turn three degrees to the left and 1.5 down. The
triangle says that the ship has to roll six degrees to the left. The small arrow says that the ship
drifts to the left, away from the path. On the right, `DST` is the distance and `CVEL` the closing
velocity.

The recipe follows from the picture:

1. Turn the ship until the X is in the middle.
2. Roll until the triangle is on top.
3. Move the ship with the small thrusters until the cross is in the middle, too.
4. Go forward, slowly, and keep everything there.

The order matters. The port of a Delta-glider is ten meters before the center of the ship. If you
turn the nose, the port moves to the side, and the cross with it. Whoever moves first and turns then
has to move again.

The colors help. The cross is green in a cone around the path, and red outside of it:

![The corridor in which the cross is green has a half angle of 5 degrees. Heights and lengths have the same scale.](../images/ch14-corridor.svg)

## How fast?

A ship of mass $m$ whose thrusters push with the force $F$ brakes with $a = F/m$. To stop within the
distance $s$ it may have at most the speed

$$
v = \sqrt{2 a s}.
$$

![A Delta-glider that brakes with its small thrusters can stop in time below the orange line. The blue line is a rule of thumb.](../images/ch14-braking.svg)

Nobody flies on this line, because it leaves no time for a mistake. A good rule is a hundredth of
the distance per second: at 100 meters one meter per second, at ten meters ten centimeters. In the
last meters you need a lowest speed, or you will never arrive, and five centimeters per second is
fine.

The rule has a pleasant side. The ratio of speed and distance is always the same, so you always have
the same hundred seconds before you would hit something.

## The right port

The Space Station of the original has five ports. How does the display know which one you mean?

It listens. A station has a **transponder** (`XPDR`), a transmitter that says its name on a certain
channel, up to a thousand kilometers away. And every port can have a radio beam, the **instrument
docking system** (`IDS`), which can be heard at up to 20 kilometers. Each of them has its own
channel. There are 640 channels between 108.00 and 139.95 megahertz, in steps of 0.05, and a pilot
finds the numbers in the documents of the mission.

How strong is such a signal? A transmitter sends the same power through every sphere around it, and
the surface of a sphere grows with the square of its radius. So the strength falls with the square
of the distance. We measure it in units of the weakest signal that a receiver can still hear:

```rust
{{#include ../../../crates/orbiter-core/src/radio.rs:strength}}
```

A cockpit has several receivers. The Delta-glider has four, `NAV1` to `NAV4`, and a display for
them, the mode `COM/NAV`. Its button `SC>` looks for the next channel on which somebody sends.

In the Docking MFD, the button `NAV` chooses the receiver. If this one hears the beam of a port, the
display shows everything about this port. If it hears only a transponder, it knows the ship and
nothing about its ports, and shows only the distance of its center and the closing velocity. When
you are nearer than 100 meters, the button `VIS` finds the next free port by itself. This is what a
pilot sees through the window.

## Gates in the sky

The head-up display has a third mode for the same task. Press `H` until it says `DOCK`. Behind this
word it names the signal that leads the way, as the Docking MFD does.

![The docking mode of the head-up display. The gates lead to the port, 50 meters apart. A square marks the station, and the circle with the cross marks the direction in which the ship flies relative to it.](../images/ch14-gates.svg)

In front of the port stand ten gates, each 14 meters wide and 10 meters high. A second line under
the upper edge says which side is up. If you fly through all of them, you arrive at the port. After
Chapter 9 this is a small piece of code, because a gate is only four points in the frame of the
port:

```rust
{{#include ../../../crates/orbiter-core/src/hud.rs:gates}}
```

And this is how it looks from a real cockpit:

![The scenario of this chapter in the simulator. The gates lead from the left to the first port of the station. The display on the left shows the same errors as numbers and marks, and the one on the right shows the receivers.](../images/screens/ch14-approach.png)

## When a port takes hold

How does the simulator notice that two ports have met? The first idea is to compare their places
after every step. If they are nearer than half a meter, the ships are docked.

This would work, but the ships would jump by half a meter each time. The original waits a little
longer. When the ports are within half a meter and still come closer, it remembers this. When it
looks again, and they are still within half a meter but now move apart, the best moment has just
passed, and it docks them.

But what happens when the clock runs fast? With fifty pictures per second and a hundredfold speed
there are two seconds between two looks. A ship with one meter per second is one meter before the
port at the first look, and one meter behind it at the second one. It has flown through the port,
and nobody has seen it.

The same problem appears in every game with fast bullets. The answer is not to look at places, but
at the way between them. During a short step the ship flies along a straight line, so we can compute
when it was nearest. If the way to the other port is $\mathbf{w}$ now and the velocity is
$\mathbf{v}$, then a moment $t$ ago the way was $\mathbf{w} + \mathbf{v}t$. Its length is smallest
where it is at a right angle to $\mathbf{v}$:

$$
(\mathbf{w} + \mathbf{v}\,t) \cdot \mathbf{v} = 0, \qquad t = -\frac{\mathbf{w} \cdot \mathbf{v}}{v^2}.
$$

If this moment was within the last step, the ports have just passed each other, and we know how near
they were:

```rust
{{#include ../../../crates/orbiter-core/src/docking.rs:capture}}
```

A program lets a thousand ships fly straight through a port and counts how many of them are caught,
by the rule of the original and by this one:

```text
{{#include ../../code/output/ch14_docking.txt:21:27}}
```

At an ordinary speed of the clock both rules agree. At long steps the original loses ships, and then
all of them.

> [!NOTE]
> **Different from the original.** Our ports catch a ship at every time warp. And we look at all
> free ports in every step. The original looks at one other ship in each step, so in a world with
> fifty ships its turn comes once in fifty steps.

### Good pilots only

Look at the fourth line of the table. A ship that flies through the port with five meters per
second, which is 18 kilometers per hour, is docked. In the simulator, a moment later, it hangs there
straight and still. The original does not ask for the speed, and it does not ask for the angle
either. You could dock sideways.

This is friendly to beginners, so we keep it. But a real port is not so patient. For the docking
system of the Space Station there is a public standard, so that ships from different countries fit.
It says what a port must be able to catch. We have taken its limits as a second set of rules:

```rust
{{#include ../../../crates/orbiter-core/src/docking.rs:gentle}}
```

Ten centimeters to the side, ten centimeters per second, four degrees. Start the simulator with
`--strict-docking`, and it accepts nothing else. That is the last column of the table.

## In Orbiter

`MfdDocking.cpp` has the display, `Nav.cpp` the radios, and `Vessel::PostUpdate` the search for
ports. A port is a `PortSpec` with a pointer to the ship that is docked there, called `mate`, and
the number of the port on its side. Both ships have such an entry, and the functions `Dock` and
`Undock` must always change both.

If a pilot opens the port with `Ctrl` and `D`, the ships push each other away, together with 20
centimeters per second. Each ship gets a part of it, the lighter one more, so that the common center
does not change its motion. For one second after this the port does not catch anything. Without this
pause it would catch the same ship again at once.

## In Rust

A pair of pointers that must agree is an invitation for mistakes. What if one ship disappears from
the world? In our program, being docked is a component of the port, and both ports have one. An
observer keeps them together:

```rust
{{#include ../../../crates/orbiter-sim/src/docking.rs:docked}}
```

If the component leaves one port, for whatever reason, the observer takes it from the other one. It
does not matter whether a pilot has pressed a key, or whether the ship with this port was removed
from the world with all its parts. There is one place in the program that knows the rule, and it
cannot be forgotten. What `regroup` does is the subject of the next chapter.

Display and head-up display have to answer the same question: to which port do I lead? So there is
one type for the answer, and both use it:

```rust
{{#include ../../../crates/orbiter-sim/src/docking.rs:guide}}
```

A `Sender` is a port with a beam, the transponder of a ship, or a station on the ground, which is of
no use here. `Guide` is an enum, and each kind has the data that it needs: a receiver has a number,
a choice has a ship or a port, and a look out of the window needs nothing. The original has an
integer for the kind, and beside it variables for all kinds, of which most are not valid at any
time. When you press the button `HUD`, the program copies one small value from one instrument to the
other. And two functions, `read` and `write`, are enough for the scenarios of both.

> [!NOTE]
> **Different from the original.** The button `TGT` of the original asks for the name of a ship and
> the number of a port. Here it shows a list of ships, and takes the free port that is nearest at
> this moment. The original also throws dice when a signal is close to the limit of its range. We do
> not, because a flight must have the same result each time.

## At work

The scenario `near-the-station.scn` puts a Delta-glider 250 meters before the station. It is 14
meters beside the path and 9 below it, looks 8 degrees to the side and 5 down, and one wing hangs
down by 12 degrees. The program `ch14_docking` flies it to the port. First it asks what the
receivers hear:

```text
{{#include ../../code/output/ch14_docking.txt:1:4}}
```

The first channel is that of port 1, and the second is that of the station itself.

The pilot of this flight is a small function that looks at the six errors ten times per second, as
you would. For every error it decides how fast this error should shrink, and fires a thruster if it
does not:

```rust
{{#include ../../code/pilots.rs:pilot}}
```

It has the same problem as you: the small thrusters turn the ship or move it, but not both at once.
So it follows the recipe. As long as the attitude is wrong by more than about one degree, it turns.
Then it moves, and it goes forward only inside of the corridor.

```text
{{#include ../../code/output/ch14_docking.txt:6:17}}
```

The first line does not say 14, 9, 8 and 5, because the errors are measured in the axes of the own
port, and these are rolled by 12 degrees. After a minute the errors of the attitude are small, and
the ship flies to the path from the side. After four minutes it is within 25 centimeters of it,
although it is still 30 meters away. Then it creeps along the path. You can see the hundredth of the
distance per second in the column `ahead`, and the five centimeters per second at the end.

In the three columns for the attitude you see a ship that is never quite right. When the angle has
grown to one degree, the program corrects it, and then it grows again. Real ships do this, too. It
is called a *deadband*, and it saves fuel.

The program flies with the strict rules, and the port has accepted it. The whole approach took less
than nine minutes and two and a half kilograms of fuel, for a ship of nearly 17 tons.

Now it is your turn:

```sh
cargo run --release -- --scenario volume-2/code/scenarios/near-the-station.scn
```

The key `/` on the number pad switches the small thrusters between turning and moving, and the panel
on the right side of the window says what they do. Do not hurry. If you lose the overview, brake
until `CVEL` is zero, and start again from the top of the recipe.

## How we know

**The fit.** The oracle docks ships with all kinds of ports in the code of the original, and a test
compares place and attitude of the other ship. Another test goes the opposite way. It puts a ship
where `mated` says, on a ship that flies and turns, and computes the approach. All errors must be
zero, the velocities as well:

```rust
{{#include ../../../crates/orbiter-core/src/docking.rs:test_golden}}
```

**The signs.** With six numbers there are six chances to confuse left and right, and no golden
vector helps, because the pilot has to like the result. So a test puts a ship before a port with one
error after the other, and says in words what the pilot should do:

```rust
{{#include ../../../crates/orbiter-core/src/docking.rs:test_errors}}
```

When this test was written, two of its lines were wrong and the code was right. It is easy to say
"the nose is too high, so the number is positive". But the number says where to go, not where you
are.

**The catch.** The same ship flies to a port with steps of 20 milliseconds, one second and 30
seconds. It must be docked each time, and be at the same place afterward.

**The flight.** The program above uses everything together: the radio, the guide, the errors, the
thrusters and the strict rules. If one sign were wrong, it would fly away from the station.

## What it leaves out

- Whoever misses the port flies through the station. The original knows no collisions between ships,
  and in this volume neither do we. Volume 3, Chapter 11 changes that.
- Real ports are springs and dampers. They catch, swing, pull the ships together and close a dozen
  hooks, which takes minutes. Here all this is one moment.
- The exhaust of the thrusters pushes the station. Real ships brake with thrusters that point to the
  side in the last meters, to protect the solar panels.
- Ports that can be closed. The port of the Delta-glider is under its nose cone. The display of the
  original warns the pilot of a closed cone, but neither program asks for it when the ports meet.

## Summary

- A port is a frame: a place, the direction out of the ship, and up. Two docked ports have the same
  place, look at each other, and agree about up.
- Six errors stand between a ship and a port: two for the place beside the path, one for the
  distance, and three for the attitude. They are measured in the axes of the own port.
- Turn first, then move. Fly with a hundredth of the distance per second.
- A logarithmic scale shows a kilometer and ten centimeters in one picture.
- The strength of a radio signal falls with the square of the distance.
- To notice a meeting, do not compare places after each step. Compute the nearest point of the way.

## Exercises

1. Two Delta-gliders dock nose to nose. Where is the center of the other one, and where is its right
   wing? Think first, then ask `mated`. *Hint: the up directions are parallel.*
2. How long does an approach take that follows the rule of thumb, from 250 meters and from one
   kilometer? Why did the program need longer? *Hint: if the speed is a hundredth of the distance,
   the distance shrinks like $e^{-t/100}$.*
3. A pilot forgets the recipe. The nose points three degrees to the side, the pilot moves the ship
   until the cross is in the middle, and then turns until the X is in the middle, too. Where is the
   cross now? *Hint: only the place of the port matters, and it is ten meters before the center.*
4. A station sends its name and the beam of a port on the same channel. What does the display show,
   and at which distance does this change? *Hint: a receiver hears the strongest signal.*
5. The rule of the original works if it sees the ship once in the last half meter before the port
   and once in the first half meter behind it. Up to which speed does this always work, and from
   which speed on never, with 50 pictures per second and a time warp of 1, 10, 100 and 1000? *Hint:
   compare the way in one step with half a meter and with a whole one.*
