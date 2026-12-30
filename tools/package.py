#!/usr/bin/env python3
"""Packs the simulator for people who do not build programs (Volume 4, Chapter 14).

    python3 tools/package.py                    build it, and make the packages for this system
    python3 tools/package.py --test             the same, then install them in an empty folder and fly
    python3 tools/package.py --test --no-build  only the second part, with the packages that are there
    python3 tools/package.py --icons            draw the icons again (on a Mac, with rsvg-convert)

The packages go to target/packages/:

    macOS      orbiter-rs-VERSION-macos-arm64.dmg
    Linux      orbiter-rs-VERSION-linux-ARCH.tar.gz and orbiter-rs_VERSION_ARCH.deb
    Windows    orbiter-rs-VERSION-windows-x86_64.zip, and -setup.exe if Inno Setup is there

A package has the program, its licenses and an icon. It has no files of the original Orbiter: the
program asks for them. The signature of the Mac app is one without a name (`codesign --sign -`).
"""

from __future__ import annotations

import argparse
import gzip
import io
import json
import os
import platform
import plistlib
import re
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PARTS = ROOT / "packaging"
OUT = ROOT / "target" / "packages"
PROGRAM = ROOT / "target" / "dist" / ("orbiter.exe" if os.name == "nt" else "orbiter")
WORKSPACE = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
VERSION = WORKSPACE["package"]["version"]
HOME = WORKSPACE["package"]["repository"]
NAME = "orbiter-rs"
SUMMARY = "A space flight simulator, after Martin Schweiger's Orbiter"
OLDEST_MACOS = "13.0"

# The licenses that a library may have if it goes into the program. None of them asks anything of
# our own code. MPL-2.0 asks for the source of the library itself, and the list says where it is.
WELCOME = {
    "0BSD", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause",
    "BSL-1.0", "CC0-1.0", "ISC", "MIT", "MIT-0", "MPL-2.0", "OFL-1.1", "Ubuntu-font-1.0",
    "Unicode-3.0", "Unlicense", "Zlib",
}


def run(*command: str | Path, **options) -> subprocess.CompletedProcess:
    return subprocess.run([str(word) for word in command], check=True, **options)


def output(*command: str | Path) -> str:
    return run(*command, capture_output=True, text=True, encoding="utf-8").stdout


def now() -> int:
    """The date in all packages: that of the last commit, so that two packages of the same source
    differ only where the compiler makes a difference."""
    try:
        return int(output("git", "-C", ROOT, "log", "-1", "--format=%ct"))
    except (OSError, subprocess.CalledProcessError):
        return int(time.time())


# The licenses

# ANCHOR: licenses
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
# ANCHOR_END: licenses


def libraries() -> list[dict]:
    """Everything that Cargo links into the program, and nothing that only helps to build it."""
    host = re.search(r"host: (\S+)", output("rustc", "-vV"))[1]
    told = json.loads(output("cargo", "metadata", "--format-version", "1", "--locked",
                             "--filter-platform", host, "--manifest-path", ROOT / "Cargo.toml"))
    packages = {package["id"]: package for package in told["packages"]}
    nodes = {node["id"]: node for node in told["resolve"]["nodes"]}
    waiting = [id for id, package in packages.items() if package["name"] == "orbiter-app"]
    found = set(waiting)
    while waiting:
        for needed in nodes[waiting.pop()]["deps"]:
            linked = any(kind["kind"] is None for kind in needed["dep_kinds"])
            if linked and needed["pkg"] not in found:
                found.add(needed["pkg"])
                waiting.append(needed["pkg"])
    others = [packages[id] for id in found if packages[id]["source"]]
    return sorted(others, key=lambda package: (package["name"], package["version"]))


def third_party() -> str:
    """The names and the licenses of all libraries, each text once."""
    names = re.compile(r"(licen[sc]e|copying|copyright|notice|unlicense|ofl|ufl)", re.IGNORECASE)
    texts: dict[str, list[str]] = {}
    lines = []
    for package in libraries():
        title = f"{package['name']} {package['version']}"
        license = package["license"] or "see its text below"
        if package["license"] and not allowed(package["license"]):
            sys.exit(f"error: {title} has the license {package['license']}")
        source = package["repository"] or f"https://crates.io/crates/{package['name']}"
        lines.append(f"{title:42} {license}\n{'':42} {source}")
        folder = Path(package["manifest_path"]).parent
        files = [file for file in folder.rglob("*") if file.is_file() and names.match(file.name)
                 and file.suffix.lower() in {"", ".md", ".txt", ".apache", ".mit"}]
        for file in sorted(files):
            text = file.read_text(encoding="utf-8", errors="replace").strip()
            users = texts.setdefault(text, [])
            if title not in users:
                users.append(title)
    parts = [f"The libraries in {NAME} {VERSION}, their licenses, and where their source is.",
             "\n".join(lines)]
    for text, users in texts.items():
        parts += ["=" * 78, "\n".join(users), "-" * 78, text]
    return "\n\n".join(parts) + "\n"


