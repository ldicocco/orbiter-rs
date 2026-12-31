#!/usr/bin/env python3
"""Verify every program of the books.

    tools/run_examples.py                    every volume
    tools/run_examples.py --volume 1         one volume
    tools/run_examples.py --only ch05        one chapter (or any name prefix)
    tools/run_examples.py --bless            rewrite the snapshots from the current output
    tools/run_examples.py --need-data        fail instead of skipping without data/
    tools/run_examples.py --patience 4       allow four times the time, on a slow machine

Two kinds of programs are checked:

volume-N/code/examples/chNN_*.rs
    // harness: run [timeout=SECONDS]   must exit with code 0; its standard output is
                                        compared with volume-N/code/output/<name>.txt
    // harness: run data                the same, but the program reads the original's files
                                        and gets their folder, data/, as its argument.
                                        Without that folder it is skipped. It never sees the
                                        maps of an installation, even if data/ has them, so
                                        that everybody gets the same numbers
    // harness: run tiles               the same with the pictures and heights of an
                                        installation of Orbiter, which are too large for
                                        data/ and are only linked there
    // harness: run kernel              like data, with the add-on of tools/kernels.py
                                        for the years 2000 to 2050. The program looks for it
                                        in Add-ons/SPICE below data/
    // harness: run last-digits=3,6-8   these lines of the output show rounding errors, and
                                        every system has a sine of its own. The snapshot
                                        comes from macOS. Elsewhere, only the words of these
                                        lines are compared, and not the numbers
volume-N/code/compile_fail/chNN_*.rs
    // harness: compile-fail E0308      must be rejected with these error codes; the
                                        diagnostics are compared with <name>.stderr

A volume's examples are compiled with one `cargo build` (package `volume-N` of the
workspace), and the programs then run in parallel. Compiler warnings count as failures.
Several runs at once, one for each volume, do not disturb each other.
Programs with a window are not here: tools/screenshot.py runs those.
"""

from __future__ import annotations

import argparse
import difflib
import os
import re
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path

import volumes
from volumes import ROOT, TARGET, Volume

HARNESS_RE = re.compile(r"^//\s*harness:\s*(\S+)\s*(.*)$")
TRAILER_RE = re.compile(
    r"^(error: aborting due to .*|For more information about (this|an) error.*|"
    r"Some errors have detailed explanations.*)$")
NUMBER_RE = re.compile(r"\d+(?:\.\d+)?(?:e-?\d+)?")
DATA = ROOT / "data"
TILES = DATA / "Textures" / "Earth" / "Archive"
KERNEL = DATA / "Add-ons" / "SPICE" / "Kernels" / "orbiter.bsp"
ENV = {**os.environ, "CARGO_TERM_COLOR": "never"}


@dataclass(frozen=True)
class Task:
    """What this run has to do."""
    only: str
    bless: bool
    patience: float
    # data/ as everybody has it: without the maps of an installation.
    data: Path


@dataclass
class Result:
    kind: str
    name: str
    problem: str = ""
    seconds: float = 0.0
    skipped: str = ""


def run(cmd: list[str], cwd: Path, **options) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=cwd, capture_output=True, encoding="utf-8", env=ENV, **options)


def directive(path: Path) -> tuple[str, list[str]]:
    match = HARNESS_RE.match(path.read_text(encoding="utf-8").split("\n", 1)[0])
    return (match.group(1), match.group(2).split()) if match else ("", [])


def line_numbers(text: str) -> set[int]:
    """`3,6-8` as the indices 2, 5, 6 and 7."""
    ranges = [part.partition("-") for part in text.split(",")]
    return {n - 1 for first, _, last in ranges for n in range(int(first), int(last or first) + 1)}


def without_numbers(text: str, lines: set[int]) -> list[str]:
    """The lines of a text. In some of them, numbers and spaces do not count."""
    return [" ".join(NUMBER_RE.sub("#", line).split()) if index in lines else line
            for index, line in enumerate(text.splitlines())]


def compare(snapshot: Path, actual: str, bless: bool, last_digits: set[int] = frozenset()) -> str:
    """The problem with an output, or an empty string."""
    if bless:
        snapshot.parent.mkdir(parents=True, exist_ok=True)
        snapshot.write_text(actual, encoding="utf-8", newline="\n")
        return ""
    if not snapshot.exists():
        return f"no snapshot {snapshot.relative_to(ROOT)} (run with --bless)"
    expected = snapshot.read_text(encoding="utf-8")
    loose = set() if sys.platform == "darwin" else last_digits
    if without_numbers(expected, loose) == without_numbers(actual, loose):
        return ""
    lines = difflib.unified_diff(expected.splitlines(), actual.splitlines(),
                                 "snapshot", "actual", lineterm="", n=1)
    return "\n".join(list(lines)[:30])


def run_example(vol: Volume, path: Path, task: Task) -> Result:
    start = time.time()
    name = path.stem
    mode, options = directive(path)
    if mode != "run":
        return Result("example", name, "line 1 must be '// harness: run'")
    limit = next((float(o[8:]) for o in options if o.startswith("timeout=")), 60.0)
    timeout = task.patience * limit
    data = DATA if "tiles" in options else task.data
    arguments = [str(data)] if {"data", "tiles", "kernel"} & set(options) else []
    if arguments and not DATA.exists():
        return Result("example", name, skipped="needs data/: tools/upstream.py fetch, then data")
    if "tiles" in options and not TILES.exists():
        return Result("example", name, skipped="needs an installation: tools/upstream.py tiles")
    if "kernel" in options and not KERNEL.exists():
        return Result("example", name, skipped="needs a kernel: tools/kernels.py")
    try:
        done = run([str(TARGET / "examples" / name), *arguments], vol.code, timeout=timeout)
    except subprocess.TimeoutExpired:
        return Result("example", name, f"timed out after {timeout:.0f} s", timeout)
    if done.returncode:
        problem = f"exit code {done.returncode}\n{done.stdout[-1500:]}{done.stderr[-1500:]}"
    else:
        last_digits = next((line_numbers(o[12:]) for o in options if o.startswith("last-digits=")), set())
        problem = compare(vol.output / f"{name}.txt", done.stdout, task.bless, last_digits)
    return Result("example", name, problem, time.time() - start)


