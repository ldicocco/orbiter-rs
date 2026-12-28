# Chapter 9 · The Head-Up Display

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 1 and Volume 1, Chapter 22. *Orbiter:* `Src/Orbiter/hud.cpp`.
> *Programs:* the simulator; `ch09_marks` without a window.

A pilot who looks down at an instrument does not see the station outside. In the 1950s fighter
planes got a glass plate that shows the numbers in front of the view. The trick is that some
of the marks are not on the glass at all: they stick to the world. The horizon line lies on the
horizon, and the little circle lies on the point that you are flying to, wherever you turn your
head.

**In this chapter you will learn:**

- how a direction in space becomes a point on the glass
- what a head-up display shows in orbit, near the ground and before docking
- how to mark something that is behind you
- where the original computes a true projection, and where it does not

## From a direction to a point

![A direction is drawn where the line of sight passes through the glass.](../images/ch09-glass.svg)

Take the direction $\mathbf{d}$ in the ship's frame. If $d_z$ is positive, it is in front, and
its mark is at

$$
x = f\thinspace \frac{d_x}{d_z}, \qquad y = f\thinspace \frac{d_y}{d_z},
$$

with the distance $f$ of the eye from the glass, in pixels. It follows from the camera's field
of view: half the height of the picture is $f \tan(\text{fov}/2)$. If $d_z$ is negative, the
direction is behind the pilot. Then an arrow at the edge shows which way to turn.

## Three modes

![The orbit mode. The ship points 7 degrees to the right of its velocity and 6 degrees above it, and is banked by 9 degrees. Computed with the formulas of the original, not a screenshot.](../images/ch09-orbit.svg)

**Orbit.** The ladder counts degrees above and below the *orbital plane*, not the horizon.
A circle with a cross marks prograde, a cross alone marks retrograde. The boxes show the orbital
speed and the distance from the center of the planet.

**Surface.** The ladder is relative to the horizon, a tape shows the heading, and the boxes show
altitude and speed. In air the speed is relative to the air, without it relative to the
ground. This mode becomes useful in Volume 3.

![The docking mode. Ten gates lead to the port, 50 meters apart. A square marks the station, and the circle with the cross marks the velocity relative to it.](../images/ch09-docking.svg)

**Docking.** Each gate is 14 meters wide and 10 meters high, with a bar on the side that must be
up. The target comes from a radio receiver that is tuned to a transponder or to the docking
port's own transmitter (Chapter 14).

## The ladder is not quite true

The markers are true projections. The ladder in orbit mode is not. The original draws its bars
in equal steps of $f\tan 10°$ along a straight line, tilted by the bank angle. In the middle of
the glass this is exact, and at the edge it is wrong by a few degrees. We keep the simple ladder
as the "classic" look and can compare it with a projected one, because the function that places
a mark is the same for all.

## In Orbiter

`hud.cpp` has a class for each mode and does everything twice: `Display` draws with lines onto a
surface, as the virtual cockpit needs it, and `UpdateMesh` builds the same picture from
textured triangles for the other cockpits. The color can be changed with a key, and a module may
add its own drawing in `clbkDrawHUD`.

## In Rust

A mode is a function from the state of the ship to a list of marks: line, circle, text, each at a
direction or at a place on the glass. Drawing the list is another function. So a test can check
that prograde is where it should be, without looking at pixels.

## At work

`ch09_marks` prints the marks for a few attitudes as text. In the simulator, `H` changes the
mode.

## Open questions

- Is the display drawn over the 3D picture with gizmos, with Bevy's 2D renderer, or on the
  canvas of Chapter 10? On screens with a high pixel density lines should be thicker than one
  pixel.
