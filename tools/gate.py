#!/usr/bin/env python3
"""The gates that a change passes before it is pushed.

    tools/gate.py                 every gate
    tools/gate.py fmt rules       only the gates that are named
    tools/gate.py --beside test   on a machine that is busy with other work

    fmt     the code is formatted
    clippy  the linter finds nothing, with warnings as errors
    test    every test passes
    db      the tests that need a database pass, against a PostgreSQL with
            PostGIS that is started in a container and thrown away
    e2e     the pages pass their checks in a real browser: Chromium, with
            axe-core, which is downloaded once and checked by its checksum
    deny    dependencies: no known vulnerability, only allowed licenses
    docs    the documentation builds, the book and the API documentation,
            and every link between files of the repository leads somewhere
    rules   the rules of this repository that a machine can check

The same script runs on a developer's machine and on the build server. On a
developer's machine the heavy gates run through `tools/heavy.py`, which
keeps the machine usable and watches its temperature. It stops the tests
while the machine is hot, and a test that failed while it was stopped runs
a second time: the last lines name the number of second runs, and on a
build server one of them fails the gate. A build server sets
`CI`, and the commands run directly. A command of a container tool never runs
through `tools/heavy.py`: the guard pauses what it runs, and a paused
container tool keeps a lock that everybody else on the machine waits for.

A gate that is told to end (`SIGTERM`), or whose terminal closes (`SIGHUP`),
stops and removes what it started before it ends.
"""

from __future__ import annotations

import argparse
import contextlib
import hashlib
import io
import os
import re
import secrets
import shutil
import signal
import subprocess
import sys
import tarfile
import time
import urllib.request
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ON_BUILD_SERVER = bool(os.environ.get("CI"))

# A switch that starts a browser without its sandbox, or with less of it. The
# browser of the tests runs a downloaded script: RFC 001, unit 08. No code and
# no configuration may hold such a switch; a document may name one to say so.
# Put together from two halves, so that this file does not hold one itself.
WEAKER_SANDBOX = re.compile(r"--(?:no|disable)-[a-z-]*" + "sandbox")
RUNS_SOMETHING = {".rs", ".py", ".js", ".sh", ".yml", ".yaml", ".toml", ".json"}

# The name of the private working folder, which no committed file may name.
# It is put together here so that this file does not name it either.
PRIVATE_FOLDER = ".git" + "-exclude"
HOME_PATH = re.compile(r"/(?:home|Users)/[A-Za-z0-9_.-]+")
WINDOWS_HOME_PATH = re.compile(r"\b[A-Za-z]:\\{1,2}Users\\{1,2}[A-Za-z0-9_.-]+")
# Tests in the file of the code that they test, and a test wherever it stands.
INLINE_TESTS = re.compile(r"^[ \t]*(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+tests\s*\{", re.MULTILINE)
A_TEST = re.compile(r"^[ \t]*#\[(?:tokio::)?test\b", re.MULTILINE)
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

# The one folder of the repository for files that the project did not write:
# notices that a license asks to be passed on with the program, and nothing
# else. They are not ours to correct, so no rule of text reads the folder, and
# it holds only what is named here: unit 003/06.
NOTICES_FOLDER = "tools/archive/notices/"
NOTICES = {"tools/archive/notices/musl/COPYRIGHT", "tools/archive/notices/musl/README.txt"}

# The database of the gate `db`: the image `postgis/postgis:18-3.7`, pinned by
# the digest of its index. A change of the pin is a change for review.
DATABASE_IMAGE = (
    "docker.io/postgis/postgis@sha256:5444531ee802df86c55f9c9b36f95b1c56b99768278c48105e9e927fe8359a7a"
)
# The roles that an operator sets up, and the database that the tests copy.
DATABASE_SETUP = """\
CREATE ROLE satorom_owner LOGIN PASSWORD '{password}';
CREATE ROLE satorom_keeper LOGIN PASSWORD '{password}';
CREATE ROLE satorom_web LOGIN PASSWORD '{password}';
CREATE DATABASE satorom_template IS_TEMPLATE true ENCODING 'UTF8';
\\connect satorom_template
CREATE EXTENSION postgis;
"""

