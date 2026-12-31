# Appendix C · Tiles and Trees: File Formats

This appendix is for people who want to read the surface of a planet from an Orbiter installation,
or to make one. It describes the files of Orbiter 2016 and later. The facts come from the source
(`Src/Orbiter/elevmgr.cpp`, `ZTreeMgr.cpp`, `Base.cpp`, `Baseobj.cpp`), from the developer manual,
and from looking into the files of an installation of Orbiter 2024. All numbers in files are
little-endian.

## Where things are

```text
Config/<Planet>.cfg                        parameters, and which formats are used
Config/<Planet>/Base/*.cfg                 surface bases
Config/<Planet>/Label.cfg                  kinds of labels and their colors
Textures/<Planet>/Archive/<Layer>.tree     all tiles of a layer in one file
Textures/<Planet>/<Layer>/08/000005/000007.dds    or: one file for each tile
```

If both exist, a setting decides which are used: single files, archives, or first single files and
then the archive. People who make tiles for one place use single files, and the big sets come as
archives.

| Layer | File | Content |
|---|---|---|
| `Surf` | `.dds` | color, 512 by 512 pixels |
| `Mask` | `.dds` | water and night lights |
| `Cloud` | `.dds` | clouds with transparency |
| `Elev` | `.elv` | heights |
| `Elev_mod` | `.elv` | corrections to the heights |
| `Label` | `.lab` | names |

## Numbers of tiles

Levels 1, 2 and 3 are one picture of the whole planet with 128, 256 and 512 pixels. From level 4 on,
a level $n$ has $2^{n-4}$ rows and $2^{n-3}$ columns of equal size in degrees. Row 0 touches the
north pole, and column 0 begins at 180 degrees west.

![A tile and its four children. The second and the third number double with each level.](../images/appc-children.svg)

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

For Cape Canaveral the program `appc_tiles` prints:

```text
level    tiles in all       tile's height     pixel    height data   file
                                    km         m              m
    4               2           20015.118  39092.03       78184.06   04/000000/000000
    5               8           10007.559  19546.01       39092.03   05/000000/000001
    6              32            5003.780   9773.01       19546.01   06/000001/000002
    7             128            2501.890   4886.50        9773.01   07/000002/000004
    8             512            1250.945   2443.25        4886.50   08/000005/000008
    9            2048             625.472   1221.63        2443.25   09/000010/000017
   10            8192             312.736    610.81        1221.63   10/000021/000035
   11           32768             156.368    305.41         610.81   11/000043/000070
   12          131072              78.184    152.70         305.41   12/000087/000141
   13          524288              39.092     76.35         152.70   13/000174/000282
   14         2097152              19.546     38.18          76.35   14/000349/000565
   15         8388608               9.773     19.09          38.18   15/000698/001130
   16        33554432               4.887      9.54          19.09   16/001397/002260
   17       134217728               2.443      4.77           9.54   17/002795/004521
   18       536870912               1.222      2.39           4.77   18/005590/009042
   19      2147483648               0.611      1.19           2.39   19/011180/018085
   20      8589934592               0.305      0.60           1.19   20/022360/036171
   21     34359738368               0.153      0.30           0.60   21/044721/072343
```

The columns "pixel" and "height data" are distances on the ground from north to south. From west to
east they are smaller by the cosine of the latitude.

**Old names.** Before 2016 the detailed tiles near bases had names like `Earth_2_W0462_N0161.dds`:
the planet, a resolution, and numbers that count from the equator and the zero meridian. The
conversion:

```rust
/// The tile that was called `<Planet>_<resolution>_<W|E>xxxx_<N|S>yyyy` before 2016.
/// West and south are negative here; the numbers in the south begin with 1.
pub fn from_old_name(resolution: u32, east: i32, north: i32) -> Option<Self> {
    let half = 1i32 << (resolution + 7);
    Some(Self {
        level: resolution + 12,
        row: u32::try_from(half - 1 - north).ok()?,
        column: u32::try_from(2 * half + east).ok()?,
    })
}
```

## Pictures

The `.dds` files have the usual header of 128 bytes and blocks of 4 by 4 pixels. They contain no
smaller versions of themselves (mipmaps).

| Layer | Compression | Bytes, 512 by 512 | Alpha channel |
|---|---|---|---|
| `Surf` | DXT1 (BC1) | 131,200 | not used |
| `Mask` | DXT1 (BC1) | 131,200 | 0 for water, which reflects |
| `Cloud` | DXT5 (BC3) | 262,272 | opacity |

The colors of a mask are the lights of the night side. The levels 1 and 2 are smaller: 8,320 and
32,896 bytes for the surface, 16,512 and 65,664 for clouds.

## Archives

A `.tree` file has a header, a table of nodes, and the compressed tiles.

