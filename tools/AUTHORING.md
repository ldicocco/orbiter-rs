# Authoring guide

The conventions of the five books of this repository: the four volumes of *Falling Around the
World* and the *Orbiter-rs User Manual*. Each book's `book/OUTLINE.md` defines the scope of its
chapters. `PORTING.md` has the rules for the code.

## 1. The readers

**The four volumes** are for people who want to understand a space flight simulator well
enough to build one.

- They know mathematics and physics from the **end of high school**: vectors, sine and cosine,
  Newton's laws, what a derivative is. Integrals, matrices, quaternions and differential
  equations are explained where they first appear; Volume 1, Appendix D refreshes the rest.
- They use **Rust** but are not experts, and they have seen a program made with **Bevy**. The
  book explains Bevy where the simulator needs something unusual from it (own schedules,
  precision, rendering without the default frame), and points to Bevy's own examples for the
  basics.
- They need not know Orbiter.

**The manual** is for people who want to fly. They know neither Rust nor this repository, and
perhaps they have never flown a simulator. It never sends them to source code. It explains
why a maneuver works in a sentence or two and points to the volumes for the reasons.

Voice, in both: clear, friendly, precise, second person ("you"; "we" for what we do
together), American spelling. No hype, no filler, no emojis, no HTML.

## 2. Accuracy

1. Rust code that claims to work is **included from a file that compiles** (`{{#include}}`).
   Anything else uses the fence `rust,ignore`, and the text says that it is not compiled.
2. Every output shown comes from a **snapshot** in `code/output/`, written by
   `tools/run_examples.py --bless` from a real run on macOS. Do not print rounding errors of a
   sine: they differ on Linux. If they are the subject, name their lines with
   `// harness: run last-digits=3,6-7`. Pictures of the program are screenshots
   made with `tools/screenshot.py`; drawings are never presented as screenshots.
   An example marked `data` gets the original's files without the maps of an installation,
   which most readers do not have: a mountain under a ship changes its numbers. Only one
   marked `tiles` sees them.
3. Say what the original does only after reading its source or its documentation, at the
   commit pinned in `upstream.toml`. Name the file. Where a sketch is not sure, it says
   "(check)".
4. Numbers have units, and a source if they are not computed: the original's file, a
   standard, a book. Cite only works you are sure of; no invented page numbers or links.
5. **Status.** The manual describes the program as it is. A chapter begins with a callout
   if a pilot has to know something first: what is simpler than in the original, or where
   the numbers and the pictures come from. Never describe a feature that does not exist.
   What is missing is in Appendix F of the manual.
6. The original's user manual (MIT license) is a source of facts, not of sentences: write
   your own.

## 3. Where things go

```text
crates/*/src/                        the simulator; anchors mark what the books show
volume-N/book/src/NN-slug.md         chapter sources (file names from SUMMARY.md)
volume-N/book/src/part-N.md          one or two paragraphs that open a part
volume-N/book/diagrams/chNN-*.dot    Graphviz sources of concept diagrams
volume-N/book/images/chNN-*.svg      rendered diagrams, and figures drawn by figures/
volume-N/book/images/screens/*.png   screenshots
volume-N/code/examples/chNN_*.rs     examples that print (snapshots in code/output/)
manual/book/...                      the same layout, without code
figures/src/                         the program that draws the figures, a module per book
```

`book/chapters/`, the PDFs, the SVG images and the contents in the READMEs are generated and
kept in git, so that they can be read on GitHub.

Later chapters extend the code; they do not rewrite what an earlier chapter shows. If code
that a chapter includes must change, reread that chapter.

## 4. A chapter

GitHub-flavored Markdown, one H1 without a chapter number (the build adds it), H2–H4 below.

```markdown
# Kepler's Clock

Opening: one to three paragraphs that raise a question.

**In this chapter you will learn:**

- 4 to 6 bullets

## <The physics>        the picture, then the derivation, then the result
## In Orbiter           how the original does it: files, classes, tricks, compromises
## In Rust              the design, the code (included), what is different and why
## At work              a program and its output
## How we know          the checks: golden vectors, exact solutions, real data
## What it leaves out   the limits of the model
## Summary              bullets
## Exercises            4 to 6, numbered, each with a "*Hint:* ..." line; some with pen and
                        paper, some in Rust
```

Not every chapter needs every section, but the order stays. 2,500 to 5,000 words.

### A sketch

A chapter that is planned but not written is a sketch, and the build and the README say so
because of its callout:

```markdown
# Kepler's Clock

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 5. *Orbiter:* `Src/Orbiter/Element.cpp`. *Programs:* `ch06_kepler`.

One to three paragraphs in the voice of the finished chapter.

**In this chapter you will learn:**

- ...

## <The sections, with the central ideas and formulas in place>

## At work

## Open questions
```

400 to 900 words. Formulas in a sketch are right or marked "(check)". No code that pretends
to compile. Figures are welcome: they often settle what the chapter is about.

### An appendix

Appendices are written early and completely, because every chapter leans on them. Tables of
numbers come from programs (`volume-N/code/examples/appb_*.rs`), not from memory.

### A chapter of the manual

```markdown
# Time and Time Warp

> [!NOTE]
> **Different from the original.** The wheel does ...

What this is for, in a paragraph. Then what you see, what you do, what happens.
Steps are numbered lists. Keys are in backticks: `Ctrl`+`T`, `Numpad 8`.
```

