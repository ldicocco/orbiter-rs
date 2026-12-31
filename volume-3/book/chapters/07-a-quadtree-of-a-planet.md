# Chapter 7 · A Quadtree of a Planet

Seen from the Moon, the Earth is as large as a coin at arm's length, and a picture of 1000 by 1000
pixels has more detail than you can see. Seen from a cockpit on a runway, the same planet needs a
picture with hundreds of trillions of pixels. You can fly from the one place to the other without a
pause, and at no moment may you notice that the picture has been exchanged. How does one store such
a picture, and which part of it is worth drawing now?

The answer is old and simple. Do not draw what is not there, and do not draw finely what is far
away. A tree with four branches at each node does both.

**In this chapter you will learn:**

- how the original cuts a planet into tiles and numbers them
- how thousands of tiles fit into one file, and how to find one of them with a few jumps
- how to choose a set of tiles that is equally sharp everywhere on the screen
- what to draw where a tile is missing, or while it is still on its way
- how to load tiles without stopping the program

## Rows and columns

![The first levels of the tree. The dot is Cape Canaveral, and the dark tile is the one that contains it.](../images/ch07-levels.svg)

A tile is a rectangle in latitude and longitude. Level $n \geq 4$ has $2^{n-4}$ rows, counted from
the north pole, and $2^{n-3}$ columns, counted from 180 degrees west. For a place with the longitude
$\lambda$ and the latitude $\phi$ in degrees,

$$
\text{row} = \left\lfloor \frac{90 - \phi}{180}\thinspace  2^{n-4} \right\rfloor, \qquad
\text{column} = \left\lfloor \frac{180 + \lambda}{360}\thinspace  2^{n-3} \right\rfloor.
$$

So the first level that divides the planet has two tiles, the west and the east. From there on every
tile has four children, at twice its row and column, plus zero or one. The other way round, the
parent of a tile has half its numbers, rounded down. No tables are needed to walk through the tree.
The numbers know the way:

```rust
/// A tile of level 4 or higher. The levels 1 to 3 are pictures of the whole planet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tile {
    /// 4 for the first level that divides the planet.
    pub level: u32,
    /// Counted from the north pole.
    pub row: u32,
    /// Counted from 180° west.
    pub column: u32,
}

impl Tile {
    /// The two halves of a planet: the west and the east.
    pub const ROOTS: [Self; 2] = [Self::root(0), Self::root(1)];

    const fn root(column: u32) -> Self {
        Self {
            level: 4,
            row: 0,
            column,
        }
    }

    /// The height and the width of the tiles of a level, in degrees.
    pub fn size(level: u32) -> f64 {
        180.0 / f64::from(Self::rows(level))
    }

    /// The number of rows of a level. There are twice as many columns.
    pub fn rows(level: u32) -> u32 {
        1 << (level - 4)
    }

    /// The tile that contains a place, given in degrees.
    pub fn at(longitude: f64, latitude: f64, level: u32) -> Self {
        let size = Self::size(level);
        let last = Self::rows(level) - 1;
        Self {
            level,
            // The south pole and 180° east belong to the last tile.
            row: (((90.0 - latitude) / size) as u32).min(last),
            column: (((longitude + 180.0) / size) as u32).min(2 * last + 1),
        }
    }

    /// The longitude of the western and the latitude of the southern edge, in degrees.
    pub fn southwest(self) -> [f64; 2] {
        let size = Self::size(self.level);
        [
            f64::from(self.column) * size - 180.0,
            90.0 - f64::from(self.row + 1) * size,
        ]
    }

    /// Northwest, northeast, southwest, southeast: the order in the archives.
    pub fn children(self) -> [Self; 4] {
        [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(south, east)| Self {
            level: self.level + 1,
            row: 2 * self.row + south,
            column: 2 * self.column + east,
        })
    }

    /// The tile of the level before that contains this one. Level 4 has none.
    pub fn parent(self) -> Option<Self> {
        (self.level > 4).then(|| Self {
            level: self.level - 1,
            row: self.row / 2,
            column: self.column / 2,
        })
    }

    /// The tile itself, its parent, and so on up to level 4.
    pub fn ancestors(self) -> impl Iterator<Item = Self> {
        std::iter::successors(Some(self), |tile| tile.parent())
    }

    /// The path of its file below the folder of a layer, without the extension.
    pub fn path(self) -> String {
        format!("{:02}/{:06}/{:06}", self.level, self.row, self.column)
    }
}
```

