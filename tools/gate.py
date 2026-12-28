#!/usr/bin/env python3
"""The gates that a change passes before it is pushed.

    tools/gate.py                 every gate
    tools/gate.py fmt rules       only the gates that are named
    tools/gate.py --beside test   on a machine that is busy with other work

    fmt     the code is formatted
    clippy  the linter finds nothing, with warnings as errors
    test    every test passes
    deny    dependencies: no known vulnerability, only allowed licenses
    docs    the documentation builds, the book and the API documentation,
            and every link between files of the repository leads somewhere
    rules   the rules of this repository that a machine can check

The same script runs on a developer's machine and on the build server. On a
developer's machine the heavy gates run through `tools/heavy.py`, which
keeps the machine usable and watches its temperature. A build server sets
`CI`, and the commands run directly.
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ON_BUILD_SERVER = bool(os.environ.get("CI"))

# The name of the private working folder, which no committed file may name.
# It is put together here so that this file does not name it either.
PRIVATE_FOLDER = ".git" + "-exclude"
HOME_PATH = re.compile(r"/(?:home|Users)/[A-Za-z0-9_.-]+/")
# English is written in American spelling. These are the British forms that
# were found in this repository or are likely to come back. Each is put
# together from two halves, so that this file does not hold one itself.
BRITISH_FORMS = re.compile(
    r"\b\w*(?:"
    + "|".join(
        head + tail
        for head, tail in [
            ("col", "our"), ("lice", "nce"), ("behav", "iour"), ("organ", "is"),
            ("recogn", "is"), ("general", "is"), ("summar", "is"), ("author", "is"),
            ("normal", "is"), ("standard", "is"), ("minim", "is"), ("priorit", "is"),
            ("anonym", "is"), ("local", "is"), ("serial", "is"), ("initial", "is"),
            ("custom", "is"), ("synchron", "is"), ("categor", "is"), ("apolog", "is"),
            ("me", "tres?\\b"), ("cen", "tres?\\b"), ("neighb", "our"), ("hon", "our"),
            ("fav", "our"), ("harb", "our"), ("lab", "our"), ("endeav", "our"),
            ("gr", "ey\\b"), ("catal", "ogue"), ("judg", "ement"), ("pract", "ised"),
            ("anal", "ys(?:e|ed|ing)\\b"), ("progr", "amme"), ("def", "ence"),
            ("canc", "elled"), ("trav", "elled"), ("mod", "elled"), ("mod", "elling"),
            ("label", "led\\b"), ("wh", "ilst"), ("am", "ongst"),
        ]
    )
    + r")\w*",
    re.IGNORECASE,
)
# Files that are not ours to respell: the license text, the lock file, and
# the policy of the RFC process, which is adopted as its author wrote it.
NOT_OURS_TO_RESPELL = {"LICENSE", "Cargo.lock", "rfcs/done/000-rfc-lifecycle-policy.md"}

RFC_FOLDERS = {
    "draft": "Draft",
    "proposed": "Proposed",
    "accepted": "Accepted",
    "done": "Implemented",
    "archive": ("Withdrawn", "Superseded"),
}


def run(command: list[str], *, heavy: bool, beside: bool, env: dict[str, str] | None = None) -> bool:
    """Runs one command in the repository and says whether it succeeded."""
    if heavy and not ON_BUILD_SERVER:
        guard = [sys.executable, str(ROOT / "tools" / "heavy.py")]
        if beside:
            guard += ["--beside", "--give-up-after", "600"]
        command = [*guard, "--", *command]
    print(f"  $ {' '.join(command)}", flush=True)
    return subprocess.run(command, cwd=ROOT, env={**os.environ, **(env or {})}, check=False).returncode == 0


def gate_fmt(beside: bool) -> bool:
    return run(["cargo", "fmt", "--all", "--check"], heavy=False, beside=beside)


def gate_clippy(beside: bool) -> bool:
    command = ["cargo", "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"]
    return run(command, heavy=True, beside=beside)


def gate_test(beside: bool) -> bool:
    return run(["cargo", "test", "--workspace", "--locked"], heavy=True, beside=beside)


def gate_deny(beside: bool) -> bool:
    if shutil.which("cargo-deny") is None:
        print("  cargo-deny is not installed: cargo install --locked cargo-deny")
        return False
    return run(["cargo", "deny", "--locked", "check"], heavy=False, beside=beside)


MARKDOWN_LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")


def link_problems() -> list[str]:
    """Links between the files of the repository that lead nowhere.

    A link to another site is not followed, and neither is a place inside a
    page. What stands in a code block or in code is an example, not a link.
    """
    problems: list[str] = []
    for path in tracked_files():
        if path.suffix != ".md":
            continue
        name = path.relative_to(ROOT).as_posix()
        fenced = False
        for number, line in enumerate((read_text(path) or "").splitlines(), 1):
            if line.lstrip().startswith("```"):
                fenced = not fenced
                continue
            if fenced:
                continue
            for target in MARKDOWN_LINK.findall(re.sub(r"`[^`]*`", "", line)):
                if target.startswith("#") or re.match(r"[A-Za-z][A-Za-z0-9+.-]*:", target):
                    continue
                if not (path.parent / target.split("#", 1)[0]).exists():
                    problems.append(f"{name}:{number}: the link `{target}` leads nowhere")
    return problems


def gate_docs(beside: bool) -> bool:
    links = link_problems()
    for problem in links:
        print(f"  {problem}")
    if shutil.which("mdbook") is None:
        print("  mdbook is not installed: cargo install --locked mdbook")
        return False
    book = run(["mdbook", "build", "docs"], heavy=False, beside=beside)
    api = run(
        ["cargo", "doc", "--workspace", "--no-deps", "--document-private-items", "--locked"],
        heavy=True,
        beside=beside,
        env={"RUSTDOCFLAGS": "-D warnings"},
    )
    return not links and book and api


def tracked_files() -> list[Path]:
    """Every file that is committed or would be: not what git ignores."""
    listed = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
        cwd=ROOT,
        capture_output=True,
        check=True,
    ).stdout.decode("utf-8")
    return [ROOT / name for name in listed.split("\0") if name and (ROOT / name).is_file()]


def read_text(path: Path) -> str | None:
    try:
        return path.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        return None


def gate_rules(beside: bool) -> bool:
    """The rules of the repository that a machine can check."""
    del beside
    problems: list[str] = []
    files = tracked_files()

    for path in files:
        name = path.relative_to(ROOT).as_posix()
        text = read_text(path)
        if text is None:
            problems.append(f"{name}: is not text in UTF-8")
            continue
        # The repository is public. Nothing in it says where it is worked on.
        if PRIVATE_FOLDER in text:
            problems.append(f"{name}: names the private working folder")
        found = HOME_PATH.search(text)
        if found:
            problems.append(f"{name}: names a home directory ({found.group(0)})")
        if name not in NOT_OURS_TO_RESPELL:
            british = sorted({found.group(0) for found in BRITISH_FORMS.finditer(text)})
            if british:
                problems.append(f"{name}: British spelling ({', '.join(british[:5])})")
        if path.suffix == ".rs":
            # One layout for modules and one place for tests.
            if path.name == "mod.rs":
                problems.append(f"{name}: a module is `name.rs` beside `name/`, not `mod.rs`")
            if re.search(r"^\s*mod\s+tests\s*\{", text, re.MULTILINE):
                problems.append(f"{name}: tests live in `tests.rs` beside the module, not inline")
            # A test of a built program is in the folder `tests` of its crate.
            of_a_program = re.fullmatch(r"crates/[^/]+/tests/.+\.rs", name) is not None
            if (
                re.search(r"^\s*#\[(?:tokio::)?test\b", text, re.MULTILINE)
                and path.name != "tests.rs"
                and not of_a_program
            ):
                problems.append(f"{name}: a test outside a `tests.rs` file")

    problems += rfc_problems()

    for problem in problems:
        print(f"  {problem}")
    return not problems


def rfc_problems() -> list[str]:
    """An RFC says the state that its folder gives it, and the index lists it."""
    problems: list[str] = []
    rfcs = ROOT / "rfcs"
    index = read_text(rfcs / "README.md") or ""
    numbers: dict[str, str] = {}
    for folder, states in RFC_FOLDERS.items():
        for path in sorted((rfcs / folder).glob("*.md")):
            name = path.relative_to(ROOT).as_posix()
            match = re.fullmatch(r"(\d{3})-[a-z0-9]+(?:-[a-z0-9]+)*\.md", path.name)
            if not match:
                problems.append(f"{name}: an RFC is named `NNN-slug.md`")
                continue
            if match.group(1) in numbers:
                problems.append(f"{name}: the number is also used by {numbers[match.group(1)]}")
            numbers[match.group(1)] = name
            status = re.search(r"^\*\*Status\.\*\*\s*(.+)$", read_text(path) or "", re.MULTILINE)
            allowed = (states,) if isinstance(states, str) else states
            if not status or not status.group(1).startswith(allowed):
                problems.append(f"{name}: the Status does not say {' or '.join(allowed)}")
            if f"./{folder}/{path.name}" not in index:
                problems.append(f"{name}: is not listed in rfcs/README.md")
    for handoff in sorted((rfcs / "handoffs").glob("*")):
        if handoff.is_dir() and handoff.name[:3] not in numbers:
            problems.append(f"rfcs/handoffs/{handoff.name}: belongs to no RFC")
    return problems


GATES = {
    "fmt": gate_fmt,
    "clippy": gate_clippy,
    "test": gate_test,
    "deny": gate_deny,
    "docs": gate_docs,
    "rules": gate_rules,
}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("gates", nargs="*", metavar="gate", help="the gates to run (default: all)")
    parser.add_argument(
        "--beside",
        action="store_true",
        help="run beside other heavy work: few cores, no waiting for a quiet machine",
    )
    arguments = parser.parse_args()
    unknown = [name for name in arguments.gates if name not in GATES]
    if unknown:
        parser.error(f"no such gate: {', '.join(unknown)} (there are: {', '.join(GATES)})")

    results: dict[str, tuple[bool, float]] = {}
    for name in arguments.gates or list(GATES):
        print(f"gate: {name}", flush=True)
        started = time.monotonic()
        results[name] = (GATES[name](arguments.beside), time.monotonic() - started)

    print()
    for name, (passed, seconds) in results.items():
        print(f"  {'pass' if passed else 'FAIL'}  {name:7} {seconds:6.1f} s")
    return 0 if all(passed for passed, _ in results.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
