# Chapter 9 · Drawing a Planet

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
/// Places the tiles around the camera, and tells them where the Sun is.
fn place(
    clock: Res<Clock>,
    eye: Res<Eye>,
    sunlight: Sunlight,
    planets: Query<(Entity, &State, &Rotation, &Land, Option<&Overcast>)>,
    mut tiles: Query<(&PieceOf, &mut Transform)>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    for (entity, state, rotation, land, overcast) in &planets {
        let surface = Light::default();
        let ceiling = |overcast| Ceiling::new(overcast, rotation, clock.date());
        let country = Country {
            light: sunlight.on(entity, false, surface).unwrap_or(surface),
            ceiling: overcast.map_or(Ceiling::CLEAR, ceiling),
            center: frame::relative(state.position, eye.0),
            radius: land.stock.radius as f32,
        };
        if let Some(mut buffer) = buffers.get_mut(&land.country) {
            *buffer = country.buffer();
        }
        let attitude = rotation.0.attitude_at(clock.date());
        let rotation = frame::rotation(attitude);
        for piece in land.ready() {
            if let Ok((piece, mut transform)) = tiles.get_mut(piece.entity) {
                let middle = state.position + attitude * piece.middle;
                transform.translation = frame::relative(middle, eye.0);
                transform.rotation = rotation;
            }
        }
    }
}
```

The tiles are independent. Each has a `Transform` of its own, as if it were a ship. The planet has
no mesh any more. (The `ceiling` is the layer of clouds. It is the subject of Chapter 15.)

`ch09_mesh` measures both kinds of rounding, and one more error, for the tiles around the runway of
the Kennedy Space Center:

```text
errors in meters
level   cell   flat cells   32 bits from the center   from the tile
    4 625472   13632.9077                    0.3431        0.347744
    6 156368     852.8058                    0.3431        0.148983
    8  39092      49.3713                    0.2764        0.041185
   10   9773       2.9608                    0.2790        0.009652
   12   2443       0.1851                    0.2737        0.002147
   14    611       0.0115                    0.2773        0.000633
   16    153       0.0007                    0.2761        0.000132
   18     38       0.0000                    0.2771        0.000043
   20     10       0.0000                    0.2759        0.000009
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
/// The ground of a tile, ready to be drawn. Directions are in the axes of the body.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    /// The middle of the tile, in meters from the center of the body.
    pub middle: DVec3,
    /// The points, row by row from the north, in meters from the middle of the tile.
    pub points: Vec<DVec3>,
    /// The direction away from the ground at each point.
    pub normals: Vec<DVec3>,
    /// Where each point is on the picture of the tile: from 0 in the west to 1 in the
    /// east, and from 0 in the north to 1 in the south.
    pub on_picture: Vec<[f64; 2]>,
}

impl Patch {
    /// The cells of a patch from one edge to the other.
    pub const CELLS: u32 = 32;
    /// The points in a row. The first and the last one belong to the skirt.
    const ROW: u32 = Self::CELLS + 3;

    /// The ground of a tile on a body with this radius in meters. Without heights it is
    /// as smooth as a ball.
    pub fn new(tile: Tile, radius: f64, heights: Option<&Heights>) -> Self {
        let size = Tile::size(tile.level);
        let [west, south] = tile.southwest();
        let at = |[right, down]: [f64; 2], height: f64| Place {
            longitude: (west + right * size).to_radians(),
            latitude: (south + (1.0 - down) * size).to_radians(),
            radius: radius + height,
        };
        let middle = DVec3::from(at([0.5; 2], 0.0));
        // The skirt hangs down as far as a cell is wide.
        let skirt = size.to_radians() * radius / f64::from(Self::CELLS);
        let mut patch = Self {
            middle,
            points: Vec::new(),
            normals: Vec::new(),
            on_picture: Vec::new(),
        };
        for (row, column) in (0..Self::ROW)
            .flat_map(|row| (0..Self::ROW).map(move |column| (row, column)))
        {
            // The points of the skirt are below those of the edge.
            let on_picture = [column, row].map(|index| {
                let step = index.saturating_sub(1).min(Self::CELLS);
                f64::from(step) / f64::from(Self::CELLS)
            });
            let is_skirt = [column, row]
                .iter()
                .any(|index| [0, Self::ROW - 1].contains(index));
            let place = at(on_picture, 0.0);
            let ground = heights.map(|heights| heights.ground(place, radius));
            let ground = ground.unwrap_or_default();
            let depth = if is_skirt { skirt } else { 0.0 };
            let point = at(on_picture, ground.elevation - depth);
            patch.points.push(DVec3::from(point) - middle);
            let normal = place.horizon().rotation * ground.normal;
            patch.normals.push(normal);
            patch.on_picture.push(on_picture);
        }
        patch
    }

