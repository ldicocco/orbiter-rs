#!/usr/bin/env python3
"""The numbers of the last chapter: how much there is, and how exact it is.

    python3 tools/verdict.py lines     lines of code of the original and of the port
    python3 tools/verdict.py golden    how far the port is from the original's own numbers

Both write a table into volume-4/code/measured/. `golden` runs the tests of three crates.
"""

import argparse
import os
import re
import subprocess
import sys
import tempfile
from collections import defaultdict
from collections.abc import Iterable
from pathlib import Path

from upstream import ROOT, UPSTREAM, modules

MEASURED = ROOT / "volume-4/code/measured"
CPP = {".cpp", ".c", ".h"}
# The parts of the original, and what is in them.
AREAS = [
    ("The core", "Src/Orbiter"),
    ("Ships", "Src/Vessel"),
    ("Lua", "Src/Module"),
    ("Headers", "Orbitersdk/include"),
    ("Planets", "Src/Celbody"),
    ("Plugins", "Src/Plugin"),
    ("Sound", "Sound/XRSound/src"),
]
# The golden files, and what is in them.
GOLDEN = {
    "math": "vectors, attitudes, orbits, dates",
    "ephemeris": "the paths of the planets and the moons",
    "planets": "rotation and air of the planets",
    "dynamics": "gravity and the methods of integration",
    "vessel": "engines and autopilots",
    "ships": "ramjets, cargo, pods, parachutes",
    "docking": "ships that are docked or carried",
    "flight": "wings, drag, the ground",
    "collision": "ships that touch each other",
    "shuttle": "the ascent of the Space Shuttle",
    "recorder": "recorded flights",
    "spice": "NASA's kernels",
}
# Texts in quotes, so that no `//` in them begins a comment; and the comments.
TOKENS = re.compile(r'"(?:\\.|[^"\\\n])*"|//[^\n]*|/\*.*?\*/', re.DOTALL)
# Where the tests of a file begin. Tests in a file of their own (`mod tests;`) are counted there.
TESTS = re.compile(r"^#\[cfg\(test\)\]\s+(?:pub\(crate\) )?mod \w+ \{", re.MULTILINE)


def text_of(path: Path) -> str:
    return path.read_text(encoding="utf-8", errors="replace")


def without_comments(text: str) -> int:
    """The lines that are left without comments and empty lines."""
    text = TOKENS.sub(lambda it: it[0] if it[0][0] == '"' else "\n" * it[0].count("\n"), text)
    return sum(1 for line in text.splitlines() if line.strip())


def count(files: Iterable[Path]) -> tuple[int, int, int]:
    """How many files, lines, and lines of code."""
    texts = [text_of(file) for file in files]
    lines = sum(len(text.splitlines()) for text in texts)
    return len(texts), lines, sum(map(without_comments, texts))


def split_tests(files: Iterable[Path]) -> tuple[int, int]:
    """The lines of code outside and inside of the modules with tests."""
    code, tests = 0, 0
    for text in map(text_of, files):
        begin = found.start() if (found := TESTS.search(text)) else len(text)
        code += without_comments(text[:begin])
        tests += without_comments(text[begin:])
    return code, tests


def lines() -> str:
    ported = {file for module in modules() for file in module.port_of}
    rows = [
        "The original (.cpp, .c and .h), without the library of NASA and the graphics client",
        "",
        "                                   all files         files that we have ported",
        "                               files     lines     files     lines   code only",
    ]
    total = [0] * 5
    for name, folder in AREAS:
        files = [file for file in sorted((UPSTREAM / folder).rglob("*")) if file.suffix in CPP]
        ours = [file for file in files if str(file.relative_to(UPSTREAM)) in ported]
        numbers = [*count(files)[:2], *count(ours)]
        total = [old + new for old, new in zip(total, numbers)]
        rows.append(row(f"{name}: {folder}", numbers, [5, 10, 10, 10, 12]))
    rows += [row("all", total, [5, 10, 10, 10, 12]), "", ""]
    rows += [
        "The port (.rs and .wesl)",
        "",
        "                               files     lines   code only    tests",
    ]
    total = [0] * 4
    crates = ["orbiter-core", "orbiter-sim", "orbiter-view", "orbiter-app", "orbiter-script",
              "orbiter-extras"]
    for crate in crates:
        folder = ROOT / "crates" / crate
        files = [file for suffix in ("rs", "wesl") for file in sorted(folder.rglob(f"*.{suffix}"))
                 if "target" not in file.parts and "examples" not in file.parts]
        apart = [file for file in files if "tests" in file.with_suffix("").parts]
        code, tests = split_tests(file for file in files if file not in apart)
        tests += count(apart)[2]
        numbers = [*count(files)[:2], code, tests]
        total = [old + new for old, new in zip(total, numbers)]
        rows.append(row(crate, numbers, [5, 10, 12, 9]))
    rows.append(row("all", total, [5, 10, 12, 9]))
    return "\n".join(rows) + "\n"


def row(name: str, numbers: list[int], widths: list[int]) -> str:
    return f"{name:31}" + "".join(f"{number:{width},}" for number, width in zip(numbers, widths))


def golden() -> str:
    """Runs the tests, and asks `orbiter-golden` to write down every comparison."""
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "deviations.txt"
        done = subprocess.run(
            ["cargo", "test", "--quiet", "--lib", "--tests", "-p", "orbiter-core",
             "-p", "orbiter-sim", "-p", "orbiter-view", "--", "--include-ignored"],
            cwd=ROOT, env={**os.environ, "ORBITER_DEVIATIONS": str(path)},
            stdout=subprocess.DEVNULL)
        if done.returncode:
            raise SystemExit("the tests failed")
        text = path.read_text(encoding="utf-8")
    by_file = defaultdict(list)
    for line in text.splitlines():
        file, test, deviation, tolerance = line.split()
        module = test.split("/")[-1].removesuffix(".rs")
        by_file[file].append((float(deviation), float(tolerance), module))
    rows = ["                                             compared   the same    typical    largest",
            "                                                       all digits deviation  deviation"]
    # These have checks of their own, for numbers with seven digits and for real places.
    for file in ("panel", "gauges", "horizons"):
        by_file.pop(file, None)
    unknown = by_file.keys() - GOLDEN.keys()
    if unknown:
        raise SystemExit(f"nobody has said what is in {', '.join(sorted(unknown))}")
    for file, what in GOLDEN.items():
        rows.append(line_of(what, by_file[file]))
    rows += [line_of("all", [entry for entries in by_file.values() for entry in entries]), ""]
    rows += ["where the largest deviation is, and what is allowed there"]
    for file, what in GOLDEN.items():
        deviation, tolerance, module = max(by_file[file])
        rows.append(f"{what:44} {deviation:8.1e}  {module:14} {tolerance:6.0e}")
    return "\n".join(rows) + "\n"


def line_of(what: str, entries: list[tuple[float, float, str]]) -> str:
    deviations = sorted(deviation for deviation, *_ in entries)
    equal = sum(1 for deviation in deviations if deviation == 0.0)
    return (f"{what:44} {len(deviations):8,} {100 * equal / len(deviations):8.0f} %"
            f" {deviations[len(deviations) // 2]:10.0e} {deviations[-1]:10.0e}")


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    tables = {"lines": lines, "golden": golden}
    parser.add_argument("table", choices=tables)
    name = parser.parse_args().table
    text = tables[name]()
    path = MEASURED / f"ch16_{name}.txt"
    path.write_text(text, encoding="utf-8")
    print(text, end="")
    print(f"written to {path.relative_to(ROOT)}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
