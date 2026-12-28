# Chapter 19 · Loading a Scenario

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 10 and 16. *Orbiter:* `Src/Orbiter/State.cpp`, `Psys.cpp` (`InitState`), `Vessel.cpp` (`ParseScenarioLine`).
> *Programs:* `ch19_scenario`.

A scenario is a snapshot of a world: a date, a list of ships, a camera, the settings of the
instruments. Orbiter writes one when you leave and offers it as "(Current state)" the next
time. Since it is text, people have written thousands of them with an editor. In this chapter
the port reads its first complete Orbiter file, and writes one that the original can read.

**In this chapter you will learn:**

- the blocks of a scenario file
- the three ways to say where a ship is
- why reading and spawning are two steps
- how to write numbers so that nothing is lost
- what to do with ships whose class we do not know

## The blocks

```text
BEGIN_ENVIRONMENT
  System Sol
  Date MJD 52006.7485132526
END_ENVIRONMENT

BEGIN_SHIPS
ISS:ProjectAlpha_ISS
  STATUS Orbiting Earth
  ELEMENTS 6734914.2 0.00090 74.51300 169.03397 328.28777 438.61137 51985.24000440
  AROT 30.00 0.00 50.00
END
...
END_SHIPS
```

A ship is `Orbiting` with `RPOS` and `RVEL` (a state), or with `ELEMENTS` (an orbit, with angles
in degrees, $L$ and $\varpi$ instead of $M$ and $\omega$), or it is `Landed` with a position on the
ground. Appendix F has the complete list.

## Two steps

![Text becomes a checked structure, and the structure becomes entities. Saving goes the other way.](../images/ch19-loading.svg)

The original reads the file and creates ships at the same time. We parse everything into a
`Scenario` first. A mistake in the file is then found before the world has changed, and tests
can compare scenarios without creating a world.

## Nothing lost

The original writes positions with three decimals, that is, millimeters. A ship that is saved
and loaded is therefore not exactly the same. For its own files the port writes the shortest
text that gives the same `f64` again, which is what Rust's `{}` does.

## Unknown ships

A scenario may name an add-on that exists only as a Windows DLL. The original refuses to start.
We keep the ship as an entity with position and orbit, and show it as a marker.

## At work

`ch19_scenario` loads *Delta-glider/Brighton Beach* and prints what it found: the ISS in orbit,
and a glider on the Moon.

## Open questions

- Blocks of the program (camera, HUD, MFDs) belong to other crates. A registry of block
  readers, or leave them as text until somebody asks?
