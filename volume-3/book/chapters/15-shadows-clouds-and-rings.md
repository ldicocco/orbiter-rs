# Chapter 15 · Shadows, Clouds and Rings

Every ninety minutes the space station flies into the night. It takes eight seconds. The Sun touches
the edge of the Earth, turns orange, then red, and is gone. For these eight seconds a simulator has
to know how much of a disk is behind another disk, and what color the rest has.

On 3 March 2026 the same thing happened to the Moon. It took an hour and not eight seconds, and at
the end the Moon was not black. It was red, in the middle of a shadow in which there is no Sun at
all. Where did the light come from?

This chapter is about everything that stands in the way of light: planets, clouds, rings, and at
last the ship itself, which would like to see its own shadow on the runway.

**In this chapter you will learn:**

- how the light goes away when a ship flies into the night, and how good the simple formula of the
  original is
- why an eclipsed Moon is red, and how to compute it
- how a layer of clouds is drawn from above, from below and from inside, with one map
- how rings and planets cast shadows on each other
- how the shadow of a ship reaches the ground in a world that is 12,000 kilometers wide

![A Delta-glider over the ocean. The clouds are a map around the Earth, seven kilometers above the ground.](../images/screens/ch15-clouds.png)

## The last eight seconds

![The shadow of a planet. In the umbra the Sun is hidden completely, in the penumbra partly, and behind the tip a ring of the Sun remains.](../images/ch15-umbra.svg)

Volume 1, Chapter 21 did the geometry. Seen from the ship, the Sun and the planet are disks with the
angular radii

$$
\alpha_s = \arcsin\frac{R_s}{d_s}, \qquad \alpha_p = \arcsin\frac{R_p}{d_p},
$$

and their centers are the angle $\theta$ apart. There is full light for
$\theta \geq \alpha_p + \alpha_s$ and none for $\theta \leq \alpha_p - \alpha_s$. In between, our
function `covered` computes the area of two overlapping disks. The original draws a straight line:

$$
f = \frac{\theta + \alpha_s - \alpha_p}{2\alpha_s}.
$$

```rust
/// The part of the Sun that is left behind a larger disk, as the original estimates it: a
/// straight line from nothing to everything. C++: `Vessel::IlluminationFactor`.
fn straight(apart: f64, behind: f64, front: f64) -> f64 {
    ((apart + behind - front) / (2.0 * behind)).clamp(0.0, 1.0)
}
```

![The part of the Sun that is visible during an eclipse: the straight line of the original, the Sun behind the edge of a planet, and the Sun behind a Moon that looks as large.](../images/ch15-overlap.svg)

How large is the mistake? The program for this chapter follows a ship at 400 kilometers. At second 0
the last piece of the Sun disappears:

```text
into the night at 400 km: how much of the sunlight is left
  seconds   Sun over   straight    exact    through the air
            the edge       line     area      red     blue
    -20        1.03°      1.000    1.000    0.976    0.869
    -18        0.90°      1.000    1.000    0.897    0.770
    -16        0.77°      1.000    1.000    0.760    0.618
    -14        0.64°      1.000    1.000    0.602    0.417
    -12        0.51°      1.000    1.000    0.500    0.210
    -10        0.38°      1.000    1.000    0.418    0.061
     -8        0.25°      0.975    0.993    0.314    0.007
     -6        0.12°      0.731    0.784    0.191    0.001
     -4       -0.01°      0.487    0.484    0.076    0.000
     -2       -0.14°      0.244    0.189    0.011    0.000
      0       -0.27°      0.000    0.000    0.000    0.000
```

The straight line is wrong by 6 percent of the full light at most, for a second or two. The original
needs it only for the tiny push of the sunlight on a ship, and there it is more than good enough.

The last two columns are the news of Chapter 14. The Sun is still a whole disk when its light begins
to come through the air. Twelve seconds before the end, half of the red light is left and a fifth of
the blue. So the sunset of an astronaut is longer than eight seconds, and it is over in color before
it is over in geometry. The ship in our scene goes through all these colors, because its lamp asks
the air of the Earth (Chapter 14).

## A red Moon

Now the shadow is in place, and it is too dark. Behind the Earth there would be nothing, and the
Moon would disappear on 3 March 2026 for almost an hour.

What is missing is in the list of what Chapter 14 left out: air bends light. A ray that comes in
from space and just misses the ground goes through ever denser air until its lowest point, and then
through ever thinner air again. All the way it is bent toward the Earth, like in a lens. For a
density that falls by the factor $e$ over the height $H$, the whole angle is

$$
\delta(h) = (n - 1)\thinspace  e^{-h/H} \sqrt{\frac{2\pi R}{H}},
$$

with the refractive index $n$ of the air on the ground, which is already in our table of gases.

