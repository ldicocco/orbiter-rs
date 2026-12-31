# Chapter 8 · Mountains

For its first sixteen years Orbiter's planets were perfectly smooth. In 2016 they got mountains, and
with them a new kind of accident: ships that had been parked safely for a decade were suddenly
inside a hill.

Height data are simple, a table of numbers. The difficulty is that two parts of the program read it
with different needs. The picture wants a rough answer for a million places. The landing gear wants
a precise one for three places, a hundred times per second. What if the two do not agree?

**In this chapter you will learn:**

- how the heights of a planet are stored
- how to get the height between the stored points, and the slope
- which level of detail the physics uses, and why it depends on the altitude
- why Mount Everest is 480 meters too low
- why ships sometimes float or sink, and how the port avoids it

## A tile of heights

![Two neighbors. A tile has one more point than it has cells, so that the points on the common edge exist twice. The hollow points are copies from beyond the edge.](../images/ch08-grid.svg)

Heights come in the same tree as the pictures of Chapter 7. A tile has 256 by 256 cells, which makes
257 by 257 points, and one further row on each side: 259 by 259 whole numbers. The outer rows are
needed for slopes and smooth curves at the edge.

The numbers are multiples of a unit, half a meter for the Earth and the Moon and one meter for Mars,
so that 16 bits are enough. In a file they can be stored in several ways. A tile in which the lowest
and the highest point are close together needs only 8 bits for each point, a smooth sea needs none
at all, and an offset puts a high plateau into the range of small numbers:

```rust
/// Reads the header. C++: `ELEVFILEHEADER`.
fn new(bytes: &'a [u8]) -> Option<Self> {
    let int = |at| Some(i32::from_le_bytes(*bytes.get(at..)?.first_chunk()?));
    let real = |at| Some(f64::from_le_bytes(*bytes.get(at..)?.first_chunk()?));
    let stride = i32::try_from(STRIDE).ok()?;
    let is_right =
        bytes.starts_with(b"ELE\x01") && int(12)? == stride && int(16)? == stride;
    is_right.then_some(Self {
        kind: int(8)?,
        scale: real(28)?,
        offset: real(36)?,
        data: bytes.get(usize::try_from(int(4)?).ok()?..)?,
    })
}

/// The heights, in steps of `unit` meters, each with a sign whether it is the largest
/// possible number. Among corrections, this number means "no change".
/// C++: `LoadElevationTile`, `LoadElevationTile_mod`.
fn points(&self, unit: f64) -> Option<Vec<(i16, bool)>> {
    const COUNT: usize = STRIDE * STRIDE;
    let offset = (self.offset / unit) as i16;
    // The original cuts the digits after the point off, and so do we.
    let height = |number: i16| {
        ((f64::from(number) * self.scale / unit) as i16).wrapping_add(offset)
    };
    Some(match self.kind {
        0 => vec![(offset, false); COUNT],
        8 => {
            let numbers = self.data.get(..COUNT)?.iter();
            numbers
                .map(|&number| (height(number.into()), number == u8::MAX))
                .collect()
        }
        -16 => {
            let (numbers, _) = self.data.get(..2 * COUNT)?.as_chunks();
            numbers
                .iter()
                .map(|&number| i16::from_le_bytes(number))
                .map(|number| (height(number), number == i16::MAX))
                .collect()
        }
        _ => return None,
    })
}
```

Zero is the mean radius of the planet. This is not quite "sea level", since a real planet is a
little flat at the poles. In Orbiter all planets are balls, and the sea is at zero.

## Between the points

A ship is almost never exactly at one of the points. What is the height in between? The simplest
answer is a straight line. In a cell with the corner heights $h _{00}, h _{10}, h _{01}, h _{11}$ and
the position $(s, t)$ between 0 and 1,

$$
h = (1-t)\left[(1-s)\thinspace h_{00} + s\thinspace h_{10}\right] + t\left[(1-s)\thinspace h_{01} + s\thinspace h_{11}\right].
$$

This has a fault that you would feel in your seat. The height is continuous, but the slope is not.
At every line between two cells, that is every ten meters, a rolling wheel would hit a small bend.

