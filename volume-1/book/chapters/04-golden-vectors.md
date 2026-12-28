# Chapter 4 · Golden Vectors

A port can be wrong in ways that nobody notices. The ship flies, the planets shine, and the Moon is
400 kilometers from where it should be. Who would see it? You cannot look it up in a textbook,
because Orbiter made choices: a constant from 1986, a tolerance here, a missing term there. If our
Moon is somewhere else than the Moon of the original, one of the two programs is wrong, and only a
comparison tells us that there is something to explain.

So the judge is the original itself. The trouble is that it is a Windows program of 72,000 lines
which wants a graphics card, and we have a single question, such as "What is the course from here to
there?". This chapter is about getting the answer, about how exactly it should match ours, and about
what it means when it does not.

**In this chapter you will learn:**

- how to run single functions of a large C++ program without the program
- what makes a good test vector, and why its numbers have 17 digits
- how much two correct programs may differ, and where the differences come from
- how to choose a tolerance, and which mistakes it catches
- what this kind of test can never find

## The oracle

In ancient Greece an oracle answered questions and gave no reasons. In testing it is the same: a
source of right answers that you can ask without understanding it. Ours is a program in the folder
`oracle/`.

![The oracle compiles the original's own files and writes inputs and results. The tests of the port read them.](../images/ch04-oracle.svg)

It compiles `Astro.cpp`, `Element.cpp`, `BodyIntegrator.cpp` and a dozen other files of Orbiter, at
the one commit that this port follows. A small `main` calls their functions with many inputs and
writes inputs and results to a file. The Rust tests read the file, call our functions with the same
inputs, and compare. Inputs with their known results are called **test vectors**, and those that
come from a reference program are **golden** ones.

This only works if a file of the original can be compiled without the other 95. `Element.cpp`, which
we need for the next chapters, begins like this:

```text
#include "Orbiter.h"
#include "Element.h"
#include "Config.h"
#include <fstream>
#include <windows.h>
```

`Orbiter.h` belongs to the program's main window. It includes the menus, the keyboard, the meshes
and, through them, 19 headers of the project and a good part of Windows. What does the mathematics
of an orbit need from all this? One date, `td.MJD0`. So we write our own `Orbiter.h`, which declares
the clock and nothing else of substance, and an empty file with the name `windows.h`. The compiler
searches our folder and never sees the real ones. Such a stand-in is a **shim**, after the thin
piece of metal or wood that fills a gap. Seven of them, 278 lines in all, are enough for everything
in this volume.

The files of the original themselves are not touched, apart from a few edits by a script which the
Makefile lists. That is the rule on which everything rests. The moment you "clean up" the code of
your judge, you are testing against yourself.

## One function, from end to end

Chapter 2 ended with a function that finds the course from one place to another. In the original it
is `Orthodome` in `Astro.cpp`. Here is how the oracle asks it:

```cpp
printf("\"orthodome\":[");
for (int i = 0; i < 6; i++) {
    double lng1 = rndr(-Pi, Pi), lat1 = rndr(-Pi05, Pi05);
    double lng2 = rndr(-Pi, Pi);
    double lat2 = (i == 5 ? lat1 : rndr(-Pi05, Pi05)); // last case: equal-lat branch
    double dist, dir;
    Orthodome(lng1, lat1, lng2, lat2, dist, dir);
    if (i) printf(",");
    printf("\n{");
    key0("lng1"); pd(lng1);
    key("lat1"); pd(lat1);
    key("lng2"); pd(lng2);
    key("lat2"); pd(lat2);
    key("dist"); pd(Orthodome(lng1, lat1, lng2, lat2));
    key("dist2"); pd(dist);
    key("dir"); pd(dir);
    printf("}");
}
printf("],\n");
```

`rndr` gives a random number between two limits, from a generator with a fixed start: the numbers
look random, and they are the same in every run. Notice the last case. Five random pairs of places
would never have the same latitude, and the function has a special branch for this. **Random inputs
find what you did not think of, and special cases are what they never hit.** Whoever writes test
vectors should read the function first and count its `if`s.

`pd` prints a number, with `"%.17g"`. The result is a line of JSON for every case:

```json
{"lng1":-1.5144875254304384,"lat1":-0.82442462312411147, ... "dir":2.0315096894572733}
```

The files are part of our repository. So `cargo test` needs neither a C++ compiler nor Orbiter, and
it runs on every system. The crate `orbiter-golden` reads them, and this is the test:

```rust
#[test]
fn courses_are_those_of_the_original() {
    let astro = section("math", "astro");
    for case in cases(&astro["orthodome"]) {
        let place = |longitude: &str, latitude: &str| Place {
            longitude: number(&case[longitude]),
            latitude: number(&case[latitude]),
            radius: 1.0,
        };
        let [from, to] = [place("lng1", "lat1"), place("lng2", "lat2")];
        let course = from.course_to(to);
        assert_close(course.angle, number(&case["dist"]), 1e-14);
        // The case on one parallel is the one that the original gets wrong.
        if from.latitude == to.latitude {
            let longitudes = (to.longitude - from.longitude).abs();
            assert_close(number(&case["dist2"]), longitudes, 0.0);
        } else {
            assert_close(course.angle, number(&case["dist2"]), 1e-14);
            assert_close(course.bearing, number(&case["dir"]), 1e-14);
        }
    }
}
```

Most of its lines translate names, from `lng1` to `longitude`. Two comments point to a place where
the original is wrong. We will come back to it. But first, what are those `1e-14`?

## How close is close enough?

The angle and the bearing of the first case, from both programs:

```text
The first course: angle and bearing, in radians
  original  2.38711890637417712  2.03150968945727328
  port      2.38711890637417667  2.03150968945727284
```

They agree to about sixteen digits, and they are not equal. Is that a mistake?

An `f64` has 53 binary digits. The result of every single operation is rounded to the nearest number
of this kind, which changes it by at most half a unit of the last digit, or in relative terms by

$$
u = 2^{-53} \approx 1.1 \cdot 10^{-16}.
$$

Rust and C++ round in exactly the same way, because both leave it to the processor and all
processors follow the same standard, IEEE 754. If two programs do the same operations in the same
order, their results are *equal*, bit by bit. Not nearly: equal. But $a + (b + c)$ is not
$(a + b) + c$. Their roundings happen to different intermediate results. The original finds the
angle with an arc cosine, and we find it with an arc tangent. In the mathematics they are the same,
and in the last digits they are not. The functions `sin` and `acos` may differ too, because the
standard does not prescribe their last digit and every system brings its own.

So how far may two correct results be apart? If every operation errs by about $u$, in a random
direction, the errors of $n$ operations do not add up to $n\thinspace u$. They stagger like a drunken walker,
who after $n$ steps is only about $\sqrt n$ steps from the lamppost:

$$
\text{relative error} \approx \sqrt{n}\enspace u.
$$

You need not believe this. The numbers between 1/2 and 1 are multiples of $2^{-53}$, so we can add
them once as `f64` and once as integers, which are exact, and look at the difference:

```rust
/// The rounding error of a long sum, in units of its last digit. The exact sum is computed
/// with integers: all numbers between 1/2 and 1 are multiples of 2^-53.
fn sums() {
    const UNIT: f64 = f64::EPSILON / 2.0;
    let error = |numbers: &mut dyn Iterator<Item = f64>| {
        let (rounded, exact) =
            numbers.fold((0.0, 0_u128), |(rounded, exact), number| {
                (rounded + number, exact + (number / UNIT) as u128)
            });
        // Both are whole numbers of units, and their difference is small.
        let difference = ((rounded / UNIT) as i128 - exact as i128) as f64;
        difference * UNIT / rounded / LAST_DIGIT
    };
```

```text
numbers          random       all equal
    100             2.7            17.0
   1000             8.0            82.5
  10000            23.9          1533.7
 100000            83.6         16823.5
1000000           271.8         71209.7
```

![The rounding error of a sum. With random numbers it grows like the square root of their count. When the same number is added again and again, the errors point in one direction and add up.](../images/ch04-rounding.svg)

A million random additions lose less than three digits out of sixteen. The other column is the clock
of Chapter 3 again. When the same number is added a million times, the roundings are not random, and
the errors march instead of staggering. It loses five digits.

A formula of twenty operations should therefore come out right to about $5 \cdot 10^{-16}$. We
compare relative differences,

$$
\frac{\lvert x - x_\text{golden} \rvert}{\lvert x_\text{golden} \rvert} \le \epsilon,
$$

and choose the tolerance $\epsilon$ for every function by such a consideration: 0 for constants and
integers, $10^{-15}$ or $10^{-14}$ for a formula, $10^{-12}$ for a chain of thousands of operations.

### Three functions, measured

```text
results                                all   equal     largest
x, y, z of a place                      36      36         0.0
courses                                 11       5         2.4
eccentricity of an orbit                 8       5         8.9
```

"Equal" means the same bits, and the last column is the largest difference in units of $u$. The
place on a globe uses the same sines and the same three products in both programs, and all of its 36
numbers are equal. The courses use different formulas, and differ by one or two units.

The last line is the interesting one. An orbit's eccentricity tells how much it differs from a
circle, and both programs get it from position and velocity with a formula that ends in a
subtraction. In one of the eight cases the orbit is almost a circle, with an eccentricity of 0.0039.
There the subtraction takes the difference of two numbers which agree in their first two digits.
Those digits are gone, and the rounding errors stay. This is **cancellation**, and it is the way in
which most digits are lost: not by long calculations, but by a single minus sign between two numbers
that are nearly equal. You will meet it in Exercise 2, in the orbits of Chapter 7 and in the gravity
of Chapter 14.

### Fused operations

Processors with the ARM architecture, like the one in a new Mac, can compute $a \cdot b + c$ in one
operation with one rounding instead of two. It is faster, and even more exact. A C++ compiler may
use it without asking, and the one of a Mac does. The same source code then gives different last
digits on a Mac and on a PC. We compiled the oracle both ways to see what it means:

| | numbers | changed by fused operations | largest relative change |
|---|---:|---:|---:|
| `dynamics.json` | 4084 | 928 | $4.8 \cdot 10^{-11}$ |
| `ephemeris.json` | 3375 | 2504 | $5.2 \cdot 10^{-9}$ |
| `planets.json` | 1729 | 602 | $1.2 \cdot 10^{-10}$ |

In the fourth file, `math.json`, 3272 of 6108 numbers change, and one of them completely. We do not
want to look for a mistake in our code and find one in a compiler option, so the oracle is compiled
with `-ffp-contract=off`. Rust never fuses on its own. If you want it, you write `a.mul_add(b, c)`.

### A sine for every system

Addition, multiplication and the square root are rounded in the same way on every computer: a
standard says so. For sine and cosine it demands nothing. They are computed by a library of the
operating system, and each library has its own. The golden files and the outputs in this book come
from a Mac. On Linux, the program of this chapter finds that only 31 of the 36 numbers for a place
on a globe are equal, not all of them, and the largest difference is 1.6 units instead of 0. The
line for the eccentricity does not change at all, since there is no sine in it.

So "the same bits" is a promise that holds on one system. A tolerance of a few units is needed even
for a perfect port. The tool that compares the outputs of our examples knows about it: a program can
name the lines whose last digits depend on the system. All other lines have to be the same
everywhere.

## What a tolerance catches

A tolerance that is too tight fails for no reason, and one that is too wide sleeps. How wide is too
wide? Let us break our function on purpose, in three ways that really happen in ports:

```text
mistake                                 largest difference
nothing wrong                                      2.7e-16
f32 on the way                                      2.1e-8
a radius of 6371 instead of 6371.01                 1.6e-6
east and west exchanged                             9.5e-1
```

The first mistake lets the position pass through an `f32` somewhere on the way. The second takes
6371 kilometers for the radius of the Earth, where Orbiter has 6371.01. The third exchanges two
axes.

![Rounding differences are small and mistakes are large, and between them there is a wide gap. A tolerance belongs near the left side of the gap.](../images/ch04-tolerance.svg)

There is a gap of almost eight powers of ten between the largest rounding difference and the
smallest mistake. That is the comfortable thing about `f64`. You need not choose the tolerance
carefully, as long as you choose it on the *left* side of the gap. A tolerance of $10^{-6}$ looks
strict, and it would let the `f32` through.

From this follows the most important rule of the chapter. When a test fails because the difference
is $3 \cdot 10^{-11}$ and the tolerance $10^{-14}$, it is tempting to write $10^{-10}$ and go on. Do
not. Every mistake lives to the right of rounding. **A tolerance that has to be raised is a
question**, and you may change it only when you can answer it. "There is a cancellation here, and it
costs four digits" is an answer. "Now it passes" is none.

## Seventeen digits

Why does the oracle print 17 digits, if an `f64` has only 16? Let us write numbers of different size
with fewer digits, read them again, and count how many are still the same:

```text
Of 100000 numbers, written and read again:
  with 15 digits   6032 come back unchanged
  with 16 digits  54784 come back unchanged
  with 17 digits 100000 come back unchanged
```

Between 1000 and 1024 the distance of two neighboring `f64` is $1.1 \cdot 10^{-13}$, and the
distance of two decimal numbers with 16 digits is $10^{-12}$. There are about nine binary numbers
for every decimal one, so eight of them do not come back. With 17 digits there are always enough
decimal numbers. Then every `f64` has one of its own, and the file holds exactly what the C++
program had.

You rarely have to think about this in Rust. `{}` and `{:?}` print as many digits as are needed to
tell a number from its neighbors, and no more: 0.1 is `0.1`. C's `printf` has no such format, so
there 17 digits are the safe choice.

## When the original moves

Orbiter is alive. In 2026 its developers reorganized how the program stores the states of bodies.
The oracle did not compile any more. After it had been adapted, 97 of the golden numbers had
changed, by at most $4 \cdot 10^{-14}$.

What do we learn from this? The change moved some operations, and nothing else. We did not have to
read all of it to know this, and we do not have to change our code. If one of the numbers had
changed by $10^{-6}$, the oracle would have told us in which function to start reading.

That is the other half of its work, and the reason why it is not a program that ran once. The
command

```sh
make -C oracle check
```

compiles everything, runs it, and compares the results with the files of the repository. Not
"nearly", but byte by byte. (It does so on a Mac. Elsewhere the sines get in the way.)

## At work

The program of this chapter reads the golden files as the tests do, and has printed all the tables
above:

```sh
cargo run -p volume-1 --example ch04_golden
```

## What it leaves out

Golden vectors answer one question: do both programs do the same? They cannot say that it is
*right*.

The special case of `Orthodome` shows it well. For two places with the same latitude it returns the
difference of their longitudes as their distance. At the equator that is correct. At 52 degrees
north it is wrong by thousands of kilometers for places that are far apart, and near a pole it is
absurd. (In a map of the original you will hardly ever see it. Two places have to have the same
latitude to 14 digits.) A port that is tested only with golden vectors reproduces this faithfully.

We found it in another way, by a **property**: a statement that must hold for all inputs, whatever
any program says. The distance must agree with the angle between the two directions. A date must
survive the way to an MJD and back. The energy of an orbit must not change. Such tests need no
original, and they find what golden vectors cannot, the mistakes that both programs share.

What do we do when the original is wrong? There are three possibilities, and all three occur in this
book:

- It is a mistake without a purpose, as here. We do it right, write a comment `DIVERGES` in the
  code, mention it in the chapter, and list it in Appendix F of the User Manual.
- It is a simplification with a reason, such as an Earth that turns evenly. We keep it and say so in
  "What it leaves out".
- It is a choice that scenarios depend on. Then we keep it even if we would choose differently
  today, because a ship should be where Orbiter's scenario puts it.

One more thing is left out, and it is a deeper one. A simulation takes thousands of steps, and every
step starts from the results of the last. Two correct programs that differ in the last digit after
one step will not agree to sixteen digits after a million. In Chapter 14 there are orbits for which
the difference grows by a factor of ten every few days, until the two programs show different skies.
No tolerance helps there. Golden vectors test the *functions*. For the flights we need other judges,
and Chapter 9 introduces the first of them.

## Summary

- The oracle compiles unchanged files of the original with small shims around them, and writes
  inputs and results to `golden/*.json`. The tests need only these files.
- Good vectors combine random inputs with one case for every branch.
- The same operations in the same order give the same bits, if there is no sine among them.
  Different but equivalent formulas differ by about $\sqrt n$ units of $1.1 \cdot 10^{-16}$, and
  more where nearly equal numbers are subtracted.
- Mistakes are millions of times larger than rounding. Put the tolerance close to the rounding, and
  never raise it without an explanation.
- 17 decimal digits bring every `f64` back.
- A golden vector shows that two programs agree. A property shows that they are right.

## Exercises

1. How many decimal digits does an `f32` need, so that all of them survive being written and read?
   *Hint:* it has 24 binary digits. In which range between two powers of ten are the binary numbers
   densest compared with the decimal ones?
2. For small $x$, the value of $(1 - \cos x)/x^2$ is close to 1/2. Compute it for $x = 10^{-1}$,
   $10^{-4}$ and $10^{-8}$. What happens? Find a formula that keeps all digits. *Hint:*
   $1 - \cos x = 2\sin^2(x/2)$.
3. How wrong is the special case of `Orthodome` for two places at 52.5 degrees north that are 90
   degrees of longitude apart? And is the way along the parallel, which has the length
   $R\thinspace \Delta\lambda \cos\varphi$, the shortest one? *Hint:* `Place::course_to`.
4. William Kahan's sum keeps a second number with what rounding took away from the last addition,
   and takes it into account in the next one. Write it as a type that implements `Sum`, and add 0.7
   a million times. *Hint:* `(sum + x) - sum` is what was really added.
5. Take the test `courses_are_those_of_the_original`, and think of three mistakes in `course_to`
   that it would *not* find. Try them. *Hint:* there are only six cases, and all of them have a
   radius of 1.