```rust
impl Mixture {
    /// The angle by which a ray is bent toward the planet on its whole way through the
    /// air, if its lowest point has this altitude.
    pub fn bending(&self, lowest: f64) -> f64 {
        let Spread::Thinning(height) = self.parts[0].spread else {
            return 0.0;
        };
        // The air is densest at the lowest point. This is what the integral along a line
        // gives for a density that thins out with the height.
        let along = (TAU * self.radius / height).sqrt();
        self.refractivity * (-lowest / height).exp() * along
    }
}
```

At the ground this is a bit more than a degree, for a ray that goes in and out again. The Earth has
a radius of 0.95 degrees as seen from the Moon. So a ray at the edge of the Earth can be bent far
enough to hit the middle of the shadow.

![Light bent by the air of the Earth. The lowest rays are bent most and reach the Moon. They are red, because they had the longest way through dense air. The drawing is not to scale.](../images/ch15-red.svg)

An astronaut who stands on the Moon at that time sees a black Earth with a thin red ring. It is
every sunrise and every sunset of the Earth at the same moment, and together they light the Moon.

How bright is the ring? Here a law of optics helps: *a surface looks as bright through a lens as
without it*. A lens can only make it look larger or smaller. So we cut the edge of the Earth into
thin rings and ask three questions for each: how large is it in the sky, in which part of it does
one see a piece of the Sun, and how much does the air take away?

```rust
/// Somebody who looks back at a planet that is in front of the Sun. Both angles are in
/// radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eclipse {
    /// The distance from the center of the planet, in meters.
    pub distance: f64,
    /// The radius of the Sun's disk.
    pub sun: f64,
    /// How far the middle of the Sun is from the middle of the planet.
    pub apart: f64,
}

impl Sky {
    /// The part of the sunlight that comes through the air around the edge of the planet.
    pub fn ember(&self, eclipse: Eclipse) -> Colors {
        const STEPS: u32 = 200;
        let Mixture { radius, top, .. } = self.mixture;
        let Eclipse {
            distance,
            sun,
            apart,
        } = eclipse;
        let rings = (0..STEPS).map(|step| {
            // A thin ring around the planet, and the next one a little higher.
            let part = (f64::from(step) + 0.5) / f64::from(STEPS);
            let lowest = top * part * part;
            let thickness = 2.0 * top * part / f64::from(STEPS);
            let seen_at = (radius + lowest) / distance;
            // Where the light of the ring really comes from: from the same side of the
            // planet, or beyond its middle from the other one.
            let from = seen_at - self.mixture.bending(lowest);
            // The part of the ring in which one sees a piece of the Sun.
            let reach = from * from + apart * apart - sun * sun;
            let share = if (from * apart).abs() < 1e-12 {
                f64::from(u8::from(reach < 0.0))
            } else {
                (reach / (2.0 * from.abs() * apart)).clamp(-1.0, 1.0).acos() / PI
            };
            let lowest_point = (radius + lowest) / (radius + top);
            let grazing = Sight {
                altitude: top,
                up: -(1.0 - lowest_point * lowest_point).sqrt(),
            };
            // The surface of a thing looks as bright through a lens as without it. So
            // only the size of the ring counts, against the size of the Sun.
            let size = 2.0 * seen_at * (thickness / distance) / (sun * sun);
            self.thinned(grazing) * share * size
        });
        rings.sum()
    }
}
```

The result, from the middle of the shadow to its edge:

```text
the light in the shadow, in millionths of the sunlight
  from the axis        red    green     blue   magnitudes
        0 km         697.5    30.44    0.076          9.4
     1145 km         736.7    40.81    0.276          9.3
     2290 km         958.3    91.06    3.079          8.9
     3435 km        1535.1   243.05   48.046          8.2
     4580 km        4989.2  2134.12 2349.469          6.4
```

A **magnitude** is the scale of astronomers. Five of them are a factor of 100, and a larger number
is fainter. In the middle there is more than 20 times as much red light as green, and blue has
almost disappeared. All of it comes from rays that passed less than four kilometers above the
ground, because only they are bent enough. Near the edge of the shadow, rays from high altitudes
arrive, too. There it is sixteen times as bright, and pink and no longer deep red.

The program computes 16 such colors for every eclipse, and the shader of the Moon looks up its own:

```rust
/// The part of the sunlight that the air of a ball bends into its shadow. The colors go
/// from the middle of the shadow to its edge.
fn bent_by(
    ball: vec4<f32>,
    sun: vec4<f32>,
    place: vec3<f32>,
    embers: array<vec4<f32>, 16>,
) -> vec3<f32> {
    let to_ball = ball.xyz - place;
    let to_sun = sun.xyz - place;
    let apart = atan2(length(cross(to_ball, to_sun)), dot(to_ball, to_sun));
    let edge = angular_radius(ball.w, length(to_ball))
        + angular_radius(sun.w, length(to_sun));
    let at = clamp(apart / edge, 0.0, 1.0) * 15.0;
    let first = u32(min(at, 14.0));
    var colors = embers;
    let color = mix(colors[first].rgb, colors[first + 1u].rgb, at - f32(first));
    return color * step(apart, edge);
}
```