| Offset | Type | Header field |
|---|---|---|
| 0 | 4 bytes | `T`, `X`, 1, 0 |
| 4 | u32 | size of the header, 48 |
| 8 | u32 | flags; 1 in all files that we have seen |
| 12 | u32 | offset of the data: header plus table |
| 16 | i64 | length of the data |
| 24 | u32 | number of nodes |
| 28 | u32 × 3 | nodes of levels 1, 2 and 3 |
| 40 | u32 × 2 | nodes of the two tiles of level 4: west, east |

A node of the table takes 32 bytes:

| Offset | Type | Node field |
|---|---|---|
| 0 | i64 | position of the tile, counted from the beginning of the data |
| 8 | u32 | size after unpacking; 0 if the node exists only to connect others |
| 12 | u32 × 4 | nodes of the children: northwest, northeast, southwest, southeast |
| 28 | 4 bytes | not used |

`0xFFFFFFFF` stands for a node that does not exist. The packed size is not stored: it is the
distance to the position of the next node, or to the end of the data for the last one. Each tile is
compressed on its own with zlib.

To find the tile 8/5/7, start with the root of level 4 and use one bit of row and column for each
level:

$$
\text{child} = 2\thinspace (\text{row}_k \bmod 2) + (\text{column}_k \bmod 2),
$$

where $\text{row}_k = \lfloor \text{row}/2^{n-k} \rfloor$ is the row of the ancestor on the level
$k$, and the same holds for the column. If a node is missing on the way, the tile does not exist,
and the last one that was found is the best substitute.

The archives of the installation that we looked at:

| Planet | Layer | Tiles | Complete to level | Finest level | Size |
|---|---|---|---|---|---|
| Earth | `Surf` | 7114 | 7 | 19 | 515 MB |
| Earth | `Mask` | 7114 | 7 | 19 | 79 MB |
| Earth | `Elev` | 6201 | 6 | 17 | 270 MB |
| Earth | `Elev_mod` | 98 | 4 | 17 | 1 MB |
| Earth | `Cloud` | 2733 | 9 | 9 | 309 MB |
| Moon | `Surf` | 2743 | 9 | 11 | 256 MB |
| Moon | `Elev` | 2772 | 9 | 12 | 272 MB |
| Mars | `Surf` | 3533 | 9 | 11 | 317 MB |
| Mars | `Elev` | 3530 | 9 | 11 | 285 MB |

The other moons and Vesta have surfaces up to level 6 or 7. Io, Vesta, Phobos and Deimos also have
heights.

## Heights

An `.elv` file, after unpacking, has a header of 100 bytes without gaps:

| Offset | Type | Field |
|---|---|---|
| 0 | 4 bytes | `E`, `L`, `E`, 1 |
| 4 | i32 | size of the header, 100 |
| 8 | i32 | type of the data: 0, 8 or −16 |
| 12 | i32 × 2 | points in the directions of longitude and latitude: 259, 259 |
| 20 | i32 × 2 | additional rows on each side: 1, 1 |
| 28 | f64 | scale |
| 36 | f64 | offset |
| 44 | f64 × 2 | southern and northern edge, in radians |
| 60 | f64 × 2 | western and eastern edge, in radians |
| 76 | f64 × 3 | smallest, largest and mean height, in meters |

Then the points follow, row by row. The first is in the southwest, one cell beyond the corner of the
tile, and the rows go to the north.

| Type | Data | Size of the file |
|---|---|---|
| 0 | none: the tile is flat, with the offset as its height | 100 bytes |
| 8 | u8 for each point | 67,181 bytes |
| −16 | i16 for each point | 134,262 bytes |

The height in meters is $\text{number} \cdot \text{scale} + \text{offset}$. The simulator converts
it to whole multiples of `ElevationResolution`, half a meter for the Earth and the Moon and one
meter for Mars.

- The tile without its border has 257 points on each side. Points on an edge belong to both
  neighbors.
- **`Elev_mod`** has the same format. A point with the value 255 (type 8) or 32767 (type −16) means
  "no change". All others replace the height. With this layer the ground under a runway can be made
  flat.
- If a tile is missing, the simulator uses the right quarter of its parent, and so on upward.
- The physics uses files of the levels up to 18, depending on the altitude (Chapter 8).

## Labels

A `.lab` file is text in UTF-8, one name per line:

```text
<type> <latitude> <longitude> <altitude or NaN> <name>
```

The type is a letter, and `Label.cfg` explains it: whether it is shown at the beginning, the form of
the mark (square, circle, diamond or none), a color, and a title.

```text
<type> <x|o> <S|O|D|N> <red> <green> <blue> <title>
```

A label appears when the picture has reached a level four steps finer than the tile of the label.

## Entries of the planet's file

