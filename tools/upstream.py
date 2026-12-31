#!/usr/bin/env python3
"""The port's link to the original Orbiter: a pinned copy, and what was ported from it.

    tools/upstream.py fetch      check out the pinned commit into upstream/ (sources and data)
    tools/upstream.py data       merge its data files into data/, laid out like an installation
    tools/upstream.py tiles DIR  link the tiles of planets from an installation of Orbiter
    tools/upstream.py sounds     fetch the recorded sounds as well (210 MB), and link them into data/
    tools/upstream.py check      every Rust module names its origin; the files named exist
    tools/upstream.py table      rewrite the table of ported files in PORTING.md
    tools/upstream.py status     what changed upstream since the pin in files we ported
    tools/upstream.py status 2024 2026   the same between two versions of the original

`upstream.toml` names the repository, the pinned commit and the folders. `check` and
`table` read the headers of the modules in crates/*/src:

    //! Port of: Src/Orbiter/Astro.h, Src/Orbiter/Astro.cpp
    //! Not ported: the string formatting (`FloatStr`, `SciStr`, `DistStr`)

or, for code without a C++ original,

    //! New: why the original has nothing like it

upstream/ and data/ are ignored by git. Without them, tests of the original's files are ignored
and the examples of Volume 1, Part III are skipped.
"""

from __future__ import annotations

import argparse
import re
import shutil
import subprocess
import sys
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
UPSTREAM = ROOT / "upstream"
DATA = ROOT / "data"
PORTING = ROOT / "PORTING.md"
TABLE_START, TABLE_END = "<!-- ported:start -->", "<!-- ported:end -->"
FIELD_RE = re.compile(r"^//! (Port of|Not ported|New): ?(.*)$")


def pin() -> dict:
    return tomllib.loads((ROOT / "upstream.toml").read_text(encoding="utf-8"))


def git(*args: str, cwd: Path = UPSTREAM, check: bool = True) -> str:
    done = subprocess.run(["git", *args], cwd=cwd, capture_output=True, encoding="utf-8")
    if check and done.returncode:
        raise SystemExit(f"git {' '.join(args[:2])} failed:\n{done.stderr.strip()}")
    return done.stdout


def fetched() -> bool:
    return (UPSTREAM / ".git").exists()


# --------------------------------------------------------------------------------------
# The headers of the Rust modules
# --------------------------------------------------------------------------------------

@dataclass
class Module:
    path: Path
    port_of: list[str] = field(default_factory=list)
    not_ported: str = ""
    new: str = ""


def read_module(path: Path) -> Module:
    """The origin fields of a module; a field continues over indented `//!` lines."""
    fields: dict[str, str] = {}
    current = None
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("//!"):
            break
        match = FIELD_RE.match(line)
        if match:
            current = match.group(1)
            fields[current] = match.group(2)
        elif current and line.startswith("//!   "):
            fields[current] += " " + line[3:].strip()
        else:
            current = None
    files = [f.strip() for f in fields.get("Port of", "").split(",") if f.strip()]
    return Module(path, files, fields.get("Not ported", ""), fields.get("New", ""))


def modules() -> list[Module]:
    return [read_module(p) for p in sorted(ROOT.glob("crates/*/src/**/*.rs"))]


# --------------------------------------------------------------------------------------
# Commands
# --------------------------------------------------------------------------------------

def cmd_fetch(with_sounds: bool = False) -> int:
    config = pin()
    if not fetched():
        UPSTREAM.mkdir(exist_ok=True)
        git("init", "--quiet")
        git("remote", "add", "origin", config["url"])
        git("config", "remote.origin.promisor", "true")
        git("config", "remote.origin.partialclonefilter", "blob:none")
    folders = [f"/{name}/" for name in config["data"]]
    # Who has fetched the sounds once keeps them.
    if with_sounds or any((UPSTREAM / config["sounds"]).glob("*/")):
        folders.append(f"/{config['sounds']}/")
    git("sparse-checkout", "set", "--no-cone", *config["sources"], *folders)
    print(f"fetching {config['commit'][:10]} of {config['url']} (the first time, about 400 MB)")
    git("fetch", "--quiet", "--depth", "1", "--filter=blob:none", "origin", config["commit"])
    git("checkout", "--quiet", "--detach", config["commit"])
    print(f"upstream/ is at {git('log', '-1', '--format=%h, %cs').strip()}")
    return 0


