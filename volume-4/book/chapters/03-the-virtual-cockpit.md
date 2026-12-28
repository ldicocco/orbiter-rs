# Chapter 3 · The Virtual Cockpit

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 2; Volume 1, Chapter 20. *Orbiter:* `Src/Orbiter/VCockpit.cpp`,
> `Src/Orbiter/Camera.cpp`, `Src/Vessel/DeltaGlider/HudCtrl.cpp`. *Programs:* `ch03_cockpit`.

A panel is a picture of a cockpit. A *virtual cockpit* is the cockpit itself: a room with walls
and seats, in which you turn your head, lean to the window, and press buttons that are somewhere
in space. Behind the glass is the Earth, 400 kilometers away. The button is half a meter away.
Both must be drawn in the same frame, and neither may tremble.

**In this chapter you will learn:**

- how to find the button that the mouse points at, in three dimensions
- how to draw a room and a planet with one camera
- why a head-up display seems to float at the stars
- how a texture becomes a screen

## Clicking in space

The mouse is a point on the window. Together with the eye it defines a ray into the cockpit.
Orbiter knows two shapes that a ray can hit. For a flat switch it is a quadrilateral, given by
its corners. For a lever or a knob it is a sphere.

![Seen from the side: the ray from the pilot's eye through the mouse hits a row of buttons below a screen. A lever nearby has a sphere around it.](../images/ch03-pick.svg)

A ray $\mathbf{e} + t\thinspace \mathbf{d}$ with a unit vector $\mathbf{d}$ passes a sphere around
$\mathbf{c}$ at the distance

$$
\rho = \bigl\lvert (\mathbf{c}-\mathbf{e}) \times \mathbf{d} \bigr\rvert,
$$

and hits it if $\rho$ is at most the radius. For the quadrilateral we need the place *within*
the area as well, because one row has six buttons. When two spheres overlap,
the original takes the one that the ray hits closer to its middle, measured in radii, and that
is what a hand would do. The chapter ports both tests and compares them with Bevy's picking,
which finds triangles of a mesh and would need no areas at all.

## Near and far

A cockpit reaches from ten centimeters to a few meters, the world from there to the stars. The
reversed depth of Volume 1, Chapter 20 can hold both. But the position of a button is a small
number in the ship and a very large one in the solar system. So the cockpit is drawn relative
to the ship, and the ship never moves through it.

In a turning ship the camera turns too. The cockpit stays still on the screen, and the world
goes around. Bevy can draw the two as layers with separate cameras; whether one camera is
enough is a question for a trial.

## Glass

The head-up display shows a horizon that lies on the real horizon, even if the pilot moves the
head. In a real aircraft, lenses make the marks appear at infinity. On a screen we have to
compute it: each mark is a *direction*, and it is drawn where the ray in that direction leaves
the glass.

![The glass of the Delta-glider's head-up display. Two eyes at different places see the same mark at different points of the glass, but in the same direction.](../images/ch03-glass.svg)

The glass is 15 centimeters high and 31 centimeters from the eye. It covers 27 degrees:

$$
\alpha = 2\arctan\frac{0.075}{0.308} \approx 27^\circ .
$$

A pilot who leans too far to the side sees the marks leave the glass, exactly as in an aircraft.

## Screens in a room

An MFD in a virtual cockpit is a rectangle of the mesh whose texture is the picture of the
instrument. The instrument does not know where it is shown. The original has the same idea, and
a ship tells it with one structure which group of which mesh is the screen.

The cockpit of Atlantis has ten such screens and 42,000 triangles, three times as many as the
outside of the ship.

## In Orbiter

The Delta-glider has five seats: the pilot and four passengers. Each has a direction to look
and ranges for turning and leaning, and `Ctrl` with an arrow key goes to a neighbor.
The areas for the mouse are registered again whenever the cockpit is loaded, with the same
numbers as for the 2-D panel. We use the same description for both: an element has a place on
the panel, a place in the cockpit, and one behavior.

## At work

`ch03_cockpit` puts you into the seat of the pilot, on the ground, with everything clickable.

## Open questions

- Shadows of the window frames on the instruments look wonderful and cost a shadow map with
  centimeter resolution. When?
- Virtual reality is not planned. Which decision here would make it impossible later?