(The levels 1 to 3 are pictures of the whole planet with 128, 256 and 512 pixels, for great
distances. We have the maps of Volume 1 for that.)

![A globe with the tiles of level 7. Each tile gets a mesh of its own, with the same number of points.](../images/ch07-sphere.svg)

The tiles become narrow toward the poles, and there they waste pixels. Other programs use the six
faces of a cube to avoid this. But the arithmetic stays simple, and the tile sets that people have
made for Orbiter over many years can be used as they are.

`ch07_tiles` prints the tiles of all levels at the northern end of the runway of the Kennedy Space
Center:

```text
The tiles at -80.7067°, 28.6321°:
level     row  column   width x height, km   layers
    4       0       0  17567.56 x 20015.12   Surf Mask Elev Cloud
    5       0       1   8783.78 x 10007.56   Surf Mask Elev Cloud
    6       1       2   4391.89 x  5003.78   Surf Mask Elev Cloud
    7       2       4   2195.95 x  2501.89   Surf Mask Elev Cloud
    8       5       8   1097.97 x  1250.94   Surf Mask Elev Cloud
    9      10      17    548.99 x   625.47   Surf Mask Elev Cloud
   10      21      35    274.49 x   312.74   Surf Mask Elev
   11      43      70    137.25 x   156.37   Surf Mask Elev
   12      87     141     68.62 x    78.18   Surf Mask Elev
   13     174     282     34.31 x    39.09   Surf Mask Elev
   14     349     564     17.16 x    19.55   Surf Mask Elev
   15     698    1129      8.58 x     9.77   Surf Mask Elev
   16    1396    2259      4.29 x     4.89   Surf Mask Elev
   17    2792    4518      2.14 x     2.44   Surf Mask Elev
   18    5585    9037      1.07 x     1.22   Surf Mask
   19   11171   18075      0.54 x     0.61   Surf Mask
```

Every picture has 512 by 512 pixels. So on level 19 a pixel is 1.2 meters of runway from north to
south, and one meter from west to east. A picture of the whole planet in this quality would have
$2^{31}$ tiles. Nobody has them, and nobody has to: the last column says which layers have a tile
here, and on most of the land the table ends at level 10.

## Seven thousand tiles in one file

A layer of the Earth has thousands of tiles. As single files they would need a folder for each row,
and a computer spends more time opening small files than reading them. So the original packs a layer
into one file, `Textures/Earth/Archive/Surf.tree`, with a table of contents at its beginning.

The table is the tree itself. Each entry has the place of a compressed tile, its size after
unpacking, and the numbers of the entries of its four children. A number of $2^{32} - 1$ says that
there is no such child. To find a tile, we begin with the largest one that contains it, and go down:

```rust
/// The node of a tile. C++: `ZTreeMgr::Idx`.
fn node(&self, tile: Tile) -> Option<usize> {
    let node = match tile.parent() {
        Some(parent) => {
            let quarter = 2 * (tile.row % 2) + tile.column % 2;
            self.nodes.get(self.node(parent)?)?.children[quarter as usize]
        }
        None if tile.level == 4 => self.roots[3 + tile.column as usize % 2],
        None => *self.roots.get(tile.level.checked_sub(1)? as usize)?,
    };
    (node != NONE).then_some(node as usize)
}

/// Whether the archive has something for this tile.
pub fn has(&self, tile: Tile) -> bool {
    let node = self.node(tile).and_then(|node| self.nodes.get(node));
    node.is_some_and(|node| node.size > 0)
}
```

The function calls itself with the parent until it arrives at level 4. The digits of row and column
in base 2 are the description of the way: the last digit of both says which of the four children to
take. The question whether the runway has a tile of level 19 is answered after 15 jumps in a table,
without touching the disk.

How many tiles are there? One look at all entries says it:

