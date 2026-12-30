A space flight simulator, after Martin Schweiger's Orbiter.

**Which file do I need?**

- **Mac with an Apple processor:** `…-macos-arm64.dmg`. Open it and drag the app onto *Applications*. macOS stops it at the first start, because nobody has paid Apple for a signature. Open *System Settings*, *Privacy & Security*, and click *Open Anyway*.
- **Windows 10 or 11:** `…-windows-x86_64-setup.exe`. Windows warns of programs that few people have started: click *More info* and *Run anyway*. The `.zip` has the same program without an installer.
- **Debian, Ubuntu and their relatives:** the `.deb` for `amd64` (most computers) or `arm64`. Install it with `sudo apt install ./name-of-the-file.deb`.
- **Other Linux systems:** `…-linux-x86_64.tar.gz` or `…-linux-aarch64.tar.gz`. Unpack it and start `bin/orbiter`.

**The original's files.** The program needs the planets, ships and scenarios of Orbiter and does not contain them. If you have Orbiter 2016 or later, keep it. If not, unpack `Orbiter-x64.zip` from the [releases of the original](https://github.com/orbitersim/orbiter/releases), on any system. The program asks for the folder at its first start.

**How well is it tested?** The program is developed on a Mac. The packages for Windows and Linux were installed and flown by machines, and no person has tried them yet. If something goes wrong, or if it simply works, please [tell us](https://github.com/ldicocco/orbiter-rs/issues).

The [User Manual](https://github.com/ldicocco/orbiter-rs/blob/main/manual/book/Orbiter-rs-User-Manual.pdf) explains the rest, and the [books](https://github.com/ldicocco/orbiter-rs#the-books) explain how the program works. `SHA256SUMS` has the checksums of all files.