![Linear interpolation has corners at the points. The cubic one is smooth, and it can overshoot.](../images/ch08-interpolation.svg)

A **cubic** curve does better. For the piece between the points $h_1$ and $h_2$ it also looks at
their neighbors $h_0$ and $h_3$. We ask for four things: the curve goes through $h_1$ and $h_2$, and
its slope at each of these points is that of the straight line between the two neighbors of the
point, so $(h_2 - h_0)/2$ at the beginning and $(h_3 - h_1)/2$ at the end. Four conditions, and a
cubic polynomial has four numbers. The solution carries the names of Catmull and Rom:

$$
h(t) = \tfrac12 \left[\thinspace  2h_1 + (h_2 - h_0)\thinspace t + (2h_0 - 5h_1 + 4h_2 - h_3)\thinspace t^2 + (3h_1 - h_0 - 3h_2 + h_3)\thinspace t^3 \right].
$$

The next piece begins with the slope with which this one ends, because both use the same rule. No
bend is left. And the derivative with respect to $t$ comes almost for free:

```rust
/// A smooth curve through four points at −1, 0, 1 and 2: its height at `t` between 0
/// and 1, and its slope there.
pub fn spline([before, from, to, after]: [f64; 4], t: f64) -> [f64; 2] {
    let slope = to - before;
    let bend = 2.0 * before - 5.0 * from + 4.0 * to - after;
    let twist = -before + 3.0 * from - 3.0 * to + after;
    [
        0.5 * (2.0 * from + t * slope + t * t * bend + t * t * t * twist),
        0.5 * (slope + 2.0 * t * bend + 3.0 * t * t * twist),
    ]
}
```

For a surface we do it twice. Four curves run from west to east through sixteen points. They give
four heights at our longitude, and a fifth curve through these runs from south to north:

```rust
/// The height at a place given in cells from the southwestern corner, and how it
/// grows from cell to cell toward the east and the north, in meters.
pub fn at(&self, [east, north]: [f64; 2]) -> [f64; 3] {
    let [column, row] = [east, north].map(|cells| cells.floor() as i32);
    let [t, s] = [east - f64::from(column), north - f64::from(row)];
    // Four curves from west to east, and one across them.
    let curves: [[f64; 2]; 4] = [-1, 0, 1, 2].map(|above| {
        let points =
            [-1, 0, 1, 2].map(|right| self.point(column + right, row + above));
        spline(points, t)
    });
    let [height, to_the_north] = spline(curves.map(|[height, _]| height), s);
    let [to_the_east, _] = spline(curves.map(|[_, slope]| slope), s);
    [height, to_the_east, to_the_north]
}
```

The function also returns how the height grows toward the east and toward the north. For the second
slope the curve of the heights is enough. For the first one we send the *slopes* of the four curves
through the same formula.

The price of the cubic curve is that it can be higher than all points around it. At the edge of a
cliff there is a small wave in the ground that no geographer has measured. It has seven percent of
the height of the step, and a smooth ride is worth it.

## The normal of the ground

The landing gear needs the direction that points straight away from the ground, the **normal**. If
the ground rises by $a$ meters for each meter to the east and by $b$ for each meter to the north,
then the vector

$$
\mathbf{n} = (-a,\enspace  1,\enspace  -b)
$$

in the axes east, up, north is perpendicular to it. You can check it with the two directions in the
ground, $(1, a, 0)$ and $(0, b, 1)$: both products are zero.

```rust
/// The ground at a place on this tile, given in radians, of a body with this radius.
pub fn ground(&self, place: Place, radius: f64) -> Ground {
    let [height, to_the_east, to_the_north] =
        self.at(self.cells(place.longitude, place.latitude));
    // The size of a cell in meters.
    let cell = (Tile::size(self.tile.level) / CELLS as f64).to_radians() * radius;
    let width = cell * place.latitude.cos().max(1e-6);
    // DIVERGES: the original mixes the slopes of the four corners, and forgets that
    // one step of the numbers is half a meter. Its slopes are twice as steep.
    let normal = DVec3::new(-to_the_east / width, 1.0, -to_the_north / cell);
    Ground {
        elevation: height,
        normal: normal.normalize(),
    }
}
```