![The Moon on 3 March 2026 at 11:33 universal time, seen from the Earth. The picture is exposed 8,000 times longer than one of the full Moon.](../images/screens/ch15-moon.png)

This Moon is almost six thousand times fainter than a full Moon. Our camera is set for daylight, and
it would not see it. For this picture we gave it the option `--exposure 13`, 13 steps more. The
bright side is the one that is near the edge of the shadow.

## A ceiling

A real cloud is a volume with an inside. We are not going to draw such clouds in this version, and
the original does not either. Its clouds are a map around the planet that has holes, seven
kilometers above the ground of the Earth:

```rust
/// The clouds of a planet. C++: the members of `Planet` whose names begin with `cloud`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clouds {
    /// How high they are, in meters. C++: `cloudalt`.
    pub altitude: f64,
    /// In how many seconds they go once around the planet. C++: `crot_t`.
    pub period: Option<f64>,
    /// How much of the light arrives in their shadow: 0 in a black one, and 1 if there is
    /// none. C++: `cloudshadowcol`.
    pub through: f64,
}

impl Clouds {
    /// The clouds in the file of a planet with this radius. Most planets have none.
    pub fn from_config(config: &Config, radius: f64) -> Result<Option<Self>, Mistake> {
        if config
            .number("MinCloudResolution")?
            .is_none_or(|level| level < 1.0)
        {
            return Ok(None);
        }
        let altitude = config.number("CloudAlt")?;
        Ok(Some(Self {
            altitude: altitude.unwrap_or(0.001 * radius),
            period: config
                .number("CloudRotPeriod")?
                .filter(|period| *period > 0.0),
            through: config.number("CloudShadowDepth")?.unwrap_or(1.0),
        }))
    }

    /// How far the clouds are ahead of the ground in the east at a Modified Julian
    /// Date, in radians. C++: `Planet::Update`.
    pub fn lead(&self, date: f64) -> f64 {
        self.period
            .map_or(0.0, |period| (date * DAY / period).fract() * TAU)
    }

    /// Where a ray from a place below the clouds goes through them. The place is seen
    /// from the center of the planet, and `radius` is that of the planet.
    pub fn crossing(&self, radius: f64, place: DVec3, direction: DVec3) -> DVec3 {
        let layer = radius + self.altitude;
        let from_center = place.length();
        let below = (layer - from_center) * (layer + from_center);
        let along = place.dot(direction);
        // The solution of a quadratic equation, written so that nothing large is
        // subtracted.
        let way = below / (along + (along * along + below).max(0.0).sqrt());
        place + direction * way
    }
}
```

The numbers come from the file of the planet. The Earth has a `CloudShadowDepth` of 0.3, and so 30
percent of the light comes through a cloud. The layer turns a little faster than the ground, once
more in 23 days.

The function `crossing` is worth a look. It answers one question for everything that follows: *a ray
starts below the clouds. Where does it go through them?* This is the quadratic equation for a line
and a ball. The solution that one learns at school subtracts two numbers near the radius of the
Earth. The form here multiplies them away. Its denominator is a sum, and so no digits are lost, not
even on a graphics card.

![One map, two questions. The eye asks where its line of sight meets the layer. A place on the ground asks where its ray to the Sun goes through.](../images/ch15-layer.svg)

### The map

The archive has 2,048 pictures of clouds on its finest level. Together they are 32,768 pixels wide.
For the ground we needed a tree of tiles (Chapter 7). Are clouds worth it? They are soft, and nobody
lands on them. We take the level below, 16,384 by 8,192 pixels, and keep it *in one piece*. A pixel
is 2.4 kilometers wide.

As colors this would be half a gigabyte. But clouds are white, and all that is in the map is their
opacity. And a picture of the kind DXT5 stores opacities in blocks of their own: 8 bytes for 16
pixels.

```rust
/// The opacity of 4 × 4 pixels in a DXT5 picture: two values, and three bits per pixel
/// that say where between the two it lies. Graphics cards know such blocks without
/// colors, too, under the name BC4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shades(pub [u8; 8]);

impl Shades {
    /// The eight values that the pixels can have.
    fn palette([first, second]: [u8; 2]) -> [u8; 8] {
        let [a, b] = [first, second].map(u16::from);
        let between = |step: usize, steps: u16| {
            let step = step as u16 - 1;
            ((a * (steps - step) + b * step) / steps) as u8
        };
        std::array::from_fn(|index| match index {
            0 => first,
            1 => second,
            _ if first > second => between(index, 7),
            6 => 0,
            7 => 255,
            _ => between(index, 5),
        })
    }

    /// The values of the pixels, row by row.
    pub fn unpack(self) -> [u8; 16] {
        let [first, second, places @ ..] = self.0;
        let palette = Self::palette([first, second]);
        let places = places.iter().rev();
        let places = places.fold(0_u64, |bits, byte| bits << 8 | u64::from(*byte));
        std::array::from_fn(|pixel| palette[(places >> (3 * pixel) & 7) as usize])
    }

    /// The block that comes nearest to these values.
    pub fn pack(pixels: [u8; 16]) -> Self {
        let first = pixels.iter().copied().max().unwrap_or(0);
        let second = pixels.iter().copied().min().unwrap_or(0);
        let palette = Self::palette([first, second]);
        let nearest = |pixel: u8| {
            let entries = palette.iter().enumerate();
            let entry = entries.min_by_key(|(_, entry)| entry.abs_diff(pixel));
            entry.map_or(0, |(index, _)| index as u64)
        };
        let places = pixels.iter().rev();
        let places = places.fold(0, |bits, pixel| bits << 3 | nearest(*pixel));
        let places = places.to_le_bytes();
        Self(std::array::from_fn(|byte| match byte {
            0 => first,
            1 => second,
            _ => places[byte - 2],
        }))
    }
}
```

