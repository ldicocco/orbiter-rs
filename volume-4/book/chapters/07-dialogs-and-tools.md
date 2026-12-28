# Chapter 7 · Dialogs and Tools

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 6; Volume 1, Chapters 7 and 18. *Orbiter:* `Src/Orbiter/DlgMgr.cpp`,
> the `Dlg*.cpp` files, `MenuInfoBar.cpp`, `Src/Plugin/ScnEditor/`. *Programs:* the
> application.

A pilot has instruments. The person who *runs* the simulation needs other tools: a map, a
clock that can jump, a list of ships, a window that says how fast the program draws, and an
editor that puts a ship wherever you want. They are not part of the simulated world, and they
must not disturb it.

**In this chapter you will learn:**

- how to keep a user interface apart from the simulation
- how one list of commands serves menus, keys, scripts and recordings
- what it means to change the date while ships are flying
- how to edit an orbit in ways that make sense

## Everything is a command

A dialog wants to change the time warp. So does a key, a script, and the player of a
recorded flight. If each of them sets the number itself, a rule such as "no warp while the
engines run" must be written four times. So nobody does. They all send a message, and one
system acts on it.

![Whatever wants to change something sends a command. Whoever wants to know listens.](../images/ch07-messages.svg)

```rust
enum Command {
    SetWarp(f64),
    Pause(bool),
    SetDate { mjd: f64, ships: WhenDateChanges },
    Focus(Entity),
    Dock { ship: Entity, port: usize, target: Entity },
    // …
}
```

The original has a console that also works without graphics. It knows a handful of commands of
this kind: `vessel`, `time`, `tacc`, `pause`, `step`, `dlg` and a few more. With the enum we get
one for free.

## The windows

| Window | Shows and does |
|---|---|
| Camera | targets, field of view, presets |
| Time | date, warp, jump to a date |
| Object info | orbit, mass, engines, state of any body |
| Map | ground tracks, bases, horizon of visibility |
| Forces and labels | the helpers of Volume 1, Chapter 23 |
| Recorder | Chapter 8 |
| Settings | Appendix C |
| Scenario editor | everything about a ship |

The original has moved its dialogs to *Dear ImGui*, a library that draws all windows anew in
each frame. `egui` works the same way in Rust, so this part of the port is closer to the
original than it would have been a few years ago.

## A new date

You move the clock forward by five hours. Where are the ships now? There is no single answer.

![Three ways to treat a ship when the date changes. The planet has turned by 75 degrees. A ship in orbit flies on along its ellipse, or stays where it was in space, or stays above the same place on the ground.](../images/ch07-date.svg)

For a ship in orbit the first way is right, and it costs almost nothing: the elements stay, the
mean anomaly advances by $n\thinspace \Delta t$. For a ship on a runway the third is right. The second is
there for people who want it: the same picture on another day. The original asks separately
for ships in orbit and ships on a suborbital path, and offers a fourth way, to delete them.

## Editing an orbit

The scenario editor shows a ship in several coordinates: elements, position and velocity,
longitude and latitude, angles and rates. Each page is a *view* of the same state, and
editing one changes all others. The conversions are those of Volume 1, Chapter 7. What
is new are the places where they fail. An ellipse cannot be edited into a parabola by typing
$e = 1$, because the semi-major axis has no value there. The editor therefore uses the periapsis
distance,

$$
r_p = a\thinspace (1-e),
$$

which stays finite for all orbits.

A simulation that is being edited is paused. The changes arrive as commands between two steps,
never in the middle of one.

## In Orbiter

The editor is a plugin, with its own DLL and a list of pages to which other ships can add
theirs. The Delta-glider adds three, for its doors, its passengers and its damage. In our port, pages are made from the components
of a ship, and a component that can describe itself needs no page of its own (check, with Bevy's
reflection).

## At work

`F4` opens the menu. All windows remember their places.

## Open questions

- Should an edit be undoable? With commands in a list it is possible, but the simulation goes on
  in between.
- Dialogs of the original belong to the window. Many people today have two screens. How well
  does Bevy handle a second window on the three systems?