    /// The corners of all triangles, as numbers of points. From outside, the points of
    /// each triangle go around it to the left, as east goes on to north.
    pub fn triangles() -> impl Iterator<Item = [u32; 3]> {
        let cells = Self::ROW - 1;
        (0..cells * cells).flat_map(move |cell| {
            let northwest = cell / cells * Self::ROW + cell % cells;
            let [northeast, southwest, southeast] =
                [1, Self::ROW, Self::ROW + 1].map(|step| northwest + step);
            [
                [northwest, southwest, northeast],
                [northeast, southwest, southeast],
            ]
        })
    }
}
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
/// Whether the planet itself hides a tile, with all mountains that may be on it.
pub fn is_behind_horizon(&self, tile: Tile) -> bool {
    let to_horizon = |height: f64| {
        let height = height.max(0.0);
        (self.ground / (self.ground + height)).acos()
    };
    // Nobody is lower than the top of the grass.
    let eye = to_horizon((self.eye.length() - self.ground).max(1.0));
    self.angle_to(tile) > (eye + to_horizon(self.highest)).min(FRAC_PI_2)
}
```

`highest` is `MaxElevation` from the file of the planet, 9 kilometers for the Earth. How much does
all this save, and what do the mountains cost?

```text
the way down to the runway
   height   tiles   triangles   without the horizon   behind it by hills
  2000 km     112      258944                   179                    9
   400 km     212      490144                   386                   15
    50 km     378      873936                   671                   37
    10 km     525     1213800                   881                   81
     1 km     721     1666952                  1127                  165
   0.1 km     704     1627648                  1133                  300
 0.002 km     690     1595280                  1133                  531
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
/// The same position, or one above the ground if a planet is in the way.
fn lifted(&self, position: DVec3) -> DVec3 {
    /// In meters.
    const LOWEST: f64 = 1.5;
    let near = self.worlds.iter().find_map(|world| {
        let (planet, state, Rotation(spin), &Radius(radius), _) = world;
        let away = position - state.position;
        // No mountain is higher than a hundredth of the radius, except on small
        // moons.
        let is_near = away.length() < radius + (0.01 * radius).max(30e3);
        is_near.then_some((planet, state.position, spin, radius, away))
    });
    let Some((planet, center, spin, radius, away)) = near else {
        return position;
    };
    let attitude = spin.attitude_at(self.clock.date());
    let place = Place::from(attitude.inverse() * away);
    let lowest = radius + self.elevation(planet, place) + LOWEST;
    let lifted = Place {
        radius: place.radius.max(lowest),
        ..place
    };
    center + attitude * DVec3::from(lifted)
}
```

## One shader

Every tile has the same light, that of its planet. If each of them had its own copy of the numbers,
we would send three hundred copies to the graphics card in every frame. So the tiles share one block
of memory there, a *storage buffer*. We write into it once per frame, and all tiles read it:

```rust
/// The ground of a tile.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GroundMaterial {
    /// What all tiles of a planet have in common. It changes with every frame.
    #[storage(0, read_only)]
    country: Handle<ShaderBuffer>,
    /// The colors, with an opacity where water is.
    #[texture(1)]
    #[sampler(2)]
    picture: Handle<Image>,
    /// The lights at night.
    #[texture(3)]
    #[sampler(4)]
    cities: Handle<Image>,
    /// A pattern for the ground close by, and how often it is repeated on the picture.
    #[texture(5)]
    #[sampler(6)]
    grain: Handle<Image>,
    #[uniform(7)]
    repeats: f32,
    /// The clouds above, for their shadows.
    #[texture(8)]
    #[sampler(9)]
    clouds: Handle<Image>,
    #[storage(100, read_only)]
    airs: Handle<ShaderBuffer>,
    #[texture(101, dimension = "2d_array")]
    rays: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    glows: Handle<Image>,
    #[storage(104, read_only)]
    beams: Handle<ShaderBuffer>,
}

/// The light on a planet, and where the planet is.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct Country {
    light: Light,
    ceiling: Ceiling,
    /// The center as seen from the camera, in meters.
    center: Vec3,
    radius: f32,
}

impl Material for GroundMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://orbiter_view/terrain.wesl".into()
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

The shader is the one of Volume 1, Chapter 21, with three additions. (The lines with `air`,
`ceiling` and `embers` are for the sky, the clouds and the red light of an eclipse. Chapters 14 and
15 come back to them, and to `left_by_ships`. `lamplight` is the landing light of a ship, in Volume
4, Chapter 1.)

