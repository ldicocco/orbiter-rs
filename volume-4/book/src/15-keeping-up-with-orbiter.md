# Keeping Up with Orbiter

The original is alive. While we wrote this volume, its developers put the last touches to a new
version, and on December 29, 2026 they released it: *Orbiter 2026*, two years after *Orbiter 2024*.
In between they moved all dialogs to a new library, built in the kernels of NASA, taught the ships
to bump into each other, and repaired errors. One of these errors was twenty years old.

A port that copies once is a photograph. The longer you look at it, the older it gets. This chapter
is about staying in touch for years, with little work. It is also about giving something back,
because whoever reads every line of a program finds things in it.

**In this chapter you will learn:**

- how a port remembers where each of its files came from
- how to turn two years of news into a short list
- what to do when the original changes a result
- why a curve can be at the right place and still move with the wrong speed
- what to do when the original is wrong, and how to report it

## A pin

The file `upstream.toml` begins like this:

```toml
{{#include ../../../upstream.toml:1:7}}
```

This is one commit out of the history of the original, the one with the tag `2026`. All statements
of these books about "the original" are about this commit. So are the golden files, and so is every
line of ported code. As long as the pin does not move, nothing changes under our feet. When we want
something new, we move it, on purpose and in one step.

![The loop. A new commit leads to a list, the list to changes, and the new golden files show whether they are right.](../images/ch15-loop.svg)

Why not simply follow the newest state? Because then two things would change at the same time, the
original and our code. If a test fails tomorrow, you want to know which of them did it.

## Where a file comes from

Each module of the port says in its first lines what it is made of. You have seen many of them. This
is the one of the rigid body:

```rust
{{#include ../../../crates/orbiter-core/src/rigid.rs:1:6}}
```

It looks like a comment for people, and it is one. But a script can read it as well.
`tools/upstream.py check` runs with every push, and it fails if a module has no such lines, or if
they name a file that does not exist. A rule that nobody checks is forgotten after three weeks.

Now the question "What does this commit mean for us?" has an answer that a program can find. It
needs two sets, the files that have changed and the files that we have ported. What counts is what
they have in common:

```python
{{#include ../../../tools/upstream.py:status}}
```

There is one trick in it. The history of the original contains 20 years of textures and programs,
and nobody wants to download them for a list. With `--filter=blob:none` Git fetches the commits and
the names of the files, but not their contents.

## Two years in one page

Our port began in December 2026, so we have never had the older version. But we can ask what would
have awaited us if we had. From *Orbiter 2024* to *Orbiter 2026*:

```sh
python3 tools/upstream.py status 2024 2026
```

```text
{{#include ../../code/measured/ch15_status.txt:1:4}}
   ...
{{#include ../../code/measured/ch15_status.txt:64:69}}
   ...
```

In these two years, 3,733 files have changed, in 176 commits. Only 64 of the commits have to do with
files that we have ported.

![Commits to the original in each month of 2025 and 2026. More than half of them are in the last three months of a year, and a third touches files that we have ported.](../images/ch15-months.svg)

Sixty-four are not few, if somebody comes back after two years and finds them all at once. Whoever
looks once a month finds three on average, and in nine of the 24 months none at all. Before a
release it is more.

At the end the script prints a second list. A file that is new cannot be in any header, so the
comparison does not see it. `CollisionCore.cpp` was such a file in October 2026, with the code for
ships that touch each other. The list names new files next to those that we know.

## Four answers

A list is not work yet. For each line there is one of four answers:

| The original has | We |
|---|---|
| fixed an error in ported code | port the correction, and a test that fails without it |
| changed a number or a formula | port it, with new golden files |
| rearranged its code | update the comments that name the origin |
| changed something that we do not have | note it, if it belongs to the plan |

Here is one of each kind.

**An error.** In May 2026 somebody corrected "phantom vessel drag". A ship without the line `CW` in
its file does not say how much the air brakes it. Until then such a ship was given the numbers that
every ship begins with. Now it has no drag. If we had ported the older version, our Space Station
would sink a little in every orbit, and Volume 3, Chapter 2 would tell a different story. The
correction itself has eight lines.