```text
The number of tiles in some archives, level by level from 1:
Earth Surf: 7114 = 1 + 1 + 1 + 2 + 8 + 32 + 128 + 217 + 868 + 3472 + 41 + 102 + 265 + 8 + 27 + 29 + 105 + 383 + 1424
Earth Mask: 7114 = 1 + 1 + 1 + 2 + 8 + 32 + 128 + 217 + 868 + 3472 + 41 + 102 + 265 + 8 + 27 + 29 + 105 + 383 + 1424
Earth Elev: 6201 = 0 + 0 + 0 + 2 + 8 + 32 + 119 + 384 + 1204 + 3971 + 42 + 104 + 265 + 8 + 27 + 9 + 26
Earth Cloud: 2733 = 1 + 1 + 1 + 2 + 8 + 32 + 128 + 512 + 2048
Moon Surf: 2743 = 1 + 1 + 1 + 2 + 8 + 32 + 128 + 512 + 2048 + 2 + 8
Mars Surf: 3533 = 1 + 1 + 1 + 2 + 8 + 32 + 128 + 512 + 2048 + 160 + 640
```

The Earth is complete to level 7, with $2 \cdot 4^3 = 128$ tiles. The deserts and forests of the
levels 8 to 10 cover the land and leave out most of the sea. What follows are islands of detail
around the bases, and 1424 tiles of level 19 around the runways.

Reading a tile is one jump in the file and one call to unpack it:

```rust
/// Reads a tile and unpacks it. C++: `ZTreeMgr::ReadData`.
pub fn read(&self, tile: Tile) -> Option<Vec<u8>> {
    let index = self.node(tile)?;
    let node = self.nodes.get(index).filter(|node| node.size > 0)?;
    let [start, length] = self.data;
    // The next tile begins where this one ends.
    let end = self.nodes.get(index + 1).map_or(length, |next| next.place);
    let mut packed = Vec::new();
    {
        let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        let place = start.checked_add(node.place)?;
        file.seek(SeekFrom::Start(place)).ok()?;
        let mut tile = file.by_ref().take(end.checked_sub(node.place)?);
        tile.read_to_end(&mut packed).ok()?;
    }
    let size = usize::try_from(node.size).ok()?;
    miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&packed, size).ok()
}
```

Two lines deserve a look. The entry does not say how long the *packed* tile is. But the tiles stand
in the file in the order of the table, so each one ends where the next begins. And the `Mutex` is
there because several threads will ask at the same time, and a file has only one place at which it
is read. The lock is held while reading, and the braces make sure that it is released before the
unpacking, which takes longer.

## Which tiles

Now the main question. A tile with the width $w$ in the distance $d$ covers about the angle $w/d$.
If this is too much, its children should be used instead:

$$
\frac{w}{d} > \tau \quad\Rightarrow\quad \text{divide}.
$$

What is too much? A window with 1080 rows that shows 50 degrees has pixels of
$2 \tan 25° / 1080 = 0.00086$. A tile has 512 pixels of its own. The two agree if

$$
\tau = 512 \cdot 0.00086 = 0.44 .
$$

With a telescope, that is with a smaller field of view, $\tau$ becomes smaller, and the tiles become
finer. We do not have to do anything for that.

The distance $d$ is that to the *nearest* point of the tile. If the eye is above the tile, that is
its altitude. If it is not, the nearest point is on an edge, and the only small difficulty is that a
degree of longitude is not a fixed length:

