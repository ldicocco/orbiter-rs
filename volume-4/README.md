# Volume 4 · The Program

From a simulation to a simulator: real ships with panels and cockpits, the launchpad, dialogs,
recordings and sound, plugins, scripts and NASA's ephemerides, and what it takes to publish a
program for three operating systems.

## Contents

<!-- toc:start -->
[Preface](book/chapters/00-preface.md)


**Part I — Real Ships**

| | Chapter |
|---|---|
| 1 | [The Delta-glider](book/chapters/01-the-delta-glider.md) |
| 2 | [Panels](book/chapters/02-panels.md) |
| 3 | [The Virtual Cockpit](book/chapters/03-the-virtual-cockpit.md) |
| 4 | [The Shuttle-A](book/chapters/04-the-shuttle-a.md) |
| 5 | [The Space Shuttle Atlantis](book/chapters/05-the-space-shuttle-atlantis.md) |

**Part II — The Application**

| | Chapter |
|---|---|
| 6 | [The Launchpad](book/chapters/06-the-launchpad.md) |
| 7 | [Dialogs and Tools](book/chapters/07-dialogs-and-tools.md) |
| 8 | [Recording a Flight](book/chapters/08-recording-a-flight.md) |
| 9 | [Sound](book/chapters/09-sound.md) |

**Part III — Open to Others**

| | Chapter |
|---|---|
| 10 | [Vessels as Plugins](book/chapters/10-vessels-as-plugins.md) |
| 11 | [Scripting with Lua](book/chapters/11-scripting-with-lua.md) |
| 12 | [Ephemerides from SPICE](book/chapters/12-ephemerides-from-spice.md) |

**Part IV — Everywhere**

| | Chapter |
|---|---|
| 13 | [Performance](book/chapters/13-performance.md) |
| 14 | [macOS, Linux and Windows](book/chapters/14-macos-linux-and-windows.md) |
| 15 | [Keeping Up with Orbiter](book/chapters/15-keeping-up-with-orbiter.md) |
| 16 | [The Verdict](book/chapters/16-the-verdict.md) |

**Appendices**

| | Chapter |
|---|---|
| A | [From the Orbiter API to the ECS](book/chapters/app-a-from-the-orbiter-api-to-the-ecs.md) |
| B | [The Lua Interface](book/chapters/app-b-the-lua-interface.md) |
| C | [Command Line and Configuration](book/chapters/app-c-command-line-and-configuration.md) |
| D | [Answers to the Exercises](book/chapters/app-d-answers-to-the-exercises.md) |
<!-- toc:end -->

## Running the examples

Each example is a small program that prints its results. From the root of the repository:

```sh
cargo run -p volume-4 --example ch02_panel
python3 tools/run_examples.py --volume 4      # all of them, compared with code/output/
```

`appa_tug` is the ship of Appendix A, and `appb_names` prints the lists of
Appendix B. The folder `code/measured/` has times and counts, which are different on every computer.
Its tables come from `tools/measure.py`, `tools/trace.py`, `tools/upstream.py` and `tools/verdict.py`.
