#!/usr/bin/env python3
"""Reads a trace of the program and says where the time goes.

Bevy can write down when every system begins and ends. Build the program with this, fly for
some seconds, and read the file (it is large, about 2 MB for each frame):

    cargo build --release -p orbiter-app --features bevy/trace_chrome --target-dir target/trace
    TRACE_CHROME=flight.json target/trace/release/orbiter -s "Delta-glider/Docked at ISS" -T 20
    python3 tools/trace.py flight.json

The first table has the time of each part per frame. The second one shows the slowest frames,
and which of their parts took longer than usual. Writing the trace takes time, too: compare
the numbers with each other, and not with those of `--times`.
"""

from __future__ import annotations

import argparse
import collections
import json
import re
import statistics
import sys
from typing import Iterator, NamedTuple

import volumes  # noqa: F401  (writes UTF-8 on every system)


class Span(NamedTuple):
    """Something that has begun and ended. Times are in milliseconds."""
    begin: float
    length: float
    name: str


def spans(path: str, skip: float) -> Iterator[Span]:
    """All spans that begin after `skip` seconds."""
    open_spans = collections.defaultdict(list)
    first = None
    with open(path, encoding="utf-8") as file:
        for line in file:
            line = line.strip().lstrip("[").rstrip(",]")
            if not line.startswith("{"):
                continue
            event = json.loads(line)
            if event.get("ph") not in ("B", "E"):
                continue
            time = event["ts"] / 1e3
            first = time if first is None else first
            stack = open_spans[event["tid"]]
            if event["ph"] == "B":
                # `system: name="flight::fly"` becomes `system flight::fly`.
                name = re.sub(r':(?: name="?([^"]*)"?)?', r" \1", event["name"], count=1)
                stack.append((time, name.strip()))
            elif stack:
                begin, name = stack.pop()
                if begin - first >= 1e3 * skip:
                    yield Span(begin, time - begin, name)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("trace", help="the file that the program has written")
    parser.add_argument("--skip", type=float, default=5.0, metavar="S",
                        help="leave out the first seconds, in which files are read")
    parser.add_argument("--lines", type=int, default=30, help="the length of the first table")
    parser.add_argument("--slowest", type=int, default=3, help="so many slow frames")
    options = parser.parse_args()

    found = list(spans(options.trace, options.skip))
    frames = [span for span in found if span.name == "update"]
    if not frames:
        print("error: there is no frame in this file", file=sys.stderr)
        return 1
    lengths = collections.defaultdict(list)
    for span in found:
        lengths[span.name].append(span.length)
    print(f"{len(frames)} frames\n\nms/frame  times/frame  part")
    by_time = sorted(lengths.items(), key=lambda item: -sum(item[1]))
    for name, times in by_time[:options.lines]:
        print(f"{sum(times) / len(frames):8.3f} {len(times) / len(frames):12.1f}  {name[:100]}")

    usual = {name: statistics.median(times) for name, times in lengths.items()}
    slowest = sorted(frames, key=lambda frame: -frame.length)[:options.slowest]
    for frame in slowest:
        end = frame.begin + frame.length
        inside = [span for span in found if frame.begin <= span.begin <= end]
        inside.sort(key=lambda span: usual[span.name] - span.length)
        print(f"\nframe {frames.index(frame)}: {frame.length:.2f} ms\n      ms    usual  part")
        for span in inside[:8]:
            print(f"{span.length:8.3f} {usual[span.name]:8.3f}  {span.name[:100]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
