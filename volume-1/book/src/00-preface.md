# Preface

In late 2000, Martin Schweiger, a researcher in computer science at University College London, put a
program on the web, written because the space games of the time did not obey the laws of physics. It
was called Orbiter. In Orbiter a ship that stops its engine keeps moving. A ship that wants to catch
up with another one has to slow down. Nobody can fly to the Moon by pointing at it.

People learned to fly it anyway, and they learned orbital mechanics on the way. They built Apollo
and Soyuz and Mars bases for it, used it in classrooms, and wrote tutorials for each other. Since
2021 the source code has been open, under the MIT license, and a community keeps it alive. It is
about a quarter of a century of C++ for Windows.

This book rebuilds it. Step by step we write a space flight simulator in Rust, with the Bevy engine,
that flies like Orbiter, reads its files and runs on macOS, Linux and Windows. It is a port: the
physics follows the original so closely that its results are compared with those of the C++ code,
digit by digit. And it is a rewrite: the design is new, because an entity component system, a borrow
checker and a modern graphics card suggest different shapes than C++ classes did in 2000.

## Who this book is for

You know mathematics and physics from the end of high school: vectors, sine and cosine, Newton's
laws, what a derivative is. You have written some Rust, and you have seen a program made with Bevy.
Everything else is explained where it is needed, and Appendix D refreshes the rest.

You need not know Orbiter. If you do, you will finally see what happens behind the instruments.

## Two subjects

Every chapter has two halves. One is about **the world**: why orbits are ellipses, why the station
that flies over your head tonight comes 23 degrees farther west one revolution later, why the Moon
keeps us from solving our equations exactly. The other is about **the program**: how to compute
these things fast, how to know that the result is right, and how to draw something ten thousand
kilometers large with numbers that have seven digits.

The two halves need each other. Physics tells the program what to compute, and the program answers
questions that no formula can.

## The four volumes

1. **Orbits** (this volume): two bodies, the solar system, the simulated world and its first
   pictures. At the end you have an orrery whose planets are where the real ones are.
2. **Ships**: engines, rotation, instruments and autopilots, rendezvous and docking, the way to the
   Moon and to Mars.
3. **Air and Ground**: atmospheres, wings, re-entry, terrain, landing, and light.
4. **The Program**: real ships with cockpits, the launchpad, recording, sound, plugins and scripts,
   and what it takes to publish a simulator.

A fifth book, the *User Manual*, is for people who only want to fly.

## How the book is made

All four volumes are complete. At the end of this one stands a program that shows the solar system
on any day, with an eclipse where the almanac says. The pictures of the program show it as it was at
that point; today's program has more ships, more keys and more light.

All code in the book is part of the simulator or of the examples, and it is included from files that
compile. All outputs come from real runs. The figures are drawn by a program with the same physics
that flies the ships. If a curve in this book is wrong, so is the simulator, and a test should have
found it.

Most of the code and of the text was written with [Claude Code](https://claude.com/claude-code), an
AI tool by Anthropic. The author set the goals and made the decisions. You do not have to take the
results on trust: the tests compare them with the original's code and with JPL's numbers, and every
output comes from a program that you can run.
