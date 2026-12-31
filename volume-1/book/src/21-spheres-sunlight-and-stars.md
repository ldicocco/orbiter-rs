# Spheres, Sunlight and Stars

Now we draw. A sphere, a light and some stars: every introduction to a game engine has them on its
first pages. In space, each of the three is a little different. The light has the strength of raw
sunlight, and at Neptune almost nothing of it is left. The shadows are black. A sphere may be an
apple or Jupiter. And the stars are not decoration, because people have found their way with them
for thousands of years.

We could place three lamps until the picture is pretty. In this chapter we compute the light
instead. Then the Moon has the right phase on every evening of the century, and an eclipse happens
by itself.

**In this chapter you will learn:**

- how much light the Sun sends to every planet, and what a camera does with it
- why there is almost no gray in space, and where the soft edge of a shadow comes from
- how to put a map around a ball, and a shader on it that is made for planets
- how to draw forty thousand stars with one mesh
- why the stars and the Earth do not fit into the same photograph

## Sunlight

At the distance of the Earth, the Sun gives 1361 watts to every square meter that faces it. Our eyes
see only a part of this light, and not all colors equally well. The unit for light as we see it is
the **lux**. In space near the Earth it is about 130,000 lux. A well-lit office has 500.

The light spreads over a sphere that grows with the square of the distance $r$:

$$
E(r) = E_1 \left(\frac{1\ \text{AU}}{r}\right)^2
$$

```rust
{{#include ../../../crates/orbiter-core/src/sunlight.rs:strength}}
```

```text
{{#include ../../code/output/ch21_light.txt:1:12}}
```

Between Mercury and Neptune there is a factor of nine thousand. The Sun also looks smaller from
farther away, exactly by the same factor in area:

![The Sun as seen from the planets, all at the same scale.](../images/ch21-suns.svg)

So every piece of its disk stays equally bright. From Neptune the Sun is a point, but one that
hurts. And 146 lux are not darkness. It is the light in a living room, and 450 times that of our
full Moon.

## What the camera does with it

A screen has 256 steps from black to white, and not a factor of nine thousand. Our eyes solve this
problem with the pupil and with nerves that get used to the dark, and a photographer with the
shutter. In both cases the light is multiplied by a number, the **exposure**.

A surface sends light back in all directions. If it is white like paper and gets the light $E$ from
the front, a camera sees it with the luminance $L = E/\pi$. The $\pi$ comes from the sum over all
directions of a half sphere. Our rule is simple: this paper shall be just white in the picture.

```rust
{{#include ../../../crates/orbiter-view/src/camera.rs:expose}}
```

In space, `depth` is zero, and only the last line of `expose` counts. The lines before it are for
the evening on a planet with air, where the light fades slowly and our eyes get used to it. They
belong to Volume 3, Chapter 14.

The logarithm is a tradition of photography. An **exposure value** that is larger by one means half
as much light. The table above has the values in its last column. For a sunny day on the Earth we
get 15, and this is what the instructions in old boxes of film said: f/16 and 1/125 of a second. For
Neptune it is 5.3, the value of a room in the evening.

Because the rule depends on the distance of the *camera* from the Sun, every planet looks well lit
when you are there. If you look from the Earth to Neptune with a telescope, the rule does not
change, and Neptune is dark. Both are right.

## No gray in space

How bright is a piece of the ground? If the light comes at an angle, the same light covers more
ground. The brightness goes with the cosine of the angle between the vertical $\mathbf{n}$ and the
direction to the Sun $\mathbf{s}$, and behind the horizon it is zero:

![The brightness of the ground depends on the angle between the vertical and the Sun. Behind the planet lies its shadow.](../images/ch21-light.svg)

$$
L = \frac{E}{\pi}\, a\, \max(0,\ \mathbf{n} \cdot \mathbf{s})
$$

Here $a$ is the **albedo**, the part of the light that the ground sends back.

On the Earth, this formula would give terrible pictures. There, a wall in the shadow still gets
10,000 lux or more, because the blue sky shines on it. Most engines have an *ambient light* for this
purpose, which makes everything a bit gray. In space there is no sky. What can shine into a shadow
is the ground of a planet nearby. The full Earth gives the Moon 13 lux:

```text
{{#include ../../code/output/ch21_light.txt:14:16}}
```

This is forty times our moonlight, and you can see it with the naked eye when the Moon is a thin
crescent: the dark part of it glows faintly. But compared with the Sun it is a ten thousandth, and
after the exposure nothing remains. So in space the ambient light is zero, and the shadows are
black, as in the photographs from Apollo.

## The edge of a shadow

