# A Million Kilometers in f32

The world is complete. It has planets, ships and a clock, and nobody has ever seen it. In this part
of the book we draw it.

The first obstacle is not a question of beauty. Graphics cards calculate with `f32`, with about
seven digits. That is enough for a room, a city, a country. Now put the origin into the Sun, where
Orbiter has it, and look at your ship near the Earth. Its nose and its tail are the same number. The
ship is not drawn badly. It is not drawn at all.

**In this chapter you will learn:**

- how the grid of `f32` numbers grows with the distance from zero
- why the camera must be the origin of the picture
- why a planet may be wrong by 16 kilometers, and a ship may not
- why everything in a picture must belong to the same instant
- how to draw a planet and a bolt with the same depth buffer

## The grid

An `f32` has 24 bits for its digits. Between 1 and 2 there are $2^{23}$ steps, and between 2 and 4
there are just as many, so there the steps are twice as large. Whenever the number doubles, its step
doubles. The numbers form a grid that gets wider toward the outside:

![The distance between two neighboring f32 numbers. At the distance of the Sun it is 16 kilometers.](../images/ch20-precision.svg)

We build a ship that consists of 25,600 corners, one every 25 centimeters, and place it near the
Earth. Then we do what a graphics card would do with an origin in the Sun: round every place to
`f32`. How many different places are left?

```rust
{{#include ../../code/examples/ch20_precision.rs:count}}
```

```text
{{#include ../../code/output/ch20_precision.txt:1:5}}
```

One. All corners lie on the same point of the grid, and this point is 3.6 kilometers from the ship.
In the right column the origin is in the camera, 100 meters from the ship. All 25,600 corners are
there, and the worst of them is wrong by the thickness of a spider's thread. At Neptune it is a
fifth of a millimeter, because there the grid of `f64` begins to show. That is the only trace that
is left of a distance of 4.5 billion kilometers.

## The eye is the origin

So we use the camera as the origin. In a picture, it stands still and the world moves around it:

![Both positions are long, but their difference is short. It is computed in f64 and only then rounded.](../images/ch20-eye.svg)

Everything depends on the order: *first subtract, then round*. The two long numbers are subtracted
in `f64`. What is left is short, and a short number has a fine grid. If you round first, the digits
that you need are gone, and no subtraction brings them back.

But now the Moon is far from the origin, and Jupiter is farther. Do they not have the same problem?
They do, and nobody can see it:

```text
{{#include ../../code/output/ch20_precision.txt:7:11}}
```

The second number is the size of a pixel, on a screen with 1080 lines and with Orbiter's normal
field of view. The error of the grid grows with the distance from the *camera*, and so does the size
of a pixel. A pixel is always about ten thousand times larger. The Sun may be wrong by 16
kilometers, because one pixel of it is as wide as ten Earths. A bolt on the ship next to you must be
exact, and it is.

This is the reason why the method works at all. Precision goes where the eye needs it.

## In Orbiter

The original has the origin of its world in the center of the solar system. Its core works in
`double` and draws nothing. It gives the programs that draw for it, the *graphics clients*, the
places of all objects and that of the camera, all in `double`: `oapiGetGlobalPos` and
`oapiCameraGlobalPos`. What a client does with them is its own affair. Every one of them has to find
the solution of this chapter.

## In Rust

In our port the border has a gate. It is the module `frame`, which you know from Chapter 2. There it
was about the *mirror*, because the original's axes are left-handed and Bevy's are right-handed:

![The same scene in both frames. The z axis points the other way, and everything else stays.](../images/ch20-mirror.svg)

```rust
{{#include ../../../crates/orbiter-view/src/frame.rs:frame}}
```

Now you can see that `relative` does three things at the same time: it subtracts, turns the z axis,
and rounds. There is no function that does only one of them. Whoever wants to bring a place into the
picture has to go through this gate, and needs an `eye` for it.

`orbiter-core` and `orbiter-sim` do not have a single position in `f32`. `orbiter-view` has them
only behind the gate. Whether this is still true can be checked by searching for `as_vec3`.

The view stands where the resource `Eye` says:

```rust
{{#include ../../../crates/orbiter-view/src/lib.rs:eye}}
```

Bevy's own camera stays at zero for the whole program. It can turn, but it never moves. Every plugin
in the list draws one kind of thing, and all of them ask `frame` where it is. Chapters 21 and 23
have the globes, the stars and the lines. Volume 2 adds the models, and Volumes 3 and 4 the rest.
`init_flight_resource` is Bevy's `init_resource` for a value that begins anew with every flight
(Volume 4, Chapter 6).

### The same instant

`place_bodies` runs in `PostUpdate`, after the simulation has made its step and after the camera has
looked for its target. This order is important. Imagine that the eye is computed before the step,
from the old place of the ship, and the bodies are placed after it. Then the ship is one frame ahead
of its camera. The Earth moves by 30 kilometers per second and the ship by 8 more. In a sixtieth of
a second this makes between 370 and 630 meters. The ship would hang half a kilometer beside the
place at which you look, and it would tremble, because no two frames take exactly the same time.

We had this in Chapter 17: do not mix two instants. Here it is even simpler, because nothing has to
be exchanged. The eye is a function of the new states, and all bodies are placed relative to this
eye.

### Down to the pixel

What happens to a corner of the ship after the gate? The mesh of the ship is stored once, with
corners relative to the center of the ship, and it never changes. In every frame the graphics card
computes three steps for each corner:

1. Turn it with the ship and add the place of the ship relative to the eye. This is the *model
   matrix*, Bevy's `GlobalTransform`.
2. Turn everything so that the camera looks along the z axis. This is the *view matrix*.
3. Divide by the distance, so that far things get small. This is the *projection*.