def hide_maps(folder: Path) -> None:
    """Fills a folder with links to everything in data/, except for the maps of planets."""
    maps = set(DATA.glob("Textures/*/Archive"))
    around = {folder for archive in maps for folder in archive.parents}

    def link(source: Path, copy: Path) -> None:
        copy.mkdir(exist_ok=True)
        for entry in source.iterdir():
            if entry in around:
                link(entry, copy / entry.name)
            elif entry not in maps:
                (copy / entry.name).symlink_to(entry, target_is_directory=entry.is_dir())

    link(DATA, folder)


def run_compile_fail(vol: Volume, path: Path, bless: bool) -> Result:
    start = time.time()
    mode, codes = directive(path)
    if mode != "compile-fail" or not codes:
        return Result("compile-fail", path.stem, "line 1 must be '// harness: compile-fail E0xxx'")
    library = TARGET / "liborbiter_core.rlib"
    with tempfile.TemporaryDirectory() as tmp:
        done = run(["rustc", "--edition", "2024", "--crate-type", "lib", "--emit=metadata",
                    "--color", "never", "-A", "warnings", "--out-dir", tmp,
                    "--extern", f"orbiter_core={library}",
                    "-L", f"dependency={TARGET / 'deps'}",
                    # Paths in diagnostics must not depend on the machine.
                    "--remap-path-prefix", f"{ROOT}{os.sep}=", path.relative_to(vol.code).as_posix()], vol.code)
    missing = [code for code in codes if f"error[{code}]" not in done.stderr]
    if done.returncode == 0:
        problem = "compiled, but must be rejected"
    elif missing:
        problem = f"expected {', '.join(missing)}; got:\n{done.stderr[-2000:]}"
    else:
        # Windows separates the folders in a path with backslashes.
        text = done.stderr.replace(f"{ROOT}{os.sep}", "").replace("\\", "/")
        lines = [ln.rstrip() for ln in text.splitlines() if not TRAILER_RE.match(ln)]
        problem = compare(path.with_suffix(".stderr"), "\n".join(lines).rstrip() + "\n", bless)
    return Result("compile-fail", path.stem, problem, time.time() - start)


def orphans(vol: Volume) -> list[Result]:
    """Snapshots left behind by a renamed or deleted program."""
    pairs = [(vol.output, "*.txt", vol.code / "examples"),
             (vol.compile_fail, "*.stderr", vol.compile_fail)]
    return [Result("snapshot", snap.name, "no program produces this snapshot; delete it")
            for folder, pattern, programs in pairs
            for snap in sorted(folder.glob(pattern))
            if not (programs / f"{snap.stem}.rs").exists()]


def report(result: Result) -> None:
    mark = "FAIL" if result.problem else "skip" if result.skipped else "ok  "
    print(f"{mark} {result.kind:<13}{result.name:<34}{result.seconds:6.2f}s  {result.skipped}".rstrip())
    if result.problem:
        print("     " + result.problem.replace("\n", "\n     "))


def check_volume(vol: Volume, task: Task) -> list[Result]:
    if not vol.has_code:
        return []
    print(f"{vol.name}")
    built = run(["cargo", "build", "--quiet", "-p", vol.package, "-p", "orbiter-core",
                 "--lib", "--examples"], ROOT)
    if built.returncode or built.stderr.strip():
        results = [Result("build", vol.name, built.stderr[-4000:])]
    else:
        examples = [p for p in sorted((vol.code / "examples").glob("*.rs"))
                    if p.stem.startswith(task.only)]
        rejected = [p for p in sorted(vol.compile_fail.glob("*.rs"))
                    if p.stem.startswith(task.only)]
        with ThreadPoolExecutor() as pool:
            results = list(pool.map(lambda p: run_example(vol, p, task), examples))
            results += pool.map(lambda p: run_compile_fail(vol, p, task.bless), rejected)
        if not task.only:
            results += orphans(vol)
    for result in results:
        report(result)
    return results


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    volumes.add_argument(parser)
    parser.add_argument("--only", default="", help="only programs whose name starts with this")
    parser.add_argument("--bless", action="store_true", help="rewrite the snapshots")
    parser.add_argument("--patience", type=float, default=1.0, metavar="N",
                        help="multiply all time limits, for a slow machine")
    parser.add_argument("--need-data", action="store_true", help="fail if data/ is missing")
    args = parser.parse_args()
    if args.need_data and not DATA.exists():
        parser.error("there is no data/: tools/upstream.py fetch, then data")
    TARGET.mkdir(parents=True, exist_ok=True)
    # A folder of its own for every run, because several may be at work.
    with tempfile.TemporaryDirectory(dir=TARGET, prefix="data-without-maps-") as folder:
        without_maps = TILES.exists()
        if without_maps:
            hide_maps(Path(folder))
        task = Task(args.only, args.bless, args.patience, Path(folder) if without_maps else DATA)
        results = [r for vol in volumes.select(args.volume) for r in check_volume(vol, task)]
    failed = sum(bool(r.problem) for r in results)
    skipped = sum(bool(r.skipped) for r in results)
    print(f"\n{len(results) - failed - skipped} passed, {failed} failed, {skipped} skipped")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
