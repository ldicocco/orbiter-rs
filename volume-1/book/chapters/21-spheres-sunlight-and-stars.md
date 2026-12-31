# Chapter 21 · Spheres, Sunlight and Stars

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
/// The sunlight at a distance of one astronomical unit, in lux.
pub const SUNLIGHT: f64 = 130_000.0;

/// The light that falls on a surface facing the Sun, in lux.
pub fn illuminance(distance: f64) -> f64 {
    SUNLIGHT * (ASTRONOMICAL_UNIT / distance).powi(2)
}
```

```text
Sunlight on 12 August 2026
            distance        light   the Sun is   exposure
                  AU          lux  wide, in '      value
Mercury        0.309      1358781        103.4       18.5
Venus          0.727       245814         44.0       16.0
Earth          1.013       126581         31.6       15.0
Mars           1.494        58255         21.4       13.9
Vesta          2.411        22358         13.3       12.5
Jupiter        5.290         4645          6.0       10.3
Saturn         9.450         1456          3.4        8.6
Uranus        19.450          344          1.6        6.5
Neptune       29.879          146          1.1        5.3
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
/// Opens or closes the camera until a white surface that faces the Sun here is just
/// white in the picture.
///
/// In the evening the camera opens as our eyes do: by far not enough to make the night as
/// bright as the day.
fn expose(
    eye: Res<Eye>,
    stars: Query<&State, (With<Celestial>, Without<Orbits>)>,
    daylights: Daylights,
    shutter: Res<Shutter>,
    mut camera: Single<&mut Exposure, With<Camera3d>>,
) {
    /// By how many steps the camera opens when there is only half of the light.
    const ADAPTION: f64 = 0.4;
    /// By how many steps it opens because meadows are darker than paper.
    const GREENER: f64 = 0.5;
    /// The part of the sunlight below which it opens no further.
    const DARKEST: f64 = 1e-4;
    let Some(sun) = stars.iter().next() else {
        return;
    };
    let away = sun.position - eye.0;
    let to_sun = away.normalize_or(DVec3::X);
    let light = daylights.at(eye.0, to_sun);
    let up = light.up.dot(to_sun);
    let here = brightness(light.sky + light.ray * up.max(0.0)).clamp(DARKEST, 1.0);
    // High above the ground there is always some sunlit land or cloud in view. Deep in
    // the air there is more gray and green to see than white.
    let steps = (GREENER - ADAPTION * here.log2()) * light.depth;
    let steps = steps + shutter.0;
    camera.ev100 = exposure_value(illuminance(away.length())) - steps as f32;
}

/// The exposure value with which a white surface in this light, in lux, becomes white.
fn exposure_value(illuminance: f64) -> f32 {
    // White paper sends the light back in all directions: one part in π to the camera.
    let luminance = illuminance / PI;
    // Bevy divides by 1.2 · 2^EV.
    (luminance / 1.2).log2() as f32
}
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
L = \frac{E}{\pi}\thinspace  a\thinspace  \max(0,\ \mathbf{n} \cdot \mathbf{s})
$$

Here $a$ is the **albedo**, the part of the light that the ground sends back.

On the Earth, this formula would give terrible pictures. There, a wall in the shadow still gets
10,000 lux or more, because the blue sky shines on it. Most engines have an *ambient light* for this
purpose, which makes everything a bit gray. In space there is no sky. What can shine into a shadow
is the ground of a planet nearby. The full Earth gives the Moon 13 lux:

