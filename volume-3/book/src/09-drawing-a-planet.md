# Drawing a Planet

We have tiles, and we know which ones we want. What remains is to put them on the screen, and three
things go wrong at once. The numbers are too large for the graphics card. Neighbors with different
detail do not fit together. And most of what we could draw is behind the horizon. How do we get a
planet that is smooth from orbit and does not shake when you stand on it?

This chapter is about our own renderer. The original leaves the drawing to its graphics clients.

**In this chapter you will learn:**

- how to give each tile an origin of its own, so that 32 bits are enough
- how fine the net of a tile has to be
- how to hide the seams between tiles of different detail
- how to skip what lies behind the horizon, but not the mountains that look over it
- why the sea has a bright spot, and how large it is
- how water, night lights and small structure get into one shader

## An origin for each tile

A number with 32 bits has about seven digits. The surface of the Earth is 6,371,000 meters away from
its center, so the seventh digit is the one of the meters. A point of the ground, measured from the
center of the planet, can be at one place or half a meter beside it, and nothing between. When the
camera moves, every point rounds in its own rhythm, and the ground trembles like the surface of a
pot shortly before it boils.

The solution is that of Volume 1, Chapter 20, one level deeper. The points are measured from the
middle of their tile. The largest number is now half the size of a tile, and at level 18 this is 600
meters instead of six million. The place of the middle itself is computed on the CPU, in 64 bits,
relative to the camera, once per frame:

```rust
{{#include ../../../crates/orbiter-view/src/terrain.rs:place}}
```

The tiles are independent. Each has a `Transform` of its own, as if it were a ship. The planet has
no mesh any more. (The `ceiling` is the layer of clouds. It is the subject of Chapter 15.)

`ch09_mesh` measures both kinds of rounding, and one more error, for the tiles around the runway of
the Kennedy Space Center:

```text
{{#include ../../code/output/ch09_mesh.txt:1:11}}
```

![Two kinds of error for each level: how far a mesh of 32 by 32 flat cells cuts below the sphere, and the steps of 32-bit numbers.](../images/ch09-errors.svg)

Compare the last two columns. From the center of the planet the error is always a quarter of a
meter. From the middle of the tile it becomes smaller with each level, because the numbers do. At
level 4 the two are the same, and there it does not matter: you see such a tile only from thousands
of kilometers.

## The net of a tile

A tile becomes a net of 32 by 32 cells, with two triangles in each. Is this enough? A flat cell of
the width $s$ lies

$$
\delta = \frac{s^2}{8 R}
$$

below the sphere in its middle, the height of a circular arc over its chord. The column "flat cells"
shows it. At level 4 the cells cut 14 kilometers deep, more than Everest is high. From level 14 on
the sphere itself is no problem any more, and only the hills need the points.

Every point asks the heights of Chapter 8 for its altitude, and for the normal of the ground, which
decides how bright it is in the sunlight:

```rust
{{#include ../../../crates/orbiter-core/src/patch.rs:patch}}
```

Why 32? A tile of the pictures has 512 pixels, so a cell has 16 of them. On the screen the cells are
then never larger than about 16 pixels. If a mountain ridge consists of straight pieces of this
length, you see a ridge. Finer cells would cost more triangles than one can see.

## Seams

Two neighbors of the same level have the same points on their common edge, and a test makes sure of
it. But at the border between two levels one of them has twice as many points. In the hills these
points lie above or below the straight line that the other tile draws. There is a crack, and through
the crack you see the stars.

![The edges of two neighbors with different detail do not meet. Skirts, strips that hang down from each edge, close the gaps.](../images/ch09-skirts.svg)

The honest solution changes the edges of the finer tile so that they fit, for each combination of
neighbors. It needs nine nets for every tile, and it has to know the neighbors. The practical one is
a **skirt**: each tile gets a small curtain around it that hangs down from its edge. Behind the
crack you now see the curtain. It has the color of the edge, and nobody notices.

In `Patch::new` the skirt is one more row of points on each side. They have the same longitude,
latitude and normal as the points of the edge, but they are deeper by the width of one cell. No
special code draws them. They are cells of the net like all others, only that they stand upright.

## Behind the horizon

![The line of sight touches the ground at the horizon. A mountain behind it is visible if it is high enough.](../images/ch09-horizon.svg)

From the height $h$ the horizon is $\sqrt{2Rh}$ away: 5 kilometers for a person on the beach, 2300
for the ISS. A point with the height $H$ is visible up to the distance

