#!/usr/bin/env python3
"""Measures how long frames and steps take, and writes the tables of Volume 4, Chapter 13.

    python3 tools/measure.py                 all tables, about fifteen minutes
    python3 tools/measure.py frames parts    only these

The tables go to volume-4/code/measured/. They are true for one computer on one day, so
their first line names the computer, and no test compares them.

Every program runs in several rounds, in turn with the others, and the fastest run counts:
everything else that a computer does can only make a program slower. A picture is made
without a window, as fast as possible, and the renderer waits for the graphics processor
after each one (`--times`). Leave the computer alone meanwhile, and keep it awake (on a Mac with
`caffeinate -is` in front of the command): if it saves power, all times are longer.
"""

from __future__ import annotations

import argparse
import os
import platform
import subprocess
import sys
import tempfile
from pathlib import Path

import volumes

OUT = volumes.get("4").dir / "code" / "measured"
RELEASE = volumes.ROOT / "target" / "release"
SCENES = ["Delta-glider/Docked at ISS", "Delta-glider/Cape Canaveral"]
FRAMES = 600
SMALL = ["window.width=320", "window.height=180"]
CARD = "the graphics processor"


def computer() -> str:
    """The processor and the system."""
    if platform.system() == "Darwin":
        ask = ["sysctl", "-n", "machdep.cpu.brand_string"]
        chip = subprocess.run(ask, capture_output=True, text=True, check=True).stdout.strip()
        return f"{chip}, macOS {platform.mac_ver()[0]}"
    chip = platform.processor()
    info = Path("/proc/cpuinfo")
    if info.exists():
        names = [line for line in info.read_text().splitlines() if line.startswith("model name")]
        chip = names[0].split(":")[1].strip() if names else chip
    return f"{chip}, {platform.system()} {platform.release()}"


def build(*what: str) -> None:
    subprocess.run(["cargo", "build", "--quiet", "--release", *what], cwd=volumes.ROOT, check=True)


def example(name: str) -> str:
    """What a program says about its times. The rest of its output is the same everywhere."""
    build("-p", "volume-4", "--example", name)
    program = RELEASE / "examples" / name
    done = subprocess.run([program, volumes.ROOT / "data"], capture_output=True, text=True,
                          encoding="utf-8", check=True)
    return done.stderr


def fly(scene: str, settings: list[str]) -> list[str]:
    """The table of one flight."""
    with tempfile.TemporaryDirectory() as home:
        env = {**os.environ, "ORBITER_HOME": home, "ORBITER_OFFSCREEN": "fast"}
        options = [text for setting in settings for text in ("--set", setting)]
        done = subprocess.run(
            [RELEASE / "orbiter", "--data", volumes.ROOT / "data", "-s", scene, "--times",
             "--max-frames", str(FRAMES), "-f", "0.0166666667", *options],
            capture_output=True, text=True, encoding="utf-8", env=env, check=True)
    return done.stdout.splitlines()


def typical(table: list[str], part: str) -> float:
    line = next(line for line in table if line.startswith(part))
    return float(line[len(part):].split()[0])


def best(flights: list[tuple[str, list[str]]], part: str, rounds: int) -> list[list[str]]:
    """The fastest table of each flight."""
    build("-p", "orbiter-app", "--features", "screenshots")
    runs = [[fly(*flight) for flight in flights] for _ in range(rounds)]
    return [min(tables, key=lambda table: typical(table, part)) for tables in zip(*runs)]


def frames(rounds: int) -> str:
    tables = best([(scene, []) for scene in SCENES], "a frame", rounds)
    return "\n\n".join("\n".join([scene, *table]) for scene, table in zip(SCENES, tables))


def window(rounds: int) -> str:
    sizes = [(320, 180), (640, 360), (1280, 720), (1920, 1080)]
    flights = [(SCENES[0], [f"window.width={w}", f"window.height={h}"]) for w, h in sizes]
    tables = best(flights, CARD, rounds)
    lines = [f"{'points':12}{'million pixels':>16}{'ms':>8}"]
    # A display of Apple has two pixels for each point, across and down.
    lines += [f"{f'{w} x {h}':12}{4e-6 * w * h:16.2f}{typical(table, CARD):8.1f}"
              for (w, h), table in zip(sizes, tables)]
    return "\n".join(lines)


def parts(rounds: int) -> str:
    choices = [("everything", []), ("no shadows", ["picture.shadows=false"]),
               ("no smooth edges", ["picture.smooth-edges=false"]),
               ("neither", ["picture.shadows=false", "picture.smooth-edges=false"])]
    tables = best([(SCENES[0], settings) for _, settings in choices], CARD, rounds)
    lines = [f"{'in ms':18}{'graphics processor':>20}{'renderer':>12}"]
    lines += [f"{name:18}{typical(table, CARD):20.1f}{typical(table, 'the renderer'):12.1f}"
              for (name, _), table in zip(choices, tables)]
    return "\n".join(lines)


def main() -> int:
    tables = {
        "step": lambda _: example("ch13_step"),
        "forces": lambda _: example("ch13_forces"),
        "threads": lambda _: example("ch13_threads"),
        "many_ships": lambda _: example("ch13_many_ships"),
        "frames": frames,
        "window": window,
        "parts": parts,
    }
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("tables", nargs="*", metavar="TABLE", help=", ".join(tables))
    parser.add_argument("--rounds", type=int, default=5, help="how often a flight is repeated")
    options = parser.parse_args()
    if unknown := set(options.tables) - set(tables):
        parser.error(f"no such table: {', '.join(sorted(unknown))}")
    OUT.mkdir(exist_ok=True)
    for name in options.tables or tables:
        text = tables[name](options.rounds).rstrip()
        file = OUT / f"ch13_{name}.txt"
        file.write_text(f"{computer()}\n\n{text}\n", encoding="utf-8", newline="\n")
        print(f"{file.relative_to(volumes.ROOT)}\n{text}\n", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
