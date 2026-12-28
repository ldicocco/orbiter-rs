# Chapter 11 · Scripting with Lua

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 7 and 10; Volume 2, Chapter 8. *Orbiter:*
> `Src/Module/LuaScript/`, `Src/Vessel/ScriptVessel/`. *Programs:* `ch11_autopilot`.

An autopilot in twenty lines, typed while you fly:

```lua
v = vessel.get_focusinterface()
while v:get_altitude() < 100 do
    v:set_thrustergrouplevel(THGROUP.HOVER, 0.6)
    proc.skip()
end
v:set_thrustergrouplevel(THGROUP.HOVER, 0.5)
```

No compiler, no restart, and if there is an error, a message appears and the ship flies on. In the original a
script can be an autopilot, an instrument, a lesson, or a whole ship. This chapter gives the port the same language with the same names, so that a script from the
original has a chance to run.

**In this chapter you will learn:**

- how a language lives inside a program
- how a script can wait without stopping the world
- how to offer hundreds of functions without writing hundreds of functions
- what a script must not be able to do

## Waiting

A script says "wait until the altitude is 100 meters". For the author it is one line in a
sequence. For the program it means to stop in the middle of a function, compute some thousand
frames, and come back to the same place.

![Three frames with one script. The original gives each script a thread and passes the control back and forth. A coroutine does the same without a second thread.](../images/ch11-threads.svg)

The original gives every script a thread of the operating system. But the thread never runs at
the same time as the simulation: two locks pass the control to the script and back once per
frame. If a script does not come back in time when the program ends, the thread is killed.

Lua has something better: *coroutines*. A coroutine is a function that can pause, with
`coroutine.yield()`, and be resumed later. `proc.skip()` becomes such a pause, and all other
waiting functions follow:

```lua
function proc.wait_simtime(t)
    while oapi.get_simtime() < t do proc.skip() end
end
```

The original's function looks nearly the same; only what is inside `proc.skip()` changes. So
scripts run at one defined place in the schedule, one after another, always in the same order.
A recorded flight with scripts can be repeated.

A script with an endless loop and no `proc.skip()` would stop the program. Lua can call a *hook*
after a number of instructions. We use it to stop such a script with a message.

## A table of names

The interface of the original has more than 600 functions: 276 methods of a ship alone. Appendix B
lists them all. Most of them read or write one number:

```lua
v:get_mass()        --> the component Mass
v:set_rcsmode(1)    --> a command
```

Reading takes a component. *Writing* goes through the commands of Chapter 7, and never directly
into the world, because a script runs at a time when other systems rely on what they have read.
The table in Appendix B is made from the same source as the code, so that it cannot lie about what
is supported.

## An autopilot

As its example, the chapter ports a hover autopilot. The altitude should become $h_0$. The first
idea, thrust in proportion to what is missing, makes the ship swing up and down forever. It needs
the vertical speed too:

$$
a = g + k_p\thinspace (h_0 - h) - k_d\thinspace \dot h .
$$

With $k_d = 2\sqrt{k_p}$ the ship comes to rest as quickly as it can without overshooting. This is
the *critical damping* of Volume 2, Chapter 8.

At high time warp a script is still called once per frame, and a frame may last a minute. The
control loop then gets unstable: with a step $\Delta t$ it needs roughly $k_d\thinspace \Delta t < 2$. The
chapter shows how it fails, and why autopilots should limit the warp.

## Which Lua?

The original uses Lua 5.1, which is from 2006. `mlua`, the library for Rust, offers several
versions. *LuaJIT* speaks 5.1, with a compiler that makes scripts fast. Lua 5.4 is
current and has integers, but it has dropped some features of 5.1 that the original's scripts
use, such as the hidden table `arg` for a variable number of arguments. (LuaJIT may lack this one
too; check.) The trial runs the scripts that
come with the original, unchanged, with both. If the speed of plain Lua suffices, we avoid
generating code at run time, which macOS restricts (Chapter 14).

## In a cage

A script comes from the internet and runs on your computer. The full standard library of Lua can
delete files. The original opens all of it (`luaL_openlibs`) and adds a library for folders. Ours
leaves out `os.execute`, `io.popen` and free access to files, so some scripts will miss
something.

## In Orbiter

`Interpreter.cpp` has the interface of the simulator, `lua_vessel_mtd.cpp` that of a ship, and
`oapi_init.lua` a part of the interface written in Lua itself. The Delta-glider brings its
autopilots as a script, `aap.lua`. `ScriptVessel` is a ship whose callbacks are Lua functions.

There is a gift in the folder `Script/Tests`: two scripts that call the functions of the
interface and compare the results. If they pass in our program, the port of the interface is
right. They have to run unchanged, with the scenario that they expect.

## At work

`ch11_autopilot` runs the hover script against the simulation without a window and prints the
altitude.

## Open questions

- Can a script define a panel? If the format of Chapter 2 is good, the script only writes the
  behavior.
