# Dialogs and Tools

A pilot has instruments. The person who *runs* the simulation needs other tools: a map, a clock that
can jump, a list of ships, a page with everything that is known about a planet, and an editor that
puts a ship wherever you want. They are not part of the simulated world, and they must not disturb
it.

The original has a dozen such windows, a menu that opens them, and a scenario editor that is a
program of its own. In this chapter we build all of them. Most of the work is not in the windows. It
is in two questions that sound simple. Who is allowed to change the world, and when? And where is a
ship after you have moved the clock forward by five hours?

**In this chapter you will learn:**

- how to build windows that can look at everything and change nothing
- how one list of wishes serves keys, buttons, windows and tests
- what it means to change the date while ships are flying, and how good the answer is
- how to edit an orbit in numbers that exist for every orbit
- how a map stays under the mouse, and how a name finds a free place

![The menu at the upper edge, and two of the windows that it opens.](../images/screens/ch07-windows.png)

## Everything is a wish

A window wants to change the speed of the time. So does a key, and so does a button in the scene. If
each of them sets the number itself, a rule such as "not while the time stands still" has to be
written three times, and it is forgotten once.

Volume 1, Chapter 23, solved this for a few buttons. A button carries a *wish*, and one function
fulfills it. The windows of this chapter ask for much more, so the enum gets one more variant,
`Work`, and behind it is a second enum with everything that a window can ask for:

```rust
{{#include ../../../crates/orbiter-app/src/work.rs:work}}
```

![Whoever wants something says it in the same language, and one function answers.](../images/ch07-messages.svg)

Read the list once more, and you know what this chapter is about. That is the first advantage of
such an enum: it is a table of contents. The second one is that nothing else can happen. There is no
window that does something secretly.

The function that answers is short, because the real work is in other modules, most of them in
`orbiter-sim`:

```rust
{{#include ../../../crates/orbiter-app/src/work.rs:carry_out}}
```

Some wishes cannot be fulfilled. A ship cannot dock at a port that is taken. Then nothing happens,
and the pilot reads the reason for a few seconds at the upper edge of the screen.

## Windows that change nothing

Chapter 6 introduced egui. Its functions draw a button and say in the same moment whether it was
clicked. The danger is that such a function can do anything at all in between. For the pages of the
Launchpad we prevented this by giving them only what they show. The windows of a flight need more.
The list of the ships needs distances, the map needs coasts, and the information window needs almost
everything. So they get the whole world, but only to look at it:

```rust
{{#include ../../../crates/orbiter-app/src/desk.rs:window}}
```

`&World` in the place of `&mut World` is all it takes. A window that tried to move a ship would not
compile. What it may change is itself (`&mut self`): the half of a name that somebody has typed, or
the page that is open.

The *desk* holds all windows, shows those that are open, and collects their wishes:

```rust
{{#include ../../../crates/orbiter-app/src/desk.rs:show}}
```

Only when the last window has finished, the wishes are fulfilled, one after the other:

```rust
{{#include ../../../crates/orbiter-app/src/desk.rs:draw}}
```

So all windows of a frame show the same moment. The world changes between two frames and never in
the middle of one, and no window has to be careful.

The menu is a row of words. It appears when the mouse is at the upper edge, or stays if you press
`F4`. If a word has a key, the key appears beside the mouse. It comes from the same table that the
keyboard uses, so it cannot be wrong, even if you change the keys.

There is one more thing to take care of. While you type a name into a window, the letters must not
fly the ship. `G` would lower the landing gear, and `K` would open the nose cone. egui knows whether
a text field has the focus. If it has, a switch turns off all keys of the program at one place:

```rust
{{#include ../../../crates/orbiter-view/src/pad.rs:test_taken}}
```

Because a window is only a function that shows a world, a test needs no screen. It builds a small
world with a star, a planet, a moon and two gliders, opens a window, and clicks:

```rust
{{#include ../../../crates/orbiter-app/src/desk/tests.rs:test_date}}
```

## What there is to know

The information window knows about 30 facts about a ship. None of them is computed in the window. A
function in `orbiter-sim` makes a list of names and values, and the window draws it. An example, a
test or a script can print the same list:

```rust
{{#include ../../code/examples/ch07_facts.rs:print}}
```

```text
{{#include ../../code/output/ch07_facts.txt:41:67}}
```