READ_ME = f"""{NAME} {VERSION}
{SUMMARY}

The program needs files of the original Orbiter: planets, ships, scenarios. It does not contain
them. If you have an installation of Orbiter 2016 or later, keep it. If not, get the file
Orbiter-x64.zip from https://github.com/orbitersim/orbiter/releases and unpack it. This works on
every system, because nothing in it has to run. At the first start, tell the program the name of
this folder.

The User Manual, the books and the source: {HOME}
"""


def documents() -> dict[str, bytes]:
    """The texts in every package."""
    ours = {name: (ROOT / name).read_bytes()
            for name in ["LICENSE-MIT", "LICENSE-APACHE", "LICENSE-ORBITER"]}
    return ours | {"THIRD-PARTY.txt": third_party().encode(), "README.txt": READ_ME.encode()}


# macOS

# ANCHOR: app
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
# ANCHOR_END: app


def hdiutil(*words: str | Path) -> None:
    """Works on disk images. macOS looks into new files by itself, and as long as it does, this
    program may say "Resource busy". So it gets more than one chance."""
    for pause in [5, 10, 20, 40]:
        try:
            run("hdiutil", *words)
            return
        except subprocess.CalledProcessError:
            print(f"hdiutil {words[0]} failed; again in {pause} seconds", flush=True)
            time.sleep(pause)
    run("hdiutil", *words)


def pack_macos() -> list[Path]:
    image = OUT / f"{NAME}-{VERSION}-macos-{platform.machine()}.dmg"
    with tempfile.TemporaryDirectory() as folder:
        # Such a folder is only for its owner, and the disk would be, too.
        os.chmod(folder, 0o755)
        make_app(Path(folder))
        # People drag the app onto this folder.
        (Path(folder) / "Applications").symlink_to("/Applications")
        hdiutil("create", "-ov", "-volname", f"{NAME} {VERSION}",
                "-srcfolder", folder, "-format", "UDZO", image)
    return [image]


# Linux

DESKTOP = f"""[Desktop Entry]
Type=Application
Name={NAME}
Comment={SUMMARY}
Exec=orbiter
Icon={NAME}
Categories=Game;Simulation;Education;Science;
Terminal=false
"""


def tree() -> dict[str, tuple[bytes, int]]:
    """Where things are in a system with Linux, below /usr or a folder like it."""
    share = {
        f"share/applications/{NAME}.desktop": DESKTOP.encode(),
        f"share/icons/hicolor/256x256/apps/{NAME}.png": (PARTS / f"{NAME}-256.png").read_bytes(),
        f"share/icons/hicolor/scalable/apps/{NAME}.svg": (PARTS / f"{NAME}.svg").read_bytes(),
    }
    share |= {f"share/doc/{NAME}/{name}": text for name, text in documents().items()}
    files = {"bin/orbiter": (PROGRAM.read_bytes(), 0o755)}
    return files | {name: (text, 0o644) for name, text in sorted(share.items())}


def tar(files: dict[str, tuple[bytes, int]], prefix: str) -> bytes:
    """A compressed archive that belongs to root, with a folder before its files."""
    packed = io.BytesIO()
    date = now()
    with (gzip.GzipFile(fileobj=packed, mode="wb", mtime=date) as stream,
          tarfile.open(fileobj=stream, mode="w", format=tarfile.GNU_FORMAT) as archive):
        folders: set[str] = set()
        for name, (content, mode) in files.items():
            path = f"{prefix}{name}"
            above = [str(folder) for folder in reversed(Path(path).parents)][1:]
            for folder in above:
                if folder not in folders:
                    folders.add(folder)
                    entry = tarfile.TarInfo(f"./{folder}/")
                    entry.type, entry.mode, entry.mtime = tarfile.DIRTYPE, 0o755, date
                    entry.uname = entry.gname = "root"
                    archive.addfile(entry)
            entry = tarfile.TarInfo(f"./{path}")
            entry.size, entry.mode, entry.mtime = len(content), mode, date
            entry.uname = entry.gname = "root"
            archive.addfile(entry, io.BytesIO(content))
    return packed.getvalue()