In most programs, step 2 also moves everything by the place of the camera, and there two large
numbers are subtracted in `f32`. With us, that place is zero. The large numbers never reach the
graphics card. In step 1 a short number is added to a short number. This is why the camera has to
stay at zero, and why it is not enough to give Bevy the exact place of the camera.

## The same problem in depth

There is a second place where the graphics card has to live with 24 bits. If two surfaces cover the
same pixel, the one in front has to win. For this purpose the card stores a number for the **depth**
of every pixel. A new surface is compared with it.

The depth is not the distance itself but something with $1/d$, for a reason that has to do with
perspective: on the screen, $1/d$ changes evenly along a straight line and $d$ does not. The usual
choice is 0 at the *near plane*, a small distance $n$ in front of the camera, and 1 far away. If
"far away" is infinitely far, this is

$$
z = 1 - \frac{n}{d}.
$$

This is an unhappy combination. At a distance of 10 kilometers and with $n$ = 10 centimeters, $z$ is
0.99999. Everything farther than that has to share the few numbers between 0.99999 and 1. And these
are numbers near 1, where the grid of `f32` is *not* fine.

Bevy does the opposite:

$$
z = \frac{n}{d}.
$$

Now the near plane is 1 and infinity is 0. What is far away lies close to zero, and there the grid
of `f32` gets finer and finer. The two effects cancel. This is called a **reversed depth**:

![What must be between two surfaces so that the depth buffer can tell them apart, with a near plane at 10 centimeters. The usual depth fails completely after 1700 kilometers.](../images/ch20-depth.svg)

```text
{{#include ../../code/output/ch20_precision.txt:13:20}}
```

With the usual depth, two surfaces 1000 kilometers away must be 678 kilometers apart. Behind that,
the Moon may be drawn over the Earth or the Earth over the Moon. The reversed one needs six
centimeters. A meter is enough up to a distance of 8,000 kilometers.

Programs with the usual depth help themselves with two or three pictures: first they draw the
planets, with a near plane at a thousand kilometers, then they erase the depth and draw the ships in
front of them. We do not need this. A bolt and the Moon are in the same picture, and Bevy gives us
that without a word in our code.

The near plane of our camera is only two centimeters away, because in a cockpit the hands of the
pilot are that near. This makes the usual depth five times worse than in the table, but the reversed
one does not care (Exercise 4). There is not even a far plane. Bevy's camera has a value `far`, and
by default it is 1000 meters. But it is not used to cut the picture off.

## At work

```sh
cargo run --release -p volume-1 --example ch20_precision
```

The counting of depths is a good example of how one can ask an `f32` about itself. `next_down` gives
the neighbor of a number, and the formula backward tells which distance belongs to it:

```rust
{{#include ../../code/examples/ch20_precision.rs:depths}}
```

## How we know

- **A meter near Saturn is a meter.** The test puts a bolt one meter from a ship that is 1.4 billion
  kilometers from the origin. Then it does the same in the wrong order and makes sure that this is
  really wrong:

  ```rust
  {{#include ../../../crates/orbiter-view/src/frame.rs:test_saturn}}
  ```

- **The mirror.** To turn and then mirror is the same as to mirror and then turn, in the other
  sense. Chapter 2 has explained this test.
- **The picture itself.** You can see trembling. Fly a camera close to a ship in the finished
  program and let it run. If something in this chapter were wrong, the ship would shiver.

## What it leaves out

- **Large meshes.** The *center* of a planet is placed exactly, but the corners of its globe are
  numbers relative to this center, up to 71,000 kilometers long in the case of Jupiter. There the
  grid is eight meters wide. From orbit this is far less than a pixel. Somebody who stands on the
  ground would see the ground jump. Volume 3 cuts planets into tiles, and each tile has an origin of
  its own.
- **Other ways.** One can also cut the world into cells and store a place as a cell and an `f32`
  inside of it. The crate `big_space` does this for Bevy. It is a good idea if the world itself is
  in `f32`. Ours is in `f64` already.
- **`f64` on the graphics card.** Some cards can do it, slowly. The language for shaders that Bevy
  uses does not have it.

## Summary

- The step between neighboring `f32` numbers doubles whenever the number doubles. At the distance of
  the Sun it is 16 kilometers.
- Subtract the place of the camera in `f64`, then round. The other order loses everything.
- The error grows with the distance from the camera, exactly as the size of a pixel does. So nobody
  sees it.
- One module knows both kinds of numbers and both kinds of axes. Every position goes through it.
- The eye and all bodies must belong to the same instant.
- A reversed depth, 1 near and 0 at infinity, can separate surfaces over the whole solar system.

## Exercises

1. A game has its origin in a corner of the map. How large can the map be if the grid of `f32`
   should be finer than a millimeter, a centimeter or a meter? *Hint:* start with the step at 1,
   which is $2^{-23}$.
2. A ship near the Earth drifts away from the camera by 5 centimeters per frame. Somebody has
   rounded first and subtracted then. What do you see in twelve frames if the origin is in the Sun,
   and what if it is in the center of the Earth? *Hint:* print
   `(origin + way) as f32 - origin as f32`.
3. In a program, the eye is computed before the step of the simulation and the bodies are placed
   after it. How far does a ship on the way to Mars hang beside its place at a time warp of 1000?
   Would you notice the mistake at the normal speed? *Hint:* in this chapter the global speed
   counted.
4. What happens to both kinds of depth if the near plane is at 1 centimeter or at 1 meter? Which
   program has to choose it carefully, and which one is free? *Hint:* change `NEAR` in
   `ch20_precision`.
5. From which height above the ground is the grid of a globe's corners smaller than a pixel? Compute
   it for the Moon, the Earth, Jupiter and the Sun. *Hint:* rounding is wrong by half a step at
   most, and a pixel is 0.00086 times the distance.