Graphics cards know exactly these blocks as pictures without colors. So the program cuts them out of
the files and hands them on without unpacking a single one. The map of all clouds on the Earth is 90
megabytes, with its smaller copies.

### Torn edges

From an orbit a pixel of 2.4 kilometers is fine. From an airliner it is a smooth gray spot. Nobody
knows what the real clouds looked like in it, so we may invent something, as we did for the ground
in Chapter 9. But clouds are not speckled everywhere. They are dense in the middle and torn at the
edges:

$$
a' = a + 2\thinspace t\thinspace a\thinspace (1-a).
$$

$a$ is the opacity of the map, and $t$ is a pattern between −0.75 and 0.75. Where the map says 0 or
1, nothing changes, and halfway it changes most:

```rust
/// How many pixels of the map lie between two repetitions of the pattern.
const SPAN: f32 = 16.0;

/// A pattern without a beginning or an end on a ball. It is painted onto it from three
/// sides, and every place takes most from the side that it faces.
fn spots(
    place: vec3<f32>,
    repeats: f32,
    level: f32,
    grain: texture_2d<f32>,
    grain_sampler: sampler,
) -> f32 {
    var sides = pow(abs(place), vec3(6.0));
    sides /= sides.x + sides.y + sides.z;
    let at = place * repeats;
    let x = textureSampleLevel(grain, grain_sampler, at.yz, level).r;
    let y = textureSampleLevel(grain, grain_sampler, at.zx, level).r;
    let z = textureSampleLevel(grain, grain_sampler, at.xy, level).r;
    return dot(sides, vec3(x, y, z));
}

/// How opaque the clouds are at a place of their layer, for an eye at this distance.
fn opacity(
    ceiling: Ceiling,
    place: vec3<f32>,
    distance: f32,
    map: texture_2d<f32>,
    map_sampler: sampler,
    grain: texture_2d<f32>,
    grain_sampler: sampler,
) -> f32 {
    let on_ball = normalize(ceiling.turn * place);
    let longitude = atan2(on_ball.z, on_ball.x);
    let latitude = asin(clamp(on_ball.y, -1.0, 1.0));
    let on_map = vec2(0.5 + longitude / (2.0 * PI), 0.5 - latitude / PI);
    // What a point of the picture covers there.
    let point = 2.0 * view.view_from_clip[1][1] / view.viewport.w * distance;
    let coarse = log2(max(point / ceiling.pixel, 1e-6));
    let known = textureSampleLevel(map, map_sampler, on_map, max(coarse, 0.0)).r;
    // Below the size of a pixel nobody knows how the clouds looked. They are torn, and
    // most of all at their edges.
    let repeats = 1.0 / (SPAN * ceiling.pixel);
    let level = coarse + log2(256.0 / SPAN);
    let finer = max(level + log2(9.0), 0.0);
    let large = spots(on_ball, repeats, max(level, 0.0), grain, grain_sampler);
    let small = spots(on_ball.yzx, 9.0 * repeats, finer, grain, grain_sampler);
    let torn = (large - 0.5) + 0.5 * (small - 0.5);
    return clamp(known + 2.0 * torn * known * (1.0 - known), 0.0, 1.0);
}
```

The pattern is the one of the ground. A ball cannot be wrapped in a square picture without folds, so
`spots` paints it on from three sides and lets every place take most from the side that it faces.

### No triangles

The layer could be a ball of triangles, like a distant planet. But such a ball has corners. In the
middle of a triangle its surface lies lower than at the corners. For a globe with 256 segments
around the Earth this is almost a kilometer, and a pilot at an altitude of 6.5 kilometers would fly
through the same clouds again and again. So we draw a rough ball only to get the pixels that may see
clouds. Then *every pixel* computes for itself where its line of sight meets the exact ball:

