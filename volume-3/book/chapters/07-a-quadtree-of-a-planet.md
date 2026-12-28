# Chapter 7 · A Quadtree of a Planet

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Volume 1, Chapters 13 and 20, and Appendix C. *Orbiter:*
> `Src/Orbiter/ZTreeMgr.cpp`, `elevmgr.cpp`, `Utils/tileedit/`. *Programs:* `ch07_tiles`.

Seen from the Moon, the Earth is as large as a coin at arm's length, and a picture of 1000 by
1000 pixels has more detail than you can see. Seen from a cockpit on a runway, the same planet
needs a picture with a trillion pixels. Between the two there is no moment at which the picture
may change visibly.

The answer is old and simple. Do not draw what is not there, and do not draw finely what is far
away. A tree with four branches at each node does both.

**In this chapter you will learn:**

- how the original cuts a planet into tiles and numbers them
- how to find the tile below a ship, its parent and its children
- how to choose a set of tiles that has the same sharpness everywhere on the screen
- how to load tiles without stopping the program, and what to show in the meantime
- why thousands of tiles are stored in one file

## Rows and columns

![The first levels of the tree. The dot is Cape Canaveral, and the dark tile is the one that contains it.](../images/ch07-levels.svg)

A tile is a rectangle in latitude and longitude. Level $n \geq 4$ has $2^{n-4}$ rows, counted
from the north pole, and $2^{n-3}$ columns, counted from 180 degrees west. For a place with the
longitude $\lambda$ and the latitude $\phi$ in degrees,

$$
\text{row} = \left\lfloor \frac{90 - \phi}{180}\thinspace  2^{n-4} \right\rfloor, \qquad
\text{column} = \left\lfloor \frac{180 + \lambda}{360}\thinspace  2^{n-3} \right\rfloor.
$$

The children of a tile are at twice its row and column, plus zero or one. Levels 1 to 3 are
pictures of the whole planet for great distances. Appendix C has the paths and the formats.

![A globe with the tiles of level 7. Each tile gets a mesh of its own, with the same number of points.](../images/ch07-sphere.svg)

The tiles become narrow toward the poles. That wastes some pixels, but the arithmetic stays
simple, and Orbiter's tile sets of many years can be used as they are.

## Which tiles

A tile with the width $w$ in the distance $d$ covers about $w/d$ of the field of view. If this
is too much, its children are used instead:

$$
\frac{w}{d} > \tau \quad\Rightarrow\quad \text{refine}.
$$

![The tiles for an eye 400 kilometers above Cape Canaveral. The rule gives many small tiles below the ship and a few large ones for the rest of the planet.](../images/ch07-refinement.svg)

149 tiles do the work of 8192. The number grows only with the logarithm of the sharpness: each
additional level adds a ring of a dozen tiles. Tiles behind the horizon and outside the field
of view are dropped (Chapter 9).

## Loading

A tile that is needed may be on a disk, compressed, or not exist at all. The program must not
wait: at 7.8 kilometers per second a new tile of level 14 comes into view every few seconds, in
each of several layers.

![Where a tile comes from. While it is on its way, or if it does not exist, a quarter of its parent stands in for it.](../images/ch07-loading.svg)

So loading is a queue with priorities, worked off by threads in the background, and a cache
that forgets what has not been used for the longest time. The parent's quarter is always there,
because a parent is loaded before its children.

## In Orbiter

`ZTreeMgr.cpp` reads the archives: one file for each layer, with a table of contents and
compressed nodes. The Earth in the standard installation has 7114 surface tiles: everything to
level 7, and more around the bases, up to level 19 at Cape Canaveral. The core itself reads
only the archives with elevations. The pictures are the business of the graphics client.

## At work

`ch07_tiles` prints the tile below any place for all levels, opens an archive, and lists which
levels are complete.

## Open questions

- Bevy's asset server knows files, not parts of files. Does the port need its own `AssetReader`
  for `Surf.tree`, or a small loader of its own beside the asset server?
- How many tiles may be uploaded to the graphics card per frame without a hitch? To be
  measured.