Here the port differs from the original, and on purpose. The original computes the slope in units of
the table instead of meters. On the Earth and the Moon a unit is half a meter, so its hillsides are
twice as steep for a landing gear as they look. It also takes the mean of the width and the height
of a cell, although a cell far from the equator is narrower than high. In the golden vectors of this
chapter the heights agree to all digits and the slopes do not, and the source says why. Whoever
lands on a slope will notice that ships slide less in the port. The manual lists the difference
(User Manual, Appendix F).

## How fine

The program of this chapter asks for the height of six places, with finer and finer data:

```text
heights in meters, and in brackets the level of the tile that has them
                                         4          6          8         10         12         17
Mount Everest                     4741 ( 4)   5931 ( 6)   7817 ( 8)   8367 (10)   8367 (10)   8367 (10)
the Dead Sea                       622 ( 4)   -393 ( 6)   -420 ( 8)   -415 (10)   -415 (10)   -415 (10)
the runway at Cape Canaveral         6 ( 4)      2 ( 6)     11 ( 8)      6 (10)      4 (12)      4 (17)
Olympus Mons                     19376 ( 4)  18623 ( 6)  18526 ( 8)  18405 (10)  18396 (11)  18396 (11)
Hellas                           -6827 ( 4)  -6792 ( 6)  -6798 ( 8)  -6795 ( 9)  -6795 ( 9)  -6795 ( 9)
Tycho's central peak             -3606 ( 4)  -2653 ( 6)  -2987 ( 8)  -3007 ( 9)  -3007 ( 9)  -3007 ( 9)
```

Look at the first line. On level 4 a cell is 78 kilometers high, and Mount Everest is a gentle bump
of 4.7 kilometers. The mountain grows with each level. The files of the Himalayas end at level 10,
with a point every 1.2 kilometers. The true summit has 8849 meters, but it is a small place, and its
surroundings within a kilometer are lower. A table of points cannot show anything that is narrower
than their distance.

At Cape Canaveral the tiles go down to level 17, with a point every ten meters. Somebody has taken
care that the runway is flat: it is four meters above the sea from one end to the other.

Which level should the physics use? The finest one is always right, but a ship that passes over the
Andes in orbit does not need it, and in the time of one step it crosses a tile of level 17
completely. The original's rule asks for the altitude $a$:

$$
\text{level} = \lfloor 32 - \log_2 a \rfloor - 3 .
$$

The first part is the level of a picture that would look sharp from there. The three levels less
come from the sizes: a picture has 512 points, and a net of 32 cells drawn below it is fine enough.
A tile of heights with its 256 cells is good for eight by eight such pictures.

```rust
/// The level of the heights that a ship needs at an altitude in meters.
/// C++: `SurfParam::Set`.
pub fn level(&self, altitude: f64) -> u32 {
    let finest_picture = 32.0 - altitude.max(100.0).log2();
    (finest_picture as u32)
        .saturating_sub(3)
        .clamp(4, self.finest)
}
```

![The level of the elevation file for the physics. Below about 2 kilometers it is always the finest one.](../images/ch08-level.svg)

```text
the level that a ship uses at an altitude
   0.1 km   18       4.8 m from point to point
   1.0 km   18       4.8 m from point to point
   3.0 km   17       9.5 m from point to point
  10.0 km   15      38.2 m from point to point
  30.0 km   14      76.4 m from point to point
 100.0 km   12     305.4 m from point to point
```

If a tile does not exist, that of an ancestor is used. This is not an exception but the rule, as the
table with the brackets has shown:

```rust
/// The heights of a tile, or of the smallest tile around it that exists.
pub fn around(&self, wanted: Tile) -> Option<Arc<Heights>> {
    let mut recent = self.recent.lock().unwrap_or_else(PoisonError::into_inner);
    let known = recent.iter().position(|(asked, _)| *asked == wanted);
    let heights = match known.and_then(|index| recent.remove(index)) {
        Some((_, heights)) => heights,
        // To look for it in the file takes longer than all the rest.
        None => {
            let mut around = wanted.ancestors();
            let tile = around.find(|&tile| self.heights.has(tile))?;
            let mut others = recent.iter().map(|(_, heights)| heights);
            match others.find(|heights| heights.tile == tile) {
                Some(heights) => Arc::clone(heights),
                None => Arc::new(self.read(tile)?),
            }
        }
    };
    recent.push_front((wanted, Arc::clone(&heights)));
    recent.truncate(Self::KEPT);
    Some(heights)
}

/// The heights for the picture of a tile. A picture has twice as many points as a
/// tile of heights, and four of them are enough for a cell of the ground.
pub fn below(&self, picture: Tile) -> Option<Arc<Heights>> {
    let wanted = picture.level.saturating_sub(3).max(4);
    self.around(picture.ancestors().find(|tile| tile.level <= wanted)?)
}

/// Whether there are heights for just this picture.
pub fn is_made_for(&self, picture: Tile) -> bool {
    let tile = picture.ancestors().nth(3);
    tile.is_some_and(|tile| self.heights.has(tile))
}

/// Reads a tile, without remembering it.
fn read(&self, tile: Tile) -> Option<Heights> {
    let corrections = self.corrections.read(tile);
    Heights::new(
        tile,
        self.unit,
        &self.heights.read(tile)?,
        corrections.as_deref(),
    )
}
```

A ship stays on the same tile for a long time. So the last tiles are kept in memory, with the newest
in front, and almost every question finds its answer in the first places of the list. Each one has a
note for which tile somebody has asked. Our first version had none, and looked for the ancestor every
time. For the flight of Volume 4, Chapter 5, this search alone took more than half of the time.

## A walk across the canyon

Now let us use it. The program walks from the south rim of the Grand Canyon to the north rim, and
asks for the height as a ship near the ground would get it, as a ship at 50 kilometers would, and as
one at 5000 kilometers would, if it asked at all:

```text
from the south rim of the Grand Canyon to the north, 112.1° west
latitude   height   slope   from 50 km   from 5000 km
 36.050°   2081 m   26.2°       2081 m         1823 m
 36.065°   1497 m   19.7°       1497 m         1840 m
 36.080°   1249 m   35.5°       1249 m         1864 m
 36.095°    985 m   25.9°        985 m         1892 m
 36.110°   1053 m   23.2°       1053 m         1924 m
 36.125°   1090 m   11.5°       1090 m         1960 m
 36.140°   1458 m   17.0°       1458 m         1997 m
 36.155°   1789 m   18.6°       1789 m         2035 m
 36.170°   1773 m   20.9°       1773 m         2074 m
 36.185°   2338 m   15.2°       2338 m         2112 m
 36.200°   2462 m    2.1°       2462 m         2149 m
 36.215°   2491 m    1.7°       2491 m         2184 m
 36.230°   2532 m    2.3°       2532 m         2221 m
```

The river is 1100 meters below the south rim and 1500 below the north rim. Every visitor knows that
the north rim is higher and colder. The slopes of up to 35 degrees are smaller than those that you
see in photographs, where the walls are vertical steps with flat terraces between them. Again it is
the distance of the points that makes the difference.

The columns "height" and "from 50 km" are equal, because there are no finer data here. From far away
there is no canyon at all.

## Ships that float

![What goes wrong if the picture is coarser than the physics. The ship stands correctly on a ground that nobody sees.](../images/ch08-mismatch.svg)

The picture and the physics use the same table, and still they can disagree. The picture draws a net
of triangles whose cells are as large as the distance allows. The physics uses a smooth curve
through the finest points. In the hills the two can differ by many meters. You would see a ship that
hovers above the ground, or that is stuck in it up to the windows.

A ship must not depend on the place of the camera. So it is the picture that has to follow. Our rule
has two parts:

- The physics near the ground always uses the finest level that exists, and never asks who is
  looking.
- The picture is refined until its cells are five meters wide wherever the camera is near, even if
  there are no finer pictures and no finer heights. The points of these small cells lie on the *same*
  cubic surface, computed by the same function.

Between two points of the net the picture is flat, and the surface is curved. If the slope changes
by one percent per meter, which is a rough hillside, the error in the middle of a cell of five
meters is $0.01 \cdot 5^2 / 8 = 0.03$ meters. Three centimeters are less than a tire gives way.