**A rearrangement.** Two days before the release the class `Body` was rebuilt, in 39 files, 25 of
them ported. Each body has two states, the present one and the next one. Until then all parts of the
program could read and write both. Now the present state can only be read, and there is one moment
in each step at which all next states become present ones. You know this rule. It is the one that we
took for our own simulation in Volume 1, Chapter 16, when `State` and `NextState` became two
components. It is good to see that others arrive at the same place. While they made the change, they
also found a place that had read the wrong one of the two states. This is what such a rule is for.

Volume 1, Chapter 4 has told what this rearrangement did to our golden files: 97 numbers changed, by
at most $4\cdot 10^{-14}$. For the port that meant to look, and to do nothing.

**Something that we do not have.** The largest change of the two years was the one of the dialogs,
from Windows to the library *Dear ImGui*. It removed 13,402 lines and added 7,003. We have dialogs
of our own (Chapter 7), and nothing to port. But it is worth reading, because people will get used
to the new windows, and ours should not be a surprise for them.

**A formula.** This one deserves its own section.

## The curve that said the wrong speed

The positions of the Moon and of Jupiter's moons come from long sums of waves. They are expensive,
so the original computes them only now and then, for the Moon every 71 seconds, and lays a curve
through the samples (Volume 1, Chapter 11). Up to June 2026 this was not the cubic curve of today.
It was this one, here in Rust:

```rust
{{#include ../../code/examples/ch15_slide.rs:old}}
```

The position goes in a straight line from one sample to the next. A straight line between two points
of a circle cuts the corner, so the function moves the result outward, to the distance that it
should have. The velocity goes in a straight line, too. The last comment is that of the original,
word for word.

Is this good enough? The author has answered it with a comment next to the 71 seconds: the error of
the interpolation is about 0.1 m. We have checked it. It is 0.11 m. So the position is fine.

But a curve makes two statements. It says where the Moon is, and it says how fast it moves. Nobody
had asked whether they fit together. Take only the distance from the planet. The position lets it
grow evenly between two samples, so the real speed away from the planet is *constant* there, and at
the next sample it jumps. The velocity that the function returns grows evenly from one sample to the
next:

![The speed of a moon like Europa away from its planet, near the lowest point of its orbit, with a sample every 100 seconds. What the old curve said is a straight line. What it did are steps.](../images/ch15-speed.svg)

At the middle of an interval both agree. At its ends they differ by half of what the speed changes
during the interval $\Delta t$:

$$
\Delta v = \tfrac{1}{2}\,\ddot r\,\Delta t .
$$

On an ellipse with little eccentricity, the change of the speed $\ddot r$ is at most
$e\,\omega^2 a$. For a circle it would be zero. There a smaller error remains, because the point on
the straight line does not run evenly around the planet. Exercise 2 finds it. If the moon covers the
angle $\theta$ between two samples, this error is

$$
\Delta v = \tfrac{5}{24}\,\theta^2 v .
$$

The program `ch15_slide` measures the difference between what the curve does and what it says, and
prints both estimates beside it:

```rust
{{#include ../../code/examples/ch15_slide.rs:slide}}
```

```text
{{#include ../../code/output/ch15_slide.txt}}
```

For the Moon, Europa and Callisto it is the distance, for Io and Ganymede it is the arc. The larger
one of the two estimates explains nearly all of it. The new curve has no such error, because its
velocity is the derivative of its position. There is nothing that could disagree.

Eight centimeters per second are not much for a moon that flies at 14 kilometers per second. For a
pilot who hovers above Europa they are a lot. The instruments say that the ship stands still, and
the ground slides away under it and comes back. The correction calls it the *sliding bug*, and
twenty years old.

What would we have done with this commit? The second line of the table: port the new formula, and
write new golden files, in which the positions move by up to three meters. And a test that fails
without it. Our port had the new formula from the beginning, so we never needed one. For this
chapter we put the old curve into our program for a moment. Seven tests failed, but not one of them
said why. Six only stumbled over a body in the center, which has no distance that one could correct.
The seventh compared the planets with their golden numbers, found $2.5\cdot 10^{-10}$, and was not
happy with it. So we wrote the missing one. It asks for the one thing that was wrong:

```rust
{{#include ../../../crates/orbiter-core/src/ephemeris.rs:test_slope}}
```

This is a good question for every function that returns a position *and* a velocity.

## When the golden files change

After each move of the pin, the oracle is built again from the new sources, and
`make -C oracle check` compares its numbers with ours. The last time was easy. We had pinned the
last state before the release, and nine commits later came the release itself. None of them touched
a file that we have ported, and all golden numbers stayed the same.

