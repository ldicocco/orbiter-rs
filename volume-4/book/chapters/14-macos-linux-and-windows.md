# Chapter 14 · macOS, Linux and Windows

"It runs on my computer" is where most programs stay. This chapter takes ours to computers that we
have never seen: with other graphics cards, other keyboards, and with an operating system that has
never heard of us and suspects the worst.

The program itself is portable already. Rust and Bevy did that. What is missing is a file that
somebody can download and start, who has no Rust and does not want any. Such a file is called a
package. Every system wants another one, and has its own ideas about whom to trust.

**In this chapter you will learn:**

- what an application is on each of the three systems, and how a script makes one
- what a signature proves, and what it does not
- why a program that was built on a new Linux does not start on an old one
- what the licenses of 456 libraries ask of you
- which digits are the same on every computer, and which are not
- how a server builds and tests everything from one tag, and why it does not publish it

## What the program knows about its system

Nothing. In all the crates of this repository there is not one line that asks "is this Windows?". In
the original, 34 of the 188 source files of the program include `windows.h`.

It is still a program for three systems, because somebody else asks. Bevy opens the window and
chooses the graphics interface: Metal, Direct3D 12 or Vulkan. The library `directories` knows where
settings belong (Chapter 6). The standard library knows what a path is. The rest is a rule: *what
comes from a file of the original goes through one function*. These files are full of names such as
`Textures\Earth.dds`, in any mixture of large and small letters, with the slashes of Windows.
Windows does not care about the letters. A Mac usually does not. Linux does. `Installation::find`
(Volume 1, Chapter 10) looks into the folder and compares the names without regard to case. So the
mistake that only Linux users would have seen cannot happen.

What users get is different everywhere:

| | macOS | Windows | Linux |
|---|---|---|---|
| processors | arm64 | x86-64 | x86-64, arm64 |
| graphics | Metal | Direct3D 12, Vulkan | Vulkan, also in software |
| the package | an app in a `.dmg` | an installer, or a `.zip` | `.deb`, or a `.tar.gz` |
| settings are in | `~/Library/Application Support` | `%APPDATA%` | `~/.config`, `~/.local/share` |
| trust comes from | a signature and Apple's servers | a signature and many users | the one who gave you the package |

`tools/package.py` makes the package for the system on which it runs. It has 500 lines, and we look
at those that teach something. First it builds the program with a profile of its own, `dist`:

- The linker looks at all crates together once more (`lto`), and removes what nobody calls.
- The names of the functions go (`strip`).

On the Mac, 174 megabytes become 87. The compiler needs three minutes on 14 cores for it, so this is
nothing for every day.

## macOS: an app is a folder

An app looks like one thing in the Finder, but it is a folder. Its name ends with `.app`, and its
inside has a fixed structure: the program, an icon, and a list of facts called `Info.plist`.

```python
def make_app(folder: Path) -> Path:
    """An app is a folder with a fixed structure."""
    contents = folder / f"{NAME}.app" / "Contents"
    facts = {
        "CFBundleName": NAME,
        "CFBundleDisplayName": NAME,
        "CFBundleIdentifier": "io.github." + ".".join(HOME.split("/")[-2:]),
        "CFBundleExecutable": "orbiter",
        "CFBundleIconFile": NAME,
        "CFBundlePackageType": "APPL",
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleShortVersionString": VERSION,
        "CFBundleVersion": VERSION,
        "LSApplicationCategoryType": "public.app-category.simulation-games",
        "LSMinimumSystemVersion": OLDEST_MACOS,
        "NSHighResolutionCapable": True,
        "NSPrincipalClass": "NSApplication",
    }
    for part in ["MacOS", "Resources"]:
        (contents / part).mkdir(parents=True)
    (contents / "Info.plist").write_bytes(plistlib.dumps(facts))
    shutil.copy2(PROGRAM, contents / "MacOS" / "orbiter")
    shutil.copy2(PARTS / f"{NAME}.icns", contents / "Resources")
    for name, text in documents().items():
        (contents / "Resources" / name).write_bytes(text)
    app = contents.parent
    run("codesign", "--force", "--sign", "-", "--options", "runtime", app)
    return app
```

