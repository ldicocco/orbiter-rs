# Chapter 6 · Cameras and Views

> [!NOTE]
> **Different from the original.** A few things are simpler: the left mouse button turns the camera
> as well as the right one, the arrow keys turn your head without `Alt`, the wheel does nothing in
> the cockpit, and there is one field of view for inside and outside.

The camera is not part of the flight. You can put it wherever you like, in the cockpit, a hundred
meters behind the ship, on a hill next to the runway, or in front of Saturn, and the ship does not
care. When you know the modes, you will never again lose your ship out of sight.

There are three families:

- **Cockpit:** you sit in the ship and see its instruments.
- **Tracking:** the camera accompanies a ship, a planet or a base from outside.
- **Ground:** the camera stands on the surface and watches.

`F1` changes between the cockpit and the outside, whatever else you have set. It always returns to
the ship that you **control**, which makes it the key for getting home.

## Looking around in the cockpit

Hold the **right** mouse button and move the mouse, or use `Alt` with the arrow keys. `Home` looks
straight ahead again. `Z` narrows the view, like binoculars, and `X` widens it. More about cockpits
is in Chapter 7.

The left button is for operating switches. Where no switch is under it, it turns your head as well.

## Following a ship

From outside:

| | Keys | Mouse |
|---|---|---|
| around the target | arrow keys, with or without `Ctrl` | left or right button and move |
| closer | `PgDn` | wheel |
| farther | `PgUp` | wheel |

`F2` goes through three ways of following.

![The same turning ship seen by the three cameras that follow it.](../images/ch06-tracking.svg)

- **Target-relative.** The camera is bolted to the ship, so to speak. When the ship turns, the
  camera turns with it. The ship stands still in the picture, and the world turns around it. Good
  for flying from outside, because left stays left.
- **Absolute direction.** The camera looks in a fixed direction, and the ship turns in the picture.
  When the ship rolls, the picture rolls along.
- **Global frame.** The camera keeps its direction and its upright, like the stars. Good for
  watching what an autopilot does, and for films.

The box in the upper left corner names the mode: `Cam track (rel-pos)`, `(abs-dir)` or
`(global frame)`.

## Keeping two things in the picture

Two more modes use a second object. You find them in the camera window, `Ctrl`+`F1`.

![The camera window: what the camera looks at, how it follows, a place on the ground, the field of view, and the views that you keep.](../images/screens/ch06-camera.png)

![With target from Sun you always see the sunlit side; with target to Sun you look at the dark side with the Sun behind it.](../images/ch06-two-objects.svg)

- **Target from**, in the window *as seen from this*, places the camera between the second object
  and the target. With *target from Sun* the ship is always lit. With *target from* your own ship
  and the station as the target, you see the station as from your window.
- **Target to**, in the window *with this behind it*, places it on the other side, so that the
  second object is behind the target. With *target to Earth* you have the picture for the album:
  your ship in front of the planet.

In these modes the direction is fixed, and you can only change the distance.

## The observer on the ground

A camera on the surface does not travel with the ship. It stays, and the ship goes by, which is the
best way to enjoy a launch.

![A free observer keeps the direction, and a locked one follows the target.](../images/ch06-ground.svg)

- **Free:** you turn the camera with the arrow keys, or with the right mouse button, and walk with
  `Ctrl` and the arrow keys.
- **Locked on the target:** the camera always looks at the ship. The mouse does not turn it, but you
  still walk with `Ctrl` and the arrow keys.
- `PgUp` raises you and `PgDn` lowers you, in both cases. Your height counts from the ground below
  you, so the camera follows the hills, and you do not walk into one.

To get there, open the camera window. Under *From the ground* choose a base, or a body with a
longitude, a latitude and a height, and press *Stand there*. The camera then follows its target.
Take away the check at *It keeps looking at its target*, and you turn it yourself.

## The field of view

![Three fields of view from the same place, and what each of them shows.](../images/ch06-field-of-view.svg)

The **field of view** is the angle between the upper and the lower edge of the picture. It begins at
50 degrees and can be set from 10 to 90.

| Key | What it does |
|---|---|
| `Z` | narrower: things look larger |
| `X` | wider: things look smaller |
| `Ctrl`+`Z`, `Ctrl`+`X` | the same in steps of ten degrees |

A small angle is a telescope. It brings the Moon near without moving you, and it makes distances
look flat. A large angle shows more of the surroundings and stretches the edges. For cockpits, 50 to
60 degrees feel natural. The angle is the same in the cockpit and outside.

> [!TIP]
> Everything on the screen has turned tiny or huge? You have touched `Z` or `X`. The current angle
> is in the upper left corner, after `FoV`. `Ctrl`+`X` or `Ctrl`+`Z` a few times brings it back to
> `50°`.

## Looking at something else

The camera can follow any ship and any planet. Click its name in the list on the left, or its mark
in the sky, or choose it in the camera window at *It looks at*. The camera flies there in three
seconds. Then change the distance with `PgUp` and `PgDn`. After a planet, a ship is very small.

You now *look* at that object, but you still *fly* your own ship. Your keys go to it, even if you do
not see it. `F1` returns to it.

To take the controls of another ship, press `F3`. A list shows all ships that can be flown, with
their class, the place where they are, and how far away they are. You can sort it by each of these,
and search it. A click on a name puts you into this ship. `Ctrl`+`F3` goes back to the one before.
The ship that you left flies on by itself, with its engines as they were.

> [!WARNING]
> Look at the first line in the upper left corner, `Tgt`, before you press an engine key. It names
> what the *camera* looks at, which need not be the ship that you control. Many a docked ship has
> torn itself off while its pilot was admiring something else.

## Presets

The camera window can keep views. *Remember this view* stores the target, the place, the mode and
the field of view, and a click on the entry returns to them. Before a launch, prepare three or four:
the cockpit, a hill, the camera on the ship looking back. Then you change between them during the
climb with a click. These *presets* are saved with the scenario, and some scenarios of the original
bring theirs along.

## In short

- Lost? `F1`.
- `F2` changes how the camera follows, `F3` changes the ship.
- The right button turns the camera, and outside the wheel moves it closer.
- `Z` and `X` change the angle and not the distance.
