# Volume 3 · Air and Ground

From a column of air to a landing on the Moon: atmospheres, wings, launch and re-entry; planets
made of tiles, mountains, contact and collisions, bases and radio navigation; blue skies,
shadows and fire.

## Contents

<!-- toc:start -->
[Preface](book/chapters/00-preface.md)


**Part I — Air**

| | Chapter |
|---|---|
| 1 | [Air That Thins](book/chapters/01-air-that-thins.md) *(sketch)* |
| 2 | [Real Atmospheres](book/chapters/02-real-atmospheres.md) *(sketch)* |
| 3 | [Lift and Drag](book/chapters/03-lift-and-drag.md) *(sketch)* |
| 4 | [Flying with Surfaces](book/chapters/04-flying-with-surfaces.md) *(sketch)* |
| 5 | [Climbing to Orbit](book/chapters/05-climbing-to-orbit.md) *(sketch)* |
| 6 | [Coming Home](book/chapters/06-coming-home.md) *(sketch)* |

**Part II — Ground**

| | Chapter |
|---|---|
| 7 | [A Quadtree of a Planet](book/chapters/07-a-quadtree-of-a-planet.md) *(sketch)* |
| 8 | [Mountains](book/chapters/08-mountains.md) *(sketch)* |
| 9 | [Drawing a Planet](book/chapters/09-drawing-a-planet.md) *(sketch)* |
| 10 | [Touching Down](book/chapters/10-touching-down.md) *(sketch)* |
| 11 | [Colliding](book/chapters/11-colliding.md) *(sketch)* |
| 12 | [Bases](book/chapters/12-bases.md) *(sketch)* |
| 13 | [Finding the Runway](book/chapters/13-finding-the-runway.md) *(sketch)* |

**Part III — Light**

| | Chapter |
|---|---|
| 14 | [Blue Sky, Red Sunset](book/chapters/14-blue-sky-red-sunset.md) *(sketch)* |
| 15 | [Shadows, Clouds and Rings](book/chapters/15-shadows-clouds-and-rings.md) *(sketch)* |
| 16 | [Fire](book/chapters/16-fire.md) *(sketch)* |
| 17 | [Capstone: From Cape Canaveral to Brighton Beach](book/chapters/17-from-cape-canaveral-to-brighton-beach.md) *(sketch)* |

**Appendices**

| | Chapter |
|---|---|
| A | [The Formulas of Atmospheric Flight](book/chapters/app-a-the-formulas-of-atmospheric-flight.md) |
| B | [Tables of the Atmospheres](book/chapters/app-b-tables-of-the-atmospheres.md) |
| C | [Tiles and Trees: File Formats](book/chapters/app-c-tiles-and-trees-file-formats.md) |
<!-- toc:end -->

## Running the examples

Each example is a small program that prints its results. From the root of the repository:

```sh
cargo run -p volume-3 --example appb_atmospheres
python3 tools/run_examples.py --volume 3      # all of them, compared with code/output/
```

`appa_flight` prints the tables of Appendix A, `appb_atmospheres` those of Appendix B, and
`appc_tiles` the table of levels in Appendix C.
