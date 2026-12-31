# Looking Around

Where is the camera? In a game the answer is easy: behind the hero. In a solar system it is a real
question. You look at a space station, and the station flies around the Earth in an hour and a half,
while the Earth turns below it and both of them go around the Sun. Does your camera fly along? Does
it turn along? What stands still in the picture, the station, the ground or the stars?

Orbiter has an answer for each of these wishes, and all of them are the same few lines of code. This
chapter builds the camera. At its end you can walk around in the solar system with a mouse, a
trackpad or a keyboard, and travel from the Earth to Jupiter in three seconds without getting dizzy.

**In this chapter you will learn:**

- how two angles and a distance describe the place of a camera
- why the modes of a camera are nothing but frames of reference
- what happens when a camera flies over a pole
- why zooming in is not the same as going closer
- how to fly from one planet to another so that eyes can follow
- how to separate what a pilot wants from the keys and hands that say it

## Two angles and a distance

A camera that looks at something from outside needs three numbers. Two of them are angles, like
longitude and latitude. The third is the distance.

![An external camera has two angles and a distance around its target.](../images/ch22-camera.svg)

We follow the original and store the direction in which the camera *looks*, not the one in which it *stands*.
Let $\mathbf{d}$ be this direction with the length 1, let $\mathbf{p}$ be the center of the target
and $R$ its radius. A camera at the distance of $D$ radii is at

$$
\mathbf{c} = \mathbf{p} - D R\, \mathbf{d}
$$

It goes backward from the target, against its own line of sight. So the target is always exactly in
the middle of the picture, and nobody has to aim. The distance is counted in radii, because then the
number 4 is a good view of everything: of a planet, a moon or a ship.

The two angles are the azimuth, around the vertical, and the elevation, above the horizontal plane:

```rust
{{#include ../../../crates/orbiter-core/src/camera.rs:heading}}
```

`turn` is the left-handed rotation of Chapter 2. The camera first raises its head and then turns
around the vertical. The product is read from right to left, as always. The result is not only a
direction but three axes, because a camera also has an upper side. The function `toward` goes the
other way, from a direction to the two angles.

### Over the pole

What happens at an elevation of 90 degrees? The camera looks straight up from below its target.
There the azimuth has lost its meaning as a direction. It only rotates the picture. This is the
famous **gimbal lock**, and many programs forbid the last degree to avoid it.

We can simply go on. An elevation of 100 degrees means that the camera has flown over the pole and
now hangs upside down. The picture stays smooth, because nothing in the formula breaks at 90
degrees. The problem comes only with the way *back* from a direction to angles. `toward` always
finds the answer that is upright. For the same direction there is a second one, turned by half a
turn around the vertical and upside down, and `upside_down` knows it. We need to choose. We will
come back to this in a moment.

## Tied to what?

The two angles need a frame in which they are measured, and this choice decides everything. If the
frame turns, the camera turns with it. The original has five frames to choose from:

```rust
{{#include ../../../crates/orbiter-core/src/camera.rs:modes}}
```

| Mode | What stands still | Good for |
|---|---|---|
| Target relative | the target | looking at a ship, or at one country |
| Absolute direction | the stars behind the target | watching how a ship turns |
| Global frame | the stars, and the ecliptic is horizontal | planets and moons |
| Target to | the second body, behind the target | seeing where a ship is going |
| Target from | the second body, behind you | seeing what somebody there would see |

The key `F2` goes through the first three. The two others need the name of a second body, so they
belong to a dialog, which comes in Volume 4, Chapter 7. Until then a scenario can ask for them, and
`--from` on the command line.

The example program puts one camera next to the Earth, waits six hours, and asks each mode where the
camera is now:

```rust
{{#include ../../code/examples/ch22_camera.rs:modes}}
```

```text
{{#include ../../code/output/ch22_camera.txt:1:10}}
```

The first two columns are the longitude and latitude in the sky, and the next two the place on the
ground over which the camera hangs. Compare the lines:

- **Tied to the target**, the camera is still over 90 degrees west. The Earth has made a quarter of
  a turn, and the camera went with it. You see the same oceans in front of other stars.
- **Absolute direction and global frame** have kept the direction among the stars. The Earth has
  turned below them, and the camera is over 180 degrees now.
- The last column shows the difference between these two. It says how far the axis of the Earth
  leans in the picture. The absolute direction keeps the axis of its target upright. The global
  frame keeps the ecliptic horizontal, and the axis of the Earth is inclined, as everybody knows it
  from a globe on a desk.
- **Target to the Moon** has the camera on the side that is opposite to the Moon. **From the Moon**,
  it is on the near side. The two directions differ by half a turn.

### The code

All five modes end in one formula. Some of them only have to find their direction first:

