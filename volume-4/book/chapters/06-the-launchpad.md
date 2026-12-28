# Chapter 6 · The Launchpad

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Volume 1, Chapter 19; Volume 2, Chapter 19. *Orbiter:*
> `Src/Orbiter/Launchpad.cpp`, `TabScenario.cpp`, `OptionsPages.cpp`, `cmdline.cpp`.
> *Programs:* the application.

Until now, a flight began with a command in a terminal. That is fine for people who write
simulators. Everybody else expects a window with a list. Orbiter calls it the *Launchpad*, and
it does more than show scenarios: it holds all settings, turns modules on and off, and, on a new
computer, is the first thing that can go wrong.

**In this chapter you will learn:**

- how to give a program several *states*, and clean up between them
- how to look for data that may be anywhere, or missing
- how to show an error so that somebody can act on it
- how settings are stored, and why only the changed ones

## One program, several states

The original is two programs in one: a Windows dialog, and, after "Launch", a full-screen
simulation that closes the dialog. Bevy has a tool for this, *states*. A system runs only in its
state, and entities can be bound to a state, so that they disappear with it.

![The states of the application. Loading can fail, and then the reason belongs on the Launchpad, not into a log file.](../images/ch06-states.svg)

The step back from a flight to the Launchpad is the hard one. Everything that a flight has
created has to go: planets, ships, textures, sounds, scripts. In a world of entities one can
count what is left. The test of this chapter starts and ends the same flight twenty times and
compares the counts.

## Finding the data

The simulator needs Orbiter's data, which the user has to install (User Manual, Chapter 2). The
program searches in a fixed order: an option on the command line, a variable of the
environment, the settings, and the usual places of the system. If there is nothing, the
Launchpad opens with a page that explains it, and with a button to choose a folder. It never
starts with an empty sky and no word about the reason.

## The list

![A design for the Launchpad. It is a plan, not a picture of the program.](../images/ch06-launchpad.svg)

Scenarios are files in folders, and the list is a tree of them. The description comes from the
scenario file itself. In the original it can be HTML. We show the text with its paragraphs,
links and emphasis, and leave out the rest.

Two entries are special. The original saves the last flight as `(Current state)` when it ends,
with a picture of it. And `Ctrl+S` saves in between, into a folder "Quicksaves". Both exist
here too, under the name "Continue the last flight".

If a scenario needs a ship that the port does not have, the list says so *before* the start.
This needs a quick look into every file. The original comes with more than 150, so it happens
in the background.

## Settings

The original has well over a hundred settings, in a file that it writes again at the end. It writes only
those that differ from the default. That is a good idea: when a later version improves a
default, everybody gets it who never touched it. In Rust it is a derived property:

```rust
#[derive(Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Physics {
    #[serde(skip_serializing_if = "is_default_steps")]
    substeps: u32,
}
```

Appendix C lists all settings of the original with their defaults, and says which of them we
keep.

## In Orbiter

The Launchpad is made of Windows dialogs, one class for each tab. Nothing of it can be ported
except what it *does*. The tab "Extra" was the attic for everything without a place. Its
physics options moved to "Options" in recent versions, and we follow this.

## At work

The program starts without arguments. `--scenario "Docking at the ISS"` still skips the
Launchpad (Appendix C).

## Open questions

- Which user interface library: `bevy_egui`, which we use for dialogs, or Bevy's own? The
  Launchpad is the place where the difference would be seen.
- How does a program with states free the memory of its textures in time, before the next flight
  loads as many again?