def copy(source: Path, target: Path) -> None:
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, target)


def destination(folder: Path, name: str, subfolders: dict[str, str]) -> Path:
    """Where the original's build puts the files of a folder called `name`."""
    source = folder.relative_to(UPSTREAM)
    if source.is_relative_to("Src/Vessel"):
        if name == "Config":
            return DATA / name / "Vessels"
        for prefix, subfolder in subfolders.items():
            if source.is_relative_to(prefix):
                return DATA / name / subfolder
    return DATA / name


def cmd_data() -> int:
    """Orbiter's build scatters its data over the source tree; an installation merges it."""
    if not fetched():
        raise SystemExit("run `tools/upstream.py fetch` first")
    config = pin()
    names = config["data"]
    copied = 0
    for name in names:
        # The bodies of the SPICE module have the same file names as the classic ones, and
        # need its kernels. tools/kernels.py makes an add-on of both.
        found = [UPSTREAM / name, *(p for p in sorted((UPSTREAM / "Src").rglob(name))
                                    if "SPICE" not in p.parts)]
        for folder in filter(Path.is_dir, found):
            target = destination(folder, name, config["subfolders"])
            for source in sorted(p for p in folder.rglob("*") if p.is_file()):
                if source.name == "CMakeLists.txt":
                    continue
                copy(source, target / source.relative_to(folder))
                copied += 1
    for source, target in config["renamed"].items():
        copy(UPSTREAM / source, DATA / target)
        copied += 1
    print(f"data/: {copied} files in {', '.join(names)}")
    return 0


def cmd_tiles(installation: Path) -> int:
    """The archives with the surfaces of planets are not in the original's repository, only in
    its releases. They have gigabytes, so data/ gets links to them and no copies."""
    archives = sorted(installation.expanduser().resolve().glob("Textures/*/Archive"))
    if not archives:
        raise SystemExit(f"no Textures/<Planet>/Archive in {installation}")
    for archive in archives:
        link = DATA / "Textures" / archive.parent.name / "Archive"
        link.parent.mkdir(parents=True, exist_ok=True)
        if link.is_symlink():
            link.unlink()
        if link.exists():
            print(f"{link.relative_to(ROOT)} exists already")
        else:
            link.symlink_to(archive, target_is_directory=True)
            print(f"{link.relative_to(ROOT)} -> {archive}")
    return 0


def cmd_sounds() -> int:
    """Recorded sounds are large, and the program has simple ones of its own."""
    cmd_fetch(with_sounds=True)
    source = UPSTREAM / pin()["sounds"]
    link = DATA / source.name
    link.parent.mkdir(parents=True, exist_ok=True)
    if link.is_symlink():
        link.unlink()
    if link.exists():
        print(f"{link.relative_to(ROOT)} exists already")
        return 0
    # Relative, so that the whole folder can move.
    link.symlink_to(Path("..") / source.relative_to(ROOT), target_is_directory=True)
    files = [p for p in source.rglob("*") if p.is_file()]
    size = sum(p.stat().st_size for p in files) / 1e6
    print(f"{link.relative_to(ROOT)}: {len(files)} files, {size:.0f} MB")
    return 0


def cmd_check() -> int:
    problems = []
    found = modules()
    files = set(git("ls-files").splitlines()) if fetched() else set()
    for module in found:
        name = module.path.relative_to(ROOT)
        if bool(module.port_of) == bool(module.new):
            problems.append(f"{name}: needs either a `//! Port of:` or a `//! New:` line")
        # Git's list, and not the disk: a Mac finds a file also by a name in the wrong case.
        problems += [f"{name}: {f} does not exist upstream"
                     for f in module.port_of if fetched() and f not in files]
    if PORTING.read_text(encoding="utf-8") != with_table(PORTING.read_text(encoding="utf-8"), found):
        problems.append("PORTING.md: the table is out of date (run `tools/upstream.py table`)")
    if fetched() and git("rev-parse", "HEAD").strip() != pin()["commit"]:
        problems.append("upstream/ is not at the pinned commit (run `tools/upstream.py fetch`)")
    for problem in problems:
        print("error:", problem)
    note = "" if fetched() else " (upstream/ is not fetched: file names not checked)"
    print(f"checked {len(found)} module(s): {len(problems)} error(s){note}")
    return 1 if problems else 0