```text
Light from a full disk, in lux
the Moon, on the Earth     0.32
the Earth, on the Moon    13.21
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
/// The part of a disk that another one in front of it covers. All three numbers are
/// angles, as an observer sees them: between the two centers, and the radii of the disk
/// behind and of the one in front.
pub fn covered(apart: f64, behind: f64, front: f64) -> f64 {
    if apart >= behind + front {
        return 0.0;
    }
    if apart <= (front - behind).abs() {
        // One is entirely inside the other.
        return (front / behind).powi(2).min(1.0);
    }
    // The two circles cross in two points. The line between them cuts off a segment of each
    // disk, and the two segments together are what is covered.
    let segment = |radius: f64, other: f64| {
        let middle = (apart.powi(2) + radius.powi(2) - other.powi(2)) / (2.0 * apart);
        let half_angle = (middle / radius).clamp(-1.0, 1.0).acos();
        radius.powi(2) * (half_angle - half_angle.sin() * half_angle.cos())
    };
    (segment(behind, front) + segment(front, behind)) / (PI * behind.powi(2))
}

/// A ball in space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ball {
    /// The place of its center.
    pub position: DVec3,
    /// Its radius.
    pub radius: f64,
}

impl Ball {
    /// The angle from the center of the ball to its edge, as seen from a place outside.
    pub fn angular_radius(&self, from: DVec3) -> f64 {
        (self.radius / self.position.distance(from)).min(1.0).asin()
    }

    /// The part of this ball that another one hides from an observer.
    pub fn covered_by(&self, front: Ball, observer: DVec3) -> f64 {
        let [to_self, to_front] = [self, &front].map(|ball| ball.position - observer);
        if to_front.length_squared() > to_self.length_squared() {
            return 0.0;
        }
        // The angle between two almost equal directions, without an arc cosine near 1.
        let apart = to_self
            .cross(to_front)
            .length()
            .atan2(to_self.dot(to_front));
        covered(
            apart,
            self.angular_radius(observer),
            front.angular_radius(observer),
        )
    }
}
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
/// How many balls can cast a shadow on another one at the same time. Jupiter has four
/// large moons.
const SHADES: usize = 4;
/// The number of colors between the middle and the edge of a shadow.
const EMBERS: usize = 16;

/// The surface of a globe or of rings.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GlobeMaterial {
    #[uniform(0)]
    light: Light,
    #[texture(1)]
    #[sampler(2)]
    map: Handle<Image>,
    /// The rings around a planet, for their shadow on it.
    #[texture(3)]
    #[sampler(4)]
    bands: Handle<Image>,
    #[storage(100, read_only)]
    airs: Handle<ShaderBuffer>,
    #[texture(101, dimension = "2d_array")]
    rays: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    glows: Handle<Image>,
    alpha_mode: AlphaMode,
}

/// Everything about the light on one body. Lengths are in its radii, seen from its
/// center.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub(crate) struct Light {
    /// The place of the Sun, and its radius.
    pub(crate) sun: Vec4,
    /// The places and radii of the balls that cast a shadow. A radius of 0 is no ball.
    pub(crate) shades: [Vec4; SHADES],
    /// The color, which is multiplied with that of the map.
    color: Vec3,
    /// The light on a surface that faces the Sun, in lux.
    pub(crate) illuminance: f32,
    /// The axis of rings.
    axis: Vec3,
    /// The light that the body sends out itself, in candela per square meter.
    glow: f32,
    /// The outer and the inner edge of rings. For a globe both are 1.
    edges: Vec2,
    /// The outer and the inner edge of the rings around a globe, or 0 if there are none.
    rings: Vec2,
    /// The light that the air of the first of the `shades` bends into its shadow, from
    /// the middle of the shadow to its edge.
    embers: [Vec4; EMBERS],
    /// The number of the body in [`Skies`], or −1 if it has no air.
    pub(crate) air: i32,
}

impl GlobeMaterial {
    fn new(light: Light, map: Handle<Image>, airs: &Airs) -> Self {
        let Airs {
            airs, rays, glows, ..
        } = airs.clone();
        Self {
            light,
            bands: map.clone(),
            map,
            airs,
            rays,
            glows,
            alpha_mode: AlphaMode::Opaque,
        }
    }
}

impl Material for GlobeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://orbiter_view/globe.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        self.alpha_mode
    }

    /// Shadows are computed, not drawn.
    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }
}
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
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSample(map, map_sampler, in.uv);
    let color = light.color * texel.rgb;
    let scene = in.world_position.xyz;
    let point = in.position.xy;
    if light.glow > 0.0 {
        let glowing = min(color * light.glow * view.exposure, vec3(BRIGHTEST));
        return vec4(seen(glowing, scene, point), 1.0);
    }

    // The mesh has the direction from the center as its normal.
    let vertical = normalize(in.world_normal);
    let place = vertical * mix(light.edges.x, light.edges.y, in.uv.y);
    let to_sun = normalize(light.sun.xyz - place);
    var lit = vec3(max(dot(vertical, to_sun), 0.0));
    if light.air >= 0 {
        // The Sun through the air, and the light of the sky.
        let air = u32(light.air);
        let sun_up = dot(vertical, to_sun);
        lit = lit * sunlight(air, 0.0, sun_up) + glow(2 * air + 1, 0.0, 1.0, sun_up);
    }
    if light.edges.x != light.edges.y {
        // Rings are a cloud of ice. It is brighter on the side of the Sun, and some of
        // the light comes through.
        let to_camera = view.world_position - in.world_position.xyz;
        let same_side = dot(light.axis, to_sun) * dot(light.axis, to_camera) > 0.0;
        lit = vec3(select(0.3, 1.0, same_side));
    }
    let unshaded = lit;
    for (var i = 0; i < 4; i++) {
        if light.shades[i].w > 0.0 {
            lit *= left_by(light.shades[i], light.sun, place);
        }
    }
    if light.shades[0].w > 0.0 {
        lit += unshaded * bent_by(light.shades[0], light.sun, place, light.embers);
    }
    lit *= left_by_rings(place, to_sun);
    let luminance = color * light.illuminance * lit / PI;
    return vec4(seen(luminance * view.exposure, scene, point), texel.a);
}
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
/// The angle from the center of a ball to its edge, as seen from a place at this
/// distance.
fn angular_radius(radius: f32, distance: f32) -> f32 {
    return asin(min(radius / distance, 1.0));
}

/// The area that a line cuts off from a disk. The line is `middle` away from its
/// center, and `half_chord` is half of its length inside the disk.
fn segment(radius: f32, middle: f32, half_chord: f32) -> f32 {
    return radius * radius * atan2(half_chord, middle) - middle * half_chord;
}

/// The part of the Sun that a ball in front of it covers: `covered` in sunlight.rs, in
/// radii of the Sun's disk, and with an arc tangent, which keeps its digits in an f32.
fn covered(apart: f32, front: f32) -> f32 {
    if apart >= 1.0 + front {
        return 0.0;
    }
    if apart <= abs(front - 1.0) {
        return min(front * front, 1.0);
    }
    let middle = (apart * apart + 1.0 - front * front) / (2.0 * apart);
    let half_chord = sqrt(max(1.0 - middle * middle, 0.0));
    let both = segment(1.0, middle, half_chord)
        + segment(front, apart - middle, half_chord);
    return both / PI;
}

/// The part of the sunlight that a ball leaves.
fn left_by(ball: vec4<f32>, sun: vec4<f32>, place: vec3<f32>) -> f32 {
    let to_ball = ball.xyz - place;
    let to_sun = sun.xyz - place;
    let apart = atan2(length(cross(to_ball, to_sun)), dot(to_ball, to_sun));
    let front = angular_radius(ball.w, length(to_ball));
    let behind = angular_radius(sun.w, length(to_sun));
    return 1.0 - covered(apart / behind, front / behind);
}
```