```rust
/// Somebody who looks at a planet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewer {
    /// The eye, in the axes of the planet, in meters from its center.
    pub eye: DVec3,
    /// How far the ground below the eye is from the center, in meters.
    pub ground: f64,
    /// How far the highest mountain is above this ground, in meters.
    pub highest: f64,
    /// A tile may be as wide as this times its distance, and no wider.
    pub coarseness: f64,
}

impl Viewer {
    /// The angle at the center of the planet between the eye and the nearest point of a
    /// tile.
    fn angle_to(&self, tile: Tile) -> f64 {
        let eye = Place::from(self.eye);
        let size = Tile::size(tile.level).to_radians();
        let [west, south] = tile.southwest().map(f64::to_radians);
        // How far the eye is east of the middle of the tile, and then outside of its
        // edges.
        let aside = eye.longitude - (west + size / 2.0);
        let aside = (aside + PI).rem_euclid(2.0 * PI) - PI;
        let aside = (aside.abs() - size / 2.0).max(0.0);
        let (sin, cos) = eye.latitude.sin_cos();
        // The square of half the chord to a point of the nearest meridian.
        let chord = |latitude: f64| {
            let across = (aside / 2.0).sin().powi(2) * cos * latitude.cos();
            ((latitude - eye.latitude) / 2.0).sin().powi(2) + across
        };
        // Where the meridian comes nearest, or the end of the tile that is nearer.
        let foot = sin.atan2(cos * aside.cos());
        let nearest = [foot.clamp(south, south + size), south, south + size]
            .map(chord)
            .into_iter()
            .fold(1.0, f64::min);
        2.0 * nearest.sqrt().asin()
    }

    /// The distance from the eye to the nearest point of a tile, in meters.
    pub fn distance(&self, tile: Tile) -> f64 {
        let angle = self.angle_to(tile);
        let eye = self.eye.length();
        // The theorem of Pythagoras, in a form that does not lose the digits of small
        // angles.
        let across = 2.0 * (angle / 2.0).sin() * (eye * self.ground).sqrt();
        across.hypot(eye - self.ground)
    }
```

Do you recognize the formula with the squares of sines? It is the haversine formula of navigation,
made for small angles. The textbook formula uses the arc cosine of a number near 1, and at a
distance of ten meters it has no correct digits left. You met the same trap in Volume 1, Chapter 7.

With this the choice is a walk through the tree. It begins with the two halves of the planet, and
everything that looks too large is replaced by its children. What is behind the horizon is left out
(Chapter 9 explains where that is):

```rust
/// The tiles that show the visible part of the planet, each point exactly once.
///
/// A tile gives way to its children if at least one of them is there, and if nobody
/// has to wait for the others.
pub fn cover(&self, mut ask: impl FnMut(Tile) -> Supply) -> Vec<Tile> {
    let is_visible = |tile: &Tile| !self.is_behind_horizon(*tile);
    let mut chosen = Vec::new();
    let mut waiting: Vec<_> = Tile::ROOTS.into_iter().filter(is_visible).collect();
    while let Some(tile) = waiting.pop() {
        if self.is_too_coarse(tile) {
            let children = tile.children().into_iter();
            let visible: Vec<_> = children.filter(is_visible).collect();
            // Everybody has to be asked, because the question may start the loading.
            let supply: Vec<_> = visible.iter().map(|&child| ask(child)).collect();
            if supply.contains(&Supply::Ready) && !supply.contains(&Supply::Coming)
            {
                waiting.extend(visible);
                continue;
            }
        }
        chosen.push(tile);
    }
    chosen
}
```

![The tiles for an eye 400 kilometers above Cape Canaveral. The rule gives many small tiles below the ship and a few large ones around them. What is behind the horizon is left out.](../images/ch07-refinement.svg)

And now see how cheap this is. The third and the fifth column are the finest levels that were
chosen:

```text
On the way down from space:
   height   tiles  finest   tiles that exist  finest
 36000 km       7       5                  7       5
  2000 km     112       9                106       9
   400 km     212      11                178      11
    50 km     378      14                141      14
    10 km     531      17                173      17
     1 km     778      20                319      19
   0.1 km     887      21                321      19
 0.002 km     873      21                317      19
```

From orbit 212 tiles do the work of 32,768. On the way from 400 kilometers down to two meters the
picture becomes sharper by a factor of 1000, and there are only four times as many tiles. This is
the whole charm of the tree. Each additional level adds a ring of about the same number of tiles,
because each ring *looks* like the one around it.

The numbers of the table are also a warning. 317 pictures of 512 by 512 pixels need 440 megabytes of
memory in the graphics card, together with their smaller copies. That is much, but it is possible.
With $\tau$ half as large it would be four times as much.

## When a child is missing

In the table above, `cover` asks a function about every child, and gets one of three answers:

```rust
/// Whether there is a tile to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supply {
    /// It can be drawn now.
    Ready,
    /// It exists, but it is still on its way.
    Coming,
    /// It does not exist. A quarter of its parent stands in for it.
    Missing,
}
```