If a number does change, there is a reason, and it has to be found before the new file is committed.
"The results are new" is not a reason. The size is a hint:

- A relative change of $10^{-16}$ to $10^{-13}$ comes from rearranged code. Sums are added in
  another order.
- A change of $10^{-4}$ in all numbers of one kind comes from a new constant.
- A change that grows with time comes from a new method.
- A change in one number out of a hundred comes from a branch: an `if` that now goes the other way.

This does not only happen with the code of others. When we made the simulation faster (Chapter 13),
the outputs of eight examples changed. Most of them were easy: a few last digits, or two moons of
Saturn whose velocity had never quite fitted. But in the ascent of the Space Shuttle the main
engines were now turned by 0.3 degrees less than before. What have faster planets to do with the
engines of a shuttle? It would have been easy to accept the new number, because the orbit was the
same.

We looked at single steps instead, and saw the engines tremble (Chapter 5). Now 16.4 degrees, a
fiftieth of a second later 16.7, and back. The log shows one of the two values, and which one is
chance. Nothing was wrong with the planets. But we had not known that the engines tremble.

## When the original is wrong

A port reads every line, so it finds errors, too. Our list has more than forty. Most of them are
small, a sign on an instrument or a lamp that lights the wrong flame. A few examples from these
books:

| What | Where it is told |
|---|---|
| The forecast of a flight to the Moon uses the new position one line too early, and ends 2,000 km beside the right place. | Volume 2, Chapter 17 |
| The method of Encke has three errors. It was switched off because it "doesn't seem very stable". | Volume 1, Chapter 18 |
| On the Earth and the Moon, every hillside is twice as steep for a landing gear as it is. | Volume 3, Chapter 8 |
| When a ship docks, the pair loses some of its momentum. | Volume 2, Chapter 15 |
| Both flames of the ramjets belong to the left engine. | Chapter 1 |
| Outside of the dates of its kernels, the program ends. | Chapter 12 |

There are rules for what happens next.

1. **Port what is there.** Only then can we compare, and only a comparison shows that we have
   understood the error and not only our dislike of the code.
2. **Write it down**, with the file, the line, and a way to see it.
3. **Decide.** Some errors stay, because people know the program with them. Others are corrected.
   Then the code says so in a comment that begins with `DIVERGES:`, the chapter has a note *Different
   from the original*, and the manual has a line in its appendix *Coming from Orbiter* for those who
   only fly.

An unmarked improvement is the worst kind of error. In five years somebody compares the two
programs, finds a difference, and nobody knows whether it was on purpose.

## Giving back

Here is the first example of the table as a report. It has the form in which one can work with it:

```text
Transfer MFD: the numerical trajectory is only accurate to first order

Version:  2026 (df8e7281)
File:     Src/Orbiter/MfdTransfer.cpp, CalcStep, lines 394 and 395

What happens:   step_gpos receives the new position in line 394. Line 395 uses
                it for the fourth stage of the Runge-Kutta step, which needs the
                old one. That stage looks one step too far ahead.
What should
happen:         All four stages begin at the old position.
How to see it:  Let CalcStep follow an ellipse around one body for one revolution,
                and compare with the exact ellipse. Then use steps of a tenth.
                The error becomes 10 times smaller. For a method of the fourth
                order it should be 10,000 times.
How much:       On a path to the Moon, more than 2,000 km at the end.
Correction:     Compute the fourth stage before line 394 and store it. To exchange
                the two lines does not help: line 394 needs the old velocity.
```

What makes a good report? It says *where*, so that nobody has to search. It has a way to see the
error that takes minutes. It says how large the error is, because somebody has to decide whether
this is work for today. And it separates what you have seen from what you believe. The last line is
an opinion, the others are facts.

In the history of the original there is a model for this. In September 2026 a commit explained why
ships near Mars were sometimes flung into space. The files of eight moons named modules that exist
only as programs with 32 bits, and a program with 64 bits cannot load them. Without a module, Phobos
and Deimos began in the center of Mars, on top of each other, and flung each other away. And because
the original knows where the common center of Mars and its moons is, and computes the planet from
it, the planet jumped, and the ground with it. The description has a symptom, a way to repeat it,
the cause, the correction, the checks, and what is still to do.