In Rust we had an arc cosine. Here it is an arc tangent, for the reason that you know from Chapter
7: near 1 the arc cosine loses half of its digits. With `f64` nobody notices. With `f32` one would
see rings of noise in the penumbra of a planet.

### Who stands in the light?

There are 33 balls in our solar system. To ask all of them in every pixel would be a waste, since
almost always the answer is "nobody". So the program finds the candidates once per frame, in `f64`,
and passes at most four of them to the shader:

```rust
impl Ball {
    /// Whether this ball takes light away from a part of another one, on which it casts its
    /// shadow or its half shadow.
    pub fn shades(&self, wall: Ball, sun: Ball) -> bool {
        let to_sun = sun.position - self.position;
        let to_wall = wall.position - self.position;
        let distance = to_sun.length();
        // How far the wall is behind this ball, and how far from the middle of the shadow.
        let behind = -to_wall.dot(to_sun) / distance;
        let beside = (to_wall + to_sun * (behind / distance)).length();
        // The half shadow gets wider, because the Sun is not a point.
        let half_shadow = self.radius + behind * (sun.radius + self.radius) / distance;
        behind > 0.0 && beside < half_shadow + wall.radius
    }
}
```

It checks whether the half shadow of one ball reaches the other. At most new moons it misses the
Earth. Then the list is empty and the shader has nothing to do.

### A map around a ball

The mesh of a ball is a grid of longitudes and latitudes:

```rust
/// A ball with the radius 1, in the frame of the scene. Its picture goes around it as
/// on a globe, from 180 degrees west to 180 degrees east and from the north pole to the
/// south.
fn ball(columns: u32, rows: u32) -> Mesh {
    let part = |index: u32, count: u32| f64::from(index) / f64::from(count);
    let corners =
        (0..=rows).flat_map(|row| (0..=columns).map(move |column| (column, row)));
    let (places, pictures): (Vec<Vec3>, Vec<Vec2>) = corners
        .map(|(column, row)| {
            let [u, v] = [part(column, columns), part(row, rows)];
            let place = Place {
                longitude: (360.0 * u - 180.0).to_radians(),
                latitude: (90.0 - 180.0 * v).to_radians(),
                radius: 1.0,
            };
            (
                frame::direction(place.into()),
                Vec2::new(u as f32, v as f32),
            )
        })
        .unzip();
    let around = columns + 1;
    let triangles = (0..rows).flat_map(|row| {
        (0..columns).flat_map(move |column| {
            let [a, b] = [row, row + 1].map(|row| row * around + column);
            [a, b, a + 1, a + 1, b, b + 1]
        })
    });
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    // The vertical of a ball with radius 1 is the place itself.
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, places.clone())
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, pictures)
    .with_inserted_indices(Indices::U32(triangles.collect()))
}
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
/// The 16 colors of a block of 4 × 4 pixels. It has two colors in 16 bits each, and two
/// bits per pixel that say where between the two its color lies.
fn block_colors(block: &[u8], may_be_clear: bool) -> impl Iterator<Item = [u8; 4]> {
    let word = |at: usize| u32::from(block[at]) | u32::from(block[at + 1]) << 8;
    let [first, second] = [word(0), word(2)];
    // Five bits for red, six for green, five for blue.
    let color = |word: u32| {
        [(word >> 11, 31), (word >> 5 & 63, 63), (word & 31, 31)]
            .map(|(part, largest)| part * 255 / largest)
    };
    let [a, b] = [first, second].map(color);
    let mix = |[p, q]: [u32; 2]| -> [u8; 4] {
        let part = |i: usize| ((a[i] * p + b[i] * q) / (p + q)) as u8;
        [part(0), part(1), part(2), 255]
    };
    let palette = if first > second || !may_be_clear {
        [[1, 0], [0, 1], [2, 1], [1, 2]].map(mix)
    } else {
        // The order of the two colors says that the last one is transparent.
        [mix([1, 0]), mix([0, 1]), mix([1, 1]), [0; 4]]
    };
    let places = word(4) | word(6) << 16;
    (0..16).map(move |pixel| palette[(places >> (2 * pixel) & 3) as usize])
}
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
/// The looks of a body while they are read in the background.
#[derive(Component)]
struct Reading(Task<Looks>);

/// Gives every new body a white ball, and starts to read what belongs on it.
fn dress(
    mut commands: Commands,
    bodies: Query<(Entity, &Name), Added<Celestial>>,
    pictures: Option<Res<Pictures>>,
    shapes: Res<Shapes>,
    airs: Res<Airs>,
    mut materials: ResMut<Assets<GlobeMaterial>>,
) {
    for (entity, name) in &bodies {
        let light = Light {
            color: Vec3::ONE,
            edges: Vec2::ONE,
            ..default()
        };
        let material = GlobeMaterial::new(light, shapes.white.clone(), &airs);
        let material = materials.add(material);
        commands
            .entity(entity)
            .insert((Mesh3d(shapes.ball.clone()), MeshMaterial3d(material)));
        if let Some(Pictures(orbiter)) = pictures.as_deref().cloned() {
            let name = name.to_string();
            let reading = AsyncComputeTaskPool::get().spawn(async move {
                Looks::read(&orbiter, &name).unwrap_or_else(|error| {
                    warn!("{error}");
                    Looks::default()
                })
            });
            commands.entity(entity).insert(Reading(reading));
        }
    }
}

/// Puts the color, the map and the rings on a body as soon as they have been read.
fn wear(
    mut commands: Commands,
    mut bodies: Query<(Entity, &mut Reading, &MeshMaterial3d<GlobeMaterial>)>,
    mut materials: ResMut<Assets<GlobeMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    airs: Res<Airs>,
) {
    for (entity, mut reading, material) in &mut bodies {
        let Some(looks) = block_on(poll_once(&mut reading.0)) else {
            continue;
        };
        commands.entity(entity).remove::<Reading>();
        if let Some(mut material) = materials.get_mut(material) {
            match (&looks.map, looks.color) {
                (Some(map), _) => material.map = images.add(image(map)),
                (None, Some(color)) => {
                    material.light.color = Vec3::from(color.map(|part| part as f32));
                }
                (None, None) => {}
            }
        }
        if let Some(rings) = looks.rings {
            let bands = Picture {
                width: 1,
                height: rings.bands.len(),
                pixels: rings.bands.clone(),
            };
            let edges = Vec2::new(rings.outer as f32, rings.inner as f32);
            let bands = images.add(image(&bands));
            if let Some(mut material) = materials.get_mut(material) {
                material.light.rings = edges;
                material.bands = bands.clone();
            }
            let light = Light {
                color: Vec3::ONE,
                edges,
                ..default()
            };
            let material = GlobeMaterial {
                alpha_mode: AlphaMode::Blend,
                ..GlobeMaterial::new(light, bands, &airs)
            };
            commands.entity(entity).with_child((
                RingsOf(entity),
                // Even if tiles are drawn instead of the ball.
                Visibility::Visible,
                Mesh3d(meshes.add(disk(&rings, 512))),
                MeshMaterial3d(materials.add(material)),
            ));
        }
    }
}

/// Rings, and the planet around which they are.
#[derive(Component)]
struct RingsOf(Entity);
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
Stars, down to a magnitude
magnitude    number   light of one   on the screen
        0         4        1.00000            1.00
        2        49        0.15849            1.00
        4       518        0.02512            0.47
        6      5041        0.00398            0.22
        8     41394        0.00063            0.10
       10    107883        0.00010            0.00
```

