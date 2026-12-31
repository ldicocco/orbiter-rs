# Ships You Can See

Until now our ships are points with a name. They have a mass, tanks and thrusters, but if you fly up
to one, there is nothing. The original comes with more than sixty shapes for ships, stations and
buildings, and in a quarter of a century people have made thousands of others. All of them are text
files. You can open one, read `GEOM 56 52` and then 56 lines with numbers, and if you have patience
you can draw the ship on paper.

If we read this format, all of these ships can fly in Bevy. It is not difficult, but on the way
there are three traps: a triangle has a front and a back, a material from the 1990s means something
else than one of today, and a ship is not rigid.

**In this chapter you will learn:**

- how the `.msh` format works, with its habits and exceptions
- why a triangle can disappear when it changes to another program
- how to compute a normal that is missing
- how an old material becomes a modern one
- how a flap, a landing gear or a robot arm moves
- how to test a loader with every mesh of the original

## A shape in a text file

![The mesh of the ShuttlePB: seven groups and 160 triangles.](../images/ch06-mesh.svg)

A **mesh** is a surface made of triangles. The file of the ShuttlePB begins like this:

```text
MSHX1
GROUPS 7
MATERIAL 1
TEXTURE 0
GEOM 56 52
-1.3 -0.7 0 0 1 1
-1 1.3 -0.5 0 0 1
```

The mesh has seven **groups**. A group is a part with one material that can move by itself. After
some optional lines, `GEOM` says how many corners and triangles follow. Each corner has a line with
up to eight numbers: its place in meters, its **normal**, which is the direction away from the
surface, and its place on a picture, the **texture**. Each triangle has a line with the numbers of
three corners, counted from 0. After the last group come the materials and the names of the
textures.

The optional lines are these:

| Line | Meaning |
|---|---|
| `LABEL name` | a name for the group |
| `MATERIAL i`, `TEXTURE i` | an index that starts at 1; 0 is none; without the line, the one of the previous group |
| `NONORMAL` | the corners have no normals |
| `FLIP` | exchange corners 2 and 3 of every triangle |
| `FLAG` | bits for special uses |
| `TEXWRAP`, `ZBIAS`, `STATIC`, `DYNAMIC` | advice for the graphics card |

Whoever writes a reader for such a format learns its habits from the files, not from its
description. A corner may leave out its last numbers. If there are fewer than six, then there is no
normal, and the fourth and fifth number are the place on the picture. The index of a corner has 16
bits, so a group has at most 65,536 corners. And one file of the original does not say `GROUPS 1`
but `GROUPS1`. The original does not mind, because it only compares the first six letters. We
noticed it because our first reader did mind.

## Which side is the front?

A triangle has two sides, and only one of them is part of the outside of a ship. To save half of the
work, a graphics card draws only triangles that turn their front to the camera. The order of the
corners says which side that is. Here the two programs have different rules: Direct3D sees the front
when the corners go around clockwise, and Bevy sees it when they go around counterclockwise.

![The same triangle in both programs. Exchanging two corners makes its front the front again.](../images/ch06-winding.svg)

It is tempting to think that the mirror from Volume 1, Chapter 20 takes care of this. There we
change the sign of every $z$, and a mirror turns clockwise into counterclockwise. But look again. We
do not hold a mirror to the world. The original counts $z$ into the screen and Bevy counts it out of
the screen, so the same point gets another *number*. The ship stays where it is, and so does its
picture. A triangle that was clockwise on the screen of the original is clockwise on ours. Bevy
would show us the back of every ship from the inside.

So two corners of every triangle have to change their places:

```rust
{{#include ../../../crates/orbiter-view/src/models.rs:mesh}}
```

If you want to check such an argument, take one triangle and compute. The corners $(0,0,0)$,
$(0,1,0)$ and $(1,0,0)$ are clockwise for somebody who looks along $+z$, with $x$ to the right and
$y$ up. The cross product of the two edges is $(0,1,0) \times (1,0,0) = (0,0,-1)$, and it points
back to the viewer: in the original's axes, the cross product of a clockwise triangle points out of
its front. In Bevy, the direction to the viewer is $+z$, but the cross product of the three places,
computed from the new numbers, is still $(0,0,-1)$. It points away from the viewer. After the
exchange it has the other sign.

## Normals

The light on a surface depends on the direction in which it faces. For a flat triangle that is the
cross product of two edges. But a curved surface is only *made* of flat triangles, and it would look
like a cut diamond. So every corner gets its own normal, and the graphics card blends the three
normals across the triangle. The edges between the triangles disappear.