```rust
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let light = country.light;
    let texel = textureSample(picture, picture_sampler, in.uv);
    let lamps = textureSample(cities, cities_sampler, in.uv).rgb;

    let place = (in.world_position.xyz - country.center) / country.radius;
    let up = normalize(place);
    let to_sun = normalize(light.sun.xyz - place);
    let to_eye = normalize(view.world_position - in.world_position.xyz);

    // The Sun has to be above the horizon, and in front of the slope.
    let sun_up = dot(up, to_sun);
    var day = vec3(smoothstep(-0.005, 0.005, sun_up));
    var sky = vec3(0.0);
    if light.air >= 0 {
        let air = u32(light.air);
        let altitude = length(in.world_position.xyz - country.center) - country.radius;
        day = sunlight(air, altitude, sun_up);
        sky = glow(2 * air + 1, 0.0, 1.0, sun_up);
    }
    let unshaded = day;
    for (var i = 0; i < 4; i++) {
        if light.shades[i].w > 0.0 {
            day *= left_by(light.shades[i], light.sun, place);
        }
    }
    if light.shades[0].w > 0.0 {
        day += unshaded * bent_by(light.shades[0], light.sun, place, light.embers);
    }
    let ceiling = country.ceiling;
    if ceiling.through >= 0.0 && length(place) < 1.0 + ceiling.height {
        // A ray of the Sun comes through a hole in the clouds or not. What the clouds
        // take away arrives from the whole sky, as far as it comes through.
        let distance = length(in.world_position.xyz - view.world_position) / country.radius;
        let toward_sun = crossing(ceiling.height, place, to_sun);
        let cover = opacity(
            ceiling, toward_sun, distance, clouds, clouds_sampler, grain, grain_sampler,
        );
        let above = up * (1.0 + ceiling.height);
        let wide = 20.0 * ceiling.height;
        let gray = opacity(
            ceiling, above, wide, clouds, clouds_sampler, grain, grain_sampler,
        );
        sky = mix(sky, ceiling.through * (max(sun_up, 0.0) * day + sky), gray);
        day *= 1.0 - cover;
    }
    // Spots of some meters and of some hundred, which no satellite has seen. In the
    // distance the smaller copies of the pattern are gray, and it disappears by itself.
    let near = textureSample(grain, grain_sampler, in.uv * repeats).r;
    let far = textureSample(grain, grain_sampler, in.uv * repeats / 16.0).r;
    let spots = 1.0 + 0.9 * (near - 0.5) + 0.5 * (far - 0.5);

    let slope = normalize(in.world_normal);
    day *= left_by_ships(in.world_position, slope, in.position.xy);
    // The opacity of the picture says where the sea is.
    let sea = texel.a;
    let ground = texel.rgb * mix(spots, 1.0, 0.7 * sea) / PI;
    let surface = mix(slope, up, sea);
    // A steep slope sees less of the sky.
    let open = 0.5 + 0.5 * dot(surface, up);
    let facing = max(dot(surface, to_sun), 0.0) * day + open * sky;
    let mirrored = sea * glitter(up, to_sun, to_eye) * day;

    // The camera is set for daylight, in which no lamp of a city would be visible.
    let night = 1.0 - smoothstep(-0.1, 0.05, sun_up);
    let color = light.illuminance * ground * facing * view.exposure
        + on_film(light.illuminance * mirrored)
        + lamps * night * 0.3
        + texel.rgb * mix(spots, 0.2, sea) * lamplight(in.world_position.xyz, surface);
    return vec4(seen(color, in.world_position.xyz, in.position.xy), 1.0);
}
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
\sigma^2 = 0.003 + 0.00512\thinspace  W .
$$

Oceanographers use this formula to this day, to measure the wind from satellites. For 5 m/s it gives
0.029, a typical slope of 10 degrees.

```rust
/// The mean square of the slope of the waves in a wind of 5 m/s (Cox and Munk, 1954).
const WAVES: f32 = 0.003 + 0.00512 * 5.0;

/// The part of the sunlight that the waves of the sea throw into a direction, per
/// steradian. All directions have the length 1.
fn glitter(up: vec3<f32>, to_sun: vec3<f32>, to_eye: vec3<f32>) -> f32 {
    // Only the faces of the waves that look to the middle between the two are bright.
    let middle = normalize(to_sun + to_eye);
    let upright = max(dot(up, middle), 0.01);
    let slope = 1.0 / (upright * upright) - 1.0;
    let faces = exp(-slope / WAVES) / (PI * WAVES * pow(upright, 4.0));
    // Water throws back 2 percent of the light that comes from above, and all of the
    // light that comes from the side.
    let reflected = 0.02 + 0.98 * pow(1.0 - max(dot(to_eye, middle), 0.0), 5.0);
    return faces * reflected / (4.0 * max(dot(up, to_eye), 0.05));
}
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
/// Two neighbors have the same points on their common edge.
#[test]
fn neighbors_meet() {
    let tile = Tile::at(-80.7, 28.6, 12);
    let east = Tile {
        column: tile.column + 1,
        ..tile
    };
    let [left, right] = [tile, east].map(|tile| Patch::new(tile, RADIUS, None));
    for row in 1..=Patch::CELLS + 1 {
        let [first, last] = [1, Patch::CELLS + 1]
            .map(|column| (row * Patch::ROW + column) as usize);
        let from = left.middle + left.points[last];
        let to = right.middle + right.points[first];
        assert!(from.distance(to) < 1e-6);
    }
}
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