The Sun is not a point. From the Earth, its disk is half a degree wide. Behind a ball there is a
cone in which the Sun is hidden completely, the **umbra**. Around it lies the **penumbra**, where a
part of the Sun is still visible. There you do not see a black shadow but a weaker light, and
somebody with dark glasses sees a Sun with a piece missing.

How much is missing? Both disks are circles in the sky. The question is how much of one circle
another one covers. The two circles cross in two points, and the line between these points cuts a
segment off each disk. Together the two segments are the covered area:

```rust
{{#include ../../../crates/orbiter-core/src/sunlight.rs:covered}}
```

![How much of the Sun a disk covers, depending on its size and its place. The Moon is almost exactly as wide as the Sun.](../images/ch21-cover.svg)

The Moon is in the middle of the three cases, by one of the greatest accidents in the solar system.
It is 400 times smaller than the Sun and 400 times closer. If it is a little closer, we get a total
eclipse for a few minutes. If it is a little farther, a ring of the Sun remains.

## In Orbiter

You will not find much of this in the core of the original. It computes how much of the Sun a ship
can see, because sunlight pushes with a tiny pressure, and for that a straight line between "all"
and "nothing" is good enough: `Vessel::IlluminationFactor`. Everything else is left to the graphics
client.

What the original does have is data. The folder `Config/CSphere` contains a catalogue of 117,955
stars, and `Textures` contains the maps of planets and moons. The file `CelSphereAPI.cpp` decides
which stars are drawn, and in which color. We port that. The rest of this chapter is new.

## In Rust

### One lamp is not enough

Bevy has a lamp for the Sun. It is called `DirectionalLight`, and it shines everywhere from the same
direction with the same strength. In a landscape this is perfect. In a picture with the Earth in
front and Jupiter behind, it is wrong twice. The shadows of Bevy do not help either. They are drawn
into a picture of the scene as the lamp sees it, and no picture has enough pixels for a moon of
3,000 kilometers and the 400,000 kilometers next to it.

But we know more than an engine for all purposes. Our bodies are balls, and all of them. The light
on a ball can be *calculated* in every pixel. So every body gets a material of our own, and the
material knows where the Sun is, seen from this body:

```rust
{{#include ../../../crates/orbiter-view/src/globes.rs:material}}
```

A `Material` is a small contract with Bevy. We write down the data and name the shader, and Bevy
brings the rest: the camera, the depth buffer, the order of drawing. `#[uniform(0)]` means that the
graphics card gets these numbers under the number 0, and the shader expects them there.

The fields with the numbers 100 to 103 and the number `air` are for planets with an atmosphere. They
get their meaning in Volume 3, Chapter 14, and so do the function `seen` and the block with
`light.air` in the shader below. `bands` and `embers` belong to the shadow of Saturn's rings and to
the red light of an eclipse, which are both in Volume 3, Chapter 15. For the Moon on an ordinary
day, all of them do nothing.

Lengths are in radii of the body. This is not only elegant, it is the lesson of Chapter 20: seen
from the center of a planet, everything that matters is between 1 and some millions, and an `f32`
can do that.

### A shader for planets

A **shader** is a program that runs on the graphics card, here once for every pixel of a ball. Its
language is WGSL, here with the extension WESL, which adds imports. It looks like Rust without a
borrow checker. The heart of ours is this:

```rust
{{#include ../../../crates/orbiter-view/src/globe.wesl:fragment}}
```

Read it with the formulas in mind. For the Sun itself, `glow` is the answer. For a planet,
`vertical` is $\mathbf{n}$, `to_sun` is $\mathbf{s}$, and `lit` is their product. Then every ball
that may stand in the light takes its part away. At the end comes $E/\pi$ and the exposure. That is
all.

The rings of Saturn take the same way with two changes. They have two sides, and `mix` finds the
place between their outer and their inner edge.

The part that a shadow takes is the function `covered` once more, now in the language of the shader.
It has a file of its own, because a globe is not the only thing that can lie in a shadow:

```rust
{{#include ../../../crates/orbiter-view/src/eclipse.wesl:left}}
```

In Rust we had an arc cosine. Here it is an arc tangent, for the reason that you know from Chapter
7: near 1 the arc cosine loses half of its digits. With `f64` nobody notices. With `f32` one would
see rings of noise in the penumbra of a planet.

### Who stands in the light?

There are 33 balls in our solar system. To ask all of them in every pixel would be a waste, since
almost always the answer is "nobody". So the program finds the candidates once per frame, in `f64`,
and passes at most four of them to the shader:

```rust
{{#include ../../../crates/orbiter-core/src/sunlight.rs:shades}}
```