When a file has no normals, the reader computes them. The normal of a corner is the mean of the
normals of all triangles that meet there. But what is a fair mean? A corner of a cube belongs to
three sides, and one of the sides may have been cut into two triangles that both touch the corner.
If each triangle counted once, that side would count twice. The original gives each triangle a
weight, the *angle* that it has at this corner. The two halves of a right angle are 45 degrees each,
and together they count as much as the other sides.

```rust
{{#include ../../../crates/orbiter-core/src/mesh.rs:normals}}
```

For corners that shall stay sharp, the file has the same place twice, with two normals. This is why
a cube has 24 corners in a mesh, and not 8.

## Old materials

The original's materials are those of the graphics cards of its youth. A material has four colors.
The *diffuse* color is that of the surface in the light of a lamp. The *ambient* color answers to
light that comes from everywhere. The *specular* color is that of the bright spot in which we see
the lamp itself. The *emissive* color is light that the surface sends out on its own, as a window
does at night. A fifth number, the exponent $s$, says how sharp the bright spot is.

Modern renderers begin elsewhere. They think of a surface as millions of tiny mirrors that are
tilted in all directions, more or less. A **roughness** between 0 and 1 says how much. When the
light comes from a certain direction, we see the few mirrors whose tilt happens to send it into our
eye.

The old formula can be read in the same way. It makes the brightness of the spot proportional to
$\cos^s \theta$, where $\theta$ is the tilt that a mirror must have to send us the light. A high
exponent means that only small tilts count. The usual conversion between the two is

$$
\text{roughness} = \left(\frac{2}{s+2}\right)^{1/4}.
$$

![Bright spots of old materials with the exponents 10, 40 and 100 (solid) and of the modern ones that take their place (dashed).](../images/ch06-spot.svg)

The dashed curves are not the solid ones. The modern spot is sharper in the middle and has a long
tail, a faint haze around the bright point. Real surfaces have this tail, too. The two are as
similar as two formulas with one number each can be.

```rust
{{#include ../../../crates/orbiter-view/src/models.rs:paint}}
```

There are two decisions in this code. Of the materials in the original's files, more than a third
have a specular color but no exponent. Taken literally, the exponent 0 would make the whole surface
shine as brightly as the spot. We draw no spot for them. And the emissive color does not depend on
the exposure of the camera. A lit window has the same brightness in the picture by day and by night,
near Mercury and near Neptune. This is wrong as physics, and right as an old habit: the people who
made the meshes looked at the result, and that is how they wanted it.

## Moving parts

![The elevator of the ShuttlePB is an animation with a state between 0 and 1. In the middle the flaps are level.](../images/ch06-flaps.svg)

A flap goes up and down, a door opens, a wheel comes out. In Orbiter all of these are an **animation**.
It has one number, its *state*, between 0 and 1. A program that wants to move something changes this
number, and does not have to know what happens in the picture.

What does happen is written in a list of movements. Each of them says: while the state goes from
here to there, turn these groups about this axis by this angle. Instead of turning, a movement can
also shift its groups, or let them grow.

```rust
{{#include ../../../crates/orbiter-core/src/animation.rs:animation}}
```

The landing gear of the Delta-glider shows what this can do. It has one state and fourteen
movements. Here is when they happen, for the wheel at the nose and for one of the two main wheels:

![The landing gear of the Delta-glider, from "in" (0) to "out" (1). The doors beside the nose wheel open first and close again behind it.](../images/ch06-gear.svg)

The doors beside the wheels open while the state goes from 0 to 0.3, and close again between 0.7 and 1.
They have two movements with opposite angles. The nose wheel waits until its doors are open. Nobody
has to program this sequence: it is in the numbers.

```rust
{{#include ../../../crates/orbiter-core/src/ships/glider.rs:gear}}
```

Some parts hang on others, as a hand hangs on an arm. When the arm turns, the hinge of the hand
moves with it, and so does its axis. The rule is short. Let $H$ be the movement of the hand while
the arm rests, and $A$ the movement of the arm. Then the hand moves by

$$
A \, H,
$$

first its own movement, then that of the arm. It does not matter which of the two really happened
first. The hand is where it is because of the two angles, and not because of their history. If the
arm hangs on something else, that comes in front, and so on until the ship.

In code, a movement becomes an *affine transformation*, a turn (or a growth) together with a shift:

```rust
{{#include ../../../crates/orbiter-core/src/animation.rs:motion}}
```