*Missing* is the normal case near the end of the tree. Of the four children of a tile near the
runway perhaps only one exists. Our first version of the program divided a tile only if all four
were there. The result was a runway that nobody could read: the finest tile on the way down had
level 12, although there are tiles of level 19. One missing child, out in the sea, was enough to
stop everything.

So now one child that exists is enough. The others get a mesh of their own, and a picture that is
borrowed: a quarter of that of their parent, or a sixteenth of that of their grandparent.

*Coming* is different. A tile that is on its way will be there in a moment. Until then the parent
stays, for all four. If the children were shown one after the other, you would see a chessboard.

![Where a tile comes from. While it is on its way, or if it does not exist, a quarter of its parent stands in for it.](../images/ch07-loading.svg)

From this follow two properties that a test can check. Each place of the visible planet is covered,
and none twice:

```rust
/// Every tile of a level belongs to exactly one of the chosen ones, or is out of
/// sight.
#[test]
fn nothing_is_shown_twice() {
    const LEVEL: u32 = 10;
    let viewer = above([-80.7, 28.6], 700e3);
    let chosen = viewer.cover(|tile| {
        // The tiles in the east are missing, and their parents have to help.
        match tile {
            tile if tile.level > LEVEL => Supply::Missing,
            tile if tile.level > 7 && tile.column % 4 == 3 => Supply::Missing,
            _ => Supply::Ready,
        }
    });
    for row in 0..Tile::rows(LEVEL) {
        for column in 0..2 * Tile::rows(LEVEL) {
            let tile = Tile {
                level: LEVEL,
                row,
                column,
            };
            let shown = tile.ancestors().filter(|tile| chosen.contains(tile));
            match shown.count() {
                0 => assert!(viewer.is_behind_horizon(tile), "{tile:?}"),
                count => assert_eq!(count, 1, "{tile:?}"),
            }
        }
    }
}
```

## In Orbiter

The archives are read by `ZTreeMgr.cpp`. (The name of the class says what is inside: trees,
compressed with zlib.) The core itself needs only two layers of them, the heights and their
corrections. The pictures are the business of the graphics client, and it has a loader and a tree of
its own. We may not look into it (its license is another one), so everything from "Which tiles" on
is ours.

There is a second way to store tiles, one file for each, in folders like
`Textures/Earth/Surf/19/011171/018075.dds`. People who make a new base for a single place use it.
The original has a setting for what counts. We always look for a single file first, and then into
the archive:

```rust
/// The tiles of a layer: single files, and an archive.
#[derive(Debug, Default)]
pub struct TileSource {
    archive: Option<Archive>,
    /// Where single files can be: first in the add-ons, then in the installation.
    folders: Vec<PathBuf>,
    /// The extension of these files.
    extension: &'static str,
    files: BTreeSet<Tile>,
}

impl TileSource {
    /// Looks what there is for a planet.
    pub fn open(orbiter: &Installation, planet: &str, layer: Layer) -> Self {
        let folder = format!("Textures/{planet}/{layer}");
        let names = |path: &str, extension| {
            let names = orbiter.names(&format!("{folder}/{path}"), extension);
            names
                .into_iter()
                .filter_map(|name| name.split('.').next()?.parse::<u32>().ok())
        };
        let mut files = BTreeSet::new();
        for level in 4..=22 {
            for row in orbiter.folders(&format!("{folder}/{level:02}")) {
                let columns = names(&format!("{level:02}/{row}"), layer.extension());
                let Ok(row) = row.parse() else { continue };
                files.extend(columns.map(|column| Tile { level, row, column }));
            }
        }
        Self {
            archive: Archive::open(orbiter, planet, layer).ok(),
            folders: orbiter.all(&folder).collect(),
            extension: layer.extension(),
            files,
        }
    }

    /// Whether there is nothing at all.
    pub fn is_empty(&self) -> bool {
        self.archive.is_none() && self.files.is_empty()
    }

    /// Whether there is something for this tile.
    pub fn has(&self, tile: Tile) -> bool {
        self.files.contains(&tile)
            || self
                .archive
                .as_ref()
                .is_some_and(|archive| archive.has(tile))
    }

    /// The file of a tile. Single files come first, so that people can replace a part
    /// of an archive.
    pub fn read(&self, tile: Tile) -> Option<Vec<u8>> {
        let file = self.files.contains(&tile).then(|| {
            let path = format!("{}.{}", tile.path(), self.extension);
            let mut folders = self.folders.iter();
            folders.find_map(|folder| fs::read(folder.join(&path)).ok())
        });
        let archived = || self.archive.as_ref()?.read(tile);
        file.flatten().or_else(archived)
    }
}
```