```rust
{{#include ../../../crates/orbiter-core/src/camera.rs:following}}
```

In the two modes that are tied to a frame, the angles stay and the frame moves. In the three others
the *direction* is known, and the program computes the angles that belong to it in the frame of the
target. This is where the choice between upright and upside down comes back.

Imagine a ship that turns head over heels while the camera keeps its absolute direction. Twice per
turn, the vertical axis of the ship passes the line of sight. If the camera always took the upright
answer, the picture would flip by 180 degrees at this moment. So the camera remembers what was up in
the last picture, and takes the answer that is closer to it.

> [!NOTE]
> The original solves this in another way: it looks for a sudden jump of the azimuth. That works as
> long as the target turns only a little between two frames. When you jump forward by six hours, the
> Earth turns by a right angle at once, and this looks like such a jump. With our first version,
> which had the rule of the original, the camera in the table above hung upside down.

Changing the mode must not move the camera. So `set_mode` first asks for the direction in which the
camera looks, and then computes the angles that have the same direction in the new frame. You press
`F2`, and nothing happens. Only then, slowly, does something else begin to move.

## Standing on the ground

There is a sixth way to look: from a place on a planet, like a spectator at a launch. A longitude, a
latitude and a height give the place. The frame is the horizon of Chapter 2, so up is up, and the
angles are a direction over the ground.

```rust
{{#include ../../../crates/orbiter-core/src/camera.rs:standing}}
```

`elevation` is the height of the ground at this place, and zero until Volume 3. Without a heading of
its own, the observer looks at the target and follows it. This is how one films a rocket. It also
makes an instrument out of the camera. Put it in front of the Brandenburg Gate, let it follow the
Moon, and ask how high it looks:

```text
{{#include ../../code/output/ch22_camera.txt:12:18}}
```

The direction is counted from north over east, as on a compass. The Moon stands in the south during
the night, goes to the west in the morning, and has set at noon. Exercise 2 asks for the minute, and
an observatory has the answer.

## Zoom is not a step forward

There are two ways to make something larger in a picture. You can go closer, or you can change the
lens. Photographers know that these are different things.

A camera has a **field of view**, the angle between the lower and the upper edge of its picture. A
thing with the size $s$ at the distance $d$ covers, in a picture with $h$ lines,

$$
\frac{s}{d}\, \frac{h}{2 \tan(\alpha/2)}
$$

pixels, where $\alpha$ is the field of view. The second factor is the same for everything in the
picture. A longer lens makes it larger, and *all* things grow by the same factor. Going closer
changes $d$. It makes near things grow quickly and far things hardly at all.

To see the difference we do both at the same time. We go away from the Earth and narrow the field of
view, so that the Earth stays equally large. Behind it is the Moon:

```text
{{#include ../../code/output/ch22_camera.txt:21:26}}
```

The Earth has 300 pixels in all four cases. The Moon has 4 in the first and 30 in the last. These
are the first and the last line of the table in the simulator:

![The Earth and the Moon with a field of view of 90 degrees, from three radii away. The Moon is a point in its ring.](../images/screens/ch22-wide.png)

![The same two bodies with a field of view of 10 degrees, from 34 radii away. The Earth is as large as before, and the Moon has become a globe.](../images/screens/ch22-tele.png)

Filmmakers love this effect, because the background seems to come closer while the actor stands
still. For us it is a tool. If you want to see the planets and moons in their true proportions, go
far away and use a long lens. If you want to feel how large something is, go close and use a wide
one.

The original allows fields of view from 10 to 90 degrees, and so do we. More than 90 would stretch
everything at the edges, and less than 10 would need a very steady hand.

## The way to another planet

A click on Jupiter, and the camera should go there. We could just put it there. But then you would
not know where you are, and where the Earth has gone. So the camera travels, and the original gives
it three seconds.

The simple way is to go from the first place $\mathbf{a}$ to the second place $\mathbf{b}$ with a
number that grows smoothly from 0 to 1:

$$
s(t) = t^2 (3 - 2t)
$$

This curve begins and ends slowly. The original uses it, for its positions in meters, and between
two ships it is perfect. But Jupiter is 700 million kilometers away. After a tenth of a second, the
camera would have gone two million of them, and the Earth would be a dot. A tenth of a second before
the end, Jupiter would jump into the picture in the same way.

The trouble is the same one as in many places of this book: a distance in space should be measured
by its *ratio*, not by its difference. What the eyes notice is how many times farther away a planet
is than a moment ago. So let us look at the ratio

$$
q = \frac{\text{distance from the old target}}{\text{distance from the new target}}
$$

It is very small at the start and very large at the end. We let the logarithm of $q$ change
smoothly, which means that $q$ is multiplied by about the same factor in every frame:

$$
q(t) = q_0 \left(\frac{q_1}{q_0}\right)^{s(t)}
$$

