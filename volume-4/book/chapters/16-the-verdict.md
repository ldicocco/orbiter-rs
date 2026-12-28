# Chapter 16 · The Verdict

> [!NOTE]
> **Sketch.** This chapter is planned, not written, and it cannot be written before the others.
> *Builds on:* everything. *Orbiter:* everything. *Programs:* none.

At the beginning of Volume 1 we had a ball that fell around the world, on one page. Now there is
a simulator. The last chapter looks back and answers, with numbers where there are some, the
questions that somebody would ask who thinks about doing the same.

**In this chapter you will learn:**

- how much of the original is in the port, and how much is not
- how exact it is, and where it is not
- what the entity component system was good for
- what we would do differently

## What was there

![The source code of the original at the commit that this book follows, in lines. The library of NASA and the graphics client are not counted.](../images/ch16-lines.svg)

That is about 217,000 lines. A port does not need all of them. The headers describe interfaces
that we do not have, the dialogs belong to Windows, and thousands of lines move switches on
panels. The chapter will show for each bar what was ported, what was replaced, and what was left
out, with the same count for our own code.

## Four questions

**Is it right?** A table of all golden tests with their greatest deviations. Next to it the
comparison that matters more: the same flights in both programs, from the start in Florida to the
Moon, and the distance between the two ships at the end.

**Is it fast?** The same scenarios with the same profiler (Chapter 13), and the number of ships at
which each program drops below 60 frames.

**Can people use it?** Which ships, scenarios, flights and scripts of the original work
unchanged? For everything that does not, a reason.

**Can people extend it?** The time that a person needs for a first ship of their own, with the
template of Chapter 10. We have to watch somebody do it.

## Classes and components

The original has classes with virtual functions, because in 2000 that was how one wrote such a
program. Our bet was that data without behavior, and functions over all entities that have it,
would fit a simulator better. Some places where the bet can be lost:

- A ship is *one* thing in the head of its author. Is it still one thing in twenty components?
- The order of systems is a graph. In C++ it was the order of the lines.
- Panels are full of small states that belong to nobody else. Do they need an ECS at all?

## What Rust did

The compiler has refused many programs. How many of its refusals were real errors? We will keep
notes while we write. The errors that it cannot find are the usual ones of this field: a minus
sign, a frame, a factor of 1000, a date in the wrong time scale. Against those only tests helped.

## What the book did

Writing a chapter before the code is finished changes the code: what is hard to explain is often
wrong. The sketches were a promise of what would come. It will be interesting to see how
many of them survived, and we will not correct the old ones silently, but tell.

## Where to go

The list of what is missing will be long, and that is good news, because each item is a project
of the right size for somebody: a planet's rings with real particles, a crew that walks,
spacecraft that several people fly together, an eclipse with the right colors.

And there is the other direction. Whoever has read this far can look up tonight, find the station
passing over, and say how high it is, how fast, when it comes back, and what it would take to
get there.