The disk image, `.dmg`, is this folder together with a link to *Applications*, so that people see
what to do: drag the one onto the other.

The last command signs the app. A **signature** has two parts. The first is a list of checksums, one
for each piece of the program and for each file beside it. If a single byte changes, the checksum
does not fit, and macOS does not start the program. The second part says *who* made the list, with a
certificate that Apple sells together with an account for developers. We do not have one. `--sign -`
means a signature without a name: the list is there, and nobody vouches for it. Apple's own
processors refuse to run a program without at least this.

What does the system think of such an app? One can ask it:

```text
$ spctl --assess -vv orbiter-rs.app
orbiter-rs.app: rejected
```

This is *Gatekeeper*. It looks at every program that comes from the internet. If the signature has a
name, and if Apple's servers have searched the program for malware and found none (this is called *notarization*),
then it starts. Otherwise the user has to say in the system settings that they want it nevertheless.
The User Manual shows how.

So what does a signature prove? That the program is the one that its maker has packed. It does not
prove that the maker is a good person, or that the program has no mistakes. And without a name, it
only protects against damage on the way.

The option `runtime` in the last line is voluntary. It switches on the *hardened runtime*, with
which a program gives up things that malware likes to do. One of them is to generate machine code
and run it. That is what LuaJIT does, and it would not run here without an exception in the
signature. Our plain Lua only reads its scripts, so nothing is missing: the test at the end of this
chapter flies with this signature. This is the reason we promised in Chapter 11.

There is no package for Macs with processors from Intel. macOS 26 was the last system for them.
Whoever has one can still build the program (Volume 1, Appendix A).

## Linux: which Linux?

There is no one Linux. There are hundreds of them, and they differ in what is there. A program for
all of them must ask for little.

It cannot ask for nothing. Every program on Linux uses the C library, `glibc`. When a function in
there changes its behavior, the library keeps the old one and gives the new one another label, such
as `GLIBC_2.39`. The linker takes the newest one that it finds on *its* system. If you start the
program on an older system, this label is missing, and you read:

```text
version `GLIBC_2.39' not found
```

There is no trick against it, only a rule: *build on the oldest system on which the program has to
run*. Our server uses Ubuntu 22.04 for this. The script reads from the finished program how new the
library must be, and does not guess:

```python
def oldest_glibc() -> str:
    """The oldest C library with all functions that the program calls."""
    asked = re.findall(r"GLIBC_([\d.]+)", output("objdump", "-T", PROGRAM))
    return max(asked, key=lambda version: [int(part) for part in version.split(".")])
```

It compares lists of numbers, and not texts. Exercise 4 asks why. On our own test system, Ubuntu
26.04, the same script writes `Depends: libc6 (>= 2.43)`. This package is as good as the other one,
but no older Ubuntu would install it.

Debian, Ubuntu and their relatives install packages that end with `.deb`. The format is 30 years old
and so simple that we do not need a tool for it. It is an archive with three files: a version
number, a label, and a compressed folder with everything that comes to `/usr`:

```python
def deb(files: dict[str, tuple[bytes, int]], processor: str) -> bytes:
    """A package for Debian and its relatives: an archive with a number, a label and the files."""
    size = sum(len(content) for content, _ in files.values()) // 1024
    control = f"""Package: {NAME}
Version: {VERSION}
Architecture: {processor}
Maintainer: {NAME} <noreply@github.com>
Installed-Size: {size}
Depends: libc6 (>= {oldest_glibc()}), libgcc-s1, libasound2t64 | libasound2, libudev1,
 libvulkan1, libx11-6, libxcursor1, libxi6, libxrandr2, libxkbcommon0, libxkbcommon-x11-0,
 libwayland-client0
Recommends: mesa-vulkan-drivers
Section: games
Priority: optional
Homepage: {HOME}
Description: {SUMMARY}
 Fly from a runway into orbit, to a space station or to the Moon, with real
 physics. The program needs files of the original Orbiter, and asks for them.
"""
    members = {
        "debian-binary": b"2.0\n",
        "control.tar.gz": tar({"control": (control.encode(), 0o644)}, ""),
        "data.tar.gz": tar(files, "usr/"),
    }
    package = b"!<arch>\n"
    for name, content in members.items():
        head = f"{name:16}{now():<12}{0:<6}{0:<6}{'100644':8}{len(content):<10}`\n"
        package += head.encode() + content + b"\n" * (len(content) % 2)
    return package