```rust
/// Whether it makes sense to draw this tile and not a quarter of its parent.
fn is_worth(&self, tile: Tile, viewer: &Viewer) -> bool {
    /// Below this one the cells of the net are five meters wide.
    const FINEST: u32 = 21;
    self.pictures.has(tile)
        || self.relief.as_ref().is_some_and(|relief| {
            let width = Tile::size(tile.level).to_radians() * self.radius;
            let is_near = viewer.distance(tile) < 2.0 * width;
            relief.is_made_for(tile) || is_near && tile.level <= FINEST
        })
}
```

This function decides for the tiles of Chapter 7 whether it is worth dividing them. A picture is a
reason, a tile of heights is one, and being near is the third.

## In Orbiter

The original's class `ElevationManager` does the same work, and the numbers in the files of level 17
mean the same there. Three things are worth knowing.

There is a second layer with the name `Elev_mod`. It contains corrections, with a special number
that means "no change here". This is how the runways became flat: somebody has drawn a rectangle of
constant height over the measured data. For our program a correction is one more loop when the tile
is read.

The original's launchpad has a setting with three values for the ground: none, linear and cubic. We
have only the last one, which is also what the original begins with.

And a ship asks only for the height *below* it. If you fly low toward a cliff, no instrument will
warn you. This is not a fault of the simulator. A radar altimeter looks down, too, and many real
accidents happened for exactly this reason.

## In Rust

The heights belong to a body, like its air. When the solar system is read, every body gets its
`Relief` if there is one, and the ships find it through their surroundings:

```rust
/// The body that a ship is near to.
#[derive(Clone, Copy, Debug)]
pub struct Neighborhood<'a> {
    /// The mean radius, in meters.
    pub radius: f64,
    /// How the body turns.
    pub spin: &'a Spin,
    /// Its air, if it has some.
    pub atmosphere: Option<&'a Atmosphere>,
    /// Its mountains, if it is not a ball.
    pub relief: Option<&'a Relief>,
    /// The direction to the Sun, in the global frame.
    pub sun: DVec3,
}

impl Neighborhood<'_> {
    /// How the body points at a date, and where the Sun is in its zenith then.
    fn moment(&self, date: f64) -> (DQuat, Daylight) {
        let attitude = self.spin.attitude_at(date);
        let sun = Place::from(attitude.inverse() * self.sun);
        let sun = [sun.longitude, sun.latitude];
        (attitude, Daylight { date, sun })
    }

    /// The altitude that no mountain reaches, in meters.
    pub fn highest(&self) -> f64 {
        self.relief.map_or(0.0, Relief::highest)
    }

    /// The ground below a place. Seen from far away, every body is a ball.
    /// C++: `SurfParam::alt_max`.
    pub fn ground(&self, place: Place) -> Ground {
        /// In meters.
        const FAR: f64 = 1e5;
        let altitude = place.radius - self.radius;
        let relief = self.relief.filter(|_| altitude < FAR);
        relief.map_or_else(Ground::default, |relief| relief.ground(place, altitude))
    }
}
```

From now on a ship has two altitudes. `altitude` is counted from the mean radius, and `height()`
from the ground below. The instruments show the second one when it is less than ten kilometers. The
letter R behind `ALT` says so: it is what a radar would measure.

There is one trap for the simulation. A `Relief` remembers the last tiles, so asking it a question
changes it, and several systems may ask at the same time. A `Mutex` keeps them apart. Does it make a
difference who comes first? Not for the answer: the height at a place does not depend on what else
is in the memory. This is what we need in order to keep the promise of Volume 1 that the same flight
gives the same numbers.

## At work

```sh
cargo run --release -- --scenario "Delta-glider/DG-S ready for takeoff"
```

The runway is four meters above the sea, and the lower right corner of the picture shows an altitude
of 6.47 meters. The rest is the ship itself: its center of mass is 2.47 meters above the ground,
because it stands on wheels. How it does that is the subject of Chapter 10.

