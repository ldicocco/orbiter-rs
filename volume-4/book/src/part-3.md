Orbiter is as rich as it is because of people who never saw its source code. They wrote ships,
instruments and whole space programs as *modules*, small libraries for Windows that the
simulator loads when it starts. Our port cannot load these files. It has to give their authors
something else.

This part looks for it in three places: ships and tools as plugins in Rust, ships and
autopilots as scripts in Lua, and planets as data from the archive that real missions use.
