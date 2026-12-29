# Contributing

Thank you for your interest. The project is young, and the most useful contributions are small.

- **You found a mistake** in the physics, the text or a figure: open an issue. Say which chapter
  or function, what you expected, and why.
- **You know Orbiter well:** compare the user manual with your experience, and tell us where the
  port behaves differently.
- **You have Linux or Windows:** run the tests and the simulator and report what happens.
- **You want to port something:** open an issue first, because a chapter of the book belongs to
  it. [PORTING.md](PORTING.md) has the rules. The one about licenses is strict: nothing from
  Orbiter's Direct3D 9 client may be used here.

## Before a pull request

```sh
cargo fmt --all
cargo clippy -p orbiter-core -p orbiter-golden -p orbiter-sim -p 'volume-*' -p figures --all-targets
cargo clippy -p orbiter-view -p orbiter-app --all-targets
cargo test -p orbiter-core -p orbiter-golden -p orbiter-sim -p 'volume-*' -p orbiter-view -p orbiter-app
python3 tools/upstream.py check
python3 tools/run_examples.py
python3 tools/build_book.py check
```

If you change code that a chapter shows, or a chapter, or a figure, rebuild the generated files
with `python3 tools/build_book.py all` and commit them too.
[tools/AUTHORING.md](tools/AUTHORING.md) explains how the books are written.

By contributing you agree that your code is licensed under MIT or Apache-2.0 and your text under
CC BY-NC-SA 4.0, like the rest.