# ANCHOR: glibc
def oldest_glibc() -> str:
    """The oldest C library with all functions that the program calls."""
    asked = re.findall(r"GLIBC_([\d.]+)", output("objdump", "-T", PROGRAM))
    return max(asked, key=lambda version: [int(part) for part in version.split(".")])
# ANCHOR_END: glibc


# ANCHOR: deb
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
# ANCHOR_END: deb


def pack_linux() -> list[Path]:
    files = tree()
    machine = platform.machine()
    processor = {"x86_64": "amd64", "aarch64": "arm64"}[machine]
    archive = OUT / f"{NAME}-{VERSION}-linux-{machine}.tar.gz"
    archive.write_bytes(tar(files, f"{NAME}-{VERSION}/"))
    package = OUT / f"{NAME}_{VERSION}_{processor}.deb"
    package.write_bytes(deb(files, processor))
    return [archive, package]


# Windows

# ANCHOR: subsystem
def without_console(program: bytes) -> bytes:
    """Windows opens a console for every program that says that it is one. This is a copy that says
    it is not: a number in the head of the file is 2 and not 3."""
    WINDOW, CONSOLE = 2, 3
    [head] = struct.unpack_from("<I", program, 0x3C)
    place = head + 0x5C
    if program[head:head + 4] != b"PE\0\0" or program[place] != CONSOLE:
        sys.exit("error: this is not a program with a console")
    return program[:place] + bytes([WINDOW]) + program[place + 1:]
# ANCHOR_END: subsystem


def pack_windows() -> list[Path]:
    name = f"{NAME}-{VERSION}-windows-x86_64"
    program = PROGRAM.read_bytes()
    files = {"orbiter.exe": program, f"{NAME}.exe": without_console(program),
             f"{NAME}.ico": (PARTS / f"{NAME}.ico").read_bytes()} | documents()
    archive = OUT / f"{name}.zip"
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as packed:
        for file, content in files.items():
            packed.writestr(f"{NAME}-{VERSION}/{file}", content)
    compiler = Path(os.environ.get("ProgramFiles(x86)", "")) / "Inno Setup 6" / "ISCC.exe"
    if not compiler.exists():
        print("there is no Inno Setup here, so there is no installer")
        return [archive]
    with tempfile.TemporaryDirectory() as folder:
        for file, content in files.items():
            (Path(folder) / file).write_bytes(content)
        run(compiler, "/Qp", f"/DVersion={VERSION}", f"/DFiles={folder}", f"/DHome={HOME}",
            f"/O{OUT}", f"/F{name}-setup", PARTS / "setup.iss")
    return [archive, OUT / f"{name}-setup.exe"]


# The test

def installed(package: Path, folder: Path) -> list[Path]:
    """Installs a package as a user would, but into this folder. Returns the programs."""
    if package.suffix == ".dmg":
        disk = folder / "disk"
        hdiutil("attach", "-nobrowse", "-readonly", "-mountpoint", disk, package)
        try:
            run("ditto", disk / f"{NAME}.app", folder / f"{NAME}.app")
        finally:
            hdiutil("detach", disk)
        run("codesign", "--verify", "--deep", "--strict", folder / f"{NAME}.app")
        return [folder / f"{NAME}.app" / "Contents" / "MacOS" / "orbiter"]
    if package.suffix == ".deb":
        run("dpkg-deb", "--extract", package, folder)
        return [folder / "usr" / "bin" / "orbiter"]
    if package.name.endswith("setup.exe"):
        run(package, "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", f"/DIR={folder}")
        return [folder / "orbiter.exe", folder / f"{NAME}.exe"]
    shutil.unpack_archive(package, folder)
    inside = folder / f"{NAME}-{VERSION}"
    if os.name == "nt":
        return [inside / "orbiter.exe", inside / f"{NAME}.exe"]
    return [inside / "bin" / "orbiter"]


# ANCHOR: foreign
def foreign(program: Path) -> list[str]:
    """Libraries that a fresh system does not have."""
    if platform.system() == "Darwin":
        names = re.findall(r"^\s+(\S+) \(", output("otool", "-L", program), re.MULTILINE)
        return [name for name in names if not name.startswith(("/usr/lib/", "/System/"))]
    if platform.system() == "Linux":
        return [line.strip() for line in output("ldd", program).splitlines() if "not found" in line]
    return []