```

The line `Depends` is the important one. It names what has to be there, and the system installs what
is missing. Without this line the program would end with "cannot open shared object file", and the
user would search the internet for the name of a file. For all other systems there is a `.tar.gz`
with the same folder. Unpack it anywhere, and start `bin/orbiter`.

Linux on ARM is a real target. Small computers and new laptops use it, and so do virtual machines on
ARM Macs. One of our test systems is such a machine, and it has taught us something. The build
worked at once, all tests passed, and the program stopped before the first picture. The machine has
no graphics card, and Vulkan is there only because a library called Mesa computes it with the
processor. Bevy asked this driver what it can do, and asked for all of it. The driver had listed *cooperative
matrices*, which are for machine learning, and refused. We need no such thing, so `orbiter-app` no
longer asks:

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

## Windows: two programs in one

Windows distinguishes two kinds of programs. One kind belongs to a console, a window with text. The
other has windows of its own. If you start a program of the first kind with a double click, Windows
opens a black console behind it, and the program ends when you close it. If you start one of the
second kind in a console, you cannot see what it prints.

Ours is both. Most people want the window. Whoever calls `orbiter --help` wants the text. A program
says which kind it is with a single number in its file. So the package has two copies, and in one of
them the script changes this number:

```python
def without_console(program: bytes) -> bytes:
    """Windows opens a console for every program that says that it is one. This is a copy that says
    it is not: a number in the head of the file is 2 and not 3."""
    WINDOW, CONSOLE = 2, 3
    [head] = struct.unpack_from("<I", program, 0x3C)
    place = head + 0x5C
    if program[head:head + 4] != b"PE\0\0" or program[place] != CONSOLE:
        sys.exit("error: this is not a program with a console")
    return program[:place] + bytes([WINDOW]) + program[place + 1:]
```

`orbiter-rs.exe` is in the start menu, and `orbiter.exe` is for the console. Python does the same
with `python.exe` and `pythonw.exe`.

An installer copies the files, writes a line into the start menu, and knows how to undo both. We use
a free tool for it, *Inno Setup*, and a text of 30 lines, `packaging/setup.iss`. The most important
one is `PrivilegesRequired=lowest`: the program is installed for one person, and nobody has to type
the password of an administrator.

What Gatekeeper is on a Mac, *SmartScreen* is on Windows. It works with a reputation. A program that
many people have downloaded without harm starts at once, and a new one gets a warning. For some
years a more expensive certificate made the warning disappear. Today Microsoft says that no
certificate does this alone. Without one, every new version begins from zero again, and only time
helps.

## What libraries ask for

Our program consists of 456 libraries by other people, and each has a license. When you publish
source code, the licenses are in the source code of the libraries, and nothing is left to do. When
you publish a *program*, you give away copies of these libraries. Nearly all licenses allow that
under one condition: their text and the names of the authors have to come along.

So the script asks Cargo for all libraries that are linked into the program, collects the texts, and
writes them into one file with 16,000 lines, `THIRD-PARTY.txt`. Nobody reads it. It is still a
promise that we have to keep.

And some licenses ask for more. The *GPL* wants the whole program to be under the GPL, too. So
before it packs anything, the script checks the expression of every library:

```python
def allowed(expression: str) -> bool:
    """Whether a license expression such as `(MIT OR Apache-2.0) AND Zlib` can be fulfilled."""
    words = re.findall(r"[()]|[^\s()]+", expression.replace("/", " OR "))

    def either() -> bool:
        result = both()
        while words and words[0] == "OR":
            words.pop(0)
            result = both() or result
        return result

    def both() -> bool:
        result = single()
        while words and words[0] == "AND":
            words.pop(0)
            result = single() and result
        return result

    def single() -> bool:
        word = words.pop(0)
        if word == "(":
            result = either()
            words.pop(0)
            return result
        if words and words[0] == "WITH":
            word = f"{word} {words.pop(0)} {words.pop(0)}"
        return word in WELCOME

    return either()