The names of all single files are read once, at the beginning. After that `has` is a search in a
set.

## In Rust

The pictures of a planet belong to `orbiter-view`. In every frame a system asks which tiles are
needed, and this is where the three answers come from:

```rust
/// Chooses the tiles that this frame needs, and sends for those that are missing.
fn survey(
    clock: Res<Clock>,
    eye: Res<Eye>,
    lens: Single<&Projection, With<Camera3d>>,
    mut planets: Query<
        (&State, &Rotation, &mut Land, &mut Visibility),
        Without<PieceOf>,
    >,
    mut tiles: Query<&mut Visibility, With<PieceOf>>,
) {
    let Projection::Perspective(lens) = *lens else {
        return;
    };
    // One point of a picture for each pixel, if the window has 1080 rows.
    let coarseness = 512.0 * 2.0 * (f64::from(lens.fov) / 2.0).tan() / 1080.0;
    for (state, Rotation(spin), mut land, mut ball) in &mut planets {
        let to_planet = spin.attitude_at(clock.date()).inverse();
        let place = to_planet * (eye.0 - state.position);
        land.now += 1;
        let chosen = land.choose(place, coarseness);
        // The ball stays until there is something better.
        ball.set_if_neq(if chosen.is_empty() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        for piece in land.ready() {
            let is_shown = chosen.contains(&piece.entity);
            if let Ok(mut visibility) = tiles.get_mut(piece.entity) {
                visibility.set_if_neq(if is_shown {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }
}

impl Land {
    fn ready(&self) -> impl Iterator<Item = &Ready> {
        self.pieces.values().filter_map(|piece| match piece {
            Piece::Ready(ready) => Some(ready),
            Piece::Coming(_) => None,
        })
    }

    /// The tiles for an eye at a place in the axes of the planet. There are none if the
    /// planet is so far away that a ball is good enough.
    fn choose(&mut self, eye: DVec3, coarseness: f64) -> Vec<Entity> {
        const FAR: f64 = 60.0;
        let stock = Arc::clone(&self.stock);
        let Stock { radius, .. } = *stock;
        if eye.length() * coarseness > FAR * radius * 0.4 {
            return Vec::new();
        }
        let place = Place::from(eye);
        let relief = stock.relief.as_ref();
        let ground = relief.map(|relief| relief.ground(place, place.radius - radius));
        let elevation = ground.unwrap_or_default().elevation;
        let viewer = Viewer {
            eye,
            ground: radius + elevation,
            highest: stock.highest - elevation,
            coarseness,
        };

        let mut wishes = Vec::new();
        let is_worth = |tile: Tile| stock.is_worth(tile, &viewer);
        let now = self.now;
        let mut ask = |tile: Tile| match self.pieces.get_mut(&tile) {
            Some(Piece::Ready(ready)) => {
                // Also a tile that waits for its neighbors is needed.
                ready.used = now;
                Supply::Ready
            }
            Some(Piece::Coming(_)) => Supply::Coming,
            // All four are needed if one of them is worth it.
            None if tile
                .parent()
                .is_none_or(|parent| parent.children().into_iter().any(is_worth)) =>
            {
                wishes.push(tile);
                Supply::Coming
            }
            None => Supply::Missing,
        };
        // Without its two halves, a planet has no ground.
        let has_halves = Tile::ROOTS.map(&mut ask) == [Supply::Ready; 2];
        let tiles = if has_halves {
            viewer.cover(ask)
        } else {
            Vec::new()
        };
        self.send_for(wishes, &viewer);
        let entities = tiles
            .iter()
            .filter_map(|tile| match self.pieces.get(tile)? {
                Piece::Ready(ready) => Some(ready.entity),
                Piece::Coming(_) => None,
            });
        entities.collect()
    }

    /// Starts to read tiles, the largest and nearest ones first.
    fn send_for(&mut self, mut wishes: Vec<Tile>, viewer: &Viewer) {
        let coming = self.pieces.len() - self.ready().count();
        wishes.sort_by(|a, b| {
            let distances = [a, b].map(|tile| viewer.distance(*tile));
            let nearer = distances[0].total_cmp(&distances[1]);
            a.level.cmp(&b.level).then(nearer)
        });
        for tile in wishes.into_iter().take(HANDS.saturating_sub(coming)) {
            let stock = Arc::clone(&self.stock);
            let task =
                AsyncComputeTaskPool::get().spawn(async move { stock.cut(tile) });
            self.pieces.insert(tile, Piece::Coming(task));
        }
    }
}
```