$$
d \approx \sqrt{2Rh} + \sqrt{2RH}.
$$

The formula is the Pythagorean theorem with the small term $h^2$ left out. The program uses the
exact version with angles, since a ship may be ten radii away. The line of sight is perpendicular to
the radius where it touches the ground, so the angle at the center of the planet from the eye to the
horizon is $\arccos\left(R/(R+h)\right)$, and the same formula holds for the mountain on the other
side:

```rust
{{#include ../../../crates/orbiter-core/src/cover.rs:horizon}}
```

`highest` is `MaxElevation` from the file of the planet, 9 kilometers for the Earth. How much does
all this save, and what do the mountains cost?

```text
{{#include ../../code/output/ch09_mesh.txt:13:21}}
```

Without the horizon, more than one and a half times as many tiles would be drawn. If there were no
mountains, we could save more: the last column counts the tiles that are drawn only because a peak
of nine kilometers *might* stand on them. Over the sea in Florida that is a waste. A better program
would use the true height of each tile, which stands in its file.

Tiles that are beside the picture or behind the camera are no concern of ours. Bevy knows a box
around every mesh and leaves out what is not in view. We only load them, so that you can turn your
head.

## Between ball and ground

From a great distance the ball of Volume 1 is still the best picture of a planet: one mesh, one map.
When you come nearer, `choose` begins to ask for the two halves. As soon as both are there, the ball
becomes invisible, and the tiles take over. If the planet has no tiles, this moment never comes.

The rings of Saturn are children of the ball in Bevy's tree, and children disappear with their
parent. So they get the word `Visible`, which means: visible even if the parent is not.

Something else has to know about the ground: the camera. Until now you could fly it straight through
a planet. Now the program lifts it if a hill is in the way:

```rust
{{#include ../../../crates/orbiter-view/src/camera.rs:lifted}}
```

## One shader

Every tile has the same light, that of its planet. If each of them had its own copy of the numbers,
we would send three hundred copies to the graphics card in every frame. So the tiles share one block
of memory there, a *storage buffer*. We write into it once per frame, and all tiles read it:

```rust
{{#include ../../../crates/orbiter-view/src/terrain.rs:material}}
```

The shader is the one of Volume 1, Chapter 21, with three additions. (The lines with `air`,
`ceiling` and `embers` are for the sky, the clouds and the red light of an eclipse. Chapters 14 and
15 come back to them, and to `left_by_ships`. `lamplight` is the landing light of a ship, in Volume
4, Chapter 1.)

```rust
{{#include ../../../crates/orbiter-view/src/terrain.wesl:fragment}}
```

**The ground close by.** Even the best satellite picture has a pixel per meter. Two meters above the
runway you would see a gray soup, and you could not tell how fast you are, or how high. So a small
pattern of spots is repeated on the ground every ten meters, and again, sixteen times larger, every
150 meters. It is invented. But a pilot needs something that moves.

**Night.** The mask of a tile has the lights of cities in its colors. A street at night has perhaps
ten candelas per square meter, and a white wall in the sunlight 40,000. A camera that is set for the
day would show nothing at all. We cheat: in the picture the lights always have the same brightness,
whatever the exposure. By day this would be about a thousand times too much.

**Water.** The mask says where the sea is, and we hide this information in the opacity of the
picture, which the ground does not need. What water does with sunlight is the most beautiful part of
this chapter.

## The glitter of the sea

A calm sea is a mirror, and in a mirror the Sun would be a disk of half a degree. In the picture of
Chapter 7 the bright spot is more than a thousand kilometers wide. Why?

The sea is not one mirror but very many small ones. Each wave has faces that are inclined in all
directions. You see a flash from every face that happens to be inclined in the right way to throw
the Sun into your eye. Near the middle of the spot a horizontal face does it, and there are many of
those. Farther outside a face must be steep, and steep faces are rare. The shape of the spot is a
map of how often each slope occurs.

In 1951 Charles Cox and Walter Munk took photographs of the glitter from an airplane over Hawaii,
and measured the wind on a ship below. They found that the slopes are distributed like the errors of
a measurement, along the bell curve, and that their mean square grows evenly with the wind speed $W$
in meters per second:

$$
\sigma^2 = 0.003 + 0.00512\, W .
$$

Oceanographers use this formula to this day, to measure the wind from satellites. For 5 m/s it gives
0.029, a typical slope of 10 degrees.