```

`OR` means that you may choose, and `AND` that you have to fulfill both. One library has
`Apache-2.0 OR GPL-2.0-only`. A search for the letters `GPL` would give a false alarm, and this
function does not. Twelve libraries have the *MPL*, most of them for reading sound files. It asks
that people can get the source of the *library*, with all changes. We have changed nothing, and the
list says where it is.

The original's files, its planets and ships, are not in the package. They would double the work of
keeping them right, and people who fly already have them.

## The same digits

In Volume 1, Chapter 4, we compared our results with those of the original, and allowed small
differences. We said that every system has a sine of its own. How different are they?

The standard for floating-point numbers, IEEE 754, says exactly what `+`, `-`, `*`, `/` and the
square root have to give: the number nearest to the true result. For sine, cosine and the
exponential function it only recommends this. They come from the library of the system, and its
authors choose between speed and the last digit.

To see which results are the nearest ones, we need better ones. Two `f64` can hold one number with
32 digits, if the second one has what does not fit into the first:

```rust
/// A number as the sum of a large part and a small one. It has 32 digits instead of 16.
#[derive(Clone, Copy, Debug, Default)]
pub struct Double(pub f64, pub f64);

impl Double {
    /// Two parts as they should be: the first is the number nearest to their sum.
    pub fn new(large: f64, small: f64) -> Self {
        let sum = large + small;
        Self(sum, small - (sum - large))
    }
}

impl Add for Double {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        let sum = self.0 + other.0;
        let part = sum - self.0;
        let lost = (self.0 - (sum - part)) + (other.0 - part);
        Self::new(sum, lost + self.1 + other.1)
    }
}

impl Mul<f64> for Double {
    type Output = Self;
    fn mul(self, factor: f64) -> Self {
        let product = self.0 * factor;
        let lost = self.0.mul_add(factor, -product);
        Self::new(product, lost + self.1 * factor)
    }
}

