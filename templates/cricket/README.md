# The Cricket: a template for your own ship

A small ship with an engine, a hatch and an air lock. Chapter 10 of Volume 4 of
[*Falling Around the World*](../../volume-4/README.md) explains it.

```sh
cargo run --release -p cricket -- --scenario "Cricket/First flight"
```

You need the files of the original Orbiter for the Earth and the station, as for the simulator
itself: see the [User Manual](../../manual/README.md).

| File | What it is |
|---|---|
| [`add-on/Config/Vessels/Cricket.toml`](add-on/Config/Vessels/Cricket.toml) | the ship file: masses, engines, the hatch |
| [`add-on/Meshes/Cricket.msh`](add-on/Meshes/Cricket.msh) | the shape, made by [`src/bin/shape.rs`](src/bin/shape.rs) |
| [`add-on/Scenarios/Cricket`](add-on/Scenarios/Cricket) | a flight that begins near the International Space Station |
| [`src/main.rs`](src/main.rs) | what no file can say: the air in the lock |

## Your own ship

1. Copy this folder, and choose another name for the package, the module and the ship file.
2. If your folder is not in this repository, replace the lines with `workspace = true` in
   `Cargo.toml` by the dependencies that the comment there shows, and remove `[lints]`.
3. Change the ship file first. `cargo test` says whether it can be read.
4. If the ship file is enough, you need no program: copy the folder `add-on` into the folder
   `Add-ons` of the simulator, and leave out the line `module`.

An add-on does not have to be a ship. A folder with textures, scenarios or a base works in the
same way, and its files come before those of the original.

Do not put files of the original into your add-on. They belong to their authors.