![The runway of the Kennedy Space Center from the camera behind the glider. The number `Alt` in the lower right corner is the altitude of the ship's center above the mean radius of the Earth.](../images/screens/ch08-runway.png)

## How we know

The oracle has a tile with invented heights. Its original function computes forty heights between
the points, and we compare:

```rust
/// The oracle has this tile, too.
fn invented() -> Heights {
    let point = |row: usize, column: usize| {
        ((row * row * 7 + column * 13 + row * column * 3) % 401) as i16 - 200
    };
    let points = (0..STRIDE)
        .flat_map(|row| (0..STRIDE).map(move |column| point(row, column)));
    Heights {
        tile: Tile {
            level: 12,
            row: 87,
            column: 141,
        },
        unit: 0.5,
        points: points.collect(),
    }
}

#[test]
fn heights_are_the_originals() {
    const RADIUS: f64 = 6.371e6;
    let heights = invented();
    for case in cases(&section("flight", "heights")) {
        let place = Place {
            longitude: number(&case["longitude"]),
            latitude: number(&case["latitude"]),
            radius: RADIUS,
        };
        let ground = heights.ground(place, RADIUS);
        let golden = number(&case["height"]);
        assert!((ground.elevation - golden).abs() < 1e-6, "{golden}");
    }
}
```

A second test uses a plane, because there everybody knows the answer. Height *and* slope have to be
exact in the cells at the corners, too, where the curve needs the outer rows:

```rust
#[test]
fn a_plane_stays_a_plane() {
    let heights = slope();
    for place in [[0.0, 0.0], [17.25, 100.5], [255.9, 0.1], [256.0, 256.0]] {
        let [height, east, north] = heights.at(place);
        let expected = 0.5 * (3.0 * (place[0] + 1.0) + 2.0 * (place[1] + 1.0));
        assert!((height - expected).abs() < 1e-9, "{height}");
        assert!((east - 1.5).abs() < 1e-9 && (north - 1.0).abs() < 1e-9);
    }
}
```

And the real world is a test: the Dead Sea, whose shore is more than 400 meters below the oceans,
comes out at −415 meters, and Olympus Mons is the highest mountain of the table by far.

## What it leaves out

- The Earth is a ball here. In reality the distance of the sea from the center changes by 21
  kilometers between the equator and the poles.
- There are no overhanging rocks, no caves and no bridges. A table has one height for each place.
- The ground does not give way, and it is as hard on a swamp as on a runway.
- The gravity of a mountain is not computed. The real Himalayas pull a plumb line to the side, by
  about a hundredth of a degree.

## Summary

Heights are stored in the same tree as pictures, as 257 by 257 points with one more row around them.
Between the points a cubic curve with continuous slopes gives the height, and its derivative the
normal of the ground. The physics uses the finest tile when the ship is low, and coarser ones when
it is high. Where a tile is missing, an ancestor answers.

The physics decides where the ground is. The picture has to follow, with cells of five meters
wherever the camera is near.

## Exercises

1. **By hand.** Compute the cubic curve through the heights 0, 0, 10, 10 in the middle of the second
   piece, and at one tenth of it. Does it overshoot?
   *Hint:* Try the pieces before and after, too, with the heights 0, 0, 0, 10 and 0, 10, 10, 10.
2. **The true Everest.** The next finer level would have a point every 611 meters. If the mountain
   were a cone with a slope of 40 degrees, how much too low would the summit be at worst? Compare it
   with the error of 480 meters on level 10.
   *Hint:* The summit is at most half a diagonal away from the nearest point.
3. **Without the outer rows.** What would happen to the slope at the edge of a tile if the two
   further rows did not exist, and one took the last point twice? Predict what a wheel would feel.
   *Hint:* The slope at a point is that between its two neighbors.
4. **In code: a profile.** Change `ch08_elevation` so that it prints the heights along a great
   circle between two places. Fly from Lima to La Paz.
   *Hint:* No spherical triangles are needed. Turn the unit vector of the first place about the axis
   that is perpendicular to both.
5. **In code: warning.** Write a function that looks for the highest ground in the direction of
   flight within the next 30 seconds, and says how many meters the ship has to climb. How many
   places must it ask?
   *Hint:* The cells of the level that belongs to your altitude are a good step.
