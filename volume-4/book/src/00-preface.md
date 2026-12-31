# Preface

At the end of Volume 3 a ship flies from a runway in Florida to a pad on the Moon. The physics is
there, the planets are there, and you can see where you are going. What is missing is everything
that makes a *program* out of a simulation.

Nobody can sit in our ships yet: they have engines, but no cockpits. Nobody can choose a flight from
a list, watch it again tomorrow, or hear the landing gear. Nobody but us can add a ship. And the
program runs on the computer of the person who wrote it, which is not yet the same as running.

This volume closes these gaps. Orbiter's makers had to close them too, and their answers are still
in the source: a flat panel is a mesh whose switches are moved by changing texture coordinates, a
script runs in a thread that hands the simulation back and forth, a recorded flight is a table of
positions with a polynomial between them. Some of these answers are still the best ones. Others come
from the Windows of their time, and we will replace them.

## Physics, still

You may expect a volume about windows and files to have no physics in it. It has less than the
others, but the questions keep coming up. How can a jet engine work at six times the speed of sound,
and why does it stop at eight? Why do the main engines of the Space Shuttle not point along the
ship? What does a crew in a turning wheel see when somebody drops a cup? Why can you not hear a
rocket that flies faster than its own noise? How do you store the path of the Moon for four
centuries in a file, exact to a meter?

## What you need

This volume uses the program of the first three. For each chapter you need the parts of it that it
mentions, and nothing else: whoever wants to write a ship can read Volume 2 and then begin here with
Chapter 1. Chapters 10 to 12 are for people who want to add something to the simulator without
changing it.

## What happens at the end

The last chapter is a verdict. By then a program of some two hundred thousand lines has been ported,
or deliberately not ported. The chapter says which ideas carried over well, what the entity
component system was good for, and what we would do differently. And it lets a ship coast to the
Moon beside one that the original has recorded.

## Files that you may want

Most examples need the files of the original (Volume 1, Appendix A). The recorded flights and the
sounds are among them. The examples of Chapter 12 also need NASA's paths of the planets, which
`tools/kernels.py` fetches. Without the files an example says what is missing, and the text shows
what it prints.

The numbers about speed in Chapter 13 are those of one computer. They stand in `code/measured/`, and
your own will be different. Some tables of Chapters 14 to 16 are there, too. They come from other
computers, from the history of the original, or from counting our own files. All other results are
in `code/output/`, and a script checks them after every change.

Appendix A is for people who have written add-ons in C++. Appendix B lists what a script can do,
Appendix C has all options, settings and folders, and Appendix D answers the exercises.

## How this volume was made

Most of the code and of the text was written with [Claude Code](https://claude.com/claude-code), an
AI tool by Anthropic. The author set the goals and made the decisions. You do not have to take the
results on trust: the tests compare them with the original's code and with JPL's numbers, and every
output comes from a program that you can run.