# ANCHOR_END: foreign


def fly(program: Path, folder: Path) -> None:
    """The first minute of a user who has nothing yet, and a flight."""
    env = {key: text for key, text in os.environ.items() if not key.startswith("ORBITER")}
    env["ORBITER_HOME"] = str(folder / "home")
    told = run(program, "--version", capture_output=True, text=True, env=env, cwd=folder).stdout
    # The copy without a console says nothing, but it works.
    if told.split() != [NAME, VERSION] and program.stem != NAME:
        sys.exit(f"error: {program} says that it is {told!r}")
    data = ROOT / "data"
    if not (data / "Config" / "Sol.cfg").exists():
        print("  there is no data/, so nothing flies")
        return
    saved = folder / "saved.scn"
    run(program, "--data", data, "-s", "Delta-glider/Docked at ISS", "--headless", "-f", "0.05",
        "-t", "10", "--save", saved, env=env, cwd=folder, stdout=subprocess.DEVNULL)
    if "GL-01:DeltaGlider" not in saved.read_text(encoding="utf-8"):
        sys.exit("error: the flight has no glider at its end")


def test(packages: list[Path]) -> None:
    for package in packages:
        with tempfile.TemporaryDirectory() as folder:
            place = Path(folder).resolve() / "a user's folder"
            place.mkdir()
            for program in installed(package, place):
                if missing := foreign(program):
                    sys.exit(f"error: {package.name} needs {', '.join(missing)}")
                fly(program, place)
            remover = place / "unins000.exe"
            if remover.exists():
                run(remover, "/VERYSILENT", "/SUPPRESSMSGBOXES")
        print(f"{package.name}: installed, and it flies")


# The icons

def draw_icons() -> None:
    """Makes the pictures that each system wants from the drawing."""
    drawing = PARTS / f"{NAME}.svg"

    def picture(size: int, file: Path) -> bytes:
        run("rsvg-convert", "-w", str(size), drawing, "-o", file)
        return file.read_bytes()

    picture(256, PARTS / f"{NAME}-256.png")
    with tempfile.TemporaryDirectory(suffix=".iconset") as folder:
        for size in [16, 32, 128, 256, 512]:
            picture(size, Path(folder) / f"icon_{size}x{size}.png")
            picture(2 * size, Path(folder) / f"icon_{size}x{size}@2x.png")
        run("iconutil", "-c", "icns", folder, "-o", PARTS / f"{NAME}.icns")
        sizes = [16, 32, 48, 256]
        pictures = [picture(size, Path(folder) / "one.png") for size in sizes]
    # An .ico file is a list of pictures with a table in front. A size of 256 is written as 0.
    place = 6 + 16 * len(sizes)
    icon = struct.pack("<3H", 0, 1, len(sizes))
    for size, content in zip(sizes, pictures):
        icon += struct.pack("<4B2H2I", size % 256, size % 256, 0, 0, 1, 32, len(content), place)
        place += len(content)
    (PARTS / f"{NAME}.ico").write_bytes(icon + b"".join(pictures))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--test", action="store_true", help="install the packages and fly")
    parser.add_argument("--no-build", action="store_true", help="take the packages that are there")
    parser.add_argument("--icons", action="store_true", help="only draw the icons")
    options = parser.parse_args()
    if options.icons:
        draw_icons()
        return 0
    if options.no_build:
        packages = sorted(file for file in OUT.glob(f"{NAME}*") if VERSION in file.name)
    else:
        env = os.environ | {"MACOSX_DEPLOYMENT_TARGET": OLDEST_MACOS}
        run("cargo", "build", "--profile", "dist", "--locked", "-p", "orbiter-app", cwd=ROOT, env=env)
        shutil.rmtree(OUT, ignore_errors=True)
        OUT.mkdir(parents=True)
        pack = {"Darwin": pack_macos, "Linux": pack_linux, "Windows": pack_windows}
        packages = pack[platform.system()]()
    if not packages:
        sys.exit("error: there are no packages")
    for package in packages:
        print(f"{package.relative_to(ROOT)}: {package.stat().st_size / 1e6:.0f} MB")
    if options.test:
        test(packages)
    return 0


if __name__ == "__main__":
    sys.exit(main())
