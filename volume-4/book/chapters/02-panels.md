# Chapter 2 · Panels

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Volume 2, Chapter 10; Chapter 1. *Orbiter:* `Src/Orbiter/Panel2D.cpp`,
> `Src/Vessel/DeltaGlider/`, `Orbitersdk/include/VesselAPI.h`. *Programs:* `ch02_panel`.

A click on the gear lever of the Delta-glider lowers the gear. For this to happen, the program
must know that the mouse is over the lever, the ship must be told, the lever on the picture must
move, and a lamp must blink for 6.7 seconds. The ship's flat panels have 55 such areas. If each of them needs
a page of code, the cockpit is larger than the simulator. In the original, it nearly is.

**In this chapter you will learn:**

- how a flat panel can be a mesh
- how to move a switch without moving anything
- how to describe an instrument as data
- why most of a panel should not be drawn again

## A picture with holes

The main panel of the Delta-glider is 1280 units wide and 572 high. It is a single picture with
rectangles that listen to the mouse, and other rectangles that show something.

![The main panel of the Delta-glider as the program sees it: areas for the mouse, colored by the time at which the original draws them again, and displays in black. The rectangles are those of the source code.](../images/ch02-areas.svg)

Each area says when it wants to be drawn: in every frame, when somebody asks for it, after a
click, or never. A tape with the speed changes all the time. A switch changes twice in a
flight.

## One texture, many switches

The panel is not painted anew. It is a mesh of a few hundred triangles, and all instruments
share one large texture, in which every switch exists in both positions, and every lamp dark
and lit. The switch on the panel is a rectangle of two triangles. To flip it, the program
leaves its corners where they are and changes the *texture coordinates*, the numbers that say
which part of the picture the corners show.

![The texture has every position of every switch. The panel shows a part of it, and the part changes.](../images/ch02-atlas.svg)

A tape works the same way: the window stays, and the tape behind it slides. For a tape with $k$
texture units per meter per second, a speed $v$ moves the coordinates by $kv$, and nothing else
happens. Only a lever that travels, like the one of the gear, moves its corners too. This trick is as old as the first graphics cards, and it is still the cheapest way to
draw an instrument. We keep it.

## Instruments as data

The original writes a class for each switch. Most of these classes differ only in numbers. We
want a file with the ship, in RON, the notation for Rust data:

```rust
Switch(
    area: (93, 373, 125, 598),
    shows: (gear, texture: (1160, 384), size: (32, 26), travel: 176),
    click: Toggle(gear),
)
```

What is left for code are the instruments with real drawing in them, such as the horizon. They
get a canvas, the same one that MFDs use (Volume 2, Chapter 10).

The numbers in this example are only an illustration; the format is an open question below.

## Who is on top?

A panel covers a part of the window, slides with the arrow keys, and scales with the window. A
click must first be offered to dialogs, then to the panel, then to the world behind it. Bevy's
picking has such an order. The chapter shows how a point of the window becomes a point of the
panel:

$$
\mathbf{p}_\text{panel} = \frac{\mathbf{p}_\text{window} - \mathbf{o}}{s},
$$

with the offset $\mathbf{o}$ and the scale $s$, and why both must be known before the first
click and not after the first frame.

## In Orbiter

There are two generations of panels in the original. The old one copies bitmaps with Windows
functions, the new one, `VESSEL3::clbkLoadPanel2D`, uses the mesh. We port only the new one; a
table in Appendix A says what replaces the old functions. The *generic* cockpit, two MFDs and
engine gauges for ships without a panel, comes first, because it works with every ship.

## At work

`ch02_panel` shows the panel without a flight. All switches move, and the areas can be made
visible, as in the figure.

## Open questions

- One RON file for each panel, or a small language? The panel of the Delta-glider will decide:
  if it needs more than a few kinds of element, the plan is wrong.
- The original's pictures were made for screens with a width of 1280. How do they look on a
  display with four times as many pixels?
