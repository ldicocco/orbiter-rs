# Reading Orbiter's Files

Twenty-five years of Orbiter have produced thousands of planets, ships and flights, and all of them
are text files. A port that can read them inherits a universe. The format looks trivial, a key, an
equals sign and a value, until you meet the challenge flights whose date is `MJD` followed by
nothing, the four configuration files that contain a Lua program, and the pilot who writes
`Size = 6371 km`.

So far our bodies came from a small table in the code, and our ships from the examples. From this
chapter on they come from the same files that the original reads.

**In this chapter you will learn:**

- which files describe the solar system and a flight, and how they refer to each other
- why a forgiving format needs an especially exact description
- how to cut a text into pieces without copying it, and what the lifetime `'a` has to do with it
- how to write errors that help the person who made the file
- how to find files as Windows does, on a system that cares about upper case
- how to test a reader with hundreds of real files

## Getting the files

The files belong to the original, and this repository does not contain them. Two commands bring
them:

```sh
python3 tools/upstream.py fetch     # the original's repository, about 400 MB
python3 tools/upstream.py data      # its data files, laid out like an installation
```

The second one makes a folder `data/` that looks like the folder in which a Windows user has
installed Orbiter. If you have such an installation, you can use it instead: every program of this
chapter takes the folder as its argument.

