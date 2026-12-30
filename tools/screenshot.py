#!/usr/bin/env python3
"""Run the simulator or a windowed example, take a screenshot at a given frame, then exit.

The program is built with its `screenshots` feature, which turns on Bevy's CI-testing
harness (`bevy_dev_tools::ci_testing`). The harness reads a RON file named by the
`CI_TESTING_CONFIG` environment variable; this script writes one that takes a screenshot
at `--frame` and then quits. The program itself needs no changes.

    tools/screenshot.py --name ch01-first-light              the simulator, for Volume 1
    tools/screenshot.py --volume manual --name first-light   the same, for the manual
    tools/screenshot.py --frame 240 --out /tmp/x.png
    tools/screenshot.py -p some-package --example ch21_spheres
    tools/screenshot.py --name x -- --scenario y             arguments for the program

The simulator draws into an image, so the display may be dark or locked. Examples draw into
their window, and so does the simulator with `--window`: then the display must be on, because
macOS draws nothing into the window of a sleeping screen.
"""

from __future__ import annotations

import argparse
import contextlib
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import volumes


@contextlib.contextmanager
def workplace(folder: str | None):
    """A folder that is there only for one picture."""
    if folder is None:
        with tempfile.TemporaryDirectory(prefix="bevy-shot-") as tmp:
            yield tmp
        return
    os.mkdir(folder)  # it fails if there is one, so nothing else can disappear at the end
    try:
        yield folder
    finally:
        shutil.rmtree(folder)


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    volumes.add_argument(p, help="the book the picture is for (default: 1)")
    p.add_argument("--package", "-p", default="orbiter-app", help="the package of the program")
    p.add_argument("--bin", default="orbiter", help="the program, if it is not an example")
    p.add_argument("--example", help="the name of an example")
    p.add_argument("--name", help="output base name (default: the program's name)")
    p.add_argument("--frame", type=int, default=120, help="frame at which to take the screenshot")
    p.add_argument("--out", help="output PNG path (default: <book>/book/images/screens/<name>.png)")
    p.add_argument("--timeout", type=int, default=90, help="seconds before the run is stopped")
    p.add_argument("--max-size", type=int, default=1600, help="shrink so that the longest side is at most this")
    p.add_argument("--ask", action="append", default=[], metavar="WISH",
                   help='what to do on the Launchpad before, such as "select Demo/DG Mk4 in orbit"; '
                        'also page, search, describe and launch')
    p.add_argument("--home", help="a folder with settings and saved flights (default: an empty one)")
    p.add_argument("--place", metavar="FOLDER",
                   help="run a copy of the program in this new folder, for pictures that show folders")
    p.add_argument("--window", action="store_true", help="photograph the window and not an image")
    p.add_argument("--realtime", action="store_true",
                   help="do not fix the frame time (by default each frame advances time by 1/60 s)")
    argv, extra = sys.argv[1:], []
    if "--" in argv:  # everything after `--` goes to the program
        i = argv.index("--")
        argv, extra = argv[:i], argv[i + 1:]
    a = p.parse_args(argv)

    name = a.name or a.example or a.bin
    out = Path(a.out).resolve() if a.out else volumes.get(a.volume or "1").screens / f"{name}.png"
    out.parent.mkdir(parents=True, exist_ok=True)
    program = ["--example", a.example] if a.example else ["--bin", a.bin]
    # The template is the simulator with one more ship.
    is_simulator = a.package in ("orbiter-app", "cricket") and not a.example
    feature = "orbiter-app/screenshots" if is_simulator else "screenshots"
    build = ["cargo", "build", "-p", a.package, "--features", feature, *program]
    # Built first and without a time limit: `--timeout` is for the program alone.
    if subprocess.run(build, cwd=volumes.ROOT).returncode != 0:
        print("error: the build failed", file=sys.stderr)
        return 5
    executable = volumes.TARGET / "examples" / a.example if a.example else volumes.TARGET / a.bin

    with workplace(a.place) as tmp:
        if a.place:
            executable = Path(shutil.copy(executable, tmp))
        setup = "" if a.realtime else "setup: (fixed_frame_time: Some(0.0166667)), "
        config = Path(tmp) / "ci.ron"
        # `Custom` is for `offscreen.rs` in the simulator, and `NamedScreenshot` for a window.
        offscreen = is_simulator and not a.window
        event = "Custom" if offscreen else "NamedScreenshot"
        # The simulator quits when the picture is saved. Bevy can only count frames.
        end = "" if offscreen else f", ({a.frame + 120}, AppExit)"
        # One wish after another, as soon as the Launchpad is there.
        asked = "".join(f'({10 * (i + 1)}, Custom("ask {wish}")), ' for i, wish in enumerate(a.ask))
        config.write_text(f'({setup}events: [{asked}({a.frame}, {event}("capture")){end}])\n',
                          encoding="utf-8", newline="\n")
        # Pictures do not depend on the settings of whoever makes them, and change nothing.
        home = Path(tmp) / "home"
        if a.home:
            shutil.copytree(a.home, home)
        env = {**os.environ, "CI_TESTING_CONFIG": str(config), "ORBITER_HOME": str(home)}
        if offscreen:
            env.setdefault("ORBITER_OFFSCREEN", "1")
        try:
            done = subprocess.run([str(executable), *extra], cwd=tmp, env=env, timeout=a.timeout)
        except subprocess.TimeoutExpired:
            print(f"error: stopped after {a.timeout} s", file=sys.stderr)
            return 2
        shot = Path(tmp) / "screenshot-capture.png"
        if not shot.exists():
            print(f"error: no screenshot (exit code {done.returncode})", file=sys.stderr)
            return 3
        shutil.copyfile(shot, out)
    if shutil.which("sips"):  # macOS; screenshots of a Retina display are large
        subprocess.run(["sips", "-Z", str(a.max_size), str(out)], stdout=subprocess.DEVNULL, check=False)
    print(out)
    return 0 if done.returncode == 0 else 4


if __name__ == "__main__":
    sys.exit(main())