# The signals that end a gate in order: the one of whoever stops it, and the
# one of a terminal that closes.
ENDING_SIGNALS = (signal.SIGTERM, signal.SIGHUP)
# How long what a gate started has to end when the gate ends before it.
STOP_LIMIT = 30.0

# How long the browser of the gate `e2e` has to start and write an empty page.
BROWSER_START_LIMIT = 60.0

# The second set of rules of the gate `e2e`: axe-core (MPL-2.0), one named
# version from the public registry of packages. It is checked by its checksum
# and is never committed. A change of the pin is a change for review.
AXE_VERSION = "4.14.1"
AXE_ARCHIVE = f"https://registry.npmjs.org/axe-core/-/axe-core-{AXE_VERSION}.tgz"
AXE_ARCHIVE_SHA256 = "e6b0ce02b84d892e2e33e403485e7f3d6c29e2be6df65daf44d89ba564139745"
AXE_SCRIPT_SHA256 = "29348999450cdf2849a8e70b7912fc2da85a849da39c0d0d5394f51d4a9ed95c"

RFC_FOLDERS = {
    "draft": "Draft",
    "proposed": "Proposed",
    "accepted": "Accepted",
    "done": "Implemented",
    "archive": ("Withdrawn", "Superseded"),
}


# What a test writes when it is run a second time, because it failed while
# the guard had stopped it: `crates/satorom-test-support/src/stops.rs`.
SECOND_RUN = ": RUN AGAIN, as run "
# How many such lines the gate that runs now has shown.
second_runs = 0


def say(line: str) -> None:
    """Writes a line of the gate. A terminal that has closed takes nothing, and
    that must not stop what the gate still has to end."""
    with contextlib.suppress(OSError):
        print(line, flush=True)


def end_in_order() -> None:
    """Lets a signal that ends the gate act as an exception does, so that what
    was started is ended and removed on the way out."""

    def ends(signum: int, _frame: object) -> None:
        # A second signal must not cut the cleaning up short.
        for each in ENDING_SIGNALS:
            signal.signal(each, signal.SIG_IGN)
        sys.exit(128 + signum)

    for each in ENDING_SIGNALS:
        # Left alone where it is ignored, as under `nohup`.
        if signal.getsignal(each) != signal.SIG_IGN:
            signal.signal(each, ends)


@contextlib.contextmanager
def started(command: list[str], **options: object) -> Iterator[subprocess.Popen]:
    """Starts a command and, where the gate ends before the command does, ends
    it: told to end, waited for, and only then killed. The guard passes the
    signal on to what it runs, which a kill of the guard would leave behind."""
    with subprocess.Popen(command, **options) as process:
        try:
            yield process
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    # What it still writes is read, so that it can end.
                    process.communicate(timeout=STOP_LIMIT)
                except subprocess.TimeoutExpired:
                    process.kill()


def completed(command: list[str], *, input: str | None = None, **options: object) -> subprocess.CompletedProcess:
    """`subprocess.run` for what a gate starts, which is ended in order."""
    if input is not None:
        options["stdin"] = subprocess.PIPE
    with started(command, **options) as process:
        written, errors = process.communicate(input)
    return subprocess.CompletedProcess(command, process.returncode, written, errors)


def run(
    command: list[str],
    *,
    heavy: bool,
    beside: bool,
    env: dict[str, str] | None = None,
    tests: bool = False,
) -> bool:
    """Runs one command in the repository and says whether it succeeded.

    A command that runs tests is read while it writes, so that every second
    run of a test is counted. On the build server nothing stops a test: a
    second run there fails the command, because it could hide a fault.
    """
    global second_runs
    if heavy and not ON_BUILD_SERVER:
        guard = [sys.executable, str(ROOT / "tools" / "heavy.py")]
        if beside:
            guard += ["--beside", "--give-up-after", "600"]
        command = [*guard, "--", *command]
    say(f"  $ {' '.join(command)}")
    environment = {**os.environ, **(env or {})}
    if not tests:
        return completed(command, cwd=ROOT, env=environment).returncode == 0

    seen = 0
    with started(
        command,
        cwd=ROOT,
        env=environment,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        encoding="utf-8",
        errors="replace",
    ) as running:
        assert running.stdout is not None
        for line in running.stdout:
            with contextlib.suppress(OSError):
                sys.stdout.write(line)
                sys.stdout.flush()
            seen += SECOND_RUN in line
    second_runs += seen
    if seen and ON_BUILD_SERVER:
        print(f"  tests run again: {seen}, on the build server, where nothing stops a test")
        return False
    return running.returncode == 0


