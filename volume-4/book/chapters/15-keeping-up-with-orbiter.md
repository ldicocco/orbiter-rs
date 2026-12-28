# Chapter 15 · Keeping Up with Orbiter

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Volume 1, Chapter 4. *Orbiter:* its history on GitHub. *Programs:*
> `tools/upstream.py`, `oracle/`.

The original is alive. While we port it, its developers fix errors, move dialogs to a new library
and add ephemerides. A port that copies once is a photograph. This chapter is about staying in
touch for years, with little work, and about giving something back.

**In this chapter you will learn:**

- how a port remembers where each of its lines came from
- how to turn the news of another project into a list of tasks
- what to do when the original changes a result, and when it is wrong
- how to report an error so that it gets fixed

## A pin

`upstream.toml` names one commit of the original. All statements of the book, all golden files and
all ported code refer to it. Nothing changes under our feet. When we want something new, we move
the pin, on purpose and in one step.

![The loop. A new commit leads to a list, the list to changes, and the new golden files show whether they are right.](../images/ch15-loop.svg)

Every module of the port begins with a comment that names the files it comes from
(`PORTING.md`). A script collects them and asks Git which of these files have changed between the old pin and the
new. The answer is usually short. From more than 200,000 lines, only the part that we have
ported matters.

For each change there are four answers:

| The original has | We |
|---|---|
| fixed an error in ported code | port the fix, and a test that fails without it |
| changed a number or a formula | port it, with new golden files |
| rearranged its code | update the comment |
| changed something we do not have | note it, if it belongs to the plan |

## When the golden files change

The oracle is built from the new commit and writes new files. A difference to the old ones has a
reason, and it has to be found before the files are committed. "The results are new" is not a
reason. The size of the difference is a hint: a rounding in the last digits comes from
rearranged code, a relative change of $10^{-4}$ from a new constant.

## When the original is wrong

A port reads every line, so it finds errors. Some that we have met: both ramjet flames of the
Delta-glider come from the same engine (Chapter 1), and the program ends when a date is outside
the kernels (Chapter 12).

The rule is in three steps. First we port what is there, because only then can we compare. Then we
report it, with the file, the line, and how to see it. Last we decide whether to correct it, and
write down the difference. An unmarked improvement is the worst kind of error: nobody finds it
again.

## Giving back

A good report is short and can be checked: what happens, what should happen, the smallest
scenario that shows it, the commit. A correction is better, if it is small and in the style of
the project. Our golden files are useful for the original as well. They are tests, and it has
few.

## License

The original is under the MIT license, and so may be used if its notice stays. The project as a
whole also contains parts with other terms. We port from files with the MIT license, name the
authors, and leave the others alone. `PORTING.md` has the list.

## At work

`python3 tools/upstream.py status` lists what has changed since the pin in the files that we have
ported, `fetch` gets the pinned commit, and `check` finds modules that do not say where they come
from.

## Open questions

- How often? Every month is a habit, every year a project.
- After version 1.0, may the port go its own way where it is better? Then the pin becomes a
  source of ideas, and no longer the measure.