`choose` is called for a planet when it is near enough. The closure `ask` looks into the map of all
tiles that we know. If a tile is not in it, but exists on the disk, the closure writes it on a list
of wishes and says *Coming*. When the walk through the tree is over, the wishes are sorted, and the
first ones are sent for: the largest tiles first, and among equals the nearest.

The order matters. When you jump to a planet, hundreds of tiles are missing at once. With this order
you see a blurred planet after a fraction of a second, and it becomes sharp ring by ring. In the
opposite order you would look at a white ball until the last tile has arrived.

Reading is done by a task in the background, in the same way as for the maps in
Volume 1, Chapter 21. Twelve tasks at a time are enough to keep all cores busy. More would only mean
that they read tiles for places that you have already left. In a later frame the results are
collected:

```rust
/// Puts the tiles that have been read into the scene, and forgets those that nobody has
/// needed for the longest time.
fn arrive(
    mut commands: Commands,
    mut planets: Query<(Entity, &mut Land, Option<&Overcast>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<GroundMaterial>>,
    shared: Res<Shared>,
    airs: Res<Airs>,
) {
    for (planet, mut land, overcast) in &mut planets {
        let land = &mut *land;
        let clouds = overcast.map_or(&shared.darkness, |overcast| &overcast.picture);
        let mut cuts = Vec::new();
        for (tile, piece) in &mut land.pieces {
            if let Piece::Coming(task) = piece
                && let Some(cut) = block_on(poll_once(task))
            {
                cuts.push((*tile, cut));
            }
        }
        for (tile, cut) in cuts {
            let parent = tile.parent().and_then(|tile| land.pieces.get(&tile));
            let borrowed = match parent {
                Some(Piece::Ready(Ready {
                    picture, cities, ..
                })) => Some([picture, cities].map(Handle::clone)),
                _ => None,
            };
            let own = cut.picture.map(|picture| {
                let cities = cut.cities.map(|cities| images.add(cities));
                [
                    images.add(picture),
                    cities.unwrap_or_else(|| shared.darkness.clone()),
                ]
            });
            let Some([picture, cities]) = own.or(borrowed) else {
                // Its parent has been forgotten in the meantime.
                land.pieces.remove(&tile);
                continue;
            };
            let entity = commands.spawn((
                PieceOf {
                    planet,
                    middle: cut.middle,
                },
                Mesh3d(meshes.add(cut.mesh)),
                MeshMaterial3d(materials.add(GroundMaterial {
                    country: land.country.clone(),
                    picture: picture.clone(),
                    cities: cities.clone(),
                    grain: shared.grain.clone(),
                    repeats: cut.repeats,
                    clouds: clouds.clone(),
                    airs: airs.airs.clone(),
                    rays: airs.rays.clone(),
                    glows: airs.glows.clone(),
                    beams: airs.beams.clone(),
                })),
                Visibility::Hidden,
            ));
            let ready = Ready {
                entity: entity.id(),
                picture,
                cities,
                used: land.now,
            };
            land.pieces.insert(tile, Piece::Ready(ready));
        }

        let too_many = land.pieces.len().saturating_sub(KEPT);
        let mut idle: Vec<_> = land
            .pieces
            .iter()
            .filter_map(|(tile, piece)| match piece {
                Piece::Ready(ready) if ready.used < land.now => {
                    Some((ready.used, *tile, ready.entity))
                }
                _ => None,
            })
            .collect();
        idle.sort_unstable();
        for (_, tile, entity) in idle.into_iter().take(too_many) {
            land.pieces.remove(&tile);
            commands.entity(entity).despawn();
        }
    }
}
```

