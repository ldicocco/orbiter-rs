So far we have formulas: functions that take numbers and return numbers. A simulator needs a
world, with bodies that exist, change and influence each other sixty times per second.

This part builds the world with Bevy's entity component system, but without a window. It runs
in a terminal, in a test and faster than real time, and it does one thing that games rarely
need: it must be right even when one frame covers an hour.
