# Chapter 10 · Vessels as Plugins

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 1 to 5; Volume 1, Chapter 16. *Orbiter:*
> `Orbitersdk/include/ModuleAPI.h`, `VesselAPI.h`, `Src/Orbiter/Vessel.cpp`. *Programs:*
> `ch10_station`, `ch10_ship`.

For more than twenty years people have written ships for Orbiter: Apollo, Soyuz, whole fictional
fleets. Each is a library for Windows. We cannot load these files, and no trick will change that.
But we can make it easy to write the next ones.

**In this chapter you will learn:**

- how far one gets without any code
- what a plugin may touch, and when
- why Rust has no plugins of the kind that C++ has, and what there is instead
- how to live in a turning wheel

## Ships without code

Many ships only need numbers and a mesh. The original has a configuration file for them, and
one of its best examples is a space station that is nothing but a file: a wheel with a radius of
250 meters that turns about twice a minute. Its line `ZrotFreq = 0.0315` gives

$$
a = \omega^2 r = (2\pi \cdot 0.0315)^2 \cdot 250 \approx 9.8\ \mathrm{m/s^2},
$$

the gravity of the Earth. The crew stands on the inner side of the rim, and it is not quite like
at home.

![A ball falls in the turning station from a height of 100 meters. From outside it flies straight on while the floor turns away. The crew sees it bend to the side and land 100 meters beside the place below the hand.](../images/ch10-wheel.svg)

What bends the path is the *Coriolis acceleration* $-2\thinspace \mathbf{w}\times\mathbf{v}$, where
$\mathbf{w}$ is the angular velocity of the station. For the same gravity, a larger wheel turns
more slowly, and the effect is smaller. This is why such stations are large.

Our own ship files say more: engines, tanks, doors, lamps, panels. The more of a ship is data, the
fewer ships need a plugin.

## What code can do

A plugin in Bevy is a function that adds components, systems and resources to the program. The
Delta-glider of Chapter 1 *is* one. There is no second kind of API for guests. What the
callbacks of the original are to a C++ author, places in our schedule are here. Appendix A
translates all of them.

## Four ways to add code

| | Native, compiled in | Dynamic library | WebAssembly component | Lua |
|---|---|---|---|---|
| speed | full | full | somewhat slower (check) | slow, enough for logic |
| users need | a Rust compiler, or a build made by somebody | the file | the file | the file |
| the same file on all systems | no | no | yes | yes |
| an error in it | a panic, caught by the compiler more often than not | can crash the program | stops the plugin | stops the script |
| can read your files | yes | yes | only if allowed | only if allowed |
| access to the ECS | everything | everything, in theory | what the interface offers | what the interface offers |

**A dynamic library** would be closest to the original. But Rust promises no stable binary
interface: a plugin must be built with the same compiler, the same versions of all libraries and
the same options as the program, or a `Transform` in one is not a `Transform` in the other. Bevy
had a loader for such plugins and removed it (check the version). An interface made of plain C
types would work, and would be a second API to maintain.

**WebAssembly** is the most interesting candidate. A component is one file for all systems, it
can be written in several languages, and it runs in a cage. The price is an interface of its
own, through which all data is copied, and a runtime inside the program that translates code
while it runs. macOS wants a special permission for that (Chapter 14).

**Lua** is there anyway (Chapter 11).

## What we recommend

![How to choose. Most wishes end at a file or a script.](../images/ch10-options.svg)

Data first, then Lua, then Rust plugins that are compiled in. A Rust author gets a template: a
small crate that depends on the simulator and adds one plugin, so that `cargo run` starts it with
the new ship.

We decide about WebAssembly after a trial, which has to show three things:

1. **Enough interface.** Can the Shuttle-A be written with it, including its panel?
2. **Enough speed.** Ten such ships with one call per step each must cost less than a
   millisecond per frame.
3. **Little enough work.** The interface must follow the components without being written by
   hand twice.

If it fails one of them, Lua gets what is missing.

## In Orbiter

A module exports `InitModule` and `ExitModule`, a ship `ovcInit` and `ovcExit`. The simulator
calls virtual functions such as `clbkPreStep`. The classes `VESSEL`, `VESSEL2`, `VESSEL3` and
`VESSEL4` show the cost of a stable interface: each new idea needed a new class, because the
old ones could not change.

We have the opposite problem. Our API changes with every version of Bevy. A plugin says for
which version it was written, and no more is promised before 1.0.

## At work

`ch10_station` flies the wheel, from a file. `ch10_ship` is the template: a ship with an engine,
a door and an instrument in some hundred lines.

## Open questions

- May a plugin change the physics, for example add a force that the core does not know? It may
  in the original, with `AddForce`. The golden tests then only hold without plugins.