```rust
{{#include ../../../crates/orbiter-core/src/camera.rs:journey}}
```

From $q$ follows the place between the two ends, with one division. The result looks like a flight.
The Earth shrinks, for a moment there are only stars, and then Jupiter grows:

![The distance from the Earth and from Jupiter during the journey. Dashed: how a journey evenly in meters would end.](../images/ch22-journey.svg)

```text
{{#include ../../code/output/ch22_camera.txt:28:37}}
```

Half a second after the start, the Earth is only a little more than twice as far away as before.
Half a second before the end, Jupiter is already large. Between two things that are close to each
other, the formula gives the original's curve. One of our tests checks this.

The direction needs a smooth way, too. For this we have `slerp`, the shortest path between two
rotations from Chapter 2. It does not know azimuths and elevations, so it does not know poles
either.

## In Orbiter

The class `Camera` in `Camera.cpp` has almost 2,000 lines, and it does two jobs. One is the camera
in a cockpit, which looks around and leans to the window. This belongs to ships, and we take it up
in Volume 2. The other is the camera outside, and this is what you have just seen. Its names there
are `rdist` for our distance, `ephi` and `etheta` for the azimuth and the elevation, and `gdir` for
the direction among the stars.

The keys come from another file, `Keymap.cpp`. It has a list of all things that a key can do and the
key for each of them, and people can change this list. In `Orbiter.cpp` the program asks the list:
is the key for "rotate left" held?

## In Rust

### Two halves

The geometry of this chapter is in `orbiter-core`. It knows neither windows nor entities, and so a
few dozen lines of tests can go around the whole sky with it. The view adds what a program needs:
who the target is, and to what the camera is tied.

```rust
{{#include ../../../crates/orbiter-view/src/camera.rs:tie}}
```

An `enum` with data is exactly right here. A camera follows, or it stands. If it stands, there is a
planet and a place. If it follows, there is a tracker. (The third way is the seat of a pilot, in
Volume 2, who can also lean, in Volume 4.) The original has one class with the fields for all cases,
and a comment next to them says when they are valid.

A journey remembers where it began:

```rust
{{#include ../../../crates/orbiter-view/src/camera.rs:departure}}
```

Note that the start is an *entity* and a view relative to it, not a place in the solar system. The
Earth goes on moving during these three seconds. With a time warp of 100,000 it moves by nine
million kilometers. If the camera had left from a fixed point, the Earth would have been gone before
the camera had turned.

### Actions, not keys

No system of our program asks whether the arrow key is down. It asks whether the pilot wants to
rotate to the left. Between the two stands the **keymap**, a list of actions and their keys:

```rust
{{#include ../../../crates/orbiter-view/src/input.rs:chord}}
```

```rust
{{#include ../../../crates/orbiter-view/src/input.rs:holds}}
```

The comparisons in `fits` are easy to forget. `X` makes the field of view wider, and `Ctrl`+`X`
takes a full step of ten degrees. If `fits` asked only for the keys that it needs, and not also that
the others are free, the second one would do both.

Most keys of a camera come in pairs, and the code wants a number from them:

```rust
{{#include ../../../crates/orbiter-view/src/input.rs:balance}}
```

If you hold both keys, they cancel each other.

`KeyCode` is a *place* on the keyboard and not a letter. On a German keyboard, `Z` and `Y` have
changed places, but `KeyCode::KeyZ` is the key to the left of `X` on every keyboard. The original
does the same.

### Hands

A mouse, a wheel and a trackpad say different things, but they mean the same two: turn around, and
come closer. So one function translates all of them into a `Gesture`, and nobody behind it needs to
know what lies on your desk:

```rust
{{#include ../../../crates/orbiter-view/src/camera.rs:gesture}}
```

- Drag with the left or the right button, and you turn around the target. The original turns with
  the right button only, because in its cockpits the left one belongs to the switches. A Mac with a
  trackpad thanks us for the other choice.
- The wheel changes the distance. So do two fingers that slide on a trackpad, and two fingers that
  pinch.
- One click without moving goes to what is under the pointer.

The step of the wheel is a part of the distance and not a number of meters. From 100 radii it goes
far, from 1.01 it goes carefully, and it never goes below the ground. Near the ground of a planet,
the turns get slower as well. Otherwise you would race around the Earth in low orbit with every
touch.

### The same on every computer

Somebody holds an arrow key for a second. How far does the camera turn? It should not depend on the
computer. The rule for this is old: multiply the speed by the time since the last frame. The
original does so. But its camera also starts and stops gently, and for this it changes the speed by
a fiftieth *with every frame*. On a slow computer it takes longer to get moving. Ours counts the
time here, too:

```rust
{{#include ../../../crates/orbiter-view/src/camera.rs:pace}}
```