It checks whether the half shadow of one ball reaches the other. At most new moons it misses the
Earth. Then the list is empty and the shader has nothing to do.

### A map around a ball

The mesh of a ball is a grid of longitudes and latitudes:

```rust
{{#include ../../../crates/orbiter-view/src/globes.rs:mesh}}
```

Two things deserve a look. There is only *one* ball in the whole program, with 33,000 corners and
the radius 1, and every body is a copy with its own size. And the places go through
`frame::direction`, the gate of Chapter 20. This is what decides whether Africa is to the right of
America or to the left of it. In a left-handed world, copying the formula from a book would give a
mirrored Earth. A test makes sure that on our map east is to the right.

The maps themselves come from the original's folder. They are compressed in a way that graphics
cards like: blocks of 4 × 4 pixels, with two colors each and two bits per pixel that choose a color
between the two. Eight bytes instead of 64:

```rust
{{#include ../../../crates/orbiter-core/src/pictures.rs:block}}
```

The large files with the extension `.tex` contain a globe that is cut into tiles, in several sizes.
For now we put the tiles of one size together to one picture. In Volume 3 every tile becomes a mesh
of its own, and only those that you look at are loaded.

> [!NOTE]
> The repository of the original has beautiful maps of Jupiter, Saturn, Uranus, Neptune, Mercury,
> Venus and many moons. For the Earth, our Moon and Mars it has only small drawings in two colors.
> The real maps of these three are gigabytes that have to be downloaded separately. Until Volume 3
> we paint the Earth from the drawing of its coastlines, like a globe for children: blue water, and
> land with the color that is common at its latitude.

Reading and unpacking a map takes time, and there is one for almost every body. If the first frame
waited for all of them, the window would stay black for a while. So every body gets a white ball at
once, and its map is read in the background:

```rust
{{#include ../../../crates/orbiter-view/src/globes.rs:dress}}
```

`Added<Celestial>` finds bodies that came into the world since the last frame. The task runs on
another thread. `wear` asks each task whether it is ready, without waiting for it. This is safe,
because looks have no influence on the simulation. A planet moves in the same way whether it is
dressed or not.

## Stars

The Greek astronomer Hipparchus is said to have sorted the stars into six classes, with the
brightest in the first and the ones that he could just see in the sixth. We still use his classes,
and call them **magnitudes**. In the nineteenth century they got a formula: five magnitudes are a
factor of 100 in light.

$$
\frac{I_1}{I_2} = 100^{(m_2 - m_1)/5}
$$

The number gets smaller when the star gets brighter. Sirius has −1.44, and that is why it can be
negative.

```text
{{#include ../../code/output/ch21_light.txt:18:25}}
```

If the screen showed the true light, there would be a few white points and nothing else, because a
star of magnitude 6 has only a 250th of the light of one with magnitude 0. Our eyes do not work like
that. Their answer is closer to a logarithm. The original therefore makes the slope gentler, and so
do we:

![The light of the stars, and how bright the screen shows them. A star of magnitude 8 has 250 times less light than one of magnitude 2, and is drawn 10 times darker.](../images/ch21-stars.svg)

```rust
{{#include ../../../crates/orbiter-core/src/stars.rs:brightness}}
```

The second half gives them a color. Hot stars are blue and cool ones red, and the catalogue has the
class of every spectrum.

### One mesh for all

Bevy could have an entity for each star. 41,000 entities are not a problem for an ECS. But every
star would want to be drawn, sorted and moved, sixty times per second, and the stars do none of
that. So they are one single mesh, made once:

```rust
{{#include ../../../crates/orbiter-view/src/stars.rs:mesh}}
```

A star is a square of four corners, and all four are at the same place. Such a square has no area.
The graphics card pulls the corners apart, by some pixels and not by some meters, so the stars have
the same size on the screen, whatever the field of view:

```rust
{{#include ../../../crates/orbiter-view/src/stars.wesl:vertex}}
```

`visible` and `left_from` dim the stars by day and near the horizon of a planet with air. In space
both are 1.

The most interesting character is the last zero of `vec4(star.position, 0.0)`. For a *place* the
fourth coordinate is 1, and the matrix of the camera moves it. For a *direction* it is 0, and the
matrix can only turn it. The stars are infinitely far away, not by a large number but exactly. The
depth gets the same treatment: with the reversed depth of Chapter 20, infinity is 0.

### Not in the same photograph

People who do not believe in the Moon landing like to ask where the stars are in the pictures. We
have all numbers to answer them. In our picture, white paper in the sunlight is white. How bright is
a star, if one pixel catches all of its light?

```rust
{{#include ../../code/examples/ch21_light.rs:photograph}}
```