Most of it stands in the files of the original. The rest follows from it. The escape velocity is
$\sqrt{2 g r}$, and the place in the sky comes from the positions of two planets.

## A new date

Now to the clock. You type another date, five hours later, and press "Go there". Where are the
ships? The planets are easy. Their theories give a position for any date (Volume 1, Chapter 11). For
a ship there is no single answer:

![Three ways to treat a ship when the date moves on by five hours. The planet turns by 75 degrees. A ship in orbit flies on along its ellipse, or waits among the stars, or turns with the planet.](../images/ch07-date.svg)

```rust
{{#include ../../../crates/orbiter-sim/src/jump.rs:moves}}
```

A ship in orbit flies on. The elements of its orbit stay, and only the mean anomaly grows, by the
mean motion times the time. This is one formula, however long the time is (Volume 1, Chapter 18). A
ship on a runway turns with its planet. And a ship that has just taken off, or is about to land? Its
ellipse leads through the ground. If it followed this ellipse for five hours, it would go through
the Earth several times, and come out somewhere. So it stays above the place where it is. The second
way is there for people who want the same picture on another day, and the fourth for those who want
an empty sky.

The original asks for both cases separately, and so do we. For each of them there is a sensible
default, and the window lets you choose:

![The window for the time: how fast it goes, which date it is, and where to go.](../images/screens/ch07-time.png)

`ch07_new_date` puts the three ways side by side, for the Space Station, for a ship on a path
through the ground, and for a glider on its runway in Habana:

```text
{{#include ../../code/output/ch07_new_date.txt:1:10}}
```

The Earth turns by 75.21° in five hours. A ship that waits among the stars sees the ground go by
exactly so far to the west. The arrow that followed its ellipse is 26° away, after it has been five
times through the Earth. The program does it if you insist.

Look at the last line and at the third. The station and the glider turn with the ground, and yet
their direction changes only by 52° and 68°, not by 75°. Exercise 1 asks why.

### How good is the answer?

A jump is not a flight. It remembers the ellipse and forgets everything else: the Moon, the Sun, the
last traces of air, the bulge of the Earth. How much is that? The example flies the station for a
day in steps of ten seconds, and compares it with a jump to the same moment:

```rust
{{#include ../../code/examples/ch07_new_date.rs:compare}}
```

```text
{{#include ../../code/output/ch07_new_date.txt:12:19}}
```

As long as the Earth pulls like a perfect ball, the jump is excellent. After a day it is wrong by a
hundred meters. But if you switch on the gravity of the real Earth, the station is more than 500
kilometers away from where the jump has put it.

This is no error in the program. It is the bulge at the equator, which turns the plane of the orbit
(Volume 1, Chapter 15). The turn is

$$
\dot\Omega = -\frac{3}{2}\,J_2\left(\frac{R}{p}\right)^{\!2} n\cos i ,
$$

and with $p = 6735$ km, $i = 51.6°$ and $n = 5655°$ per day it is about 5.1° per day to the west.
Where the orbit crosses the equator, this moves the ship to the side by $p \sin i$ times this angle,
which is 470 kilometers. After a day the station is close to such a point, and the 461 kilometers in
the table fit well.

One could put this turn into the jump. The original does not, and we do not either. Whoever jumps by
a month gets an orbit of the right shape, at the right height and with the right inclination. If you
have to meet the station on a certain day, jump first and plan afterward.

## Numbers that always exist

The scenario editor shows how a ship moves in three languages. One page has the elements of its
orbit. The next has position and velocity along three axes. The third has longitude, latitude and
altitude. All of them describe the same six numbers. If you change one page, the others change with
it.

![The scenario editor with the orbit of a glider, and the information window beside it.](../images/screens/ch07-editor.png)

Volume 1, Chapter 7, has the formulas for the elements, and with them comes a problem. It starts
with the semi-major axis $a$. Imagine that you raise the eccentricity of an orbit slowly to 1. The
lowest point stays where it is, and the highest point moves away. The ellipse becomes longer and
longer, and at $e = 1$ it is a parabola, which does not close at all. Its $a$ is infinite. The
original avoids this number: if somebody types 1, it takes 1.0000001.

But something stays finite all the time, namely the distance of the lowest point:

$$
r_p = a\,(1-e) .
$$

It exists for circles, ellipses, parabolas and hyperbolas. (The picture is in Volume 1, Chapter 7.)
So our page begins with it:

```rust
{{#include ../../../crates/orbiter-core/src/editing.rs:conic}}
```

The conversion needs $a$ nowhere. The *semi-latus rectum* $p$, half the width of the orbit at its
focus, follows from the angular momentum $h$ alone, and from it follows the lowest point:

$$
p = \frac{h^2}{\mu}, \qquad r_p = \frac{p}{1+e} .
$$

```rust
{{#include ../../../crates/orbiter-core/src/editing.rs:from_state}}
```

Is this more than a question of taste? `ch07_conics` takes orbits with the same lowest point, turns
each into a state and back, and computes $r_p$ in both ways:

```text
{{#include ../../code/output/ch07_conics.txt:1:9}}
```

With $a$, the error grows as the orbit approaches the parabola. For the orbit with
$e = 0.9999999999$ it is half a meter, and for the parabola 830 kilometers. The reason is the
difference $1-e$, in which almost all digits cancel (Volume 1, Chapter 4). Without it, the error
stays at a few billionths of a meter in every row.

People usually do not think in eccentricities. They want an orbit "from 250 to 35,786 kilometers".
So the page has a field for the highest point, too, and if somebody types the two in the wrong
order, the lower one is still the lowest:

```rust
{{#include ../../../crates/orbiter-core/src/editing.rs:highest}}
```

## The axes under it

An inclination of 74.5° or 51.6°? For the Space Station both are right. The first is what the
scenario has, measured from the ecliptic. The second is measured from the equator, and it is the one
that you read in the newspaper. And if you type a position over the ground, the axes turn with the
planet. So every page needs to know its axes:

```rust
{{#include ../../../crates/orbiter-core/src/editing.rs:axes}}
```

`view` and `state` are opposites, and a test goes there and back for all three. The interesting part
is `drift`. In the axes of the ground, a ship that stands on its runway has the velocity zero. Seen
from the stars it moves at up to 465 meters per second. A conversion that turned only the directions
and forgot this would throw every ship to the east or to the west.

## An editor without a window

What does the editor change? Seven things:

```rust
{{#include ../../../crates/orbiter-sim/src/editing.rs:edit}}
```

They are in `orbiter-sim`, and the window only fills them in. So we can edit a scenario in an
example:

```rust
{{#include ../../code/examples/ch07_editor.rs:work}}
```

```text
{{#include ../../code/output/ch07_editor.txt:1:21}}
```

The ferry is 1.46 meters above the ground, and this is how high its center is when it stands on its
feet. The altitude is another number, although it looks the same here: it counts from the mean
radius of the Moon. If you have the maps of an installation, the program prints −2.565 km, and this
is no mistake. Brighton Beach is in a plain that lies so much lower.

Such an editor looks like a tool in which nothing can go wrong. But a ship is seldom alone. It may
be docked to a station, carry a satellite, or stand on its wheels. Move one of them, and the others
have to come along. Volume 2 has the functions for this: `company_of` finds everybody who belongs
together, and `carry` puts the cargo in its place. An edit that they do not allow gives an error
that says why:

```text
{{#include ../../code/output/ch07_editor.txt:24:28}}
```

Docking needed most care. In a real flight both ships move when they meet, and the lighter one moves
more. The function `dock` of Volume 2, Chapter 15, does this, and it is right there. In an editor it
would be a nuisance. Whoever docks a ferry to a station does not want the station to change its
orbit. If the ferry stood on the Moon a moment ago, the station would even take over a part of the
speed at which the Moon flies around the Earth. So the ferry first goes to the same place with the
same velocity, and docks then:

```rust
{{#include ../../../crates/orbiter-sim/src/editing.rs:connect}}
```

At the end, the scenario is saved as in Chapter 6, and the ferry is in it:

```text
{{#include ../../code/output/ch07_editor.txt:31:38}}
```

## A map under your hand

The map window shows the same as the Map mode of a display, and it *is* the same. The display draws
lines and letters on its `Sketch`. The window takes this sketch and paints it larger. Two things are
new, and both are about the mouse.

![The large map with the coasts, the bases, the night side of the Earth and the track of the station.](../images/screens/ch07-map.png)

If you drag the map, the place under the mouse has to stay under the mouse. So the way of the mouse
has to be turned from units of the screen into radians, and the scale depends on the zoom:

