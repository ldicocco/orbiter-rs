# Attachments and Payloads

In April 1984 the crew of the Challenger wanted to repair a satellite in orbit. Solar Max was
turning slowly, and it had a pin on its side, but no port. George Nelson flew to it with a jet pack
on his back and a clamp in front of him, and bumped into the pin. The clamp did not close. He tried
again, twice, and each time he bounced off, and the satellite began to wobble about all three axes.

Two days later they came back. This time the shuttle flew close to the satellite, and Terry Hart
took it with the robot arm at the first attempt. He put it into the payload bay like a box on a
shelf. A few days before, he had lifted another satellite out of the same bay, nine meters long, and
let it go so gently that it stayed upright without any thrusters.

None of this is docking. Something that hangs on an arm does not fly. It has no say in where it
goes, and it goes wherever the arm goes. The original has a second, simpler kind of connection for
this: a ship that carries, and one that is carried.

**In this chapter you will learn:**

- how an attachment differs from a docking port
- how to compute where the load is, also at the end of a moving arm
- why the load is moved last
- what a satellite gets along when it is let go, and why one stops the turn first
- why something that is pushed away gently may come back after one revolution
- how to find the angles of two joints for a place that the hand shall reach

## A place to hold on

![A satellite on an attachment point. The parent's point and two directions determine its place and attitude.](../images/ch16-frames.svg)

An attachment point is described like a docking port: a place $\mathbf{a}$, a direction $\mathbf{d}$
away from the ship, and a direction $\mathbf{u}$ that says which side is up. We call the point of
the ship that carries a **hold**, and that of the load a **hook**. When both meet, the places are
the same, the directions $\mathbf{u}$ are the same, and the directions $\mathbf{d}$ look at each
other. This is exactly the calculation of Chapter 14, and so the port uses it again:

```rust
{{#include ../../../crates/orbiter-core/src/attachment.rs:grip}}
```

With $R$ as the matrix that turns the axes of the load into those of the ship, the place of the
load is

$$
\mathbf{r} = \mathbf{a}_\text{hold} - R\,\mathbf{a}_\text{hook}.
$$

There is one new thing. A hold can be *loose*. Then it does not turn the load, and $R$ is the
attitude in which the load was caught. This is what a robot arm needs: a hand takes a satellite as
it is, and does not twist it around.

The function does not return $R$ and $\mathbf{r}$, but the axes of the load in those of the
*hold*. We call this the **grip**. It never changes as long as the load hangs there, and that will
be useful in a moment.

## What is different from docking

| | Docked | Attached |
|---|---|---|
| connection | two equal partners | one carries, the other is carried |
| motion | one body, all forces count | the load follows, its forces are ignored |
| mass and inertia | added | not added |
| begins | when the ports meet | when a program says so |
| ends with | a push for both | a push for the load |

The third line surprises most people, and we come back to it. The fourth line explains what the
names of the points are for. Nothing happens by itself when two attachment points meet. A program
looks around whether there is a point with the right mark, and near enough. In the original, the
payload bay of Atlantis takes what is marked with `XS`, its arm takes `GS`, and the freighter
Shuttle-A takes `SH`.

A point can be described in the file of a ship. The capsule *Carina* of the original has two hooks,
one below and one above:

```text
BEGIN_ATTACHMENT
P 0 0 0  0 -1 0  0 0 1  XS
P 0 0.9 0.1  0  1 0  0 0 1  GS
END_ATTACHMENT
```

The letter `P` stands for *parent*: here the capsule hangs on something. A `C`, for *child*, is
a hold. Then come the three vectors and the mark.

## In Orbiter

Each `Vessel` has two lists of `AttachmentSpec`, one for each kind of point. `AttachChild` connects
two of them. `InitAttachmentToParent` computes the matrix `attach_rrot` and the vector `attach_rpos`
of the load, and in the update of every step, the function `UpdatePassive` gives it the position,
the attitude and the spin that follow from those of the parent. Loads can have loads. So the
function calls itself for everything that hangs on this load.

If the module of a ship moves a hold, it calls `SetAttachmentParams` with three new vectors. This
function finds out how the hold has turned, and turns `attach_rrot` in the same way. As this happens
again and again while an arm moves, the errors of rounding add up, and the function has to make the
matrix straight again each time.

The scenario of a load has a line such as

```text
ATTACHED 0:0,STS-41-C
```

with the number of the own point, the number of the point on the other ship, and the name of this
ship. The load needs no place of its own.

## The load is moved last

In the port, the points of a ship are entities, like its tanks and its ports. So a load does not
point to the ship that carries it, but to the hold:

```rust
{{#include ../../../crates/orbiter-sim/src/attachments.rs:attached}}
```

This is a relationship as in Chapter 15, with one difference. The other side, `Load`, has not a list
but a single `Entity`. If a second load came to the same hold, Bevy would take the first one off. A
hold cannot carry two things, and now the types say so. Our function `attach` does not let it come
so far: it refuses a hold that is taken.

And here is what happens in each step:

```rust
{{#include ../../../crates/orbiter-sim/src/attachments.rs:carry}}
```

Look at the order. In Volume 1 we were strict: every system reads the old state and writes the new
one, and nobody sees the new state of anybody else before all are done. The load is an exception. It
cannot find out by itself where it will be. It must wait until its carrier has moved, and so
`follow` runs after everything else, when the new states are public. If it ran before, each load
would be one step behind its ship. At 7.7 kilometers per second, and 60 steps per second, that is
128 meters.

`with_loads` begins at a ship that nobody carries and collects everything that hangs on it, and what
hangs on that. It is the same search as in `regroup`, only simpler: here nobody can be found twice.

In the last line of the loop three frames are multiplied: the ship, the hold in the axes of the
ship, the load in the axes of the hold. The third is the grip, and it never changes. Only the second
can change, if the hold sits on an arm. There is no matrix that is turned again and again, and so
there is nothing to make straight.

> [!NOTE]
> **Different from the original.** A load on a turning ship swings around, so its velocity is not
> that of the ship. The original gives it the velocity of the ship all the same, until it is let go.
> Here it has its true velocity all the time.

## The load weighs nothing

The program `ch16_payload` puts the capsule on the back of a ShuttlePB. Then it burns the main
engines for a second:

```text
{{#include ../../code/output/ch16_payload.txt:1:9}}
```

At first the capsule is five meters above the center of the ship. The hook is then almost two meters
from the hold, so it is not in reach. `attach` takes it nevertheless, because it does not ask for
the distance, and the capsule jumps to its place.

The capsule has four times the mass of the ship, and the ship does not notice it. This is not a
mistake in the port. The original does not make the parent heavier. The *module* of the ship has to
do it: when the arm of Atlantis takes a satellite, its program adds the mass of the satellite to the
empty mass of the shuttle, and subtracts it when the satellite leaves. In the example this looks as
follows:

```rust
{{#include ../../code/examples/ch16_payload.rs:weight}}
```

Should we do better? We could treat the pair as a composite. Then the mass would be right, and the
center, and the inertia. But the ships of the original that carry loads already add the masses
themselves. When we port them in Volume 4, every load would count twice. So we keep this as it is:
whoever writes a ship that carries something has to think of its weight.

It is still only half of the truth. The center of mass does not move, and the ship is as easy to
turn as before. An exercise shows what a real ShuttlePB would do with five tons on its back.

## Letting go

![A satellite is released from a ship that turns. From outside it flies along a straight line, and from the ship it seems to curve away.](../images/ch16-release.svg)

At the moment of release the load is on its own. If the ship stands on the ground, there is no push,
and the load stays where it was. In flight, it gets a new velocity. This is the velocity of its
place on the ship, plus a push along the direction of the hold. If the ship has the velocity
$\mathbf{v}$ and the spin $\mathbf{w}$, this is, with the signs of Orbiter's left-handed axes,

$$
\mathbf{v}_\text{load} = \mathbf{v} + R_\text{ship}\left(\mathbf{r}\times\mathbf{w} + v_\text{push}\,\mathbf{d}\right).
$$

```rust
{{#include ../../../crates/orbiter-sim/src/attachments.rs:release}}
```

The spin is easy to forget. The capsule is about three meters above the center of the ship. If the
ship pitches by one degree per second, the capsule swings with

$$
3.1\ \text{m} \cdot 0.0175\ \text{rad/s} = 0.054\ \text{m/s}.
$$

That does not sound like much. But Atlantis pushes a satellite out of its bay with only 0.1 m/s. Is
the swing important, then? Let the program find out. It turns the back of the ship to five
directions, lets the capsule go with 0.1 m/s, and waits for one revolution, about 93 minutes. Then
it does the same with a ship that pitches:

```text
{{#include ../../code/output/ch16_payload.txt:11:18}}
```

All numbers are in meters, as seen from the ship. First read the left half. From Chapter 13 we know
what to expect. Whoever is pushed forward is far *behind* after one revolution, here 1.7 kilometers.
For each revolution it is the same distance again, so this capsule will not come back for a long
time.

But "up" is different. This is the direction that looks natural, away from the Earth and from the
ship. The capsule leaves, flies around a small ellipse, is almost 400 meters away at the most, and
after 93 minutes it is back, only 59 meters away. With a little less luck it would hit the ship.
"Down" and "aside" are no better. In all three cases the push does not change the time for one
revolution, and so the capsule returns to where it was let go. A shuttle that releases a satellite
like this has to leave itself.

Where do the 59 meters come from? The capsule was not in the center of the ship, but three meters
higher, with the same velocity. There it needs a little more time for one revolution, and this is
worth $6\pi \cdot 3.1$ meters.

Now read the right half. The ship pitches with one degree per second, and nothing in the table is as
planned. The capsule that should have come back is almost one kilometer away. This may even be
better, but nobody has chosen it. The swing of five centimeters per second goes along the orbit, and
along the orbit every centimeter per second makes 167 meters in one revolution. So one stops the
turn first.

## A hand at the end of an arm

In Chapter 6 we have built animations: parts that turn around a hinge, and parts that hang on other
parts. A robot arm is nothing else. The arm of Atlantis has six joints, two in the shoulder, one in
the elbow and three in the wrist. All of them are turns that hang on each other.

What is missing is the hand. A hold can say on which part of the animations it sits, and then it
moves with this part:

```rust
{{#include ../../../crates/orbiter-core/src/attachment.rs:arm}}
```

That is all. `point_now` in the listing above calls `moved` with the present state of the arm, and
the load follows, because its grip is measured from the hold.

A program that wants to take something has the opposite question. It knows where the hand shall be.
How far must the joints turn? For six joints this is a chapter in books about robots. For two joints
it is a triangle:

![A robot arm with two joints. The two parts of the arm and the way from the shoulder to the hand make a triangle with two equal sides.](../images/ch16-arm.svg)

Both parts of the arm have the length $L$, and the way from the shoulder to the hand has the
length $s$. The triangle has two equal sides. Its height divides it into two right triangles with
the hypotenuse $L$ and the side $s/2$, so the angles at the shoulder and at the hand are both

$$
\beta = \arccos\frac{s}{2L}.
$$

If the direction to the hand is $\alpha$ above the direction in which the arm rests, the shoulder
has to turn by $\alpha - \beta$. The outer angle at the elbow is the sum of the two inner angles
that are not beside it, $2\beta$:

```rust
{{#include ../../code/examples/ch16_payload.rs:joints}}
```

There would be a second solution, with the elbow on the other side. The program takes the one that
keeps the elbow away from the ship.

## At work

The program gives a ShuttlePB such an arm, with two parts of three meters, and lets the capsule go
from the back of the ship into the hand:

```rust
{{#include ../../code/examples/ch16_payload.rs:grab}}
```

The function `hook_near` does what the program of Atlantis does when the crew closes the hand. It
looks for a hook with the right mark, not more than half a meter away from the hand. The original
takes the first one that it finds, and we take the nearest:

```rust
{{#include ../../../crates/orbiter-sim/src/attachments.rs:reach}}
```

If there is one, `attach` takes the capsule off the back and hangs it on the hand. This is the
output, with the angles of shoulder and elbow and the place of the capsule in the axes of the ship:

```text
{{#include ../../code/output/ch16_payload.txt:20:26}}
```

The arm lifts the capsule over the ship and holds it seven and a half meters in front of the center.
The capsule turns with the hand. When it is let go, without a push, it stays there. After a minute
it has moved by three or four centimeters, because its orbit is not quite that of the ship.

You can also see a load in the simulator. A ship with a hold needs only a small file, because
everything else is as in a ShuttlePB:

```text
{{#include ../../code/Config/Vessels/Lorry.cfg}}
```

Copy it from `volume-2/code/Config/Vessels` into the folder `Config/Vessels` of your Orbiter, as in
Chapter 7. Then start this flight:

```sh
cargo run --release -- --scenario volume-2/code/scenarios/lorry.scn
```

![A ShuttlePB with a capsule on its back, in the simulator. The scenario has no place for the capsule, only the line ATTACHED.](../images/screens/ch16-lorry.png)

Turn the ship, and the capsule turns with it. You cannot let it go yet. In the original, there is no
key for that which works in every ship, since each module has its own. The ships that use
attachments, Atlantis and the Shuttle-A, come in Volume 4.

Nineteen flights of the original begin with a load. As long as the port does not know the holds of
these two ships, their loads fly at the same place as the ship that should carry them. The line
`ATTACHED` stays in the file when you save.

## How we know

**The numbers of the original.** The oracle contains the four functions of the original:
`InitAttachmentToParent`, `SetAttachmentParams`, `UpdatePassive` and `DetachFromParent`. In forty
cases a ship with a random attitude and a random spin takes a load, moves its hold to another place,
and lets go, half of them with a loose hold. The place, the axes and the velocity must be the same:

```rust
{{#include ../../../crates/orbiter-core/src/attachment.rs:test_golden}}
```

**Following.** A ship turns, burns its engine, and carries a load that burns its own engine, too. In
200 steps the load must not move on the ship by more than a micrometer:

```rust
{{#include ../../../crates/orbiter-sim/src/attachments.rs:test_follow}}
```

**The arm.** A box points somewhere, a hand takes it, and the arm goes up. The box must have turned
with the hand, from the attitude that it had, and not from any other.

**The table.** The equations of Clohessy and Wiltshire give 1664 meters for the push forward and 58
meters for the pushes up and down. The simulation says 1679, and 59 and 58. Most of the difference
is the place of the hold. It is 0.8 meters behind the center of the ship. When the ship points its
nose down to push the capsule forward, the capsule begins 0.8 meters higher, and Chapter 13 has
shown what height does in one revolution.

**All flights.** The test from Volume 1 that loads, saves and loads every scenario of the original
still passes, with the nineteen flights that have a load.

## What it leaves out

- The ship does not feel its load: neither the center of mass, nor the inertia, nor the push at the
  release. If it lets something go that is as heavy as itself, it should fly backward.
- An arm that moves gives its load no velocity. If the arm of a real ship swings and opens its hand,
  it throws.
- The arm has no motors that could be too weak, and it does not bend.
- `attach` can bring a load from anywhere, in no time. Whether the load is near is the question of
  the program that calls it.
- A docked ship cannot be carried. It has to undock first. Two ships cannot carry each other,
  either. The original does not check this.

## Summary

- A load hangs with its hook on a hold. Its place follows from the two points and their directions,
  as with two docking ports.
- The grip, the axes of the load in those of the hold, never changes. If the hold sits on an arm,
  the load moves with it.
- The load is moved after everything else, because it has to see the new state of its carrier.
- The simulator does not add the mass of a load to that of the ship. The program of the ship has to
  do it.
- When it is let go, a load has the velocity of its place, and this includes the swing of a turning
  ship.
- A push up, down or to the side brings a load back after one revolution. A push along the orbit
  does not.
- Two joints and a place for the hand make a triangle, and the angles follow from it.

## Exercises

1. A ship pitches with two degrees per second and lets a load go without a push. The center of the
   load is four meters away from that of the ship. How fast does it leave? Where is it after one
   revolution at an altitude of 400 kilometers, if the swing went along the orbit? *Hint: 6π times
   the velocity, divided by the angular velocity of the orbit.*
2. Where is the true center of mass of a ShuttlePB of 1250 kilograms with the capsule of 5000
   kilograms on its back? The main engines push with 30 kN through the center of the empty ship.
   Which torque would they produce, and what would the ship do? *Hint: Chapter 15.*
3. The function `joints` in this chapter returns something strange if the place is too far away.
   What? Change it so that the caller has to think about this case. Then find the angles for a hand
   that is straight above the shoulder, and for one half a meter in front of it. Can the arm of the
   example reach both places? *Hint: the arc cosine of a number above 1.*
4. `release` pushes only the load. Change it so that ship and load get their shares, as in `undock`.
   How fast do the ShuttlePB and the capsule become if they part with 0.1 m/s? *Hint: the momentum
   of both together stays zero.*
5. Add a second hold to `Lorry.cfg`, below the ship, and hang a second capsule on it. Which line
   does the scenario need for it? Where does the top of this capsule look? *Hint: a hook looks
   against the direction of its hold.*
