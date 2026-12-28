# Chapter 19 · Capstone: From Low Orbit to the ISS

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* everything in this volume. *Orbiter:* `Scenarios/Demo/DG ISS
> Approach.scn`. *Programs:* the simulator; `ch19_mission` flies it without a window.

A Delta-glider is in an orbit 200 kilometers high. The International Space Station is somewhere
else, twice as high and sixty degrees ahead. You have all the instruments of this volume, and
nothing in this chapter is new. That is the point of it: it is the first time that everything has to
work together, the program and the pilot.

**In this chapter you will learn:**

- how to turn a goal into a plan with numbers
- how to check each step before the next one
- how to correct a plan that no longer fits
- how to test a simulator with a complete mission
- what the milestone of this volume means

## The plan

![Four conditions, one after the other. Each has its own instrument.](../images/ch19-plan.svg)

The order matters. A plane can be corrected cheaply only at a node, so it comes first. The time
of the meeting is next, because it depends on the size of the orbit. The speed comes third and
the axis last. The numbers on the arrows are targets, not laws of nature.

## The numbers

![The distance to the station during the whole flight, computed. Two rises and a final approach, on a logarithmic scale.](../images/ch19-chase.svg)

On a circle 200 kilometers high the ship needs 88.4 minutes for a revolution and the station
92.4. So the ship gains nearly 16 degrees each time, and waiting costs nothing. After three and a
half revolutions the station is close enough, and the first two burns, 55 meters per second each,
bring the ship to 10 kilometers below it. From there the ship gains only 94 kilometers per
revolution. This is the time to measure, to correct, and to turn the last tenths of a degree.
The second rise costs 3 meters per second and ends a kilometer behind the station. The rest is
Chapter 14.

The whole flight takes seven and a half hours and 120 meters per second. The Delta-glider has
nearly thirty thousand (Appendix B), so there is room for errors. Pilots who want to feel
what astronauts feel can fly it with Atlantis, whose orbital engines have five hundred.

## When the plan fails

It will. The burn was two seconds too long, or the plane was off by a third of a degree. A plan is
not a script but a list of conditions, and after each step the instruments tell how far the
ship is from the next one:

- too high after the first rise: the ship is slower than the station and falls behind. Lower the
  periapsis and wait.
- too far ahead: raise the orbit above that of the station and let it catch up.
- too fast within the last kilometer: stop first, then think. At rest relative to the station
  there are many minutes until the ship drifts noticeably.

## In Orbiter

The scenario `DG ISS Approach` starts 580 meters from the station and is the place to practice the
end. `Mission 1` of the checklists begins on the runway in Florida and has a complete checklist.
Its first half needs air, and is the subject of Volume 3, Chapter 5.

## At work

`ch19_mission` loads the scenario, flies the plan with the autopilots of Chapter 8 and the
functions of Chapters 12 to 14, writes a line for every event, and ends when the ship is docked.
It uses no window, so it runs with every change of the code. If someone breaks the integrator, the
order of the systems, or the sign of an angle, this test does not dock.

Then you fly it yourself. That is milestone M3: a ShuttlePB and a Delta-glider in space, with
head-up display and multifunction displays, a meeting with the ISS, and the way to the Moon open.

## Open questions

- How strict should the automatic flight be? A fixed list of burns shows small changes
  in the physics, a controller hides them. Perhaps both.
- Should the phase of 60 degrees be random in the simulator, so that no two flights are the same?
