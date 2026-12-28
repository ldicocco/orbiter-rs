# Chapter 10 · A Canvas for Instruments

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 9. *Orbiter:* `Orbitersdk/include/DrawAPI.h` (`Sketchpad`),
> `Src/Orbiter/Mfd.cpp`, `Pane.cpp`. *Programs:* `ch10_canvas`.

An MFD, a multifunction display, is a small square screen with twelve buttons around it. A
fighter pilot has two or three of them, and each can be a map, a radar or a list of weapons.
Orbiter took them over, and they became the heart of the program: everything that a pilot
knows about an orbit is drawn with green lines on a black square 256 pixels wide. Hundreds of
add-ons draw on it too, through one small interface.

**In this chapter you will learn:**

- which few drawing functions all instruments need
- why we draw them on the processor and not on the graphics card
- what happens between a line and a pixel
- when a display is drawn again, and why not in every frame
- how to test a picture

## Twelve functions

The original's `Sketchpad` can draw text, single pixels, lines, rectangles, ellipses, polygons
and chains of lines, and it can change its pen, its brush, its font and its colors. All built-in
instruments get along with that. Our canvas is a trait with the same abilities, and a list
of commands is its simplest implementation.

![From the state of the simulation to the picture in the cockpit.](../images/ch10-pipeline.svg)

## On the processor

The same picture is needed in three places: on a panel, on a screen in a virtual cockpit, and
in a window of its own. If it is an ordinary image, each of them simply shows it. The
processor draws 256 by 256 pixels in well under a millisecond, and it draws them
the same way on every machine. That is what makes it possible to compare a display with a
stored picture in a test.

![A line on a grid of pixels. On the left a pixel is on or off, on the right it is as bright as the part of it that the line covers.](../images/ch10-pixels.svg)

There are two candidates for the drawing itself, the libraries tiny-skia and vello's version for
the processor. The chapter writes the same display with both and measures quality, speed and
the text.

## Text

An MFD is mostly text, in columns. The original counts in characters: `cw` and `ch` are the
width and height of a letter, and an instrument places its lines at multiples of them. For
an MFD 256 pixels wide the lines are about 11 pixels apart. The font has to be monospaced, free,
and readable at this size.

Numbers have four digits and a prefix: `6.771M`, `408.0k`, `92.40`. The functions `DistStr` and
`FloatStr` in `Astro.cpp` do this, and they reserve a place for the sign, so that a list does
not jump when a value becomes negative.

## When to draw

![How often a display is drawn, depending on the time warp. Above ten pictures per second nobody can read the numbers.](../images/ch10-refresh.svg)

An instrument is drawn again after half a second of simulated time, or a quarter for the Surface
and HSI displays. At high time warp there is a second limit: not more than ten times per real
second. The interval can be changed in the configuration, and a key press redraws at once.

## In Orbiter

`Instrument` in `Mfd.cpp` is the base class. It owns two surfaces, a pen for each of five color
pairs, bright and dim, and the labels of the buttons. A mode is a derived class with functions
for drawing, for keys and for buttons. Each mode also remembers its settings when the pilot
switches to another one and back. An add-on registers its own modes with
`oapiRegisterMFDMode`, and they appear in the same menu. Up to twelve displays can exist at
the same time.

## At work

`ch10_canvas` draws one test picture with every function, saves it as a PNG file, and compares it
with a stored one.

## Open questions

- Should an MFD have more pixels on a modern screen? Coordinates in characters make it easy.
  Add-ons that count in pixels are the difficulty.
- tiny-skia or vello: the trial decides.