This is one of the most common mistakes in games, and it is hard to find, because the program feels
right to the person who wrote it. Exercise 5 measures it.

### A name for every point

When you see the whole solar system, there is nothing to see. Every planet is smaller than a pixel.
So the simulator draws a small ring and a name for everything that is too small, and the rings can
be clicked:

```rust
{{#include ../../../crates/orbiter-view/src/labels.rs:click}}
```

`hit` takes the *smallest* thing under the pointer. When Io is in front of Jupiter, you mean Io.
Everything is at least as large for the pointer as a fingertip needs it, even a ship that has no
size at all.

And there are three cases in which a body gets no name: it is behind the camera, it is hidden behind
another ball, or it is a moon so close to its planet in the picture that the names would lie on top
of each other. (A globe that fills the window needs no name either.) For the second case we already
have a function. `covered_by` from Chapter 21 says how much of a disk another one covers, and it
does not care that this time the disk is not the Sun.

## At work

Start the simulator with the files of the original:

```sh
cargo run --release -- --look-at Earth
```

| You want to | Hand | Key |
|---|---|---|
| turn around the target | drag | arrow keys, also with `Ctrl` |
| go closer or away | wheel, two fingers, pinch | `PgDn`, `PgUp` |
| zoom in or out | | `Z`, `X`, in steps with `Ctrl` |
| change the frame | | `F2` |
| go to another body | click it, or its name in the list | |

Try this: look at the Earth from four radii, press `T` until the time warp is 1,000, and then go
through the three modes with `F2`. In one of them the Earth stands still and the stars race. In the
two others it turns. Then let the camera hang over a pole.

All actions with their keys are in the User Manual, Appendix A.

## How we know

- **The original's matrix.** One test compares our three axes with the columns of the matrix in
  `Camera::SetRelPos`, for a direction without any symmetry.
- **The target is in the middle.** A property that must hold for every mode, every angle and every
  place is worth more than ten examples:

```rust
{{#include ../../../crates/orbiter-core/src/camera.rs:test_center}}
```

- **No somersaults.** A target turns head over heels twice, in 720 steps of one degree, and the
  picture never turns by more than a degree between two of them. Another test makes jumps of 90,
  120, 180 and 270 degrees.
- **The way to Saturn.** After a tenth of a journey to Saturn, the Moon, where it began, is still
  large in the picture, and a tenth before the end Saturn is.
- **The Moon over Berlin.** Its setting agrees with the U.S. Naval Observatory to a minute. For this
  the camera, the horizon, the turning Earth and the Moon all have to be right at the same time.

## What it leaves out

- **The cockpit.** The camera inside a ship, with its panels and its virtual cockpit, comes in
  Volume 2 together with the ships that have one.
- **A list of favorite views.** The original can store and recall them.
- **Mountains.** The observer stands on a ball. In Volume 3 the ground gets its height, and the
  camera has to stay above it.
- **Things in the way.** A journey goes in a straight line. If the Sun is between you and Jupiter,
  you fly through it.

## Summary

- An external camera is a direction and a distance in radii. It stands behind its line of sight, so
  the target is always in the middle.
- The modes differ only in the frame of their angles: the target, the stars, or the line to a second
  body.
- Two pairs of angles belong to every direction, one of them upside down. A camera that remembers
  what was up can fly over a pole.
- Going closer changes the proportions in a picture. Changing the field of view does not.
- Distances between planets want ratios. A smooth logarithm makes a smooth journey.
- Hands and keys are translated into wishes at one place. The rest of the program knows only the
  wishes.

## Exercises

1. The camera is tied to the Earth and goes around it once a day. At which distance could a
   satellite do the same without an engine? *Hint:* the speed of a circular orbit from Chapter 5,
   and a day of 86,164.1 seconds.
2. At which minute does the Moon set in Berlin on December 29, 2026? *Hint:* the table shows between
   which hours. For an almanac the Moon has set when its *upper edge* is gone, and the air lifts
   everything at the horizon by 34 minutes of arc.
3. In the table of the lenses, the Moon grows from 4 to 30 pixels. How large can it get, if you go
   farther and farther away? Which field of view would you need to come close to it? *Hint:* what
   happens to the distances of the Earth and the Moon from you?
4. A camera looks with the azimuth 10° and the elevation 80°. It could go on to (190°, 80°) or to
   (10°, 100°). Where does it look in both cases, and by which angle does it turn? *Hint:*
   `angle_between` of two quaternions.
5. Hold an arrow key for one second, with 30, 60 and 120 frames per second. How far does the camera
   turn with the original's rule, and how far with ours? *Hint:* the original adds a fiftieth of the
   full speed per frame, we add 1/0.8 of it per second. The full speed is half a radian per second.