def with_table(text: str, found: list[Module]) -> str:
    rows = ["| Rust module | Ported from | Not ported |", "|---|---|---|"]
    for module in found:
        if module.port_of:
            files = ", ".join(f"`{f}`" for f in module.port_of)
            rows.append(f"| `{module.path.relative_to(ROOT)}` | {files} | {module.not_ported or '—'} |")
    start, end = text.index(TABLE_START) + len(TABLE_START), text.index(TABLE_END)
    return text[:start] + "\n" + "\n".join(rows) + "\n" + text[end:]


def cmd_table() -> int:
    PORTING.write_text(with_table(PORTING.read_text(encoding="utf-8"), modules()), encoding="utf-8", newline="\n")
    print("updated PORTING.md")
    return 0


# ANCHOR: status
def cmd_status(old: str | None, new: str | None) -> int:
    """What has changed between two versions in files that we have ported."""
    if not fetched():
        raise SystemExit("run `tools/upstream.py fetch` first")
    config = pin()
    if old:
        # `--no-prune`: the settings of the user may tell Git to remove strange references.
        git("fetch", "--quiet", "--no-prune", "--depth", "1", "--filter=blob:none",
            "origin", f"+{old}:refs/pin/old")
    old, name = ("refs/pin/old", old) if old else (config["commit"], config["commit"][:10])
    day = git("log", "-1", "--format=%cs", old).strip()
    # Commits and lists of files since then. Nobody needs their contents for that.
    # Without a time, git would take the current one and leave out the old version itself.
    git("fetch", "--quiet", "--filter=blob:none", f"--shallow-since={day}T00:00:00Z",
        "origin", new or config["branch"])
    new, last = git("rev-parse", "FETCH_HEAD").strip(), new or config["branch"]
    ported: dict[str, list[str]] = {}
    for module in modules():
        for file in module.port_of:
            ported.setdefault(file, []).append(str(module.path.relative_to(ROOT)))

    log = git("log", "--reverse", "--abbrev=8", "--format=%x00%h %cs %s",
              "--name-only", f"{old}..{new}")
    commits = [commit.splitlines() for commit in log.split("\0")[1:]]
    ours = [(title, set(files) & ported.keys()) for title, *files in commits]
    ours = [(title, files) for title, files in ours if files]
    print(f"{len(commits)} commit(s) from {name} to {last}, "
          f"{len(ours)} in files that we have ported")
    for title, files in ours:
        print(f"  {title[:90]}  ({len(files)})")
    changed = set(git("diff", "--name-only", old, new).splitlines()) & ported.keys()
    print(f"{len(changed)} of {len(ported)} ported files have changed")
    for file in sorted(changed):
        first, *others = ported[file]
        print(f"  {file}  ->  {first}" + (f" and {len(others)} more" if others else ""))
    # No header can name a file that did not exist: new ones next to those that we know.
    folders = {Path(file).parent for file in ported}
    added = git("diff", "--name-only", "--no-renames", "--diff-filter=A", old, new)
    added = [file for file in added.splitlines() if Path(file).suffix in {".cpp", ".h"}
             and Path(file).parent in folders and file not in ported]
    print(f"{len(added)} new file(s) next to them that we have not ported")
    for file in added:
        print(f"  {file}")
    if changed:
        print(f"read them with: git -C upstream diff {name} {new[:10]} -- <file>")
    return 0
# ANCHOR_END: status


def main() -> int:
    commands = {"fetch": cmd_fetch, "data": cmd_data, "check": cmd_check,
                "table": cmd_table, "sounds": cmd_sounds}
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=[*commands, "tiles", "status"])
    parser.add_argument("words", nargs="*", metavar="DIR | OLD NEW",
                        help="for tiles: the folder of an Orbiter; for status: two versions")
    args = parser.parse_args()
    if args.command == "tiles":
        if len(args.words) != 1:
            parser.error("tiles needs the folder of an installation")
        return cmd_tiles(Path(args.words[0]))
    if args.command == "status":
        return cmd_status(*[*args.words, None, None][:2])
    return commands[args.command]()


if __name__ == "__main__":
    sys.exit(main())