If the screen showed the true light, there would be a few white points and nothing else, because a
star of magnitude 6 has only a 250th of the light of one with magnitude 0. Our eyes do not work like
that. Their answer is closer to a logarithm. The original therefore makes the slope gentler, and so
do we:

![The light of the stars, and how bright the screen shows them. A star of magnitude 8 has 250 times less light than one of magnitude 2, and is drawn 10 times darker.](../images/ch21-stars.svg)

```rust
/// How bright stars are drawn. C++: `StarRenderPrm`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StarBrightness {
    /// Stars up to this magnitude are as bright as possible.
    pub brightest: f64,
    /// Stars from this magnitude on are not drawn.
    pub faintest: f64,
    /// How bright the faintest of them is.
    pub smallest: f64,
}

impl Default for StarBrightness {
    fn default() -> Self {
        Self {
            brightest: 2.0,
            faintest: 8.0,
            smallest: 0.1,
        }
    }
}

impl StarBrightness {
    /// The red, green and blue light of a star on the screen, each from 0 to 1.
    /// C++: `CelestialSphere::StarData2RenderData`.
    pub fn color(&self, star: &Star) -> [f64; 3] {
        let slope = -self.smallest.ln() / (self.faintest - self.brightest);
        let brightness = (-(star.magnitude - self.brightest) * slope).exp();
        let brightness = brightness.max(self.smallest).min(1.0);

        let spectrum = f64::from(star.spectrum);
        // From `low` to `high` while the spectrum goes from `from` to `to`.
        let between = |[from, to]: [f64; 2], [low, high]: [f64; 2]| {
            low + (spectrum - from) / (to - from) * (high - low)
        };
        let red = between([0.0, 25.0], [0.75, 1.0]).min(1.0);
        let green = between([0.0, 20.0], [0.85, 1.0])
            .min(between([50.0, 70.0], [1.0, 0.75]))
            .min(1.0);
        let blue = between([30.0, 70.0], [1.0, 0.6]).min(1.0);

        // A colored star has as much light as a white one, unless a color would exceed 1.
        let largest = red.max(green).max(blue);
        let scale = (3.0 / (red + green + blue)).min(1.0 / (brightness * largest));
        [red, green, blue].map(|part| (brightness * scale * part).min(1.0))
    }
}
```

The second half gives them a color. Hot stars are blue and cool ones red, and the catalogue has the
class of every spectrum.

### One mesh for all

Bevy could have an entity for each star. 41,000 entities are not a problem for an ECS. But every
star would want to be drawn, sorted and moved, sixty times per second, and the stars do none of
that. So they are one single mesh, made once:

```rust
/// One mesh for all stars. The four corners of a star have the same place, its direction,
/// and the graphics card moves them apart by some pixels.
fn sky(stars: &[Star], brightness: &StarBrightness) -> Mesh {
    const CORNERS: [Vec2; 4] = [
        Vec2::new(-1.0, -1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, 1.0),
    ];
    // The catalogue begins with the brightest star.
    let count = stars.partition_point(|star| star.magnitude < brightness.faintest);
    let mut places = Vec::with_capacity(4 * count);
    let mut colors = Vec::with_capacity(4 * count);
    for star in &stars[..count] {
        let color = brightness.color(star).map(|part| part as f32);
        places.extend([frame::direction(star.direction); 4]);
        // The brightest stars are a little larger, because no point can be brighter
        // than white.
        let size = 1.0 + 0.4 * (brightness.brightest - star.magnitude).max(0.0) as f32;
        colors.extend([Vec3::from(color).extend(size); 4]);
    }
    let squares = (0..count as u32)
        .flat_map(|star| [0, 1, 2, 2, 3, 0].map(|corner| 4 * star + corner));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, CORNERS.repeat(count))
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(squares.collect()))
}
```

