# Tiles and Trees: File Formats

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
{{#include ../../../crates/orbiter-core/src/tiles.rs:tile}}
```

For Cape Canaveral the program `appc_tiles` prints:

```text
{{#include ../../code/output/appc_tiles.txt}}
```

The columns "pixel" and "height data" are distances on the ground from north to south. From west to
east they are smaller by the cosine of the latitude.

**Old names.** Before 2016 the detailed tiles near bases had names like `Earth_2_W0462_N0161.dds`:
the planet, a resolution, and numbers that count from the equator and the zero meridian. The
conversion:

```rust
{{#include ../../../crates/orbiter-core/src/tiles.rs:legacy}}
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
\text{child} = 2\,(\text{row}_k \bmod 2) + (\text{column}_k \bmod 2),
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