```rust
{{#include ../../../crates/orbiter-core/src/mfd/map.rs:scale}}
```

The wheel is trickier. The simple solution makes everything larger around the middle of the window.
Then the island that you wanted to see moves out of the picture, and you have to follow it. It is
better if the map grows around the mouse. This needs no new formula. Drag the place under the mouse
to the middle, change the zoom, and drag it back:

```rust
{{#include ../../../crates/orbiter-core/src/mfd/map.rs:drag}}
```

The two drags do not cancel, because the scale has changed between them.

## Names and arrows

Some helpers are not in windows but in the scene. `Alt`+`F9` writes the names of cities, craters and
bases on the ground. The original has lists of them for the Earth, for Venus and for the large
moons, with a longitude, a latitude and a name in each line. If all of them were written, nobody
could read any. So every name has to find a free place:

```rust
{{#include ../../../crates/orbiter-view/src/landmarks.rs:choose}}
```

The test for the far side is one product. The arrow from the center of the planet to the place, and
the arrow from the place to the eye, must point to the same side. This is exact for a ball, and good
enough for a planet with mountains.

![Names on the ground of the Earth. Those on the far side are not written, and no name covers another one.](../images/screens/ch07-places.png)

The other helper draws the forces on a ship as arrows. The simulation adds up all pushes and forgets
the parts, because nobody needs them. For the arrows they are computed once more, and only while
somebody looks:

```rust
{{#include ../../../crates/orbiter-sim/src/forces.rs:forces}}
```

![The forces on a climbing glider: weight, thrust, lift, drag, and their sum in white.](../images/screens/ch07-forces.png)

This picture teaches more than many formulas. The white arrow shows where the velocity changes. In a
glide with a constant speed there is no white arrow, although all others are there. And in orbit,
with the engines off, the yellow and the white one are the same: nothing works against the weight,
and that is why nobody feels it.

> [!NOTE]
> **Different from the original.** The page for the orbit has the lowest point and the true anomaly
> in the place of the semi-major axis and the mean longitude, so that a parabola works. Over the
> ground, velocities are in meters per second and not in degrees per second. The attitude has the
> three angles of the head-up display, measured from the horizon, and not three turns about the axes
> of the ecliptic. A new ship begins at the planet of the pilot; in the original it always begins at
> the Earth. When the date changes, ships that are docked move with the orbit of their common
> center; the original takes that of the first ship. The map grows around the mouse.

## A window that nobody opens

One window is in no menu. It appears when somebody has a question, and disappears with the answer.
Three may ask: a display, such as the Align MFD, which wants the inclination of a plane
(Volume 2, Chapter 10), then the head-up display, when you choose its reference, and later the
scripts of Chapter 11.

It would be easy to let each of them open the window and wait. But a display belongs to the
simulation, and knows of no window. So the window looks for questions:

```rust
{{#include ../../../crates/orbiter-app/src/questions.rs:asker}}
```

Nobody has to tell the window that a question is gone. If you press another button of the display
while the window is open, the display has no question any more, and in the next frame there is no
window. The state exists only once, in the one who asks.

An answer can be wrong. Then the window stays, says so, and keeps what you have typed. This is what
a test does, with "28.5" where two numbers are needed:

```rust
{{#include ../../../crates/orbiter-app/src/desk/tests.rs:test_questions}}
```

## In Orbiter

| Here | There |
|---|---|
| `desk.rs` | `MenuInfoBar.cpp`, `DlgMgr.cpp`, `DialogWin.cpp` |
| `desk/camera.rs`, `ships.rs`, `time.rs` | `DlgCamera.cpp`, `DlgFocus.cpp`, `DlgTacc.cpp` |
| `desk/facts.rs`, `facts.rs` | `DlgInfo.cpp` |
| `desk/map.rs`, `mfd/map.rs` | `DlgMap.cpp`, `VectorMap.cpp` |
| `desk/editor.rs`, both `editing.rs` | `Src/Plugin/ScnEditor/Editor.cpp` |
| `jump.rs` | `Vessel::Timejump`, `PlanetarySystem::Timejump` |
| `questions.rs` | `Select.cpp` |
| `markers.rs`, `landmarks.rs` | `Planet::ScanLabelLists` |