```rust
{{#include ../../../crates/orbiter-view/src/terrain.wesl:glitter}}
```

`middle` is the direction in which a mirror has to look in order to throw the light from the Sun to
the eye. The exponential says how many faces do. And `reflected` is the part of the light that a
face reflects: only 2 percent if it comes straight from above, but almost all if it comes flat from
the side. This is why a lake is dark when you look down from a bridge, and blinding in the evening.

## In Orbiter

The classes in the core end at `oapi::GraphicsClient`. Everything visible is behind this interface.
The planet's file has parameters for the clients, and we read those that mean something to our
renderer: `MaxPatchResolution`, `MaxElevation` and `ElevationResolution`. Others belong to tricks
that we do not need. `HorizonExcess`, for example, says how far beyond the horizon the tiles must be
drawn, as a number that somebody has tried out for each planet. We compute it from the height of the
mountains.

## At work

```sh
cargo run --release -- --look-at Moon --from Sun --distance 1.12
```

![The Moon from 210 kilometers, seen from the direction of the Sun.](../images/screens/ch09-moon.png)

Mountains are most beautiful from below. This is a view to the southwest from a place 700 meters
above the ground near Zermatt, in Switzerland. The highest mountain is the Matterhorn:

![The Matterhorn in the morning. The air, the light in the shadows and the clouds come from Chapters 14 and 15.](../images/screens/ch09-matterhorn.png)

In the heights of the original there is a point every 150 meters here, so the mountain has lost its
sharp edges and 200 of its 4,478 meters. But everybody who knows it recognizes it.

The slopes that look away from the Sun are not black, as they would be on the Moon. The blue sky
lights them. A shader with only what this chapter has described would paint them pitch-black, and
that was what our first pictures looked like. The sky comes in Chapter 14.

## How we know

- Neighbors meet, up to a thousandth of a millimeter:

```rust
{{#include ../../../crates/orbiter-core/src/patch.rs:test_seams}}
```

- Every triangle looks outward. Bevy leaves out triangles that are seen from behind, so a mistake
  here would make holes.
- The depth of a flat cell in the middle agrees with $s^2/8R$ to a thousandth.
- The horizon of somebody whose eyes are two meters above the sea is five kilometers away, and a
  mountain of 2000 meters is visible from 156 kilometers.

## What it leaves out

- The ground throws no shadow on itself. A valley in the evening is as bright as the slope above it.
- The sea is flat and has no waves that you could see. Only its reflection knows about them. The
  wind is always 5 m/s.
- Between two levels there is a hard change, as Chapter 7 has said.
- There are no trees, and no houses outside of the bases of Chapter 12. What looks like them is
  painted on the ground.

## Summary

Each tile is a net of 32 by 32 cells whose points are measured from the middle of the tile in 32
bits. The middle is placed relative to the camera in 64 bits. Skirts hide the cracks between levels.
Tiles behind the horizon are left out, with a margin for the highest mountain.

All tiles share the light of their planet in one buffer. The shader knows ground, sea and night. The
bright spot on the sea is as wide as the waves are steep.

## Exercises

1. **By hand.** From how far away can you see Mount Everest from a beach, if nothing is in between?
   And from the cabin of an airplane at 11 kilometers?
   *Hint:* Use the formula for $d$ with both heights.
2. **The size of the glitter.** The bright spot ends about where the faces have to be twice as steep
   as $\sigma$. The Sun is behind you and you look straight down from 1600 kilometers. How wide is
   the spot? Compare it with the picture of Chapter 7.
   *Hint:* A face that is inclined by $\theta$ turns the light by $2\theta$. The sea is curved, too:
   the vertical there is not yours.
3. **The Moon.** How far is the horizon for an astronaut whose eyes are 1.7 meters above the ground?
   What did the crew of Apollo 11 see of a crater rim that was 5 kilometers away and 20 meters high?
   *Hint:* The radius is 1738 kilometers.
4. **In code: fewer tiles.** Change `ch09_mesh` so that `highest` is the largest height within the
   horizon, taken from the relief at some hundred places. How many tiles does this save at the
   runway, and how many in Nepal?
   *Hint:* `Relief::ground` with a coarse level is fast.
5. **In code: other nets.** Count the triangles for nets of 16, 32 and 64 cells at an altitude of 1
   kilometer, and compute the largest error in the middle of a cell in *pixels*. Which one would you
   choose?
   *Hint:* An error of $\delta$ meters in the distance $d$ has $\delta/d$ divided by 0.00086 pixels.
