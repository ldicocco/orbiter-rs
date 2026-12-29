# A Quadtree of a Planet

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
\text{row} = \left\lfloor \frac{90 - \phi}{180}\, 2^{n-4} \right\rfloor, \qquad
\text{column} = \left\lfloor \frac{180 + \lambda}{360}\, 2^{n-3} \right\rfloor.
$$

So the first level that divides the planet has two tiles, the west and the east. From there on every
tile has four children, at twice its row and column, plus zero or one. The other way round, the
parent of a tile has half its numbers, rounded down. No tables are needed to walk through the tree.
The numbers know the way:

```rust
{{#include ../../../crates/orbiter-core/src/tiles.rs:tile}}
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
{{#include ../../code/output/ch07_tiles.txt:1:18}}
```

Every picture has 512 by 512 pixels. So on level 19 a pixel is 1.2 meters of runway from north to
south, and one meter from west to east. A picture of the whole planet in this quality would have
$2^{31}$ tiles. Nobody has them, and nobody has to: the last column says which layers have a tile
here, and on most of the planet the table ends at level 10.

## Seven thousand tiles in one file

A layer of the Earth has thousands of tiles. As single files they would need a folder for each row,
and a computer spends more time opening small files than reading them. So the original packs a layer
into one file, `Textures/Earth/Archive/Surf.tree`, with a table of contents at its beginning.

The table is the tree itself. Each entry has the place of a compressed tile, its size after
unpacking, and the numbers of the entries of its four children. A number of $2^{32} - 1$ says that
there is no such child. To find a tile, we begin with the largest one that contains it, and go down:

```rust
{{#include ../../../crates/orbiter-core/src/archive.rs:node}}
```

The function calls itself with the parent until it arrives at level 4. The digits of row and column
in base 2 are the description of the way: the last digit of both says which of the four children to
take. The question whether the runway has a tile of level 19 is answered after 15 jumps in a table,
without touching the disk.

How many tiles are there? One look at all entries says it:

```text
{{#include ../../code/output/ch07_tiles.txt:20:26}}
```

The Earth is complete to level 7, with $2 \cdot 4^3 = 128$ tiles. The deserts and forests of the
levels 8 to 10 cover the land and leave out most of the sea. What follows are islands of detail
around the bases, and 1424 tiles of level 19 around the runways.

Reading a tile is one jump in the file and one call to unpack it:

```rust
{{#include ../../../crates/orbiter-core/src/archive.rs:read}}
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
{{#include ../../../crates/orbiter-core/src/cover.rs:viewer}}
```

Do you recognize the formula with the squares of sines? It is the haversine formula of navigation,
made for small angles. The textbook formula uses the arc cosine of a number near 1, and at a
distance of ten meters it has no correct digits left. You met the same trap in Volume 1, Chapter 7.

With this the choice is a walk through the tree. It begins with the two halves of the planet, and
everything that looks too large is replaced by its children. What is behind the horizon is left out
(Chapter 9 explains where that is):

```rust
{{#include ../../../crates/orbiter-core/src/cover.rs:cover}}
```

![The tiles for an eye 400 kilometers above Cape Canaveral. The rule gives many small tiles below the ship and a few large ones around them. What is behind the horizon is left out.](../images/ch07-refinement.svg)

And now see how cheap this is. The third and the fifth column are the finest levels that were
chosen:

```text
{{#include ../../code/output/ch07_tiles.txt:28:37}}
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
{{#include ../../../crates/orbiter-core/src/cover.rs:supply}}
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
{{#include ../../../crates/orbiter-core/src/cover.rs:test_cover}}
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
{{#include ../../../crates/orbiter-core/src/archive.rs:source}}
```

The names of all single files are read once, at the beginning. After that `has` is a search in a
set.

## In Rust

The pictures of a planet belong to `orbiter-view`. In every frame a system asks which tiles are
needed, and this is where the three answers come from:

```rust
{{#include ../../../crates/orbiter-view/src/terrain.rs:survey}}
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
{{#include ../../../crates/orbiter-view/src/terrain.rs:arrive}}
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