```rust
/// The ways along a line of sight to the layer, first on its upper and then on its lower
/// side. A way of 0 means that the line does not come there.
fn ways(direction: vec3<f32>) -> vec2<f32> {
    let height = layer.ceiling.height * layer.radius;
    let from_center = layer.radius + layer.altitude;
    let along = from_center * dot(layer.up, direction);
    // Twice the theorem of Pythagoras, without the square of the radius.
    let above_ground = layer.altitude * (from_center + layer.radius);
    let above_clouds = (layer.altitude - height) * (from_center + layer.radius + height);
    let square = along * along - above_clouds;
    if square <= 0.0 {
        return vec2(0.0);
    }
    let root = sqrt(square);
    let hits_ground = along < 0.0 && along * along > above_ground;
    // Of the two solutions, the one without a difference of equal numbers.
    let comes_down = along < 0.0 && above_clouds > 0.0;
    let first = select(0.0, above_clouds / (root - along), comes_down);
    let second = select(root - along, -above_clouds / (root + along), along > 0.0);
    return vec2(first, select(second, 0.0, hits_ground));
}
```

Seen from above there is one point, from below there is one, too, and near the horizon there can be
two, because the line enters the ball and leaves it again. The next function gives each of them its
light: the Sun and the sky of Chapter 14 at that altitude, the shadow of other bodies, and a shadow
of its own.

```rust
/// One side of the layer: its color as the camera sees it, and its opacity.
fn side(way: f32, direction: vec3<f32>, point: vec2<f32>, is_upper: bool) -> vec4<f32> {
    let light = layer.light;
    let ceiling = layer.ceiling;
    let place = (direction * way - layer.center) / layer.radius;
    let up = normalize(place);
    let to_sun = normalize(light.sun.xyz - place);
    let sun_up = dot(up, to_sun);
    // At a small angle, a point of the picture covers a long piece of the layer.
    let distance = way / layer.radius / sqrt(max(abs(dot(up, direction)), 0.01));
    let dense = opacity(ceiling, place, distance, map, map_sampler, grain, grain_sampler);
    if dense <= 0.002 {
        return vec4(0.0);
    }

    var day = vec3(smoothstep(-0.05, 0.05, sun_up));
    var sky = vec3(0.0);
    if light.air >= 0 {
        let air = u32(light.air);
        let height = ceiling.height * layer.radius;
        day = sunlight(air, height, sun_up);
        sky = glow(2 * air + 1, 0.0, 1.0, sun_up);
    }
    for (var i = 0; i < 4; i++) {
        if light.shades[i].w > 0.0 {
            day *= left_by(light.shades[i], light.sun, place);
        }
    }
    // Clouds have hills. Where it is thicker toward the Sun, a hill casts its shadow.
    let toward_sun = place + to_sun * 1.5 * ceiling.pixel;
    let hill =
        opacity(ceiling, toward_sun, distance, map, map_sampler, grain, grain_sampler);
    let relief = clamp(1.0 + 1.2 * (dense - hill), 0.3, 1.6);

    let falling = (0.1 + 0.9 * max(sun_up, 0.0)) * day * relief + sky;
    var bright = falling * select(max(ceiling.through, 0.2), 0.8, is_upper) / PI;
    // Thin clouds in front of the Sun shine.
    bright += day * phase(vec3(0.8), dot(to_sun, direction)) * (1.0 - dense);
    let on_map = normalize(ceiling.turn * place);
    let longitude = atan2(on_map.z, on_map.x);
    let where_ = vec2(0.5 + longitude / (2.0 * PI), 0.5 - asin(on_map.y) / PI);
    let color = textureSampleLevel(colors, colors_sampler, where_, 0.0).rgb;
    let luminance = on_film(color * light.illuminance * bright);
    return vec4(seen(luminance, view.world_position + direction * way, point), dense);
}
```

Three lines make a flat map look like clouds. `hill` asks the map again, a little further toward the
Sun. If it is denser there, a hill of cloud is standing in the light. Seen from below, only
`through` arrives, and so clouds are bright from above and gray from below. And thin clouds in front
of the Sun shine, because drops scatter light forward like haze.

![The evening at Cape Canaveral, with clouds. They are lit by a Sun that has almost no blue left.](../images/screens/ch15-sunset.png)

### Under the clouds

A cloud does two things to the ground. It takes away the Sun, and it gives a part of the light back
from the whole sky. On a gray day there are no shadows, but it is not dark. These are two places in
the map: the shadow comes from where the *Sun* goes through the layer, the gray light from *above*.
The first is `crossing` once more, now in the shader of the ground.

How far apart are a cloud and its shadow? With the zenith angle $z$ of the Sun and the altitude $h$
it is $h \tan z$, as long as the Earth is flat enough:

```text
the shadow of a cloud at 7 km
  Sun     beside the cloud
  90°          0.0 km
  45°          7.0 km
  20°         19.1 km
   5°         74.9 km
   0°        298.5 km
```

In the evening the formula says "infinity". The program says 300 kilometers. Whoever stands in the
shadow at sunset looks at clouds that are over another country.

The ships ask the same map. The lamp of a ship under a cloud becomes weaker, and its light from the
sky becomes gray. For this the program itself needs the opacity, and not only the graphics card. It
keeps a small copy with pixels of ten kilometers.