A star is a square of four corners, and all four are at the same place. Such a square has no area.
The graphics card pulls the corners apart, by some pixels and not by some meters, so the stars have
the same size on the screen, whatever the field of view:

```rust
@vertex
fn vertex(star: Vertex) -> Spot {
    // A direction has no place, so its fourth coordinate is 0: moving the camera changes
    // nothing, and only turning it does.
    var position = view.clip_from_world * vec4(star.position, 0.0);
    // The farthest depth there is.
    position.z = 0.0;
    // Division by w comes later, so the size in the picture is multiplied by it.
    let height = view.viewport.w;
    let radius = max(SIZE * height / 1000.0, 1.5) * star.color.a;
    position += vec4(star.uv * 2.0 * radius / view.viewport.zw * position.w, 0.0, 0.0);
    // Near the horizon the air makes stars faint and red.
    let color = star.color.rgb * visible * left_from(normalize(star.position));
    return Spot(position, star.uv, color);
}

@fragment
fn fragment(spot: Spot) -> @location(0) vec4<f32> {
    let light = exp(-4.0 * dot(spot.corner, spot.corner));
    return vec4(spot.color * light, 0.0);
}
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
/// The light of a star with magnitude 0, in lux.
const MAGNITUDE_0: f64 = 2.54e-6;
// A pixel of a picture with 900 lines and a field of view of 50 degrees.
let pixel = (2.0 * 25_f64.to_radians().tan() / 900.0).powi(2);
let paper = SUNLIGHT / PI;
println!("\nIn a photograph in which white paper in the sunlight is white");
for (name, magnitude) in [("Sirius", stars[0].magnitude), ("a faint star", 6.0)] {
    let luminance = MAGNITUDE_0 * light(magnitude) / pixel;
    println!(
        "{name:<12} is {:.0e} of white. Expose {:.0e} times longer!",
        luminance / paper,
        paper / luminance
    );
}
```

```text
In a photograph in which white paper in the sunlight is white
Sirius       is 2e-4 of white. Expose 5e3 times longer!
a faint star is 2e-7 of white. Expose 4e6 times longer!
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
/// The Sun, the Earth and the Moon.
struct Trio {
    almanac: Almanac,
    /// Their numbers in the catalogue.
    bodies: [usize; 3],
}

impl Trio {
    /// How far the Moon is ahead of the Sun in the sky of the Earth, as an angle along the
    /// ecliptic, and the part of the Moon that is lit.
    fn moon_at(&self, date: f64) -> (f64, f64) {
        let states = self.almanac.states_at(date);
        let [sun, earth, moon] = self.bodies.map(|body| states[body].position);
        let [to_sun, to_moon] =
            [sun, moon].map(|body| Place::from(body - earth).longitude);
        let lit = lit_part(phase_angle(moon, sun, earth));
        ((to_moon - to_sun).rem_euclid(TAU), lit)
    }

    /// The date near `guess` at which the Moon is `angle` ahead of the Sun.
    fn date_of(&self, angle: f64, guess: f64) -> f64 {
        /// The days from one new moon to the next, on average.
        const MONTH: f64 = 29.530_59;
        let mut date = guess;
        // The Moon is never much faster or slower than on average, so every correction is
        // at least five times smaller than the one before.
        for _ in 0..20 {
            let missing = angle - self.moon_at(date).0;
            let missing = missing - (missing / TAU).round() * TAU;
            date += missing / TAU * MONTH;
        }
        date
    }
}
```

```text
Tue Dec 29 18:00:00 2026 UT
The Moon is 257 degrees ahead of the Sun, and 61 % of it is lit.

                          observatory  difference      lit
new   Jan 18 19:52:46 2026  19:52   +0.77 min   0.09 %
new   Feb 17 12:01:56 2026  12:01   +0.94 min   0.01 %
new   Mar 19 01:24:18 2026  01:23   +1.32 min   0.02 %
new   Apr 17 11:52:33 2026  11:52   +0.56 min   0.12 %
new   May 16 20:01:46 2026  20:01   +0.77 min   0.19 %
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