`between` needs both ends, because a mesh is not always drawn in the state 0. The flaps of the
ShuttlePB are drawn level, which is the state 0.5, and the wheels of the Delta-glider are drawn
outside, which is 1.

The place of a part comes from the state alone, every time. We could also move the corners a little
in each step, from wherever the last step has left them. But then every step would add a rounding
error, and after many of them a flap would be out of shape.

## In Orbiter

The mesh reader is in `Mesh.cpp`, an `operator>>` of almost 200 lines that reads line by line into a
buffer of 256 characters. It ignores a line that it does not understand. A group with a mistake is
left out without a word, and the ship has a hole. Its counterpart, which writes a mesh, has a small
error: it writes the index of a texture without adding the 1 that the reader subtracts. Nobody sees
it, because the same function writes a `0` in place of the name of every picture.

The reader leaves out empty groups. That is dangerous, because the modules refer to groups by their
numbers. No mesh of the original has an empty group, so it does no harm there. We keep them.

Drawing is not the business of the simulator. Orbiter hands meshes, textures and animations to a *graphics
client*, a plugin that somebody else may write. We have the same border in another place, between
`orbiter-sim` and `orbiter-view`.

## In Rust

The model of a file is plain data:

```rust
{{#include ../../../crates/orbiter-core/src/mesh.rs:model}}
```

Everything is in `f64` and in the left-handed axes of the ship, as everywhere in `orbiter-core`.
This costs some memory for a moment, and keeps the rule of Volume 1, Chapter 20: there is one place
in which numbers are rounded and turned around, and that is `frame.rs`.

The reader goes from the top to the bottom. A small helper hands out lines and knows where it is, so
that every mistake has a line number:

```rust
{{#include ../../../crates/orbiter-core/src/mesh.rs:read}}
```

Reading a group is longer, but there is nothing new in it. The interesting part is the slice pattern
that decides what the numbers of a corner mean: `[x, y, z, picture @ ..] if has_normals`. It says in
one line what the paragraph below the table says in two sentences.

The simulation gets two components. `Shape` has the names of the meshes and the list of movements.
`AnimationStates` has a state and a speed for each animation, and a system of a few lines moves the
states until they arrive. A scenario can contain both numbers, such as `GEAR 1.0000 0.0000`.

```rust
{{#include ../../../crates/orbiter-sim/src/animations.rs:run}}
```

(With a `goal`, an animation stops on its way. The air brakes of Volume 3 do that.)

`orbiter-view` does the rest. A ship with the component `Shape` asks for its meshes by name, and a
task reads the files in the background. When they are there, the ship gets one child entity for
every group:

```rust
{{#include ../../../crates/orbiter-view/src/models.rs:dress}}
```

`Coat` is Bevy's material with a small addition for ships in air, which `airs.before` prepares
(Volume 3, Chapter 14).

A Delta-glider becomes 122 entities. That sounds like a lot, but ten Delta-gliders share the same
triangles and the same materials, because the workshop keeps every mesh only once. Bevy notices this
and draws equal things together.

The ship itself has a `Transform` with its place relative to the camera and its attitude. Its
children have only their place on the ship, and for almost all of them that never changes:

```rust
{{#include ../../../crates/orbiter-view/src/models.rs:pose}}
```

The filter `Moved` is worth a look. `Changed<AnimationStates>` finds the ships whose states somebody
has written to, and `Changed<Children>` those that have just got their parts. For all others the
system does nothing.

## A lamp for the ships

In Volume 1 we gave the planets a shader of their own, because each of them is lit from another
direction. A ship that we can see is always close to the camera, so for ships one lamp is enough. It
shines from the Sun to the camera, with the strength that sunlight has there, less what planets and
moons cover:

```rust
{{#include ../../../crates/orbiter-view/src/models.rs:sunlight}}
```

(`in_cockpit` and the second layer of the lamp are for the shadows inside a virtual cockpit, in
Volume 4, Chapter 3. `OfFlight` marks what disappears when a flight ends, in Chapter 6 of the same
volume.)

In space the `sky` in the last lines is black, because there is no air to scatter the light. Only
the part of the `ground` stays, with three percent of the sunlight, so that you can still see the
side of a ship that faces away from the Sun. Far away from all planets this is too much, because
that side would be black. In a low orbit it is too little, as you will see in Exercise 4.

## At work

![The Delta-glider of the scenario "DG Mk4 in orbit" in the simulator.](../images/screens/ch06-glider.png)

![Mir with a docked Delta-glider that is not yet in its place.](../images/screens/ch06-mir.png)