impl Div<f64> for Double {
    type Output = Self;
    fn div(self, divisor: f64) -> Self {
        let ratio = self.0 / divisor;
        let rest = ratio.mul_add(-divisor, self.0) + self.1;
        Self::new(ratio, rest / divisor)
    }
}
```

The tricks in there are old. After `sum = a + b`, one can compute exactly what was lost, with a few
more additions. And `mul_add` multiplies and adds with a single rounding, so it finds what a
multiplication has lost. With such numbers we add up the series of the three functions:

```rust
/// The numbers nearest to sin x, cos x and exp x, for x from 0 to 1.
pub fn nearest(x: f64) -> [f64; 3] {
    let [mut sin, mut cos, mut exp] = [Double::default(); 3];
    let mut term = Double(1.0, 0.0);
    for power in 0..30 {
        if power > 0 {
            term = term * x / f64::from(power);
        }
        exp = exp + term;
        let sum = if power % 2 == 0 { &mut cos } else { &mut sin };
        let is_positive = power % 4 < 2;
        *sum = *sum + if is_positive { term } else { -term };
    }
    [sin, cos, exp].map(|sum| sum.0)
}
```

Now a hundred thousand numbers, on every system that we have:

```text
not the nearest number, in %      sin      cos      exp    + - * / and roots
macOS, arm64                    4.284    5.006    0.152    1795f67a6181e6e3
Linux, arm64 (glibc 2.43)       0.197    0.060    0.090    1795f67a6181e6e3
Linux, x86-64 (glibc 2.43)      0.197    0.060    0.090    1795f67a6181e6e3
Windows, x86-64                 3.680    4.451    0.452    1795f67a6181e6e3
```

Two lessons are in this table. The first is good. The checksum in the last column is the same
everywhere: it covers all bits of half a million additions, multiplications, divisions and roots.
Whoever computes only with these gets the same digits on every computer.

The second is a warning. The sines are not the same. They are never wrong by more than one unit of
the last place, but not always in the same places. It is the library that decides, and not the
processor: the two machines with Linux have different processors and the same library, and all their
sines are equal to the last bit. A flight calls them a thousand times, and the differences grow
(Volume 1, Chapter 3). That is why the golden files have tolerances, why 25 of the examples in these
books say in their first line which digits depend on the system, and why a recording stores where a
ship was, and not which keys were pressed (Chapter 8).

Exercise 5 shows a way out: a sine of our own. It is not even worse than that of the Mac. Then a
flight would end at the same place everywhere. We have not taken this way, because the libraries
under our program call the system's functions, too, and because nobody has asked for it yet.

## One tag, eight files

A release that somebody builds on their laptop depends on this laptop. Which compiler was it? Was
everything saved? Nobody knows a year later. So a server does it, and it begins with an empty disk
each time. The order is in `.github/workflows/packages.yml`, and what starts it is a *tag*, a name
for one state of the source:

![From a tag to the downloads. Four machines build the packages, others install them, and a person publishes the draft.](../images/ch14-release.svg)

The interesting part is the test. The script has the option `--test`, and then it does what a user
does. It mounts the disk image and copies the app. It unpacks the archive, or runs the installer.
The folder is called "a user's folder", with an apostrophe and a space, because such names have
broken many programs. Then it asks which libraries the program needs that a fresh system does not
have:

```python
def foreign(program: Path) -> list[str]:
    """Libraries that a fresh system does not have."""
    if platform.system() == "Darwin":
        names = re.findall(r"^\s+(\S+) \(", output("otool", "-L", program), re.MULTILINE)
        return [name for name in names if not name.startswith(("/usr/lib/", "/System/"))]
    if platform.system() == "Linux":
        return [line.strip() for line in output("ldd", program).splitlines() if "not found" in line]
    return []