def gate_fmt(beside: bool) -> bool:
    return run(["cargo", "fmt", "--all", "--check"], heavy=False, beside=beside)


def gate_clippy(beside: bool) -> bool:
    command = ["cargo", "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"]
    return run(command, heavy=True, beside=beside)


def gate_test(beside: bool) -> bool:
    return run(["cargo", "test", "--workspace", "--locked"], heavy=True, beside=beside, tests=True)


def container_tool() -> str | None:
    """The tool that runs containers here: `podman`, or else `docker`."""
    return shutil.which("podman") or shutil.which("docker")


def database_is_ready(tool: str, container: str, give_up_after: float = 120.0) -> bool:
    """Waits until the server in the container answers on its port."""
    # While the image sets itself up, its server listens on a local socket
    # only, so asking over TCP waits for the server that stays.
    command = [tool, "exec", container, "pg_isready", "--host", "127.0.0.1", "--username", "postgres"]
    deadline = time.monotonic() + give_up_after
    while time.monotonic() < deadline:
        if completed(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE).returncode == 0:
            return True
        time.sleep(1)
    return False


def set_up_database(tool: str, container: str, password: str) -> str | None:
    """Creates the roles and the template, and returns the port of the server."""
    if not database_is_ready(tool, container):
        print("  the database did not start; its log follows")
        completed([tool, "logs", "--tail", "40", container])
        return None
    # The statements hold a password, so they are written to the standard
    # input and are never part of a command.
    psql = [tool, "exec", "--interactive", container, "psql", "--username", "postgres"]
    made = completed(
        [*psql, "--quiet", "--set", "ON_ERROR_STOP=1"],
        input=DATABASE_SETUP.format(password=password),
        text=True,
    )
    if made.returncode != 0:
        return None
    mapped = completed(
        [tool, "port", container, "5432/tcp"],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    if mapped.returncode != 0:
        return None
    return mapped.stdout.split()[0].rsplit(":", 1)[1]


def gate_db(beside: bool) -> bool:
    """The tests that need a database, against one that is thrown away."""
    tool = container_tool()
    if tool is None:
        print("  neither podman nor docker is installed")
        return False
    print(f"  containers are run by {Path(tool).name}")
    tests = ["cargo", "test", "--locked", "-p", "satorom-store", "-p", "satorom"]
    # Built first, so that no database waits while the guard does.
    if not run([*tests, "--no-run"], heavy=True, beside=beside):
        return False

    password = secrets.token_hex(24)
    container = f"satorom-db-{secrets.token_hex(6)}"
    start = [
        tool, "run", "--detach", "--rm", "--name", container,
        # Named here and given its value through the environment.
        "--env", "POSTGRES_PASSWORD",
        "--publish", "127.0.0.1::5432",
        DATABASE_IMAGE,
        # The data is thrown away with the container.
        "-c", "max_connections=200", "-c", "fsync=off", "-c", "full_page_writes=off",
        # The guard can stop the tests in the middle of logging in, and the
        # server's clock runs on. A minute, the default, has not been enough.
        "-c", "authentication_timeout=600s",
    ]

    try:
        if not run(start, heavy=False, beside=beside, env={"POSTGRES_PASSWORD": password}):
            return False
        port = set_up_database(tool, container, password)
        if port is None:
            return False
        return run(
            [*tests, "--", "--ignored"],
            heavy=True,
            beside=beside,
            env={"SATOROM_TEST_PORT": port, "SATOROM_TEST_PASSWORD": password},
            tests=True,
        )
    finally:
        run([tool, "rm", "--force", "--volumes", container], heavy=False, beside=beside)


def checked(data: bytes, expected: str, what: str) -> bool:
    """Says whether a downloaded file is the one that was named."""
    found = hashlib.sha256(data).hexdigest()
    if found != expected:
        print(f"  {what} is refused: its SHA-256 is {found} and not {expected}")
    return found == expected


def e2e_folder() -> Path:
    """What the gate `e2e` keeps and writes, under `target/`."""
    return ROOT / os.environ.get("CARGO_TARGET_DIR", "target") / "e2e"


def axe_script() -> Path | None:
    """The script of axe-core, downloaded once and kept under `target/`."""
    folder = e2e_folder()
    folder.mkdir(parents=True, exist_ok=True)
    archive = folder / f"axe-core-{AXE_VERSION}.tgz"
    if not archive.exists():
        print(f"  downloading {AXE_ARCHIVE}", flush=True)
        try:
            with urllib.request.urlopen(AXE_ARCHIVE, timeout=120) as answer:
                data = answer.read()
        except OSError as error:
            print(f"  axe-core cannot be downloaded: {error}")
            return None
        if not checked(data, AXE_ARCHIVE_SHA256, "the archive that was downloaded"):
            return None
        archive.write_bytes(data)
    data = archive.read_bytes()
    if not checked(data, AXE_ARCHIVE_SHA256, f"{archive} (delete it to download it again)"):
        return None
    # One file is read out of the archive by its name. Nothing is unpacked.
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as packed:
        member = packed.extractfile("package/axe.min.js")
        assert member is not None
        script = member.read()
    if not checked(script, AXE_SCRIPT_SHA256, "the script in the archive"):
        return None
    path = folder / "axe.min.js"
    path.write_bytes(script)
    return path


def chromium_and_driver() -> tuple[str, str] | None:
    """The browser and its driver, where both are installed."""
    browser = shutil.which("chromium") or shutil.which("chromium-browser")
    driver = shutil.which("chromedriver")
    # The image of the build server names the folder of its driver.
    if driver is None and "CHROMEWEBDRIVER" in os.environ:
        driver = shutil.which("chromedriver", path=os.environ["CHROMEWEBDRIVER"])
    if browser is None or driver is None:
        missing = "Chromium" if browser is None else "chromedriver"
        print(f"  {missing} is not installed: install Chromium and the ChromeDriver of the same version")
        return None
    return browser, driver


def browser_starts(browser: str) -> bool:
    """Starts the browser by itself and says whether it wrote a page.

    A browser that cannot start would otherwise show as every test failing
    with "session not created", which does not say why. This does not run
    through the guard: it is one empty page, with a limit of its own.
    """
    home = e2e_folder() / "start"
    shutil.rmtree(home, ignore_errors=True)
    home.mkdir(parents=True)
    page, said = home / "page.html", home / "said.txt"
    command = [
        browser,
        "--headless=new",
        f"--user-data-dir={home / 'profile'}",
        # It reaches nothing: it is shown no name and no address.
        "--host-resolver-rules=MAP * ~NOTFOUND",
        "--no-first-run",
        "--disable-background-networking",
        "--disable-component-update",
        "--disable-crash-reporter",
        "--dump-dom",
        "about:blank",
    ]
    # Nothing of the user's own: no settings, no flags, no profile.
    environment = {
        "PATH": os.environ.get("PATH", ""),
        "HOME": str(home),
        "XDG_CONFIG_HOME": str(home / "config"),
        "XDG_CACHE_HOME": str(home / "cache"),
    }
    print(f"  $ {' '.join(command)}", flush=True)
    # To files and not to pipes, which a process that the browser leaves behind
    # would hold open. A group of its own, so that all of it can be ended.
    with page.open("wb") as written, said.open("wb") as errors:
        started = subprocess.Popen(
            command,
            env=environment,
            stdin=subprocess.DEVNULL,
            stdout=written,
            stderr=errors,
            process_group=0,
        )
        try:
            code: int | None = started.wait(timeout=BROWSER_START_LIMIT)
        except subprocess.TimeoutExpired:
            code = None
        finally:
            with contextlib.suppress(ProcessLookupError):
                os.killpg(started.pid, signal.SIGKILL)
            started.wait()
    wrote_a_page = "<html" in page.read_text(encoding="utf-8", errors="replace")
    if code == 0 and wrote_a_page:
        shutil.rmtree(home, ignore_errors=True)
        return True
    if code is None:
        print(f"  the browser did not end within {BROWSER_START_LIMIT:.0f} seconds")
    elif code != 0:
        print(f"  the browser does not start: it ended with {code}")
    else:
        print("  the browser started and wrote no page")
    print("  the last lines of what it said:")
    for line in said.read_text(encoding="utf-8", errors="replace").splitlines()[-20:]:
        print(f"    {line}")
    print(
        "  The usual cause is the sandbox of the browser. Read docs/src/guide/development.md,\n"
        '  "When the browser cannot start".'
    )
    return False


def gate_e2e(beside: bool) -> bool:
    """The checks of the rendered pages, in a real browser."""
    found = chromium_and_driver()
    if found is None:
        return False
    browser, driver = found
    for program in found:
        completed([program, "--version"])
    if not browser_starts(browser):
        return False
    script = axe_script()
    if script is None:
        return False
    tests = ["cargo", "test", "--locked", "-p", "satorom-e2e"]
    if not run([*tests, "--no-run"], heavy=True, beside=beside):
        return False
    return run(
        [*tests, "--", "--ignored"],
        heavy=True,
        beside=beside,
        env={
            "SATOROM_E2E_BROWSER": browser,
            "SATOROM_E2E_CHROMEDRIVER": driver,
            "SATOROM_E2E_AXE": str(script),
        },
        tests=True,
    )


def gate_deny(beside: bool) -> bool:
    if shutil.which("cargo-deny") is None:
        print("  cargo-deny is not installed: cargo install --locked cargo-deny")
        return False
    return run(["cargo", "deny", "--locked", "check"], heavy=False, beside=beside)


# The target of a link: in angle brackets it may hold spaces, and a title may
# follow it.
LINK_TARGET = r"""(<[^<>]*>|[^)\s]+)(?:\s+(?:"[^"]*"|'[^']*'|\([^)]*\)))?"""
MARKDOWN_LINK = re.compile(r"\[[^\]]*\]\(\s*" + LINK_TARGET + r"\s*\)")
# The definition of a reference, a line of its own. A footnote is none.
REFERENCE_LINK = re.compile(r"^\s{0,3}\[(?!\^)[^\]]+\]:\s*" + LINK_TARGET + r"\s*$")
# The marks that open and close a block of code, with what stands after them.
CODE_FENCE = re.compile(r"\s*(`{3,}|~{3,})(.*)$")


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
        # The marks that opened the block of code, while the lines are in one.
        fence = ""
        for number, line in enumerate((read_text(path) or "").splitlines(), 1):
            marks = CODE_FENCE.match(line)
            if fence:
                # Closed by the same mark, as many times or more, and no word.
                if marks and marks[1].startswith(fence) and not marks[2].strip():
                    fence = ""
                continue
            if marks and not (marks[1].startswith("`") and "`" in marks[2]):
                fence = marks[1]
                continue
            line = re.sub(r"`[^`]*`", "", line)
            definition = REFERENCE_LINK.match(line)
            targets = MARKDOWN_LINK.findall(line) + ([definition[1]] if definition else [])
            for target in targets:
                target = target.removeprefix("<").removesuffix(">")
                if target.startswith("#") or re.match(r"[A-Za-z][A-Za-z0-9+.-]*:", target):
                    continue
                place = target.split("#", 1)[0]
                # A path from the root of a file system is no path of the repository.
                if place.startswith("/") or not (path.parent / place).exists():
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


def lines_of(pattern: re.Pattern[str], text: str) -> list[tuple[int, str]]:
    """The lines on which a pattern is found, each once, with what was found
    there first."""
    found: dict[int, str] = {}
    for match in pattern.finditer(text):
        found.setdefault(text.count("\n", 0, match.start()) + 1, match[0])
    return list(found.items())


def text_problems(path: Path, name: str, text: str) -> list[str]:
    """What the rules refuse in the text of one file, each with its line."""
    problems: list[str] = []

    def refuse(pattern: re.Pattern[str], what: str) -> None:
        for line, found in lines_of(pattern, text):
            problems.append(f"{name}:{line}: {what.replace('{}', found.strip())}")

    # The repository is public. Nothing in it says where it is worked on.
    refuse(re.compile(re.escape(PRIVATE_FOLDER)), "names the private working folder")
    refuse(HOME_PATH, "names a home directory ({})")
    refuse(WINDOWS_HOME_PATH, "names a home directory ({})")
    # A script says what runs it in its first line, whatever its name is.
    if path.suffix in RUNS_SOMETHING or text.startswith("#!"):
        refuse(WEAKER_SANDBOX, "a browser without its whole sandbox ({})")
    if name not in NOT_OURS_TO_RESPELL:
        refuse(BRITISH_FORMS, "British spelling ({})")
    if path.suffix == ".rs":
        # One layout for modules and one place for tests.
        if path.name == "mod.rs":
            problems.append(f"{name}: a module is `name.rs` beside `name/`, not `mod.rs`")
        refuse(INLINE_TESTS, "tests live in `tests.rs` beside the module, not inline")
        # A test of a built program is in the folder `tests` of its crate.
        of_a_program = re.fullmatch(r"crates/[^/]+/tests/.+\.rs", name) is not None
        if path.name != "tests.rs" and not of_a_program:
            refuse(A_TEST, "a test outside a `tests.rs` file")
    return problems


def gate_rules(beside: bool) -> bool:
    """The rules of the repository that a machine can check."""
    problems: list[str] = []

    for path in tracked_files():
        name = path.relative_to(ROOT).as_posix()
        if name.startswith(NOTICES_FOLDER):
            if name not in NOTICES:
                problems.append(f"{name}: the folder of notices holds nothing but what unit 003/06 names")
            continue
        data = path.read_bytes()
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError as error:
            line = data.count(b"\n", 0, error.start) + 1
            problems.append(f"{name}:{line}: is not text in UTF-8")
            continue
        problems += text_problems(path, name, text)

    problems += rfc_problems()

    for problem in problems:
        print(f"  {problem}")
    # The tests of the tools need no build, so they run without the guard.
    tests = [sys.executable, "-B", "-m", "unittest", "discover", "--start-directory", "tools/tests"]
    tested = run(tests, heavy=False, beside=beside)
    return tested and not problems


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
            text = read_text(path) or ""
            status = re.search(r"^\*\*Status\.\*\*\s*(.+)$", text, re.MULTILINE)
            allowed = (states,) if isinstance(states, str) else states
            if not status or not status.group(1).startswith(allowed):
                # Where there is no line of the status, there is none to name.
                line = f":{text.count(chr(10), 0, status.start()) + 1}" if status else ""
                problems.append(f"{name}{line}: the Status does not say {' or '.join(allowed)}")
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
    "db": gate_db,
    "e2e": gate_e2e,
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
    end_in_order()
    unknown = [name for name in arguments.gates if name not in GATES]
    if unknown:
        parser.error(f"no such gate: {', '.join(unknown)} (there are: {', '.join(GATES)})")

    global second_runs
    results: dict[str, tuple[bool, float, int]] = {}
    for name in arguments.gates or list(GATES):
        print(f"gate: {name}", flush=True)
        started = time.monotonic()
        second_runs = 0
        passed = GATES[name](arguments.beside)
        results[name] = (passed, time.monotonic() - started, second_runs)

    print()
    for name, (passed, seconds, again) in results.items():
        note = ""
        if again:
            # Said where everybody looks: a second run can hide a fault that
            # shows only now and then.
            # The number comes last: before the words it reads as a time.
            note = f"   tests run again after a stop: {again} (read above what failed)"
        print(f"  {'pass' if passed else 'FAIL'}  {name:7} {seconds:6.1f} s{note}")
    return 0 if all(passed for passed, _, _ in results.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