### In the white

And when a ship flies through the layer? A map has no thickness. For one moment the picture would be
cut by a line, and that was it. So the program pretends that the clouds are 600 meters thick, and
that there is mist in them:

```rust
/// The white around a camera that is inside a cloud, for the graphics card.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct Mist {
    /// Its light, for a Sun that gives one lux.
    light: Vec3,
    /// The part of the light that it takes away on a meter.
    dense: f32,
    /// The altitudes between which it is.
    bottom: f32,
    top: f32,
}

impl Daylights<'_, '_> {
    /// The mist around an eye.
    fn mist(&self, planet: Entity, eye: DVec3, to_sun: DVec3) -> Mist {
        /// Half of the thickness of the clouds, in meters.
        const HALF: f64 = 300.0;
        /// How far one sees in the middle of the densest cloud, in meters.
        const SIGHT: f64 = 60.0;
        let inside = || {
            let away = eye - self.states.get(planet).ok()?.position;
            let (overcast, rotation) = self.clouds.get(planet).ok()?;
            let turn = overcast.turn(rotation, self.clock.date());
            let [opacity, height] = overcast.around(away, turn);
            let deep = 1.0 - height.abs() / HALF;
            (deep > 0.0).then_some((opacity * deep, away.length() - height))
        };
        let Some((dense, middle)) = inside() else {
            return Mist::default();
        };
        let Daylight { ray, sky, up, .. } = self.at(eye, to_sun);
        let falling = ray * up.dot(to_sun).max(0.0) + sky;
        let radius = self.skies.of(planet).map_or(0.0, |sky| sky.mixture.radius);
        Mist {
            light: (0.6 / PI * falling).as_vec3(),
            dense: (dense / SIGHT) as f32,
            bottom: (middle - HALF - radius) as f32,
            top: (middle + HALF - radius) as f32,
        }
    }
}
```

The function `seen` of Chapter 14 puts this mist in front of everything: the ground, the ships and
the sky. In a climb the picture turns white within a few seconds, and then blue again. Between two
clouds nothing happens, because `around` asks the map, too.

## Rings

![A planet with rings like Saturn's, lit from the front left. The planet's shadow falls on the far half of the rings, and the rings draw a dark band on the planet.](../images/ch15-rings.svg)

A planet with rings has two shadows, and each is a line of geometry. A point $\mathbf{p}$ of the
rings, seen from the center of the planet, is dark if the planet is between it and the Sun:

$$
\mathbf{p}\cdot\mathbf{s} < 0 \quad\text{and}\quad \lvert\mathbf{p}\times\mathbf{s}\rvert < R,
$$

with the direction $\mathbf{s}$ to the Sun. This one we had already. For the rings, the planet is a
ball in the light like any other, and `left_by` even gives the shadow its soft edge.

The other shadow falls from the rings on the planet. A point of the planet asks where its ray to the
Sun goes through the plane of the rings, and looks up in the picture of the rings how opaque they
are at this distance:

```rust
/// The part of the sunlight that the rings of the planet leave.
fn left_by_rings(place: vec3<f32>, to_sun: vec3<f32>) -> f32 {
    // Where the ray goes through the plane of the rings.
    let rising = dot(light.axis, to_sun);
    let way = -dot(light.axis, place) / rising;
    let distance = length(place + way * to_sun);
    let across = (light.rings.x - distance) / (light.rings.x - light.rings.y);
    if light.rings.x <= 0.0 || way <= 0.0 || across < 0.0 || across > 1.0 {
        return 1.0;
    }
    let opacity = textureSampleLevel(bands, bands_sampler, vec2(0.5, across), 0.0).a;
    // A ray at a small angle has a longer way through the ice.
    return pow(1.0 - opacity, 1.0 / max(abs(rising), 0.01));
}
```

The last line says that a slanted ray has a longer way through the ice, and there the ring is
denser. If a part $1-a$ of the light gets through at a right angle, $(1-a)^{1/\sin\eta}$ gets
through at the angle $\eta$.

![Saturn in May 2017. The shadow of the rings is the dark band in the far south, and the shadow of the planet does not reach the outer edge of the rings.](../images/screens/ch15-saturn.png)

Saturn's axis is tilted like the Earth's, so it has seasons. In 29 years the shadow of the rings
moves from the north to the south and back:

```text
the Sun over the rings of Saturn, and the shadow at noon
  year   height      from latitude to
  2009    -0.2°       0.0°       0.2°
  2013    19.3°      -5.7°     -33.5°
  2017    26.7°      -8.4°     beyond
  2021    18.1°      -5.3°     -30.3°
  2025    -1.3°       0.4°       1.8°
  2029   -21.2°       6.3°      39.5°
  2032   -26.7°       8.3°     beyond
```

Twice in that time the Sun shines exactly on the edge of the rings. Then their shadow is a line on
the equator. The rings themselves are less than a kilometer thick, and from the Earth they almost
disappear. It happened in August 2009 and in May 2025. In the years between, a large part of one
hemisphere has a winter in which even at noon the Sun is behind the rings.

