# The Virtual Cockpit

A panel is a picture of a cockpit. A *virtual cockpit* is the cockpit itself: a room with walls and
seats, in which you turn your head, lean to the window, and press buttons that are somewhere in
space. Behind the glass is the Earth, 400 kilometers away. The button is half a meter away. Both
have to be drawn in the same picture, and neither may tremble.

The room of the Delta-glider has 133 parts with 14,531 triangles, more than the outside of the ship.
There are 91 places that a hand can touch, and 93 in the version with ramjets. The good news is that
we have already done most of the work. A switch is still two lists, one for what it shows and one
for what a hand does there (Chapter 2). This chapter puts the same switches at an angle, into a
room, and then takes care of everything that a room has and a picture has not: depth, light, shadows
and other people.

**In this chapter you will learn:**

- how to describe a panel and a room with the same types
- how to find the button that the mouse points at, in three dimensions
- why a cockpit must not know where in the solar system it is
- why the marks of a head-up display seem to float among the stars, and how to compute that
- how a texture becomes a screen
- how sunlight comes through a window, and what a lamp needs to look right

![The virtual cockpit of a DG-S on the runway at Cape Canaveral. The displays, the instruments and the switches are parts of a room. The green marks on the glass lie exactly on the horizon behind it.](../images/screens/ch03-cockpit.png)

## From a picture to a room

What is different about a room? The unit is a meter instead of a pixel. The mesh has the axes of the
ship: x to the right, y up and z forward. And there is no "in front of the window" any more, but a
place where somebody sits.

```rust
{{#include ../../../crates/orbiter-sim/src/panels.rs:room}}
```

The most important line is the first one in `Room`. A `Console` is a mesh with everything that lives
on it, and a flat panel has one, too. So the code that moves the corners of a switch, asks the ship
for its state and tells the ship what a hand has done exists only once. It does not know whether it
works on a picture or in a room.

A room has walls, and most switches sit on one of four of them. A wall is described by one
direction, the one that goes up on it. All of them are parallel to the wings, so "right" is always
the x axis, and the direction toward the pilot follows from the other two:

```rust
{{#include ../../../crates/orbiter-sim/src/panels/cockpit.rs:wall}}
```

The table of the switches looks almost like that of Chapter 2, with meters instead of pixels. This
is the beginning of the part for the small switches that flip up and down, with the five valves of
the cabin:

```rust
{{#include ../../../crates/orbiter-sim/src/panels/cockpit.rs:flip}}
```

One of these orders is worth a second look. On the panel above the head, "up" is toward the pilot,
because this wall hangs over the head like a roof. The upper half of a switch is therefore the half
that is nearer to you, and pushing it forward means "off". Nobody has to think about that in the
table. It is hidden in the direction of `OVERHEAD`.

## Levers that really turn

On the flat panel a lever slides, or it shows another piece of the picture. In a room, it turns
around a hinge. Every corner of the lever goes on a circle. If the hinge is at $\mathbf{h}$, the
axis is the unit vector $\mathbf{a}$, and a corner is at $\mathbf{p}$, then only the part of
$\mathbf{r} = \mathbf{p}-\mathbf{h}$ that is perpendicular to the axis turns:

$$
\mathbf{p}' = \mathbf{h} + \mathbf{a}\,(\mathbf{a}\cdot\mathbf{r}) +
\bigl(\mathbf{r} - \mathbf{a}\,(\mathbf{a}\cdot\mathbf{r})\bigr)\cos\varphi +
(\mathbf{a}\times\mathbf{r})\sin\varphi .
$$

This is what `Change::Turn` of Chapter 2 does, with a quaternion instead of the formula, because we
know these already (Volume 2, Chapter 1). It has one field that the flat changes hardly need: `rest`
is the value that the lever has in the file. The makers of the mesh have drawn the throttle in the
middle of its slot and not at its end, and if we forget this, all levers are a little beside their
marks.

![A lever of the main engines from the side. It turns around a hinge below the console, from the retro engines over the notch in the middle to full thrust. The area for the hand lies along its way.](../images/ch03-lever.svg)

One lever is for two engines. Pushed forward from its notch, it opens the main engine. Pulled back,
it opens the retro engine. A third of the way belongs to the retro engine and two thirds to the main
engine.

## Clicking in space

