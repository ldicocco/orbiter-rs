# Chapter 14 · macOS, Linux and Windows

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Volume 1, Appendix A; Chapters 6, 10 and 11. *Orbiter:* none; the original runs
> on Windows only. *Programs:* `.github/workflows/`, `tools/`.

"It runs on my computer" is where most programs stay. This chapter takes ours to computers that
we have never seen: with other graphics cards, other keyboards, and with an operating system
that has never heard of us and suspects the worst.

Rust and Bevy make the program itself portable. The rest is work that nobody sees when it is done
well.

**In this chapter you will learn:**

- what an application is on each of the three systems
- why systems want signatures, and what a signature proves
- how a server builds everything from one tag
- which tests need a real computer, and which do not

## One tag, four builds

![From a tag to the downloads. Every step runs on a server, so that no release depends on somebody's laptop.](../images/ch14-release.svg)

| | macOS | Windows | Linux |
|---|---|---|---|
| processors | arm64, x86-64 | x86-64 | x86-64, arm64 |
| graphics | Metal | Direct3D 12, Vulkan | Vulkan, also in software |
| what a user gets | an app in a `.dmg` | an installer | `.tar.gz`, `.deb`, AppImage |
| data | `~/Library/Application Support` | `%APPDATA%` | `~/.local/share` |
| trust comes from | signature and notarization | signature | the package, checksums |

The program knows the paths through one function (Appendix C), and nothing else in the code asks
on which system it runs.

## macOS

An app is a folder with a fixed structure: the program, the icon, a list of facts called
`Info.plist`. A *universal binary* contains the program twice, for Apple's own processors and for
those of Intel; `lipo` joins the two. Apple has announced that macOS 26 is the last version for
Macs with Intel processors. We decide with the release whether the second half is still worth its
size.

A program from the internet is stopped by *Gatekeeper* unless it is signed and *notarized*:
Apple's servers have looked at it and found no known malware. This needs a paid developer
account. It also needs the *hardened runtime*, which forbids things that malware likes to do, and
two of them concern us:

- generating code at run time, which LuaJIT and most WebAssembly runtimes do (Chapters 10 and 11)
- loading libraries that somebody else has signed

Each can be allowed with an entry in the signature. It is one more reason to prefer plain Lua and
plugins that are compiled in.

## Windows

Windows needs an installer, or a folder that simply works. *SmartScreen* warns of programs that few
people have started so far; a signature helps, and time does (check the current rules). The
original's users are here, with their data: the program should find an installed Orbiter and
offer to use its textures.

Paths deserve a test of their own. The original's files contain names such as
`Textures\Earth.dds` in any mixture of large and small letters. Windows does not care. Linux
does. All names from such files go through one function that searches without regard to case.

## Linux

There is no one Linux. A program that was built on a new system does not start on an older one,
because it asks for newer versions of the C library. So we build on the oldest system that we
want to support. Sound, controllers and windows need libraries that not every system has, and the
package lists them.

Linux on ARM is a real target: small computers and new laptops use it, and so do virtual machines
on ARM Macs. One of our test systems is such a machine, with Ubuntu for arm64.

It has already taught us something. The build worked at once, all tests passed, and the program
stopped before the first picture. The machine has no graphics card, and Vulkan is there only
because a library called Mesa computes it with the processor. Bevy asked this driver what it
can do, and asked for all of it. The driver had listed *cooperative matrices*, which are for
machine learning, and refused. We need no such thing, so `orbiter-app` no longer asks:

```rust
/// Bevy's renderer without wgpu's experimental features.
///
/// By default Bevy asks for everything that the graphics driver lists. Mesa's software
/// driver, which virtual machines use, lists cooperative matrices, a feature for machine
/// learning, and then refuses to start with them (Mesa 26.2, wgpu 30).
fn renderer() -> RenderPlugin {
    RenderPlugin {
        render_creation: WgpuSettings {
            disabled_features: Some(WgpuFeatures::all_experimental_mask()),
            ..default()
        }
        .into(),
        ..default()
    }
}
```

A program should ask for what it needs, not for what there is.

## What to test where

| Test | Server | Virtual machine | Real computer |
|---|---|---|---|
| physics against the golden files, on each processor | ✓ | ✓ | |
| the program starts, loads, draws one picture | software renderer | ✓ | ✓ |
| installation on a fresh system | ✓ | ✓ | |
| speed, sound, controllers, high-resolution displays | | | ✓ |
| Gatekeeper and SmartScreen | | ✓ | ✓ |

The first line is not a formality. Processors agree on addition and multiplication, bit by bit.
They need not agree on `sin` and `exp`, which come from a library. This is why golden files have
tolerances, and a recording made on one system is played as states and not as inputs (Chapter 8).

## In Orbiter

The original is made for Windows and Visual Studio, and its own description still calls it a 32-bit
application. Its Windows parts are everywhere: `HWND` in the interface for plugins, Direct3D in the renderer,
dialogs as resources. That is the reason why this project is a port to new shapes and not a
translation.

## At work

A tag `v0.x` creates a release. The page of the release tells users what to download, in one
sentence for each system.

## Open questions

- An app store, or Flatpak? Both restrict access to files, and the user's Orbiter data is
  somewhere else.
- Who tests on Windows between releases, if nobody who develops uses it?