Drawings show the instruments with the texts and colors of the original. The rule for
completeness: someone who reads the chapter about an instrument can explain every number on
its screen.

## 5. Markdown that works in both places

The text must read well on GitHub and in the PDF. `tools/build_book.py check` finds most
mistakes.

- **Figures:** an image alone in its paragraph, with a path like
  `../images/ch06-areas.svg`. The alt text is the caption: a full sentence that says what to
  see, without Markdown and without TeX.
- **Callouts**, sparingly: `> [!NOTE]`, `> [!TIP]`, `> [!IMPORTANT]`, `> [!WARNING]`.
- **References:** "Chapter 5", "Appendix C" in the same book; "Volume 2, Chapter 5" and
  "User Manual, Chapter 5" for the others. The build checks that they exist.
- **Includes:** `{{#include ../../code/examples/ch01_orbit.rs:step}}`,
  `{{#include ../../../crates/orbiter-core/src/time.rs:clock}}`. The anchors are lines
  `// ANCHOR: name` and `// ANCHOR_END: name`.
- **Line breaks:** a wrapped line must not begin like a list item (a number and a period, `-`,
  `+`).

### Mathematics

TeX between dollars; display math has `$$` on lines of its own. No `aligned`, `align`,
`\boldsymbol` or `\bm`: write one display block per line of a calculation. No formula right
after a quotation mark or inside `*emphasis*`. No line of display math that begins with
`+ `, `- ` or a number and a period. In tables, write `\lvert` instead of `|`.

| Quantity | Written | In code |
|---|---|---|
| position, velocity, acceleration | $\mathbf{r}$, $\mathbf{v}$, $\mathbf{a}$ | `position`, `velocity`, `acceleration` |
| length of a vector | $r = \lvert\mathbf{r}\rvert$ | `.length()` |
| gravitational constant, parameter | $G$, $\mu = GM$ | `GRAVITATIONAL_CONSTANT`, `mu` |
| specific angular momentum, specific energy | $\mathbf{h}$, $\varepsilon$ | |
| semi-major axis, eccentricity, inclination | $a$, $e$, $i$ | |
| longitude of the ascending node, argument of periapsis | $\Omega$, $\omega$ | |
| true, eccentric, mean anomaly; mean motion | $\nu$, $E$, $M$, $n$ | |
| longitude of periapsis, mean longitude | $\varpi = \Omega + \omega$, $L = \varpi + M$ | |
| periapsis and apoapsis distance, semi-latus rectum | $r_p$, $r_a$, $p$ | |
| flight-path angle | $\gamma$ | |
| attitude quaternion, rotation matrix | $q$, $R$ | |
| angular velocity (`\boldsymbol` is not available), inertia per mass | $\mathbf{w}$, $\mathbf{J}$ | |
| thrust, exhaust speed, specific impulse, propellant flow | $F$, $v_e$, $I_{sp}$, $\dot m$ | |
| air density, pressure, temperature, dynamic pressure | $\varrho$, $p$, $T$, $q_\infty$ | |
| lift, drag, moment coefficients; angle of attack | $c_L$, $c_D$, $c_M$; $\alpha$ | |
| time step, time warp | $\Delta t$, $W$ | `step`, `warp` |

Meters, seconds, kilograms, radians and Modified Julian Dates everywhere, unless an
instrument shows something else. In running text use kilometers and degrees, but say so.

**Conventions that must not vary:** the simulation's frames are the original's, left-handed
with $y$ up (Volume 1, Appendix C). Textbook derivations are right-handed, and say so when it
matters. "Ship" in the prose, "vessel" for the original's concept and in code.

## 6. Figures

Use many: a picture first, then the formula.

- `figures/` draws them as deterministic SVG. Compute what is drawn (orbits, curves, fields)
  with the simulator's own functions as soon as they exist; never sketch a curve by eye.
- One module per book. A figure is a function that returns a `Canvas` and has an entry in the
  module's `FIGURES` table; its name begins with `chNN-` or `appx-`.
- The canvas has a palette by meaning: `Orbit` for what the figure is about, `Motion` for
  velocities, forces and burns, `Frame` for frames and the second thing to compare, `Other`
  for a third, `Neutral` for text and `Faint` for grids. Instruments are drawn on `Glass` in
  `Phosphor`, `Amber` and `Cyan`.
- Labels use Unicode's italic and bold letters (𝑎, 𝐯) and `_{..}`, `^{..}`. Headings in
  sans-serif letters use plain text: Helvetica has no mathematical letters.
- About 440 points is the width of the PDF's text; wider figures are shrunk.
- Look at every new figure at its real size: labels must neither touch curves nor leave the
  canvas.
- Concept diagrams (who calls whom, what depends on what) are Graphviz files with
  `rankdir=LR` or `TB`, `fontname="Helvetica"`, and rounded boxes filled in `#e8f0f8`.

## 7. Before you are done

```sh
python3 tools/build_book.py figures            # draw
python3 tools/build_book.py check              # links, references, TeX, unused figures
python3 tools/run_examples.py                  # examples and their snapshots
python3 tools/build_book.py all --volume 1     # Markdown, PDF and READMEs
```

Then open the PDF and look at the pages you changed.