In the second picture something is wrong. The Delta-glider is docked, but it is *in* the station.
The scenario only says that the two are connected, and where the ship goes then is the subject of
Chapter 14.

The program of this chapter reads every mesh of the installation. For some of them it prints how
large they are, how many of their pictures it did not find, and for how many triangles the front is
on the side of the normals:

```text
{{#include ../../code/output/ch06_mesh.txt:1:17}}
```

One file is empty, and it is empty in the original, too. No picture is missing. One of them, in the
cockpit of the Delta-glider, is of a third kind, DXT5, which `Picture::dds` learned for the clouds
of Volume 3, Chapter 15.

The last part of the program follows the lowest corner of two wheels while the gear comes out:

```text
{{#include ../../code/output/ch06_mesh.txt:19:21}}
```

At 0.25 the nose wheel has not moved, because its doors are still opening. The main wheel swings out
from the beginning.

## How we know

The last column of the table is the best test that we have for the order of the corners. The people
who made these meshes gave most of them normals, and those point outward. If we had the rule the
wrong way around, the numbers would be close to zero. It does not show 100 everywhere, because a
normal belongs to a corner and not to a triangle, and where the surface has a sharp bend, a narrow
triangle can disagree with the mean of its three corners.

The reader itself has a test with a file that is small enough to check by eye, and one that reads
all files:

```rust
{{#include ../../../crates/orbiter-core/src/mesh.rs:test_all}}
```

This test found `GROUPS1`. It also found that the space station asks for two materials that its file
does not have. The original gives such a group its default material, and we give it a plain white
one.

For the movements there is one question that a test with numbers does not answer: is the sign right?
A left-handed frame, an axis that points to the left, an angle that is negative. We could compare
with the original's code and make the same mistake twice. But we know what a flap is for. When the
pilot wants the nose up, the ends of the elevator go up, so that the air pushes the tail down:

```rust
{{#include ../../../crates/orbiter-core/src/animation.rs:test_flaps}}
```

## What it leaves out

- Pictures in formats other than DXT1, DXT3, DXT5 and BMP.
- Normal maps, night maps and other additions for newer graphics clients. We only read what is in
  the mesh file.
- Most of the moving parts of the Delta-glider, and all of the ships whose modules we have not
  ported. Those ships are in the simulator, and you can see them, but nothing on them moves (Volume
  4).
- Flaps and rudders do nothing in space. They get their work in Volume 3.
- Flames, and the light and the shadows of the air (Volume 3, Chapters 14 to 16).
- The light of the planets. A planet below a ship is a large, bright lamp.

## Summary

- A mesh file is a list of groups with corners and triangles, then the materials and the names of
  the textures. Its rules are simple, and its exceptions are found by reading all files.
- The order of the corners says which side of a triangle is the front. Changing the sign of $z$ does
  not mirror the picture, so for Bevy two corners have to change their places.
- A missing normal is the mean of the triangles around a corner, weighted with their angles.
- The exponent of an old material becomes a roughness. The bright spots are similar, not equal.
- An animation is one number between 0 and 1. The place of every part follows from this number
  alone, and a part that hangs on another one takes over its movement.

## Exercises

1. A triangle has the corners $(0, 0, 0)$, $(0, 0, 1)$ and $(0, 1, 0)$ in the axes of a ship. Can
   somebody see its front who sits on the right side of the ship, at $x > 0$, or somebody on the
   left? *Hint:* compute the cross product.

2. Write a mesh file for a pyramid with a corner at the origin and one on each axis, with
   `NONORMAL`, and let `Model::read` compute its normals. Then look at them: the pyramid will look
   round. What do you have to change to make its edges sharp? *Hint:* how many corners does a cube
   have?

3. A robot arm has three joints that turn about the $z$ axis, with parts of 4, 3 and 1 meters behind
   them. When all angles are 0, it points along $x$. Build it as `Animations` and find out where its
   end is when the angles are 90, $-90$ and $-90$ degrees. Then check the result on paper.
   *Hint:* the joints must turn both ways, so where is the middle?

4. The Earth reflects about 30 % of the sunlight. A ship is 400 kilometers above the middle of its
   day side. How bright is the light on the side of the ship that faces the ground, compared with
   the sunlight on the other side? *Hint:* seen from far away, light from a surface gets thinner
   with the square of the distance from the *center* of the ball, and at the ground there are 30 %
   of the sunlight.

5. Write a function that starts the landing gear of the Delta-glider toward its other end, wherever
   it is at the moment. The whole way takes 6.7 seconds. What should happen if somebody presses the
   key while the gear is moving? *Hint:* only the speed has to change.