| Entry | Meaning |
|---|---|
| `TileFormat = 2` | surface tiles in the format of this appendix |
| `CloudFormat = 2`, `LabelFormat = 2` | the same for clouds and labels |
| `MaxPatchResolution` | finest level of the surface |
| `MinCloudResolution`, `MaxCloudResolution` | levels at which clouds are drawn as tiles |
| `MinElevation`, `MaxElevation` | limits of the terrain, in meters: −420 and 9000 for the Earth |
| `ElevationResolution` | unit of the stored heights, in meters |
| `HorizonExcess` | how much is drawn beyond the horizon; 0.002 if it is missing |

Moon and Mars reach from −9200 to 10,800 and from −8300 to 21,300 meters.

## Bases

A base is a text file in `Config/<Planet>/Base/`:

```text
BASE-V2.0
Name = Cape Canaveral
Location = -80.65165 +28.58438
Size = 1000
MapObjectsToSphere = TRUE

BEGIN_NAVBEACON
VOR KSCX -80.53835 28.43352 112.70 500
END_NAVBEACON

BEGIN_OBJECTLIST
LPAD2A
  POS 6851.61 0 -2367.58
  ROT 45
  TEX Lpad02a
  NAV 128.10
END
END_OBJECTLIST
```

| Entry | Meaning |
|---|---|
| `Location` | longitude and latitude in degrees, east and north positive |
| `Size` | radius in meters, for the decision when it is drawn |
| `ObjectSize` | size of a typical object in meters, 100 if it is missing |
| `MapObjectsToSphere` | objects follow the curvature of the planet |

In the frame of a base, $x$ points south, $y$ up and $z$ east, in meters. `ROT` is an angle in
degrees around the vertical.

A line of the list of beacons has the kind (`VOR`), a name, longitude, latitude, a frequency in
megahertz and a range. The documentation gives the range in meters; the code multiplies it by 1000,
so it is in kilometers.

### Objects

Every object ends with `END`. Buildings, landing pads and meshes take part in collisions if they
contain the word `COLLISION`. For the others the original ignores it. Our program knows it for
trains, too.

| Object | Parameters |
|---|---|
| `BLOCK`, `HANGAR`, `HANGAR3` | `POS`, `SCALE`, `ROT`, `TEX1` to `TEX3` |
| `HANGAR2` | the same, and `ROOFH`, the height of the roof |
| `TANK` | the same, and `NSTEP`, the number of sides |
| `RUNWAY` | `END1`, `END2`, `WIDTH`, `ILS1`, `ILS2` (MHz), `NRWSEG`, `RWSEG1` and further, `RWTEX` |
| `RUNWAYLIGHTS` | `END1`, `END2`, `WIDTH`, `COUNT1` (40), `PAPI`, `VASI` |
| `BEACONARRAY` | `END1`, `END2`, `COUNT` (10), `SIZE`, `COL` |
| `SOLARPLANT` | `POS`, `SCALE`, `SPACING` (40 40), `GRID` (2 2), `ROT`, `TEX` |
| `TRAIN1`, `TRAIN2` | `END1`, `END2`, `MAXSPEED` (30), `SLOWZONE` (100), `TEX`; `HEIGHT` (11) for the second |
| `LPAD1`, `LPAD2`, `LPAD2A` | `POS`, `SCALE`, `ROT`, `TEX`, `NAV` (85 to 140 MHz) |
| `MESH` | `FILE`, `POS`, `SCALE`, `ROT`, `TEX`, and switches: `WRAPTOSURFACE`, `SHADOW`, `OWNSHADOW`, `UNDERSHADOWS`, `OWNMATERIAL`, `LPAD`, `PRELOAD` |

Numbers in parentheses are used if an entry is missing.

- `PAPI 20.0 3.0 -2000` means: approach angle 20 degrees, 3 degrees for each lamp, 2000 meters from
  the end of the runway.
- `VASI 1.5 152 671` means: angle 1.5 degrees, 152 meters between the two bars, 671 meters from the
  end.
- `ILS1` belongs to `END1`: it guides ships that land in the direction from `END1` to `END2`.
- Textures must be listed in `Config/Base.cfg`.

A planet finds its bases in its folder `Base`. With `BEGIN_SURFBASE` in its own file it can use
other folders (`DIR`), also only for certain scenarios (`CONTEXT`).

## Reading them today

Python can open an archive in a few lines, which is a good way to check a reader. We ran this
snippet for all archives of the installation:

```python
import struct, zlib

with open("Elev.tree", "rb") as file:
    header = struct.unpack("<4sIIIqI5I", file.read(48))
    data, length, count = header[3], header[4], header[5]
    nodes = [struct.unpack("<qI4I4x", file.read(32)) for _ in range(count)]
    ends = [node[0] for node in nodes[1:]] + [length]
    position, size, *children = nodes[header[9]]        # level 4, west
    file.seek(data + position)
    tile = zlib.decompress(file.read(ends[header[9]] - position))
    assert len(tile) == size
```