The second half of this function is the opposite of loading. Whoever flies around the Earth once has
seen thousands of tiles, and the memory would be full after an hour. So every tile remembers the
number of the frame in which it was needed last, and when there are more than 700, those go whose
number is the smallest. Programmers call this a cache with the rule *least recently used*. It has
one trap: the parents of the tiles on the screen are not on the screen themselves. If we forgot
them, the view would fall back by many levels as soon as you climb. This is why `choose` marks all
ancestors of a chosen tile as used.

## At work

You need the tiles of an installation of Orbiter 2016 or later. They are too large for the
repository of the original, and for ours, too. A command connects them, without copying anything:

```sh
python3 tools/upstream.py tiles /path/to/Orbiter
cargo run --release -- --look-at Earth --from Sun --distance 1.25 --date 2026-06-21T17:00
```

![Florida, Cuba and the Bahamas from an altitude of 1600 kilometers. The bright spot in the middle is the reflection of the Sun on the sea. The air and the clouds come from Chapters 14 and 15.](../images/screens/ch07-florida.png)

Now go nearer with the mouse wheel. The picture becomes sharp ring by ring. If you have no tiles,
everything works as before, and the Earth is the painted globe of Volume 1.

`ch07_tiles` takes a longitude and a latitude as arguments. Try your own town.

## How we know

- The names and the order of the tiles come from the original's source. For `Archive` a test writes
  a small archive with two tiles and reads it again.
- The number of tiles that the program finds in the archive of the Earth, 7114, is the number of
  entries with content in its table. The sum of the levels is the same.
- The test above checks the choice of tiles for all 8192 tiles of level 10. Another one compares the
  distance to a tile with that to 441 of its points.
- And the picture is the best test of all. If row and column were exchanged, or the order of the
  children, Florida would not look like Florida.

## What it leaves out

- There is no soft change from a tile to its children. In a slow approach you can see how a part of
  the ground becomes sharp in one moment.
- The tiles of the whole circle around you are loaded, also those behind your back. This costs
  memory, but you can turn your head without waiting.
- At the poles the tiles are narrow triangles, and $w$ is their width in the other direction. They
  are finer than necessary.

## Summary

A planet is a tree. Two tiles are its halves, and each tile has four children with twice the detail.
Row and column of a tile say where it is, and their binary digits describe the way to it. An archive
stores the tiles of a layer in one file, with the tree as its table of contents.

To draw a planet, begin with the halves and divide everything that looks larger than $\tau$. The
number of tiles grows only by a fixed amount for each doubling of the sharpness. Where a child does
not exist, a quarter of its parent stands in for it. While a child is still on its way, the parent
stays. Tiles are read in the background, the largest first, and the ones that nobody has used for
the longest time are forgotten.

## Exercises

1. **By hand.** Which row and column on level 6 has Sydney (151.2° east, 33.9° south)? What is its
   parent?
   *Hint:* Level 6 has 4 rows and 8 columns.
2. **Counting pixels.** How many tiles would level 19 have for the whole Earth, and how many
   terabytes would they need in the format of Appendix C? How much of this does the archive have?
   *Hint:* A tile has 131,200 bytes before it is packed.
3. **A better screen.** Your window has 2160 rows. What is $\tau$ if every pixel gets its own point
   of a picture? Predict the number of tiles at 400 kilometers, then change `ch07_tiles` and
   compare.
   *Hint:* The area of a ring is proportional to the square of its width.
4. **In code: the way of a tile.** Write a function that turns a tile into a text of digits, one for
   each level: 0 for northwest, 1 for northeast, 2 for southwest, 3 for southeast. Web maps call
   this a *quadkey*. What do the keys of two neighboring tiles have in common, and when nothing?
   *Hint:* `ancestors` gives the way backwards.
5. **In code: the crowded cache.** Simulate one orbit of the Earth at 400 kilometers with `cover`,
   and count how many different tiles were needed, and how many were loaded twice if only 300 are
   kept. *Hint:* Move the eye by a hundredth of the orbit at a time, and keep the tiles in a
   `VecDeque`.