```

On a computer for developers there is always more installed than on others. This function finds it
out before the first user does. At last, the program says its version, and flies for ten seconds at
the space station. On Linux another machine with a newer system installs the `.deb` with `apt`,
flies a minute and removes it again.

The last step makes a *draft* of a release, with checksums and a text that says which file is for
whom. It does not publish it. A server can test that a program starts. Whether it is good enough to
be given to people is a question for a person.

## What to test where

| Test | Server | Virtual machine | Real computer |
|---|---|---|---|
| physics against the golden files, on each processor | ✓ | ✓ | ✓ |
| installation on a fresh system | ✓ | ✓ | |
| a picture, computed without a graphics card | ✓ | ✓ | |
| speed, sound, controllers, displays with a high resolution | | | ✓ |
| the warnings of Gatekeeper and SmartScreen | | ✓ | ✓ |

For the third row, the tests make three pictures on each system and keep them. GitHub's machines
with Linux and Windows have no graphics card. On Linux, Mesa computes the picture, and on Windows a
part of Direct3D named *WARP*. This is the first time that we see our program on Windows:

![Saturn on a computer with Windows. It has no graphics card, so the processor has drawn the picture.](../images/screens/ch14-windows.png)

Its two processor cores needed more than two minutes for the forty frames up to this one. The first
attempt gave no picture at all. The program had asked for all its frames in less than half a minute
and left, long before its picture was drawn. Now it waits for each frame, and quits when the picture
is saved.

## In Orbiter

The original is made for Windows and Visual Studio. Windows is not only in its source files but also
in its interface for plugins: the types `HWND`, `HDC` and `HINSTANCE` are in eight of its header
files, so every ship and every MFD that people have written depends on them. Its dialogs are
resources of Windows, and its renderers use Direct3D. That is the reason why this project is a port
to new shapes, and not a translation.

Its releases are `.zip` files without an installer. The program writes into its own folder, so it
has to be in a place where this is allowed. For us this has an advantage. The file can be unpacked
on every system, and then it has everything that we need. It does not matter that the programs in it
do not run.

## At work

```sh
python3 tools/package.py --test
```

- This builds the packages for your system, installs them in an empty folder and flies.
- `python3 tools/package.py --icons` draws the icon in all sizes again, from one drawing.
- On the page *Actions* of the repository, *Packages* can be started by hand. The files stay there
  for two weeks. Nobody needs a tag to try it.
- `tools/test_on.sh user@host --window` copies the source to another machine and runs all tests
  there.

## How we know

- Every change runs all tests on Linux, macOS and Windows, and makes three pictures there.
- The packages are installed and flown before anybody can download them.
- A library with a license that we have not looked at stops the script.
- A test looks for the original's files in the wrong case, with the wrong slashes.
- `ch14_digits` has the same checksum on every system. If a compiler ever changes the order of an
  addition, we will know.

## What it leaves out

- **Signatures with a name.** They need an account and money every year, on both systems. The script
  has one place where an identity would go. We have not tried it.
- **Flatpak, Snap, AppImage and the stores.** Most of them put a program into a cage that sees only
  its own files. The original's files are somewhere else.
- **Updates.** The program does not look for a new version, and tells nobody that you use it.
- **A person with Windows.** Machines have run it there. No human has flown it yet.
- **An icon in the `.exe` file itself.** Only the start menu shows it.

## Summary

- Ask for the system in one place, or let a library do it. All names from old files go through one
  function.
- An app for macOS is a folder, a `.deb` is an archive, and an installer is a script. None of them
  is magic.
- A signature proves who has packed a program, and that nobody has changed it since. It does not
  prove that it is good.
- On Linux, build on the oldest system on which the program has to run.
- Who gives away a program gives away its libraries. Their licenses come along.
- `+`, `*`, `/` and roots are the same everywhere. A sine is not.
- A server builds, installs and tests. A person publishes.

## Exercises

1. **What does it prove?** Beside each release is a file with checksums. Somebody breaks into the
   page and replaces a package. Does the file help? Would a signature with a name help?
   *Hint:* what else can the burglar replace?
2. **Which licenses?** `allowed` gets these three: `MIT OR GPL-3.0-only`, `MIT AND GPL-3.0-only`,
   and `MIT OR Zlib AND GPL-3.0-only`. What does it say, and which rule decides the third?
   *Hint:* follow the calls: which function looks for `AND`, and who calls it?
3. **Open a package.** Write a function that lists the files in an archive such as a `.deb`: names
   and sizes. The script above shows the format.
   *Hint:* the head of each file has 60 bytes, and everything begins at an even place.
4. **The newest version.** The script turns `2.35` into a list of numbers before it compares. What
   would happen with the texts `2.4`, `2.17` and `2.35`?
   *Hint:* how does a dictionary sort?
5. **A sine for all.** Write a sine for numbers from 0 to 1 that needs only `+`, `*` and `/`, so
   that it gives the same bits everywhere. How often does it miss the nearest number?
   *Hint:* use the series, and begin with the smallest term. Seventeen is a good power to end with.