![How Orbiter's text files refer to each other, from a scenario down to a texture.](../images/ch10-files.svg)

A **scenario** is the beginning of a flight. It names a planetary system, usually `Sol`. The file of
the system names the bodies, and every body has its own file. We follow the left side of the picture
down to the bodies. The right side, ships and their shapes, belongs to Volume 2.

> [!NOTE]
> Since 2026 the original has a second set of files for the planets, made for NASA's SPICE toolkit.
> They have the same names, in folders called `SPICE`, and slightly different numbers. Here we read
> the classic ones. The others get their turn in Volume 4, Chapter 12.

## A format without a description

Nobody ever wrote down the rules of this format. The rules are what the original's reader does. Here
is the beginning of the Earth's file, shortened:

```text
; === Configuration file for planet Earth ===
Name = Earth
Module = Earth
ErrorLimit = 1e-8
; === Physical Parameters ===
Mass = 5.973698968e+24
;Size = 6.378165e6             ; equatorial radius
Size = 6.37101e6               ; mean radius
```

From the code of `GetItemString` and its family we collect:

1. A semicolon begins a comment. Spaces and tabs around keys and values do not count.
2. Upper and lower case are the same in keys.
3. If a key appears twice, the *first* one counts. If this one has no value, the key counts as
   missing, even if there is a second one.
4. A line `END_PARSE` ends the search. Everything after it is invisible.
5. Between `BEGIN_NAME` and `END_NAME` there may be a list of lines with their own rules.
6. A number is whatever C's function `sscanf` takes for one: the *longest beginning* of the value
   that looks like a number. The rest is ignored.

The last rule is the interesting one. `Size = 6371 km` is a valid line, and the size is 6371 meters.
`Size = 1.4D3`, as a Fortran programmer would write, is 1.4 and not 1400. A forgiving reader never
complains, and that is not the same as being right.

What about the fourth rule? The instruments that are written in Lua keep their settings and their
program in one file:

```text
Name = Attitude RCS
Script = Attitude.cfg
Key = 0x19 ; 'T'
END_PARSE
```

After this line comes the program. Our reader has to stop where the original stops, or it would find
items like `page = 1` in the middle of it.

> [!TIP]
> When a format has no description, collect three things before writing a line of code: what the old
> reader accepts, what the existing files contain, and what a person might write by mistake. The
> parser is then the shortest text that agrees with all three.

## Cutting without copying

The original opens the file, looks for one key from the first line on, and closes it. For the next
key it begins again. The Earth's file has 3338 lines. This is slow, but there is a better reason to
do it differently: a reader that has forgotten everything but the value cannot say in which *line*
the value was.

We cut the text once and remember where every piece came from:

```rust
{{#include ../../../crates/orbiter-core/src/config.rs:line}}
```

A `Line` has no text of its own. It has a `&'a str`, a view of a part of the file's text that
somebody else keeps. The name `'a` stands for the time during which that text exists, and `Line<'a>`
says to the compiler: this value must not live longer than the text it looks at. If you try to give
a `Line` away and drop the text, the program does not compile.

![A line of a file, and the three slices of it that the reader remembers.](../images/ch10-line.svg)

The same is true for `Item<'a>` and `Config<'a>`. Look at the functions `item` and `entry` once
more. They take a `Line<'a>` and give an `Item<'a>` with the *same* `'a`: the item does not depend
on the `Line`, which is gone at the end of the function, but on the text behind it.

A `Config` is a list of lines, without the empty ones:

```rust
{{#include ../../../crates/orbiter-core/src/config.rs:config}}
```

`parse` cannot fail. In this format every text is a valid file, even a novel. What is wrong with it
can only be said when somebody asks for a value and says what kind of value it should be.

Several small tools of the standard library do the work here:

- `split_once(';')` gives the two sides of the first semicolon, or `None` if there is none. `map_or`
  turns this into "the left side, or everything".
- `zip(1..)` numbers the lines, from 1, as every text editor does.
- `find(…).filter(…)` is rule 3 in one line. `find` takes the first item with the key; `filter` then
  throws it away if it is empty. In the other order, `filter` before `find`, a second item would get
  its chance, and the rule would be broken.
- `transpose` turns an `Option<Result<f64, _>>` inside out, into a `Result<Option<f64>, _>`. We want
  to treat "there is no such key", "here is the number" and "this is not a number" as three
  different cases, and to pass on only the last one with a question mark.

## Three answers instead of two

This last point is where we leave the original. Its functions return `true` or `false`. If the value
is missing, the variable keeps the default that it had before. If the value is *nonsense*, the same
happens. A planet with `Mass = heavy` gets the default mass, which is one kilogram; a comment in the
code calls it "desperate default". The planet is then a perfect ball of nothing, and nobody is told.

```rust
{{#include ../../../crates/orbiter-core/src/config.rs:mistake}}
```

A `Mistake` carries the line, the text of the line and the reason. That is what the author of the
file needs. The comment in the code says `DIVERGES`: here the port does something else than the
original on purpose. A key that is missing has a default, as before, and a value that makes no sense
is an error.

Note what we do *not* change. `Size = 6371 km` remains 6371 meters. There may be files out there
with a unit behind the number that have worked for twenty years. Being stricter than the original is
allowed where the original goes wrong. Where it works, we do the same.

### A number is what `sscanf` says

Rust's own `parse::<f64>()` is strict: it wants the whole text to be a number. So we have to find
out ourselves how far the number goes, and then give this part to `parse`:

```rust
{{#include ../../../crates/orbiter-core/src/config.rs:numbers}}
```

It follows a number from left to right: a sign, digits, perhaps a point and more digits, perhaps an
exponent. The exponent is the tricky part. In `2 eggs` and in `2e` the letter does not belong to the
number, because no digit follows. The `if length > 0` decides that.

Since `Numbers` is an iterator, one number, three numbers and all numbers are the same thing with
different ends:

```rust
{{#include ../../../crates/orbiter-core/src/config.rs:item}}
```

`numbers::<3>()` returns `[f64; 3]`, not a list that might have two entries. The number of numbers
is part of the type, and the caller can write `let [x, y, z] = item.numbers()?;`. How many are
wanted is usually clear to the compiler from the place where they go.

## Files as Windows sees them

On Windows `Config\Earth.cfg`, `CONFIG\EARTH.CFG` and `config/earth.cfg` are the same file. On Linux
they are three, and usually only one of them exists. On a Mac it depends on how the disk was
formatted. Authors of scenarios have never had a reason to be careful, so our reader must find files
as Windows does:

```rust
{{#include ../../../crates/orbiter-core/src/files.rs:installation}}
```

Next to the folder there are two more fields, for files and ships that other people add. Both are
empty until Volume 4, Chapter 10, and `find` then only looks into the folder itself.

`all` asks `below` for each folder. This function takes the first name of the path, looks for it,
and calls itself with the rest. The function `spellings` finds a name. First it tries the name as it
is written, which nearly always works and costs little. Only then does it read the folder and
compare without regard to case. Iterators are lazy, and `find` takes one item. So what is in
`once_with` does not even run if the first try leads to the file. `names` lists the files of a
folder, for example all bases on a planet, and `folders` its folders.

Three details have a reason:

- **`..` is refused**, and so is `C:`, which leads out on Windows. A scenario comes from the
  internet, from people you do not know. A file name in it must not lead out of the folder of the
  installation. Reading a wrong file would do little harm today. But the same function will be used
  for files that the program executes.
- **The candidates are sorted.** On Linux a folder can contain `Earth.cfg` *and* `earth.cfg`. The
  order in which a disk lists them is different from one computer to the next, and then the solar
  system would be, too.
- **The search goes on.** Somebody packs a folder `Config` and a folder `config` into one archive.
  On Windows they become one folder, on Linux two. If a file is not in the first, it may be in the
  second.

The second problem of old files is their letters. In a text file, *é* is a number, and which number
depends on when and where the file was written. New files use UTF-8. Old ones from Windows use a
table that is called code page 1252:

```rust
{{#include ../../../crates/orbiter-core/src/files.rs:decode}}
```

This works because UTF-8 is a picky format. Text in the old table that contains an *é* or a *ü* is
almost never valid UTF-8 by accident. So we try the picky one first. `Cow` means "clone on write".
The usual case costs nothing, since the bytes *are* the text, and only an old file needs a new
`String`.

> [!NOTE]
> The files of the original's repository are all in UTF-8 today, three of them with a letter outside
> of ASCII. The old ones are on the disks of people who have collected add-ons since 2001.

## The solar system

Now the reader gets its first customer. The file of the system is a list of names:

```text
Star1 = Sun
Planet1 = Mercury
Planet2 = Venus
Planet3 = Earth
Earth:Moon1 = Moon
```

The keys contain a tree. `Earth:Moon1` is the first moon of the Earth, and `Earth:Moon1:Moon1` would
be a moon of the Moon. We store this tree as a list in which every body knows the place of its
parent:

```rust
{{#include ../../../crates/orbiter-core/src/system.rs:system}}
```

A C++ programmer would use pointers from the planet to its moons and back, and so does the original.
In Rust two values cannot own each other, and an index into a list is the usual replacement. It is
also what we need later: in Chapter 16 the list becomes a set of entities.

There is a promise in the comment: *a parent comes before its children*. The function that reads the
system keeps it, because it adds a body before it looks for its moons. (`without_air` takes two
things away again that the first two volumes do not use: the air of the planets and the heights of
their mountains.)

```rust
{{#include ../../../crates/orbiter-core/src/system.rs:read}}
```

This promise will save us work in Chapter 12. The position of the Moon is relative to the Earth, and
the Earth's to the Sun. If we compute the positions in the order of the list, the parent is always
ready.

What a body's file says is translated into typed values: where its orbit comes from, how it turns,
how it differs from a ball. The next five chapters use them one after the other. Here is the first
group:

```rust
{{#include ../../../crates/orbiter-core/src/system.rs:orbit}}
```

`Module` names a DLL, a piece of a Windows program. We cannot run it. But we can write in Rust what
it computes, and choose it by its name. That is the subject of the next two chapters. The fields
`kernels` and `target` stay empty until Volume 4, where the planets come from NASA's files.

## Ships in a scenario

A scenario uses the same lists, but inside them there is no equals sign. A line is a word and what
follows:

```text
BEGIN_SHIPS
ISS:ProjectAlpha_ISS
  STATUS Orbiting Earth
  ELEMENTS 6734918.9 0.00090 74.51300 169.03400 328.27205 361.47656 51982.10678799
  ...
END
END_SHIPS
```

`ELEMENTS` are the six numbers of Chapter 7, with angles in degrees, and a date. Other ships have
`RPOS` and `RVEL`, the state vector of Chapter 5. The file can say one thing or the other, and not
both. In Rust this is an `enum`:

```rust
{{#include ../../../crates/orbiter-core/src/scenario.rs:scenario}}
```

`Option<Relative>` looks like a detail, and it is the result of a failed test. The first version did
not have it, because every ship in orbit has a position. Then the test over all files found the
Delta-glider `GL-02` in *Docked at ISS*, which has none. It is docked, and its place is where the
station is. The type now says what the files say.

To get the ships out of the list, we split it at every `END`:

```rust
{{#include ../../../crates/orbiter-core/src/scenario.rs:ships}}
```

`collect` into a `Result<Vec<Ship>, Mistake>` ends at the first mistake and returns it. `partners`
finds the names of the ships to which this one is docked, and Chapter 19 will ask them for the place
of `GL-02`. Everything else in the block, such as tanks and engines, goes into the `notes`: a list
of words, each with the rest of its line. Nobody reads them in this volume. They wait for the
chapters that know what a tank is.

## At work

`ch10_config` first counts what is special about the original's files:

```sh
cargo run --release -p volume-1 --example ch10_config
```

```text
{{#include ../../code/output/ch10_config.txt:1:8}}
```

Then it reads the solar system. The tree comes from the list with a function that calls itself for
every body whose parent is the current one:

```rust
{{#include ../../code/examples/ch10_config.rs:tree}}
```

```text
{{#include ../../code/output/ch10_config.txt:10:42}}
```

33 bodies. The last column says where the position comes from. "Six numbers" means a mean orbit in
the file. The other names are DLLs. The planets, our Moon, the large moons of Jupiter and most moons
of Saturn have one whose source code is in the original's repository, and we will port them.

For eight moons this is not so: Phobos and Deimos, the five moons of Uranus and Triton have a DLL,
and nobody has the source. The DLLs are for 32-bit processors, and a modern 64-bit Orbiter cannot
load them either. It writes a warning into its log and uses the six numbers from the file. We do the
same, without the warning. (Triton's file has given up: the line with its DLL is only a comment.)

Finally the ships of two flights:

```text
{{#include ../../code/output/ch10_config.txt:44:57}}
```

The first path is written in the wrong case and with backslashes, on purpose. The flight has no
date: it takes place now. The second one begins on March 14, 2001.

And this is what happens with a broken file:

```text
{{#include ../../code/output/ch10_config.txt:59:61}}
```

## How we know

- **The numbers.** The oracle has given 23 texts to the real `sscanf`, among them `2e+`, `.5`, `--1`
  and `5067034.512,[s]`. Our iterator finds the same numbers in all of them.
- **All files.** Two tests read the complete installation. One reads the solar system and checks
  that every body has a mass, a radius, a parent that comes before it, and something that says where
  it is. The other reads all 152 scenarios and looks up the body of every ship. It found the docked
  glider, and three flights whose date is `MJD` without a number.
- **The catalogue.** The table of bodies from Chapter 1 has the same masses, radii and periods as
  the files.

These tests need the files of the original, so they do not run by themselves. They are marked with
`#[ignore]` and a reason, and run with

```sh
cargo test -p orbiter-core -- --ignored
```

## What it leaves out

- **Misspelled keys.** `Obliqity = 0.4` is a valid item that nobody asks for. Neither the original
  nor our reader says anything. Exercise 2 does.
- **Most of the content.** Colors, clouds, surface bases, radio beacons: we read a value when we
  have a use for it.
- **Writing.** A scenario can be saved, and nothing that the reader did not understand may get lost.
  That is a different design, and it waits until Chapter 19.

## Summary

- Orbiter's text files consist of items, lists and comments. A scenario names a system, the system
  names bodies, and a body names the theory that moves it.
- The rules of an undocumented format are what the old program does, including the longest beginning
  of a value that is a number.
- `Config<'a>` borrows the text and copies nothing. Because every item remembers its line, errors
  can name it.
- "Missing" and "wrong" are different answers. `Result<Option<T>, Mistake>` keeps them apart, where
  the original does not.
- File names are found without regard to case, never outside of the installation, and in an order
  that does not depend on the disk.
- A test over all real files finds what no imagined example contains.

## Exercises

1. What does the reader make of these values, a number or a mistake: `6371 km`, `6.371.000`,
   `1.4D3`, `-.5e-1x`, `,5` and `+-2`? Decide first, then let it answer. *Hint:* what is the longest
   beginning that is a number?
2. Write a function that takes a `Config` and a list of known keys, and returns the items with other
   keys. Try it on a file with `Obliqity = 0.5`. *Hint:* `items()` gives all items, and `Item::is`
   compares without regard to case.
3. Read the solar system and compute the mean density of every body. Which three are the lightest,
   which three the heaviest? The lightest one would float on water. *Hint:* a ball has the volume
   $\tfrac{4}{3}\pi R^3$.
4. The file of Jupiter says `SidRotPeriod = 13500.3`, and in a comment `35729.685`, which is right.
   A synchronous orbit has the same period as the planet. How high above the clouds is it with
   either number? *Hint:* solve $T = 2\pi\sqrt{a^3/\mu}$ for $a$.
5. Read `Scenarios/Demo/Today.scn` and print, for every ship with `ELEMENTS`, its mean height and
   its period. *Hint:* `Orbit::new` wants the elements and $\mu$, and `Orbit::period` returns an
   `Option`. Why?
6. Can a broken `Sol.cfg` send `System::read` into an endless recursion, for example with
   `Earth:Moon1 = Earth`? *Hint:* which key does the next call look for?
