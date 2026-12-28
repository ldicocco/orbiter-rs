# Chapter 4 · Golden Vectors

> [!NOTE]
> **Sketch.** This chapter is planned, not written; the tools it describes exist.
> *Builds on:* Chapters 2 and 3. *Orbiter:* all files that the oracle compiles.
> *Programs:* `oracle/`, `cargo test -p orbiter-core`.

A port can be wrong in ways that nobody notices. The ship flies, the planets shine, and the
Moon is 400 kilometers from where it should be. Textbook formulas do not help, because Orbiter
made choices: constants from 1986, a tolerance here, a missing term there. The only judge is
the original itself. So we ask it.

**In this chapter you will learn:**

- how to run single functions of a large C++ program without the program
- what makes a good test vector, and why 17 digits are needed
- how much two correct programs may differ, and where the differences come from
- how one file format connects C++, Rust and the book
- what happened when upstream changed

## The oracle

![The oracle compiles the original's own files and writes inputs and results. The tests of the port read them.](../images/ch04-oracle.svg)

`oracle/` contains three small C++ programs. They compile `Vecmat.cpp`, `Element.cpp`,
`BodyIntegrator.cpp` and a dozen other files of the pinned commit, unchanged. The headers that
would pull in Windows and the rest of Orbiter are replaced by *shims*, a few lines that
declare only what these files need. The results go to `golden/*.json`, which is part of the
repository: `cargo test` needs neither a C++ compiler nor Orbiter.

## How close is close enough?

Rounding makes $a + (b + c)$ different from $(a + b) + c$ in the last digit. An `f64` has a
relative precision of $1.1 \cdot 10^{-16}$, and a chain of $n$ operations typically loses about
$\sqrt n$ units of that. We compare relative differences,

$$
\frac{\lvert x - x_\text{golden} \rvert}{\lvert x_\text{golden} \rvert} \le \epsilon,
$$

and choose $\epsilon$ for every function: 0 for constants, $10^{-15}$ for a formula,
$10^{-12}$ for a solution found by iteration. A tolerance that must be raised to pass a test is
a question, not an answer.

Fused multiply-add is one source of differences: compilers for ARM processors may use it, and
then the C++ code gives different last digits on a Mac and on a PC. The oracle is compiled
with `-ffp-contract=off`.

## When the original moves

In 2026 upstream reorganized how it stores the states of bodies. The oracle did not compile any
more, and after it was adapted, 97 of the numbers had changed, by at most $4 \cdot 10^{-14}$.
That is what an oracle is for: we know that the change was only one of rounding, and we did
not have to read it line by line to believe it.

## At work

The chapter follows one function, `Elements::Calculate`, from the C++ source through the JSON
file to the Rust test, and then breaks the port on purpose to see the test fail.

## Open questions

- Property tests (energy is conserved, there and back gives the identity) find errors that
  golden vectors cannot, namely those of the original. How many of each do we want?