The original has begun to move its dialogs to *Dear ImGui*, a library that draws all windows anew in
each frame. egui works the same way. So this part of our port is closer to the original than it
would have been some years ago. The scenario editor is still made of dialogs of Windows, and it is a
plugin with its own DLL. Other ships can add pages to it. The Delta-glider adds three, for its
doors, its passengers and its damage. In our program the window "Ship controls" has the doors of all
ships. It needs no page from anybody, because it reads the animations of the ship. If there is a
robot arm, as in Atlantis, each of its joints has two buttons, and moves as long as you hold one.

## At work

Start a flight, and press `F4`:

```sh
cargo run --release -- --scenario "Delta-glider/Docked at ISS"
```

The menu opens the ship list (`F3`), the camera (`Ctrl`+`F1`), the time (`Ctrl`+`F2`), the
information window (`Ctrl`+`I`), the map (`Ctrl`+`M`), the controls of the ship (`Ctrl`+`Space`),
the helpers (`Ctrl`+`F9`), the settings (`F6`) and the list of the keys (`Alt`+`F1`). The scenario
editor is behind "Functions", as in the original (`Ctrl`+`F4`). `Esc` closes the window that you
opened last. On a Mac, the system takes some of these keys for itself. The menu works in any case.

A good first experiment is an orbit that would take hours to reach. Pause, open the scenario editor,
set the highest point to 35,786 km, and press "Put it there". Then look at the map.

## How we know

- `every_orbit_comes_back` turns circles, ellipses, a parabola and hyperbolas into a state and back.
  `a_parabola_has_the_speed_of_escape` checks the one case that the original leaves out.
- `all_axes_lead_back` does the same for the three kinds of axes.
- `a_jump_leads_where_a_flight_does` compares a jump with a flight of ten hours, and
  `a_ship_in_orbit_has_three_ways` measures the angles of the ways.
- `docked_ships_move_together` moves a pair of ships by the one that does not lead, and measures the
  distance of the two afterward.
- `the_place_under_the_mouse_stays_there` drags and zooms the map.
- At the end of this volume, the windows have sixteen tests that click, type and look for what has
  changed. One of them opens all windows at the same time, in a cockpit and without any ship.

## What it leaves out

- The menu shows words and no pictures, and its entries cannot be moved.
- Windows forget their places when the flight ends.
- The large map does not show the names of cities and craters.
- The original can show single lists of names. We show those that are switched on in their files.
- The editor of the original has pages that belong to certain ships, and pictures of the ships.
- An edit cannot be taken back. Exercise 4 builds a first version.
- Windows cannot leave the main window for a second screen.

## Summary

- One enum says everything that somebody can ask for, and one function answers.
- A window gets `&World`. It cannot change anything, and the compiler makes sure of it.
- A jump to another date moves ships along their orbit, leaves them among the stars, or turns them
  with the ground. It ignores disturbances, and the bulge of the Earth is the largest.
- The distance of the lowest point exists for every orbit, and the semi-major axis does not. Near a
  parabola, $a(1-e)$ also loses its digits.
- An editor has to move everything that belongs together.
- To zoom around the mouse, drag, zoom and drag back.

## Exercises

1. **Only 68 degrees.** The Earth turns by 75.21° in five hours. The glider in Habana stands on it,
   and yet its direction, seen from the center of the Earth, changes only by 68.34°. Why? Which
   place on the Earth has exactly 75.21°, and which has zero?
   *Hint:* Habana is at 23° north. It moves on a circle that is smaller than the equator.
2. **Away from here.** A ship is in a circle 400 kilometers above the Earth. You type $e = 1$ into
   the editor and keep the lowest point. How much faster is the ship afterward? By which factor?
   *Hint:* $v^2 = \mu\,(1+e)/r_p$ at the lowest point.
3. **The next pass.** When does the Space Station fly over Habana again? Write a function that finds
   the date with jumps of a minute, and leaves the world as it was.
   *Hint:* compare two directions as seen from the center of the Earth, and stop when the angle
   grows again.
4. **Undo.** Write a function that changes a ship and returns the changes that lead back. For which
   `Edit` is one change enough, for which are several needed, and for which is an `Edit` not enough?
   *Hint:* what does the world know before the change that nobody knows after it?
5. **A line of text.** The original accepts commands in a terminal. Write an enum with `warp 100`,
   `later -2.5`, `date 2026-12-31 18:00` and `pause`, and read it from a line of text.
   *Hint:* `FromStr`. The dates of `orbiter-core` have it already.
