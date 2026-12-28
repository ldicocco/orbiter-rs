# Chapter 10 · Reading Orbiter's Files

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 3. *Orbiter:* `Src/Orbiter/Config.cpp` (`GetItemString` and its family), `Util.cpp`, `State.cpp`.
> *Programs:* `ch10_config`.

Twenty-five years of Orbiter have produced thousands of planets, ships and flights, and all of
them are text files. A port that can read them inherits a universe. The format looks trivial,
`Key = Value`, and it is, until you meet the file that writes `SidRotPeriod=5067034.512;[s]`
in Windows-1252 with a tab in front. This chapter writes a parser that forgives as much as the
original does, and says more when it cannot.

**In this chapter you will learn:**

- which files describe the solar system, and how they refer to each other
- why a forgiving format still needs a precise description
- how to parse line by line with borrowed text and good error messages
- how to test a parser against hundreds of real files
- how to look up files as Windows does, on a system that cares about upper case

## The map

![How Orbiter's text files refer to each other, from a scenario down to a texture.](../images/ch10-files.svg)

Appendix F describes the formats. All of them are made of three things: items (`Key = Value`),
lists between `BEGIN_NAME` and `END_NAME`, and comments after a semicolon.

## What "forgiving" means

- Keys are compared without regard to case. So are file names, because they come from Windows.
- The first line with a key wins, and a line `END_PARSE` ends the search.
- `GetItemReal` uses `sscanf`: it reads the longest prefix that is a number and ignores the
  rest. `1.4D3` is 1.4 and not 1400.
- Encodings: ASCII, but names of places contain Windows-1252 letters.

## In Rust

The original opens a file once per item and searches it from the start. We parse a file once
into items and lists that borrow from the text (`Item<'a>`), and give typed access:
`config.number("Mass")?`. An error carries file, line and key.

Two consumers follow at once: the catalogue of Chapter 1 is replaced by the real
`Config/*.cfg` files, and scenarios (Chapter 19) use the same lists.

## Where the data comes from

`tools/upstream.py data` collects the configuration files, meshes and scenarios of the pinned
commit in `data/`, laid out like an installation of Orbiter. Surface textures are not part of
the repository of upstream. The high-resolution packs are separate downloads, and the
simulator must do without them.

Since 2026 upstream also has a second set of planets, for NASA's SPICE toolkit, with the same
names and slightly different masses. We read the classic ones and come back to SPICE in Volume
4, Chapter 12.

## At work

`ch10_config` reads every configuration file of the installation and prints what it does not
understand.

## Open questions

- `serde` for the typed structures, with a deserializer for this format, or hand-written
  conversions? The second is probably clearer, since few keys map one to one.
