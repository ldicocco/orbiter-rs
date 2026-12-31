# Chapter 20 · A Million Kilometers in f32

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
/// How many different places the corners have if the picture has its origin at
/// `origin`, and how far the worst of them is from its right place. `offset` is the way
/// from the origin to the ship as it should be.
fn drawn(ship: DVec3, origin: DVec3, offset: DVec3) -> (usize, f64) {
    let mut places = BTreeSet::new();
    let mut worst: f64 = 0.0;
    for corner in corners() {
        let place = (ship + corner - origin).as_vec3();
        places.insert(place.to_array().map(f32::to_bits));
        worst = worst.max((place.as_dvec3() - offset - corner).length());
    }
    (places.len(), worst)
}
```

```text
25600 corners of a ship, 100 m from the camera
the ship is near           origin in the Sun  origin in the camera
the Earth                          1, 3.6 km        25600, 6.83 µm
Saturn                            1, 23.9 km       25600, 54.60 µm
Neptune                           1, 78.7 km      25600, 218.39 µm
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
The same distance in the world and on the screen
          100.00 m: one f32 is    7.63 µm, one pixel     86.35 mm
          400.0 km: one f32 is   31.25 mm, one pixel     345.41 m
       384400.0 km: one f32 is    32.00 m, one pixel     331.9 km
  149.6 million km: one f32 is    16.4 km, one pixel  129182.7 km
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
/// The place of `position` as seen from `eye`.
///
/// The difference is taken in `f64`, before anything is rounded: a bolt of a ship near
/// Saturn stays where it is, because only its distance from the camera becomes `f32`.
pub fn relative(position: DVec3, eye: DVec3) -> Vec3 {
    direction(position - eye)
}

/// A direction, or a vector that is already relative to the camera.
pub fn direction(vector: DVec3) -> Vec3 {
    (vector * DVec3::new(1.0, 1.0, -1.0)).as_vec3()
}

/// The same rotation, seen in the mirror: `R' = M R M` with `M = diag(1, 1, -1)`.
///
/// The axis of a rotation is not an ordinary vector. The mirror keeps its part along z
/// and reverses the others.
pub fn rotation(rotation: DQuat) -> Quat {
    let DQuat { x, y, z, w } = rotation;
    DQuat::from_xyzw(-x, -y, z, w).as_quat()
}
```

Now you can see that `relative` does three things at the same time: it subtracts, turns the z axis,
and rounds. There is no function that does only one of them. Whoever wants to bring a place into the
picture has to go through this gate, and needs an `eye` for it.

`orbiter-core` and `orbiter-sim` do not have a single position in `f32`. `orbiter-view` has them
only behind the gate. Whether this is still true can be checked by searching for `as_vec3`.

The view stands where the resource `Eye` says:

```rust
/// Where the camera is in the simulated world.
///
/// Bevy's camera itself stays at the origin of the scene, and the world moves around it.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Eye(pub DVec3);

/// Keeps the scene around the [`Eye`]: every body with a [`State`] and a [`Transform`] is
/// placed relative to it.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_flight_resource::<Eye>()
            .configure_sets(
                PostUpdate,
                (Look, Place).chain().before(TransformSystems::Propagate),
            )
            .add_plugins((
                air::plugin,
                clouds::plugin,
                globes::plugin,
                terrain::plugin,
                stars::plugin,
                lines::plugin,
                models::plugin,
                bases::plugin,
                fire::plugin,
                lamps::plugin,
                letters::plugin,
                quality::plugin,
            ))
            .add_systems(PostUpdate, place_bodies.in_set(Place));
    }
}

/// The systems that decide where the camera is.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Look;

/// The systems that place things in the scene. The camera has its place already.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Place;

fn place_bodies(eye: Res<Eye>, mut bodies: Query<(&State, &mut Transform)>) {
    for (state, mut transform) in &mut bodies {
        transform.translation = frame::relative(state.position, eye.0);
    }
}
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
What must be behind this distance to have another depth
          distance       usual depth    reversed depth
            1.00 m           0.36 µm           0.06 µm
          100.00 m           7.25 mm           6.89 µm
           10.0 km           46.24 m           1.16 mm
         1000.0 km          677.7 km          59.37 mm
       384400.0 km             never           39.25 m
  149.6 million km             never            9.6 km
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
/// The distance of the near plane, in meters.
const NEAR: f64 = 0.1;
/// The distance of the far plane, for a depth that needs one: behind Neptune.
const FAR: f64 = 1e13;

/// The next distance behind `distance` that has another depth: as usual, with 0 at the near
/// plane and 1 at the far plane.
fn next_usual(distance: f64) -> f64 {
    let scale = FAR / (FAR - NEAR);
    let depth = ((1.0 - NEAR / distance) * scale) as f32;
    NEAR / (1.0 - f64::from(depth.next_up()) / scale)
}

/// The same for the reversed depth, with 1 at the near plane and 0 at infinity.
fn next_reversed(distance: f64) -> f64 {
    let depth = (NEAR / distance) as f32;
    NEAR / f64::from(depth.next_down())
}
```

## How we know

- **A meter near Saturn is a meter.** The test puts a bolt one meter from a ship that is 1.4 billion
  kilometers from the origin. Then it does the same in the wrong order and makes sure that this is
  really wrong:

  ```rust
  #[test]
  fn a_meter_near_saturn_is_still_a_meter() {
      let ship = DVec3::new(1.43e12, 3.0e10, -2.0e11);
      let bolt = ship + DVec3::new(0.0, 0.0, 1.0);
      let seen = relative(bolt, ship);
      assert!((seen - Vec3::NEG_Z).length() < 1e-3);
      // Rounded first, the two are the same point, or many kilometers apart.
      assert_ne!((bolt.as_vec3() - ship.as_vec3()).length(), 1.0);
  }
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