## The shadow of the ship

The last shadow is the one a pilot looks for in the last seconds of a landing, because it says how
high the wheels are.

For balls and rings we had formulas. A ship is no ball. It has some thousand triangles, and to ask
all of them for every point of the picture would take too long. The usual answer is a **shadow
map**: draw the scene once more, as the Sun sees it, and store for every pixel only how far away the
surface is. Then a place is in the light if it is as far from the Sun as the map says, and in the
shadow if something nearer is in the way.

Its weakness is the number of its pixels. Spread over 12,000 kilometers, one pixel would cover six.
So Bevy uses several maps, one inside the other, a **cascade**: the first reaches 30 meters in front
of the camera, and the last one a kilometer. This is enough, because a glider at a distance of a
kilometer is only some twenty pixels wide, and its shadow, too.

Our ground is drawn by a material of our own, so it does not know about the lamps of Bevy. It has to
ask:

```rust
/// Whether a ship or a building stands between a place and the Sun: 0 in its shadow.
fn left_by_ships(place: vec4<f32>, slope: vec3<f32>, point: vec2<f32>) -> f32 {
    if lights.n_directional_lights == 0u {
        return 1.0;
    }
    // Bevy has drawn the scene as the Sun sees it, in several sizes. Which one is right
    // for this place depends on how far it is in front of the camera.
    let forward = view.view_from_world * place;
    return fetch_directional_shadow(0u, place, slope, forward.z, point);
}
```

The result takes away the Sun and leaves the sky, so the shadow on the grass is not black but a dark
blue-green.

![The glider at Cape Canaveral in the late afternoon. Its wing lies on the ground as a shadow, and the fuselage casts another one on the wing.](../images/screens/ch15-ship.png)

A map of the scene needs coordinates in which a wingtip is not lost in the digits. We have them
already: the camera is at the origin (Volume 1, Chapter 20).

## In Orbiter

The note `lighting.tex` in the documentation of the original describes the formulas for the umbra
and the penumbra, and what a graphics client should do with them. The core uses them in
`Vessel::IlluminationFactor`, every ten seconds, and every second near the edge of a shadow. For
clouds the core computes only one angle: `Planet::Update` divides the date by the period. All
drawing is left to the client.

For shadows on the ground the original has a number, `ShadowDepth`. If a planet file does not give
it, it follows from the density of the air on the ground: $e^{-0.6\varrho_0}$, but at most 0.8 and
at least 0.1. The idea is right: the thicker the air, the more light comes from the sky.

> [!NOTE]
> **Different from the original.** We use the area of the disks and not the straight line, and we do
> not read `ShadowDepth`: how dark a shadow is follows from the light of the sky, and in the evening
> it is softer than at noon. The clouds take their heights, their period and `CloudShadowDepth` from
> the files. How they look is our own work: the torn edges, the hills, the mist. The red light in
> the shadow of the Earth does not exist in the original.

## At work

`ch15_eclipse` also looks at the Moon on 3 March 2026. It stands on three places of the Moon and
asks how much of the Sun it sees. One place is on the side where the shadow is deep, one in the
middle, one on the side near its edge:

```text
the Moon on 3 March 2026: the part of the Sun that is seen from there
   UTC      near edge     middle   far edge
  09:50       0.0072     0.5400     0.9990
  10:20       0.0000     0.0400     0.6047
  10:50       0.0000     0.0000     0.1301
  11:00       0.0000     0.0000     0.0313
  11:10       0.0000     0.0000     0.0000
  11:34       0.0000     0.0000     0.0000
  12:00       0.0000     0.0000     0.0000
  12:10       0.0000     0.0000     0.0484
```

```rust
// How much of the Sun one sees from the northernmost and the southernmost place of
// the Moon that face it, across the shadow, and from the middle. The light that
// arrives there has passed the Earth 1.3 seconds before. `air` makes the Earth
// larger.
let evening = utc_to_tt(Date::new(2026, 3, 3).mjd());
let at = |minute: f64| evening + (11.0 + minute / 60.0) / 24.0;
let left = |minute: f64, seconds: f64, air: f64| -> [f64; 3] {
    let date = at(minute);
    let [sun, mut earth, moon] = [
        (sun, date),
        (earth, date - seconds / 86_400.0),
        (moon, date),
    ]
    .map(|(index, date)| ball(index, date));
    earth.radius += air;
    let away = moon.position - earth.position;
    let axis = (earth.position - sun.position).normalize();
    let aside = (away - axis * away.dot(axis)).normalize();
    [-1.0, 0.0, 1.0].map(|side| {
        let place = moon.position + aside * side * moon.radius;
        1.0 - sun.covered_by(earth, place)
    })
};
```

The argument `air` makes the Earth larger. We need it in a moment.