Before you send something, read the rules of the house. In the original they are in
`CONTRIBUTING.md`. Look first whether somebody has reported the same. Keep a change small, and in
the style of the file. Do not break the programs of others that use the interface. Be ready to talk
about it. The project also accepts no code and no descriptions that were written by a generative
tool. The people behind it are few, and they do this in their free time. So write the report
yourself, in your own words.

Our golden files could be useful there, too. The original has only a few tests, 23 cases when we
counted, and 15 of them are about collisions.

When we wrote this, none of our reports had been sent.

## The license

All this is possible because Orbiter is free. Martin Schweiger published the source code in 2021
under the MIT license. It allows nearly everything, as long as the notice with the names stays. You
find it in `LICENSE-ORBITER`.

But a license belongs to a file, and not to a folder on a server. The repository of the original
also contains parts by others, and they have other terms. The graphics client for Direct3D is under
the GPL and LGPL. We have not read it for our renderer, let alone ported it. A few files say "All
rights reserved" in their first lines. One would have to ask first, and so we left them alone, too.
`PORTING.md` has the list. If you port something, read the first ten lines of each file before you
read the rest.

## At work

This is the whole routine:

```sh
python3 tools/upstream.py status        # what is new since the pin
#   ... read the differences, change the port, set the new commit in upstream.toml ...
python3 tools/upstream.py fetch         # get the new commit
python3 tools/upstream.py data          # and its data
make -C oracle check                    # which golden numbers have changed?
python3 tools/upstream.py check         # does each module still name files that exist?
```

How often? Once a month to look, because it costs a minute. To move the pin takes longer. Do it when
a correction is worth it, or before a version of your own. Version 1.0 of the port follows *Orbiter
2026*.

## What it leaves out

The script knows *which* files have changed, but not *what*. A commit that corrects the years in the
copyright notices is in the list as well, with eleven files. Somebody has to read the differences,
and this will stay so.

The oracle does not cover everything. It knows about the physics, the instruments and the
autopilots, but nothing about colors, sounds and windows. There you can only read and look.

And one question is open. When a port is finished, should it still follow? We think that the two
halves have different answers. Physics, file formats and keys belong to the original, because people
move between both programs with their scenarios and their habits. There the pin stays the measure.
The structure of the program, its windows and its pictures are ours. There the original is a source
of good ideas, and that is a fine thing to be.

## Summary

- A pin names one commit. It moves on purpose, and never by itself.
- Every module names the files that it comes from, and a script checks that. This makes the question
  "What does the news mean for us?" a comparison of two sets.
- Every change gets one of four answers: port the correction with a test, port the formula with new
  golden files, update the comments, or note it for later.
- A curve that returns a position and a velocity makes two statements. A test should ask whether
  they fit together.
- A changed number needs a reason. Its size is a hint.
- Errors of the original are ported first, then reported, then perhaps corrected, and always marked.

## Exercises

1. The old curve again. How large is the wrong speed for our Moon, if it is close to its lowest
   point? Use $e = 0.055$, $a = 384{,}400$ km, a period of 27.3 days and samples every 71 seconds.
   Compare with the table. *Hint:* at the lowest point, $\ddot r = e\,\omega^2 a$.
2. Where does $\tfrac{5}{24}\theta^2 v$ come from? Take a circle, and look at the middle between two
   samples. How long is the velocity that the function returns? How fast does the corrected point
   run along the circle? *Hint:* draw the chord and its angle $\theta$. The point on the chord moves
   with $\frac{2r}{\Delta t}\sin\frac{\theta}{2}$, at the distance $r\cos\frac{\theta}{2}$. Then use
   $\cos x \approx 1 - x^2/2$ and $\tan x \approx x + x^3/3$.
3. How many commits changed `Src/Orbiter/Vessel.cpp` between 2024 and 2026? Choose two of them, read
   them, and give each one of the four answers. *Hint:*
   `git -C upstream log --oneline 2024..2026 -- FILE` and `git -C upstream show COMMIT -- FILE`.
4. The original could correct its mistakes in the forecast to the Moon tomorrow. Which of our files
   would the script name? What would the oracle say, and which of our notes and comments would have
   to go? *Hint:* `grep -rn "MfdTransfer.cpp" crates oracle`, and Volume 2, Chapter 17.
5. Write a report for another error from these books, in the form of this chapter. Give it to
   somebody who does not know the program. Can they say what is wrong, and how to see it? *Hint:*
   the second error in Volume 2, Chapter 17 is a good one: a path that begins at the wrong time.