The mouse is a point in the window. Together with the eye it defines a ray into the cockpit, and
Chapter 2 has already computed where a ray meets a flat area. There, the answer was trivial. Here it
is not, because the panel is tilted, the eye is somewhere, and the head is turned.

![Seen from the side: the ray from the pilot's eye through the mouse hits a button below a screen. A lever nearby has an area of its own.](../images/ch03-pick.svg)

The ray starts in the axes of the window and has to end in those of the ship. The eye is easy: we
know where it is in the ship, because somebody sits there. For the direction, we ask the viewfinder
of the head-up display (Volume 2, Chapter 9), which can turn a place of the window into a direction
in the world. Then we turn it back by the attitude of the ship. From there on, everything is as in
Chapter 2: among all areas that the ray hits, the nearest one gets the hand.

How large is a button, seen from the seat? The example measures it for a window with 900 lines that
shows 60 degrees:

```text
{{#include ../../code/output/ch03_cockpit.txt:5:9}}
```

A button of 18 pixels can be hit with a mouse, but not without looking. That is why it is worth
having `Z` and `X`, which make the field of view smaller and larger, and a head that can lean
forward. And only 17 of 93 places are in the window at all. A room is beautiful, but it is a slow
cockpit. Pilots who want to have everything at once stay with the flat panel.

A lever is held, and the hand moves. Then it is not enough to know whether the ray hits the area.
The hand may slip off, and the lever must not stop. So a hand that holds something asks for the
place where the ray meets the *plane* of the area, which goes on forever:

```text
{{#include ../../code/output/ch03_cockpit.txt:11:18}}
```

> [!NOTE]
> **Different from the original.** Orbiter has a second shape for areas: a ball around a round
> button. The ray hits it if it passes the center within the radius. Our buttons have small squares
> that face the hand, and one kind of area is enough. If two areas lie behind each other, Orbiter
> takes the one that the ship has registered last. We take the nearest. And in Orbiter a throttle
> moves as far as the mouse does, whereas here it goes to the hand.

## Near and far

The button is half a meter away, and Volume 1 has taught us to be afraid of large numbers. A
position in the solar system is a number with twelve digits. How far apart are two neighboring
numbers of this size, and how large is that step for an eye half a meter away?

```text
{{#include ../../code/output/ch03_cockpit.txt:29:34}}
```

With `f32`, the numbers of the graphics card, a button in orbit would jump by almost 800 pixels.
Nobody would try that. But look at the last line. With `f64`, the numbers of our simulation, a
button near Neptune still jumps by more than a pixel. If we compute the place of the eye among the
planets, and then subtract the place of the ship, the cockpit trembles on every flight to the outer
planets. The difference is small, but its error is that of the two large numbers.

The cure is not a better number. It is not to add what we would have to subtract again. The pilot
sits in the ship, so the eye is computed in the ship, as if the ship were at the origin of the
world:

```rust
{{#include ../../../crates/orbiter-view/src/camera.rs:from_seat}}
```

And the room is drawn around the eye without ever hearing of the Sun:

```rust
{{#include ../../../crates/orbiter-view/src/panels/room.rs:place}}
```

The ship turns, and the room turns with it. The camera turns in exactly the same way, so on the
screen the walls stand still, and the world goes around. That is what a pilot sees.

There is a second danger. The graphics card decides with a depth, one `f32` for each pixel, which of
two things is in front. The room begins two centimeters before the eye, and the stars never end. In
Volume 1, Chapter 20 we have seen the reversed depth: 1 at the nearest plane, 0 at infinity, and
$n/z$ in between. It was made for planets. Is it good enough for a cockpit in front of a planet?

```text
{{#include ../../code/output/ch03_cockpit.txt:36:39}}
```

It is. At half a meter it sees differences of less than a ten-thousandth of a millimeter, and at 400
kilometers still those of three centimeters. So one camera draws both, the room and the planet, in
one picture. Many programs need two passes for this, one for the world and then one for the cockpit
on top of it. With one pass, the sunlight, the shadows and the glow around the lamps are the same
for both, without any further work.

## Glass

In front of the pilot there is a glass plate, 15 centimeters high, and on it a horizon that lies on
the real horizon. Move your head to the side, and it still does. How can a mark on a plate at arm's
length lie on something that is a thousand kilometers away?

In an aircraft, a lens does this. Below the glass there is a small bright picture, exactly at the
focus of the lens. The light of one point of the picture leaves the lens as a bundle of parallel
rays, and the glass reflects it to the eye. Parallel rays are what comes from a star. The eye
believes them, and sees the mark at infinity. One says that the light is *collimated*. It is the
reason why pilots can read their speed without looking away from the runway: the eyes do not have to
focus on anything near.

For us, it means that a mark is not a place. It is a *direction* $\mathbf{d}$, always the same one,
whatever the head does. To draw it, take the ray $\mathbf{e} + t\,\mathbf{d}$ from the eye, and find
out where it goes through the glass. We have a function for that. It is the one that finds the
button under the mouse.

![The glass of the head-up display. Two eyes at different places see the same mark at different points of the glass, but in the same direction.](../images/ch03-glass.svg)

```rust
{{#include ../../../crates/orbiter-view/src/panels/room.rs:pane}}
```

The head-up display itself has not changed by a single line. It still draws into a square of 512
pixels, and it is still a `Sketch`. What has changed is the projector. In Volume 2, the square was
the window. Here it is what a projector sees that looks through the glass from the pilot's seat.
`through` turns a pixel of the square into a direction, and `meet` finds its place on the glass. At
the edges, `cut` divides the lines, because beyond the glass there is nothing on which light could
fall.

The example moves the head to the right, and asks where a mark straight ahead is:

```text
{{#include ../../code/output/ch03_cockpit.txt:20:27}}
```

The mark walks over the glass, just as far as the head moves, and stays in its direction. A mark
that is painted on the glass would seem to move by more than three degrees with every two
centimeters. After eight centimeters our mark leaves the glass. A real pilot has the same problem.
The place from which everything can be seen is called the *eye box*, and in some aircraft it is not
larger than a shoe box.

> [!NOTE]
> **Different from the original.** Orbiter computes the same shift, paints the marks into a picture
> of 512 pixels, and puts it on a rectangle of the mesh. Our marks are lines in space, so they are
> as sharp as the window, and equally wide in every distance.

## Screens in a room

A display is a square of the mesh, and its paint is the picture of the instrument. The instrument
does not know where it is shown. The same `Sketch` is painted into the corner of the glass cockpit,
onto a flat panel, or here.

For the texts, we need a place. The original has one large picture for the labels of the buttons,
and some corners of the mesh that show pieces of it. When a label changes, it paints that piece
again. We want to paint each text for itself, so we ask the mesh a question the other way around:
where in the room is this piece of the picture?

```rust
{{#include ../../../crates/orbiter-core/src/panel.rs:on_picture}}
```

Three corners of a flat piece are enough. Between them, places in the picture and places in the room
belong together in a linear way. If the pictures of the corners differ by the columns of the matrix
$\mathsf{M}$, and their places by $\mathbf{s}_1$ and $\mathbf{s}_2$, a step $\mathbf{q}$ in the
picture is $\mathbf{q} = \mathsf{M}\,(\alpha, \beta)$, and so it is the step
$\alpha\,\mathbf{s}_1 + \beta\,\mathbf{s}_2$ in the room.

The text is painted on a sheet of glass, as in the last chapter, and the sheet lies 0.4 millimeters
in front of the button. `raised` does that, with the cross product as the direction. It has to go
toward the pilot, and in a left-handed frame it is easy to get this wrong. With the opposite sign,
all the letters are inside the wall.

How many pixels does a text need? As many as it covers in the window. This depends on its distance
and on the field of view, so the picture is painted again when you zoom in. The number of pixels is
rounded to powers of two, or the zoom would paint new letters in every frame.

## Light

A room in space has hard light. Outside there is the Sun, and inside almost nothing.

**Sunlight** comes from the lamp that also lights the ships (Volume 2, Chapter 6), and it comes
through the windows, because the walls throw shadows. There is a catch. The walls of the mesh have
only one side, the inner one. The graphics card does not draw a triangle from behind, and that is
how it should be: some parts are made for another seat, and from the pilot's seat you are supposed
to look through them. The Sun, however, sees all walls from behind, and shines through them as if
the cockpit were an open box. So every part has a twin with two sides. The twin belongs to a layer
that no camera looks at, but the light does. It throws a shadow and is never seen.

The shadows need a finer grid, too. The map for the shadows has 2048 by 2048 pixels. For ships on
the ground, its first piece reaches 30 meters. Inside a cockpit it reaches three, and then a pixel
of the shadow is between three and four millimeters wide.

**The lamp** above the pilot has a knob, a switch, and two colors. The red one is not there for the
mood. The most sensitive cells of the human eye do not see red light. They need about half an hour
in the dark until they work well, and a single look at a white map ruins it. With a red lamp, the
pilot can read the switches and still see the stars.

```rust
{{#include ../../../crates/orbiter-view/src/panels/room.rs:lighten}}
```

A lamp is measured against the camera. By day the camera lets in little light, and a cockpit lamp of
a fixed strength would not be visible, which is right. But then nobody could read the switches in
the shadow. The eyes of a person adapt, and look at the dark panel and the bright runway one after
the other. A picture has only one exposure. So we cheat like the original: the lamp is as bright as
the camera needs it. For the same reason there is a second light, very weak, which is always on. It
stands for what the walls throw back.

**The labels** shine by themselves. `emissive` is a color that a material adds to the light that
falls on it. Orbiter has three colors for the labels, green, yellow and blue, but no switch for
them: a scenario chooses.

![The same cockpit at night. The labels of the switches shine, and the red lamp lights the panel just enough to see its shape.](../images/screens/ch03-night.png)

## Sitting and leaning

The Delta-glider has five seats: the pilot and four passengers. Each of them has a place for the
eyes, three ways to lean, neighbors, and a body. Who looks through the eyes of somebody must not see
their face from inside, so the head and the visor of that person are hidden. Empty seats are empty.
`Room::unseen` makes a list of both.

Turning and leaning need time. A head that is somewhere else in the next frame makes people dizzy,
and nobody knows any more where the window was. So the eyes get faster at first, up to 2 meters per
second, and slower near the goal:

```rust
{{#include ../../../crates/orbiter-core/src/camera.rs:advance}}
```

The speed near the goal is a trick. If somebody brakes with the deceleration $a$, the distance that
is left and the speed belong together: $v = \sqrt{2as}$. `brake` allows only half of this speed. So
the head stays on the safe side, arrives gently, and needs no plan. In each frame it is enough to
know how far away the goal is. The pilot leans 20 centimeters to the left window in a little more
than a second:

```text
{{#include ../../code/output/ch03_cockpit.txt:41:53}}
```

The eyes move by 27 centimeters and not by 20, because the head also turns, and the eyes are in
front of its axis.

## In Orbiter

A ship builds its cockpit in `clbkLoadVC`. In `DeltaGlider.cpp` this function registers the
displays, the head-up display, the seats, and the areas for the mouse, and each subsystem adds its
switches. `VCockpit.cpp` finds the area under the mouse, and `Camera.cpp` leans. The places of the
switches are in `dg_vc_anim.h`, a file that the authors have generated together with the mesh.

The cockpit has more switches than functions. The dials for the gimbals and for the balance of the
hover engines are there, and so are the pump of the cooling loop and the switch that folds the
head-up display away. In our program they do not react yet, because what they control does not
exist, apart from the last one.

Our room is in four places. `orbiter-core/src/panel.rs` has the areas and the changes, and
`orbiter-sim/src/panels.rs` the types and the hand. The table of the Delta-glider is
`orbiter-sim/src/panels/cockpit.rs`. `orbiter-view/src/panels/room.rs` draws it, and has the lamps
and the glass.

> [!NOTE]
> **Different from the original.** In Orbiter only the right mouse button turns the head, and in a
> cockpit the left one belongs to the switches. Here the left button turns the head as well, if
> there is no switch under it. In Orbiter only the head of the pilot is hidden from its owner. We
> hide those of the passengers, too. The warning lamp for failures is prepared in the room of the
> original, but it never shines there. Ours does.

## At work

Start "Demo/Virtual cockpit", or any other scenario with a Delta-glider. `F1` goes into the cockpit,
and `F8` switches from the glass cockpit to the flat panel and from there to the room.

- Drag with the mouse to look around, or hold `Alt` and use the arrow keys. `Home` turns the head
  back to the front.
- `Ctrl`+`Alt` with an arrow key leans forward, to the left and to the right. With the arrow down
  you sit straight again.
- `Ctrl` with an arrow key goes to another seat. From the pilot's seat, the left and the right arrow
  go to the first two passengers.
- `Z` and `X` change the field of view. A small one is good for small switches.

On macOS, `Ctrl` with the left and the right arrow may belong to the system, which changes the
desktop. You can switch that off in its settings for the keyboard, or change our keys in
`keymap.cfg` (User Manual, Appendix A).

On the command line, `--seat 0` begins in the seat of the pilot, and `--direction 0,50` looks at the
panel above the head.

![The view of the passenger on the left in the second row. The pilot sits in front, and the window shows the clouds.](../images/screens/ch03-cabin.png)

## How we know

**The places.** The oracle reads the original's list of areas and hinges, and a test compares it
with our table. The largest allowed difference is half a millimeter. A second test takes the mesh of
the original, and checks that every part of the table exists there, that no text is askew, and that
none is stretched much.

**The hand.** A test sits down on the pilot's seat, looks at the middle of the area of each switch,
and presses. Then it asks the ship. The same test pushes the lever of the hover engines, turns the
knob of the lamp, and lets go.

**The glass.** One mark is looked at from several places. It has to move over the glass as far as
the head, and its direction may not change by more than $10^{-12}$.

**The eye of the author.** Three errors could only be seen. The digits on two tapes were upside
down, because in the room their lower corners come first, and on the flat panel the upper ones. Some
texts were there in one picture and gone in the next: they and the paper below them are both
transparent and equally far away, and it was left to chance which one was drawn last. And while the
walls had two sides, gauges that belong to nobody floated in front of the pilot, seen from behind.

## What it leaves out

- **The missing functions** from the section "In Orbiter": gimbals, balance, cooling, and folding
  the glass away.
- **Hands.** The left hand of the pilot lies on the throttle, and it stays there when the throttle
  moves. The original does not move it either.
- **Virtual reality.** A headset needs two eyes and a head that is measured. Nothing here makes that
  impossible: the seat, the lean and the turn of the head are separate, and the marks of the head-up
  display are correct for every eye.
- **Other ships.** The Shuttle-A (Chapter 4) and Atlantis have cockpits, too. They need tables of
  their own.

## Summary

- A room and a flat panel have the same type of console. Only the eye and the unit differ.
- Levers turn around a hinge. The file has them in some position, and one has to know which one.
- The mouse is a ray from the eye. The nearest area gets the hand, and a hand that holds something
  asks for the plane and not for the area.
- The eye is computed in the ship. Whoever adds the position of the ship first and subtracts it
  later loses digits, near Neptune even with `f64`.
- With a reversed depth, one camera can draw a button and a planet.
- The marks of a head-up display are directions. They are drawn where the ray in that direction goes
  through the glass.
- Walls with one side need a second one for the shadows.

## Exercises

1. A round knob is 0.53 m away and has a diameter of 2 cm. How large is it in a window with 900
   lines and a field of view of 60°? And with 20°? *Hint:* Near the middle of the window, one radian
   is $450/\tan(\alpha/2)$ pixels.
2. The glass is 15 cm wide and 30.8 cm away from the eye. How far can the pilot move to the side
   until a mark straight ahead disappears? How far for a mark that is 10° to the right, if the pilot
   moves to the left? *Hint:* The ray goes through the glass at $x = e + d\tan\beta$.
3. From which distance to the Sun on does the step between two `f64` numbers become larger than a
   tenth of a millimeter? *Hint:* An `f64` has 52 bits after the first one.
4. A handle is 20 cm above its hinge. The lever turns by 50° from one end to the other. How far does
   the handle travel, and how far would it be along a straight line? *Hint:* An arc and a chord.
5. Programming: which of the five seats sees the most switches? Look from each seat at the middle of
   each area, and count those within 60° from straight ahead. *Hint:* `room.chairs` has the eyes,
   and `Area` the corners. Walls do not count.
6. Programming: a ball instead of a square. Write a function that finds out whether a ray passes a
   center $\mathbf{c}$ within a radius, and compare it with `Area::around` for the 12 buttons of a
   display. How often do the two disagree? *Hint:* For a unit vector $\mathbf{d}$, the distance is
   $\lvert(\mathbf{c}-\mathbf{e})\times\mathbf{d}\rvert$.