In the program itself, try this: `--look-at Moon --from Earth --date 2026-03-03T10:30`, and let the
time run a hundred times as fast. The shadow of the Earth creeps over the Moon, and its edge is
round. Aristotle took this as a proof that the Earth is a ball. Or load a scenario with a ship on a
runway in the morning, and look for the shadow of the next cloud.

## How we know

**The eclipse.** When was the whole Moon without direct sunlight? Tables say for 58 minutes and 18
seconds, with the middle at 11:33:40 universal time. Our first try, on the first line, did not
agree:

```text
no direct light on the whole Moon
  light on its way for 0.0 s,  0 km of air: from 11:07.7 for 53.8 minutes
  light on its way for 1.3 s,  0 km of air: from 11:06.9 for 54.0 minutes
  light on its way for 1.3 s, 75 km of air: from 11:04.5 for 58.8 minutes
```

Two things were missing. The light that is on the Moon now left the edge of the Earth 1.3 seconds
ago, and in that time the Earth moves by 38 kilometers. This is most of a minute at the beginning of
the eclipse. And nobody sees the edge of a shadow that is made by the ground. Rays that pass near
the ground are so weak that the lower air belongs to the shadow. André Danjon proposed to add 75
kilometers to the radius of the Earth, and astronomers still do something like it. With both
corrections we get 58.8 minutes, and the middle at 11:33.9. The tables and we agree within half a
minute.

**The bending.** Sailors have tables for how much too high the Sun stands on the horizon: 34 minutes
of arc. Such a ray comes in and ends on the ground, so it has half of our angle. We get 33. The
formula knows only one temperature.

**The red light.** Observers report that the Moon becomes between ten thousand and a million times
fainter in a total eclipse. Ours has 9.4 magnitudes, which is a factor of 6,000. It is too bright,
and we know why. All its light passes less than four kilometers above the ground, and on the real
Earth there are clouds along much of the edge. Exercise 6 puts some there.

**The clouds.** The map exists in many sizes, and each was made from other files. All have the same
average opacity, 27 percent. The shadow of a cloud and the cloud itself come from one function in
one map, so they cannot drift apart.

## What it leaves out

- **Light time.** The program for this chapter counts it. The simulator does not: it draws every
  body where it is now, and not where it was when its light left. For the red Moon this is a minute.
- **Clouds with an inside.** There are no towers, no layers at several altitudes, and it never
  rains. The same clouds go around the Earth for ever.
- **Rings from close up.** They are not a surface but billions of pieces of ice. Fly through them,
  and you fly through a picture.
- **Shadows of mountains.** A slope that looks away from the Sun is dark, but the valley behind it
  is not. The maps of the cascade contain ships and buildings, not the ground.
- **A soft edge for ships.** The Sun is half a degree wide, and the shadow of a ship high above the
  ground should be blurred. Exercise 2 says by how much.

## Summary

- Between light and shadow lies the area of two overlapping disks. A straight line is wrong by 6
  percent at most.
- Air bends light, and the lowest rays most. This is why light arrives in the middle of the Earth's
  shadow, and why it is red.
- A surface looks as bright through a lens as without it. Only its size changes.
- Clouds are one map on one ball. The eye, the ground, the ships and the mist ask it with the same
  function.
- A pixel can compute for itself where it meets a ball. Then there are no corners, at any distance.
- The shadows of balls and rings are formulas. Only a ship needs a shadow map, and only near the
  camera.

## Exercises

**1.** The Moon's distance from the center of the Earth is between 356,500 and 406,700 kilometers.
How much sunlight is left in the middle of an eclipse for somebody who has the Moon straight above?
And on Mars, when Phobos passes the Sun? Its radius is 11.1 kilometers, and its orbit has a radius
of 9,376.
*Hint:* one disk is completely in front of the other. What part of the larger one does it cover?

**2.** The wings of a glider are 18 meters wide. How blurred is the edge of their shadow when it
flies 2, 20, 200 and 2,000 meters high?
*Hint:* a place at the edge of the shadow sees half of the Sun. How far must it move to see all of
it?

**3.** How long does the last piece of the day take on other orbits: at 200 kilometers, for a
navigation satellite at 20,200, for a television satellite at 35,786? And for the Moon?
*Hint:* the ship turns around the Earth by the angular diameter of the Sun.

**4.** In the files, the clouds of the Earth go around once in 2,000,000 seconds, those of Venus in
346,000 and those of Triton in 490,000. What wind is that at the equator?
*Hint:* their path is a circle.

**5.** A piece of ice in Saturn's rings goes into the shadow once per revolution. For how long, at
1.3 and at 2.4 radii of the planet? In the picture above, the shadow does not reach the outer edge.
Why?
*Hint:* start with $\lvert\mathbf{p}\times\mathbf{s}\rvert = R$ for a point on a circle, and with
the Sun at an angle over the plane of the rings.

**6.** Put clouds at the edge of the Earth that stop every ray below 2, 3, 4 or 6 kilometers. How
much darker does the eclipsed Moon become?
*Hint:* copy `ember` and leave out the lowest rings.
