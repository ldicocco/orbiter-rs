# Preface

The first two volumes happen in a vacuum. That makes them simple: nothing slows a ship down, nothing
holds it up, and its path is known for weeks in advance. But the interesting part of a space flight
happens in its first eight minutes and in its last forty. A rocket has to get through the air, and a
ship that comes home has to get rid of the energy that the rocket gave it. In between, somebody has
to look out of the window, and there should be something to see.

This volume adds what was missing: air, ground and light. At its end you take off from a runway in
Florida, fly to an orbit and to the Moon, and land on a pad of a base there. On the way you also
learn to come home, through the air and onto a runway without engines, which is harder.

## What you need

You have the simulator of Volume 2, or at least its idea: ships that are rigid bodies with engines,
instruments and autopilots. The mathematics stays at the level of the end of high school, with the
additions of Volume 1. Two kinds of new things come in:

- **Physics that is not exact.** Kepler's laws are true to many digits. The drag of a real ship is
  known to perhaps five percent, and the air at the height of the space station changes by a factor
  of twenty with the hour and the mood of the Sun. We learn to compute with numbers that are only
  roughly right, and to know how rough they are.
- **Data that does not fit.** The Earth's surface, with a height every five meters, is many
  terabytes. A simulator has to be content with the few hundred megabytes that matter now, and to
  exchange them thirty seconds later without a hitch.

## Three parts

**Air** begins with a column of air at rest and ends with a glowing ship. **Ground** cuts a planet
into square tiles, gives them mountains, and lets ships roll, bounce, and collide on them. **Light**
explains why the sky is blue, and makes it blue.

The parts meet in the last chapter, but they can be read in any order. If you are interested in
graphics, begin with Chapter 7 and continue with Chapter 14.

## What is different from the original

For flight the rule stays the one of the other volumes: the port computes what Orbiter computes. A
wing with a strange coefficient gets the same strange coefficient, and where the original has a
mistake the text says so and the port offers a choice.

For the picture this rule is not possible. The free part of the original contains the physics of the
ground, but not a renderer: its drawing is done by separate graphics clients, whose license is not
the one of this project. So Chapters 9 and 14 to 16 use published methods, and the original only
decides which data there is and what it means.

## Files that you may want

Most examples need the files of the original (Volume 1, Appendix A), and some of Chapters 7 to 9 and
the flights over real ground also need its maps with mountains. Those are too large for the
repository of the original. They come with an installation of Orbiter 2016 or later, and Chapter 7
says how to connect one. Without them the examples say what is missing, and the text shows what they
print.

The curves in the figures are computed, many of them with the code of this volume, and more than one
of them has corrected the text next to it. Appendix A collects the formulas, Appendix B has the
tables of the atmospheres, Appendix C describes the files with tiles and elevations byte by byte,
for those who want to write their own reader, and Appendix D answers the exercises.

## How this volume was made

Most of the code and of the text was written with [Claude Code](https://claude.com/claude-code), an
AI tool by Anthropic. The author set the goals and made the decisions. You do not have to take the
results on trust: the tests compare them with the original's code and with JPL's numbers, and every
output comes from a program that you can run.