```text
{{#include ../../code/output/ch21_light.txt:27:29}}
```

Sirius, the brightest star of the sky, needs an exposure five thousand times longer. After that the
ground of the Moon would be a white desert without any detail. A camera has to decide for one of the
two.

Should our simulator be honest and leave out the stars? The original shows them, always. We do the
same, and we say so: the stars in our pictures are at least five thousand times too bright, because
a sky without stars is of no use to anyone who wants to know where they are.

## At work

The program for this chapter computes the new and the full moons of a year. It asks for the date at
which the Moon is 0 or 180 degrees ahead of the Sun:

```rust
{{#include ../../code/examples/ch21_phases.rs:elongation}}
```

```text
{{#include ../../code/output/ch21_phases.txt:1:9}}
```

The third column is from the U.S. Naval Observatory. We are never wrong by more than a minute and a
half. But we are always *late*, in all 25 cases, and that is not an accident. Exercise 2 finds the
reason.

And now the picture. With the files of the original in the folder `data`, start the simulator:

```sh
cargo run --release -- --look-at Saturn --distance 5
```

![Saturn, drawn by orbiter-rs. The planet's shadow cuts through its rings.](../images/screens/ch21-saturn.png)

Nobody has drawn this shadow. In the shader, the ball of Saturn stands between a piece of the ring
and the Sun.

## How we know

- **The sky of the original.** The brightness and the colors of the stars follow the original's
  formulas, and tests check their limits: the brightest star is white, the faintest has a tenth of
  it, and the one in the middle the geometric mean.
- **Circles.** `covered` is tested where the answer is known: for circles that touch, for one inside
  the other, and for two equal ones whose edges go through each other's centers.
- **The whole globe.** A test goes through all triangles of a small ball and checks that their outer
  side is outside. Another reads every map and every star of the original.
- **The Moon.** 25 dates from an observatory, less than two minutes away. In Chapter 23 the shadow
  of the Moon will have to fall on the right country.

## What it leaves out

- **Air.** The Earth has no blue edge and no red evening yet. Bevy can draw an atmosphere, and the
  first picture of this book has it. But it colors the light on *every* surface as if this surface
  were inside the air. The Moon would turn red with every sunset. Volume 3, Chapter 14, takes care
  of it.
- **The red Moon.** For the same reason, a Moon in the shadow of the Earth is black here. In reality
  it gets a little red light from all the sunrises and sunsets around the Earth
  (Volume 3, Chapter 15).
- **The shadow of the rings on Saturn.** The planet takes light from the rings, but not the rings
  from the planet.
- **Dust.** Our balls get darker toward their edge. The full Moon does not: it looks like a flat
  disk. Its ground is dust, which sends light back to where it came from. Exercise 5 tries it.
- **The Milky Way**, and all stars that are too faint for the catalogue.

## Summary

- Sunlight gets weaker with the square of the distance: 130,000 lux at the Earth, 146 at Neptune.
  The disk of the Sun gets smaller, not darker.
- An exposure multiplies the light, so that white paper in the sunlight is white in the picture.
- Without a sky there is no ambient light. Shadows are black, with a soft edge, because the Sun is a
  disk.
- One lamp cannot light a solar system. A material of our own computes the light for every body.
- Five magnitudes are a factor of 100. A screen has to flatten this.
- Forty thousand stars are one mesh, with directions instead of places.

## Exercises

1. How much light do all the stars together give, compared with the full Moon? *Hint:* `light` gives
   the light of a star compared with one of magnitude 0, which sends 2.54 · 10⁻⁶ lux.
2. Why are our new moons always late? *Hint:* the light of the Sun needs 499 seconds and that of the
   Moon 1.3. How far does the Moon move ahead of the Sun in this time, and what does `ch21_phases`
   know about it?
3. `globes.rs` says that the disk of the Sun has a luminance of 1.9 · 10⁹ candela per square meter.
   Compute this number from the 130,000 lux. Why is it the same for Neptune? *Hint:* luminance is
   the light divided by the size of the source in the sky.
4. How long is the umbra of the Moon? Does it always reach the Earth? *Hint:* the distance of the
   Moon at new moon is between 356,500 and 406,700 kilometers, and that of the Sun between 0.983 and
   1.017 AU.
5. Make the full Moon flat. Astronomers use the formula $\mu_0/(\mu_0 + \mu)$ for dusty ground,
   where $\mu_0$ is the cosine of the angle to the Sun and $\mu$ that of the angle to the observer.
   Put it into the shader in place of `lit`. *Hint:* `view.world_position` is the place of the
   camera, and for a full Moon $\mu_0$ and $\mu$ are equal.
