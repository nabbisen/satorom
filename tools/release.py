#!/usr/bin/env python3
"""Builds the archive of a release, and checks one.

    tools/release.py build --target x86_64 --out DIRECTORY
    tools/release.py check ARCHIVE
    tools/release.py notes --out FILE

`build` writes, for one of the two kinds of machine, the archive of the
program and the list of what the program is built from (SPDX 2.3). The target
of Rust has to be installed; the script does not install it. The program is
built without a library of the system and without the paths of the machine
that builds it. The same commit gives the same bytes. The archive carries the
licenses of everything that is in the program: of the packages that the build
tool reports, of the standard library of Rust, which the toolchain brings,
and of the C library, whose notice the repository keeps.

`check` compares a finished archive with the checkout that it runs in, which
has to be that of the commit of the archive. It looks in the program for the
paths of the machine that it runs on, and it starts the program to ask for
its version: run it on an archive that you or the workflow built.

`notes` writes the part of the change log for the version of the workspace,
which the workflow of a release gives to the draft of the release.

It needs nothing but Python and the Rust toolchain of the repository. On a
developer's machine the build runs through `tools/heavy.py`; a build server
sets `CI`, and there the command runs directly.
"""

from __future__ import annotations

import argparse
import datetime
import gzip
import hashlib
import io
import json
import os
import platform
import re
import struct
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zlib
from dataclasses import dataclass
from pathlib import Path

import gate

ROOT = Path(__file__).resolve().parent.parent
PACKAGE = "satorom"
PROGRAM = "satorom"
TARGETS = {"x86_64": "x86_64-unknown-linux-musl", "aarch64": "aarch64-unknown-linux-musl"}
# What the header of a program says about the kind of machine that it is for.
ELF_MACHINES = {"x86_64": 62, "aarch64": 183}
ARCHIVE_NAME = re.compile(r"satorom-(?P<version>.+)-linux-(?P<machine>x86_64|aarch64)\.tar\.gz")
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
# The words of the file `README.txt` of an archive.
WORDS = "tools/archive/README.txt"
# The notice of musl, the C library that the toolchain links into the program,
# and beside it the record that says of which release it is.
MUSL_NOTICES = "tools/archive/notices/musl"

# The British spelling of "license" is put together, so that this file does
# not hold it.
_TEXT_NAMES = ["license", "lice" + "nce", "copying", "unlicense"]
# A file of a package that the archive takes along.
TAKEN_ALONG = re.compile("|".join([*_TEXT_NAMES, "notice"]), re.IGNORECASE)
# A file at the top of a package that is a license text: a notice is none.
LICENSE_TEXT = re.compile("|".join(_TEXT_NAMES), re.IGNORECASE)

DIRECTORY_MODE = 0o755
PROGRAM_MODE = 0o755
FILE_MODE = 0o644


class Failure(Exception):
    """Why the script ends without doing what it was asked."""


def said(command: list[str], *, cwd: Path = ROOT, env: dict[str, str] | None = None) -> str:
    """Runs a command that only reports, and returns what it wrote."""
    try:
        done = subprocess.run(command, cwd=cwd, env=env, capture_output=True, text=True, encoding="utf-8")
    except OSError as error:
        raise Failure(f"{command[0]} cannot be run: {error}") from error
    if done.returncode != 0:
        raise Failure(f"{' '.join(command)} ended with code {done.returncode}:\n{done.stderr.strip()}")
    return done.stdout


# What is known about the checkout.


def workspace_version(root: Path = ROOT) -> str:
    manifest = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    return manifest["workspace"]["package"]["version"]


def commit_of(root: Path = ROOT) -> tuple[str, int]:
    """The commit of the checkout and its time, in seconds."""
    commit, time = said(["git", "log", "-1", "--format=%H %ct"], cwd=root).split()
    return commit, int(time)


def committed(root: Path = ROOT) -> None:
    """Fails unless the checkout is what its commit holds: an archive names
    the commit that it is built from, and that has to be true."""
    more = said(["git", "status", "--porcelain", "--untracked-files=all"], cwd=root).rstrip()
    if more:
        raise Failure(
            "an archive is built from a commit, and the checkout holds changes that are not committed, "
            f"or files that git does not know:\n\n{more}\n\nCommit them, or build from a clean checkout."
        )


def deploy_files(root: Path = ROOT) -> dict[str, Path]:
    """The folder `deploy/` as the repository has it, each file by its name."""
    names = said(["git", "ls-files", "-z", "--", "deploy"], cwd=root).split("\0")
    return {name: root / name for name in names if name}


# What the program is built from.


@dataclass(frozen=True)
class Package:
    """One package of somebody else that is linked into the program."""

    name: str
    version: str
    source: str | None
    checksum: str
    license: str | None
    folder: Path


def linked(triple: str, manifest: Path) -> list[tuple[str, str]]:
    """What the build tool says is linked into the program: the packages of a
    normal build for the target, without procedural macros."""
    written = said([
        "cargo", "tree", "--manifest-path", str(manifest), "--package", PACKAGE, "--locked",
        "--target", triple, "--edges", "normal,no-proc-macro", "--prefix", "none", "--format", "{p}",
    ])
    found = set()
    for line in written.splitlines():
        words = line.split()
        if len(words) >= 2 and words[1].startswith("v"):
            found.add((words[0], words[1][1:]))
    return sorted(found)


def metadata_of(triple: str, manifest: Path) -> dict:
    return json.loads(said([
        "cargo", "metadata", "--manifest-path", str(manifest), "--locked", "--format-version", "1",
        "--filter-platform", triple,
    ]))


def packages_of(names: list[tuple[str, str]], metadata: dict, lock: str) -> list[Package]:
    """The packages among `names` that are not of the workspace itself, with
    what is known of each: the checksum is the one of the lock file."""
    checksums = {
        (entry["name"], entry["version"], entry.get("source")): entry.get("checksum")
        for entry in tomllib.loads(lock)["package"]
    }
    members = set(metadata["workspace_members"])
    known: dict[tuple[str, str], dict] = {}
    for package in metadata["packages"]:
        key = (package["name"], package["version"])
        if key in known:
            raise Failure(f"two packages are called {key[0]} {key[1]}")
        known[key] = package
    found = []
    for name, version in names:
        package = known.get((name, version))
        if package is None:
            raise Failure(f"nothing is known of the package {name} {version}")
        if package["id"] in members:
            continue
        checksum = checksums.get((name, version, package["source"]))
        if not checksum:
            raise Failure(f"the lock file has no checksum for the package {name} {version}")
        found.append(Package(
            name=name,
            version=version,
            source=package["source"],
            checksum=checksum,
            license=package["license"],
            folder=Path(package["manifest_path"]).parent,
        ))
    return found


def linked_packages(triple: str, root: Path = ROOT) -> tuple[list[Package], dict]:
    manifest = root / "Cargo.toml"
    names = linked(triple, manifest)
    metadata = metadata_of(triple, manifest)
    lock = (root / "Cargo.lock").read_text(encoding="utf-8")
    return packages_of(names, metadata, lock), metadata


# What the toolchain links into the program.


@dataclass(frozen=True)
class Toolchain:
    """The toolchain of the repository: its release, and its own folder."""

    release: str
    folder: Path


def toolchain() -> Toolchain:
    written = said(["rustc", "--version", "--verbose"])
    release = re.search(r"^release: (\S+)$", written, re.MULTILINE)
    if release is None:
        raise Failure("rustc does not say its release")
    return Toolchain(release[1], Path(said(["rustc", "--print", "sysroot"]).strip()))


def standard_library_texts(folder: Path) -> dict[str, Path]:
    """What a toolchain brings about the licenses of its standard library."""
    brought = folder / "share" / "doc" / "rust"
    document, texts = brought / "COPYRIGHT-library.html", brought / "licenses"
    if not document.is_file():
        raise Failure(f"the toolchain does not bring the file {document}")
    found = sorted(path for path in texts.rglob("*") if path.is_file()) if texts.is_dir() else []
    if not found:
        raise Failure(f"the toolchain does not bring license texts in the folder {texts}")
    below = "licenses/rust-standard-library"
    return {
        f"{below}/{document.name}": document,
        **{f"{below}/licenses/{path.relative_to(texts).as_posix()}": path for path in found},
    }


def member_of(library: bytes, wanted: str) -> bytes | None:
    """The member of that name of a library, which is an archive of `ar`."""
    if library[:8] != b"!<arch>\n":
        raise ValueError("not a library")
    at = 8
    while at + 60 <= len(library):
        name = library[at:at + 16].decode("ascii", "replace").rstrip()
        size = int(library[at + 48:at + 58])
        # A short name ends with a slash. A long one stands elsewhere, and
        # none that is looked for here is long.
        if name == f"{wanted}/":
            return library[at + 60:at + 60 + size]
        at += 60 + size + size % 2
    return None


def constant_of(compiled: bytes, symbol: str) -> bytes | None:
    """The text that a symbol of a compiled file of 64 bits names."""
    if compiled[:6] != b"\x7fELF\x02\x01":
        raise ValueError("not a compiled file of 64 bits")
    (headers_at,) = struct.unpack_from("<Q", compiled, 40)
    size, count = struct.unpack_from("<HH", compiled, 58)
    sections = [struct.unpack_from("<IIQQQQIIQQ", compiled, headers_at + index * size) for index in range(count)]
    for _, kind, _, _, table_at, table_length, link, _, _, _ in sections:
        if kind != 2:  # the table of symbols
            continue
        names_at = sections[link][4]
        for at in range(table_at, table_at + table_length, 24):
            name, _, _, section, value, length = struct.unpack_from("<IBBHQQ", compiled, at)
            start = names_at + name
            if compiled[start:compiled.index(b"\0", start)] != symbol.encode() or not 0 < section < len(sections):
                continue
            place = sections[section][4] + value
            return compiled[place:place + length].split(b"\0")[0]
    return None


def musl_release(libraries: Path) -> str:
    """The release of musl that a toolchain holds for a target, as the C
    library itself states it. No table says which Rust brings which."""
    library = libraries / "self-contained" / "libc.a"
    if not library.is_file():
        raise Failure(f"the toolchain has no C library at {library}")
    try:
        member = member_of(library.read_bytes(), "version.lo")
        # The constant of musl itself: the file also holds the release of the
        # compiler that built it, which looks like one of musl.
        stated = None if member is None else constant_of(member, "__libc_version")
    except (ValueError, IndexError, struct.error):
        stated = None
    if stated is None or not re.fullmatch(rb"[0-9]+\.[0-9]+\.[0-9]+", stated):
        raise Failure(f"the C library {library} states no release of musl")
    return stated.decode("ascii")


def musl_record(root: Path = ROOT) -> tuple[str, str]:
    """The release of musl whose notice the repository keeps, and the
    checksum that the notice has to have."""
    record = (root / MUSL_NOTICES / "README.txt").read_text(encoding="utf-8")
    values = []
    for key in ["release", "sha256 of COPYRIGHT"]:
        found = re.search(rf"^{key}: (\S+)$", record, re.MULTILINE)
        if found is None:
            raise Failure(f"{MUSL_NOTICES}/README.txt does not say \"{key}:\"")
        values.append(found[1])
    return values[0], values[1]


def musl_notice(held: str, root: Path = ROOT) -> None:
    """Fails unless the kept notice is the one that its record names, and is
    that of the release that the toolchain holds."""
    release, checksum = musl_record(root)
    found = hashlib.sha256((root / MUSL_NOTICES / "COPYRIGHT").read_bytes()).hexdigest()
    if found != checksum:
        raise Failure(
            f"{MUSL_NOTICES}/COPYRIGHT is not the file that the record beside it names: its SHA-256 is {found}"
        )
    if held != release:
        raise Failure(
            f"the toolchain holds musl {held}, and the notice in {MUSL_NOTICES}/ is of {release}. "
            f"Fetch the notice of {held} from musl's release, and change the record beside it"
        )


def offers_apache(expression: str) -> bool:
    """Whether a license expression can be met with Apache-2.0 alone. What
    cannot be read offers nothing."""
    tokens = re.findall(r"\(|\)|/|[A-Za-z0-9.+-]+|\S", expression)
    position = 0

    def next_is(*words: str) -> bool:
        nonlocal position
        if position < len(tokens) and tokens[position] in words:
            position += 1
            return True
        return False

    def one() -> bool:
        nonlocal position
        if next_is("("):
            value = either()
            if not next_is(")"):
                raise ValueError(expression)
            return value
        if position >= len(tokens) or tokens[position] in (")", "/", "OR", "AND", "WITH"):
            raise ValueError(expression)
        name = tokens[position]
        position += 1
        if next_is("WITH"):
            position += 1
            return False
        return name == "Apache-2.0"

    def both() -> bool:
        value = one()
        while next_is("AND"):
            value = one() and value
        return value

    def either() -> bool:
        value = both()
        while next_is("OR", "/"):
            value = both() or value
        return value

    try:
        value = either()
    except ValueError:
        return False
    return value and position == len(tokens)


def taken_along(package: Package) -> list[str]:
    """The license texts and notices of a package, in any of its folders."""
    found = []
    for folder, _, files in os.walk(package.folder):
        for name in files:
            if not TAKEN_ALONG.match(name):
                continue
            path = Path(folder, name)
            if path.is_symlink():
                raise Failure(f"a license file of the package {package.name} {package.version} is a link")
            found.append(path.relative_to(package.folder).as_posix())
    return sorted(found)


# The first words of `licenses/README.txt`.
FIRST_WORDS = """\
The licenses of what is in the program, besides satorom itself.

Each package that is linked into the program is named below with its
version and with the license as it declares it. Its own license texts and
notices are in the folder of that name. Where a package offers a choice of
licenses, satorom uses it under one of them that the project accepts; which
those are is in the file deny.toml of the repository.

The toolchain links more into the program, which is in no package of the
list. The folder rust-standard-library/ is what Rust {rust} brings about
the licenses of its standard library: one document, and the license texts
that the toolchain names. Some of those texts are for parts of the
toolchain that are not in the program.

The folder musl/ is the notice of musl {musl}, the C library that the
toolchain links into the program.
"""


def licenses_of(packages: list[Package], *, rust: str, musl: str) -> dict[str, Path | bytes]:
    """The folders of the packages under `licenses/` of an archive, and the
    words that say what the folder holds. Fails, by name, for a package that
    brings no license text and does not offer Apache-2.0."""
    files: dict[str, Path | bytes] = {}
    lines = [*FIRST_WORDS.format(rust=rust, musl=musl).splitlines(), ""]
    for package in sorted(packages, key=lambda each: (each.name, each.version)):
        folder = f"{package.name}-{package.version}"
        found = taken_along(package)
        for name in found:
            files[f"licenses/{folder}/{name}"] = package.folder / name
        declared = package.license or "no license expression"
        lines.append(f"{package.name} {package.version}: {declared}")
        if any("/" not in name and LICENSE_TEXT.match(name) for name in found):
            continue
        if not offers_apache(package.license or ""):
            raise Failure(
                f"the package {package.name} {package.version} brings no license text, "
                f"and its license ({declared}) does not offer Apache-2.0"
            )
        lines.append("  It brings no license text of its own. It offers Apache-2.0, and the text")
        lines.append("  of that license is the file LICENSE at the top of this archive.")
    files["licenses/README.txt"] = ("\n".join(lines) + "\n").encode("utf-8")
    return files


# The list of contents.


def download_location(package: Package) -> str:
    if package.source == CRATES_IO:
        return f"https://crates.io/api/v1/crates/{package.name}/{package.version}/download"
    return package.source or "NOASSERTION"


def spdx_id(package: Package) -> str:
    return "SPDXRef-Package-" + re.sub(r"[^A-Za-z0-9.-]", "-", f"{package.name}-{package.version}")


def of_the_toolchain(name: str, release: str, license: str, remark: str) -> dict:
    """The entry of something that the toolchain links into the program. The
    lock file has no checksum for it."""
    return {
        "SPDXID": f"SPDXRef-Toolchain-{name}",
        "name": name,
        "versionInfo": release,
        "downloadLocation": "NOASSERTION",
        "filesAnalyzed": False,
        "licenseDeclared": license,
        "comment": remark,
    }


def contents_list(
    packages: list[Package], *, version: str, machine: str, commit: str, time: int, rust: str, musl: str,
) -> bytes:
    """The list of contents of one archive, a document of SPDX 2.3."""
    name = f"satorom-{version}-linux-{machine}"
    program = {
        "SPDXID": "SPDXRef-satorom",
        "name": PROGRAM,
        "versionInfo": version,
        "sourceInfo": f"built from commit {commit}",
        "downloadLocation": "NOASSERTION",
        "filesAnalyzed": False,
        "licenseDeclared": "Apache-2.0",
        "primaryPackagePurpose": "APPLICATION",
    }
    ordered = sorted(packages, key=lambda each: (each.name, each.version))
    entries = [
        {
            "SPDXID": spdx_id(package),
            "name": package.name,
            "versionInfo": package.version,
            "downloadLocation": download_location(package),
            "filesAnalyzed": False,
            "checksums": [{"algorithm": "SHA256", "checksumValue": package.checksum}],
            # The old way to write "OR" is not one of SPDX.
            "licenseDeclared": re.sub(r"\s*/\s*", " OR ", package.license) if package.license else "NOASSERTION",
            "externalRefs": [{
                "referenceCategory": "PACKAGE-MANAGER",
                "referenceType": "purl",
                "referenceLocator": f"pkg:cargo/{package.name}@{package.version}",
            }],
        }
        for package in ordered
    ]
    entries += [
        of_the_toolchain(
            "rust-standard-library", rust, "MIT OR Apache-2.0",
            "It stands for the standard library of Rust and the packages inside it, which the folder "
            "licenses/rust-standard-library/ of the archive lists.",
        ),
        of_the_toolchain(
            "musl", musl, "MIT",
            "It is the C library that the toolchain brings for the target and links into the program.",
        ),
    ]
    created = datetime.datetime.fromtimestamp(time, datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    document = {
        "spdxVersion": "SPDX-2.3",
        "dataLicense": "CC0-1.0",
        "SPDXID": "SPDXRef-DOCUMENT",
        "name": name,
        "documentNamespace": f"https://spdx.org/spdxdocs/{name}-{commit}",
        "creationInfo": {"created": created, "creators": ["Tool: satorom-release"]},
        "documentDescribes": ["SPDXRef-satorom"],
        "packages": [program, *entries],
        "relationships": [
            {
                "spdxElementId": "SPDXRef-DOCUMENT",
                "relationshipType": "DESCRIBES",
                "relatedSpdxElement": "SPDXRef-satorom",
            },
            *(
                {
                    "spdxElementId": "SPDXRef-satorom",
                    "relationshipType": "CONTAINS",
                    "relatedSpdxElement": entry["SPDXID"],
                }
                for entry in entries
            ),
        ],
    }
    return (json.dumps(document, indent=2, sort_keys=True, ensure_ascii=False) + "\n").encode("utf-8")


# The archive.


def readme(template: str, *, version: str, commit: str, machine: str) -> bytes:
    """The words of `README.txt` with the three values filled in."""
    values = {"{version}": version, "{commit}": commit, "{machine}": machine}
    for mark, value in values.items():
        if mark not in template:
            raise Failure(f"{WORDS} does not hold {mark}")
        template = template.replace(mark, value)
    return template.encode("utf-8")


def archive_contents(
    program: Path | bytes,
    packages: list[Package],
    *,
    version: str,
    commit: str,
    machine: str,
    brought: Toolchain,
    musl: str,
    root: Path = ROOT,
) -> dict[str, Path | bytes]:
    """Every file of an archive, by its name under the top folder: the table
    of what an archive holds."""
    template = (root / WORDS).read_text(encoding="utf-8")
    return {
        PROGRAM: program,
        "LICENSE": root / "LICENSE",
        "NOTICE": root / "NOTICE",
        "README.txt": readme(template, version=version, commit=commit, machine=machine),
        **licenses_of(packages, rust=brought.release, musl=musl),
        **standard_library_texts(brought.folder),
        "licenses/musl/COPYRIGHT": root / MUSL_NOTICES / "COPYRIGHT",
        **deploy_files(root),
    }


def folders_of(top: str, names: list[str]) -> set[str]:
    """The top folder and every folder that holds one of the files."""
    folders = {top}
    for name in names:
        parts = name.split("/")
        folders.update(f"{top}/{'/'.join(parts[:length])}" for length in range(1, len(parts)))
    return folders


def tar_of(top: str, files: dict[str, Path | bytes], time: int) -> bytes:
    """The files under one top folder, written so that nothing of the disk is
    in the bytes but what the files hold."""
    entries: dict[str, Path | bytes | None] = dict.fromkeys(folders_of(top, list(files)))
    entries.update({f"{top}/{name}": source for name, source in files.items()})
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w", format=tarfile.USTAR_FORMAT) as archive:
        for name in sorted(entries):
            source = entries[name]
            member = tarfile.TarInfo(name)
            member.mtime = time
            member.uid = member.gid = 0
            member.uname = member.gname = ""
            if source is None:
                member.type = tarfile.DIRTYPE
                member.mode = DIRECTORY_MODE
                archive.addfile(member)
                continue
            data = source.read_bytes() if isinstance(source, Path) else source
            member.size = len(data)
            member.mode = PROGRAM_MODE if name == f"{top}/{PROGRAM}" else FILE_MODE
            try:
                archive.addfile(member, io.BytesIO(data))
            except ValueError as error:
                raise Failure(f"the name {name} is too long for the archive") from error
    return out.getvalue()


def compressed(data: bytes) -> bytes:
    """`data` as gzip, with no name and no time in it."""
    out = io.BytesIO()
    with gzip.GzipFile(filename="", mode="wb", fileobj=out, mtime=0, compresslevel=9) as packed:
        packed.write(data)
    return out.getvalue()


# What `check` looks at.


def program_needs(data: bytes) -> tuple[int, str | None, list[str]]:
    """For a program of Linux of 64 bits: the kind of machine that it is for,
    the interpreter that it asks for, and the libraries that it needs."""
    if data[:6] != b"\x7fELF\x02\x01":
        raise ValueError("not a program for Linux of 64 bits")
    try:
        (machine,) = struct.unpack_from("<H", data, 18)
        (headers_at,) = struct.unpack_from("<Q", data, 32)
        size, count = struct.unpack_from("<HH", data, 54)
        loaded, dynamic, interpreter = [], None, None
        for index in range(count):
            kind, _, offset, address, _, length = struct.unpack_from("<IIQQQQ", data, headers_at + index * size)
            if kind == 1:
                loaded.append((address, offset, length))
            elif kind == 2:
                dynamic = (offset, length)
            elif kind == 3:
                interpreter = data[offset:offset + length].rstrip(b"\0").decode("utf-8", "replace")
        needed_at, names_at = [], None
        if dynamic:
            for at in range(dynamic[0], dynamic[0] + dynamic[1], 16):
                tag, value = struct.unpack_from("<qQ", data, at)
                if tag == 0:
                    break
                if tag == 1:
                    needed_at.append(value)
                elif tag == 5:
                    names_at = value
        needed = []
        for at in needed_at:
            place = next(
                (offset + names_at - address for address, offset, length in loaded
                 if names_at is not None and address <= names_at < address + length),
                None,
            )
            if place is None:
                needed.append("(a library whose name cannot be read)")
                continue
            needed.append(data[place + at:data.index(b"\0", place + at)].decode("utf-8", "replace"))
    except struct.error as error:
        raise ValueError("the program is cut short") from error
    return machine, interpreter, needed


def machine_places(target: Path, root: Path = ROOT) -> dict[str, list[str]]:
    """The folders of this machine that a program must not name, each as the
    ways in which it can be written."""
    home = Path.home()
    places = {
        "the checkout": root,
        "the home of cargo": Path(os.environ.get("CARGO_HOME") or home / ".cargo"),
        "the home of rustup": Path(os.environ.get("RUSTUP_HOME") or home / ".rustup"),
        "the target folder": target,
        "the home of the user": home,
    }
    return {
        what: sorted({os.path.abspath(path), os.path.realpath(path)})
        for what, path in places.items()
    }


def version_of(program: bytes) -> str:
    """Asks the program for its version."""
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / PROGRAM
        path.write_bytes(program)
        path.chmod(PROGRAM_MODE)
        try:
            done = subprocess.run(
                [str(path), "--version"], cwd=folder, env={}, capture_output=True, text=True, timeout=60,
            )
        except (OSError, subprocess.TimeoutExpired) as error:
            return f"(it did not run: {error})"
    return done.stdout.strip()


def check_archive(
    path: Path,
    *,
    expected: dict[str, Path | bytes],
    time: int,
    places: dict[str, list[str]],
    here: str | None,
) -> tuple[list[str], list[str]]:
    """What is wrong with an archive, and what was not looked at.

    `expected` are its files under the top folder, by their names, with what
    each holds; what the program holds is not compared. `time` is that
    of the commit, `places` are the folders of this machine, and `here` is the
    kind of this machine, where a program of it can be run."""
    named = ARCHIVE_NAME.fullmatch(path.name)
    if not named:
        return [f"{path.name} is not the name of an archive of a release"], []
    version, machine = named["version"], named["machine"]
    top = path.name.removesuffix(".tar.gz")
    problems: list[str] = []
    notes: list[str] = []

    data = path.read_bytes()
    if data[:3] != b"\x1f\x8b\x08":
        return ["the file is not compressed by gzip"], []
    if data[3] != 0 or data[4:8] != bytes(4):
        problems.append("the compressed file carries a name, a time or a remark")
    try:
        unpacker = zlib.decompressobj(wbits=31)
        tar = unpacker.decompress(data) + unpacker.flush()
        if not unpacker.eof or unpacker.unused_data:
            problems.append("the compressed file is cut short or has bytes after its end")
        with tarfile.open(fileobj=io.BytesIO(tar), mode="r:") as archive:
            members = archive.getmembers()
            contents = {
                member.name: archive.extractfile(member).read()
                for member in members if member.isreg()
            }
    except (zlib.error, tarfile.TarError) as error:
        return [*problems, f"the archive cannot be read: {error}"], []

    times = {member.mtime for member in members}
    if len(times) == 1 and time not in times:
        # Everything else that could be said would follow from this.
        return [
            f"the files carry the time of another commit than that of this checkout ({times.pop()} "
            f"and not {time}): check an archive from a checkout of its commit"
        ], []

    names = [member.name for member in members]
    if names != sorted(names) or len(set(names)) != len(names):
        problems.append("the names in the archive are not in order, each once")
    for member in members:
        if not (member.isreg() or member.isdir()):
            problems.append(f"{member.name}: is neither a file nor a folder")
        if member.uid or member.gid or member.uname or member.gname:
            problems.append(f"{member.name}: has an owner or a group")
        if member.pax_headers:
            problems.append(f"{member.name}: carries more than a name, a time and a mode")
        if member.mtime != time:
            problems.append(f"{member.name}: its time is {member.mtime}, and that of the commit is {time}")
        wanted = DIRECTORY_MODE if member.isdir() else PROGRAM_MODE if member.name == f"{top}/{PROGRAM}" else FILE_MODE
        if member.mode != wanted:
            problems.append(f"{member.name}: its mode is {member.mode:04o} and not {wanted:04o}")

    files = {f"{top}/{name}" for name in expected}
    folders = folders_of(top, sorted(expected))
    for name in sorted({member.name for member in members} - files - folders):
        problems.append(f"{name}: is in the archive, and an archive does not hold it")
    for name in sorted(files - set(contents)):
        problems.append(f"{name}: is missing")
    for name in sorted(folders - {member.name for member in members if member.isdir()}):
        problems.append(f"{name}/: the folder is missing")
    for name, source in sorted(expected.items()):
        held = contents.get(f"{top}/{name}")
        if name == PROGRAM or held is None:
            continue
        if held != (source.read_bytes() if isinstance(source, Path) else source):
            problems.append(f"{top}/{name}: does not hold what the checkout gives for it")

    if not problems:
        below = {name.removeprefix(f"{top}/"): held for name, held in contents.items()}
        if tar_of(top, below, time) != tar:
            problems.append("the archive is not written in the way that gives the same bytes")

    program = contents.get(f"{top}/{PROGRAM}")
    if program is None:
        return problems, notes
    for what, ways in places.items():
        for way in ways:
            if way.encode("utf-8") in program:
                problems.append(f"the program holds the path of {what}: {way}")
    try:
        built_for, interpreter, needed = program_needs(program)
    except ValueError as error:
        return [*problems, f"the program cannot be looked at: {error}"], notes
    if built_for != ELF_MACHINES[machine]:
        problems.append(f"the program is not for {machine}")
    if interpreter is not None:
        problems.append(f"the program needs an interpreter to start: {interpreter}")
    for library in needed:
        problems.append(f"the program needs a library of the system: {library}")
    if here != machine:
        notes.append(f"the program was not asked for its version: it is for {machine}, and this machine is not")
    elif built_for == ELF_MACHINES[machine]:
        answer = version_of(program)
        if answer != f"{PROGRAM} {version}":
            problems.append(f"the program does not say that it is {PROGRAM} {version}: it says {answer!r}")
    return problems, notes


# Where a link of markdown begins, and its target: in a text, in a list of
# targets, and between angle brackets.
LINK = re.compile(r"(\]\(\s*<?|^ {0,3}\[[^\]\n]+\]:\s*<?|<(?=[A-Za-z][A-Za-z0-9+.-]*:))([^)\s>]*)", re.MULTILINE)
CODE = re.compile(r"(```.*?```|`[^`\n]*`)", re.DOTALL)


def with_addresses(part: str, *, repository: str, commit: str) -> str:
    """A part of the change log with each link to a file of the repository
    written as the address of that file at the commit, so that it works in the
    text of a release. A link of another form ends it, by the link."""
    def written(found: re.Match[str]) -> str:
        start, target = found[1], found[2]
        if target.startswith("./"):
            return f"{start}{repository.rstrip('/')}/blob/{commit}/{target[2:]}"
        if target.startswith("https://"):
            return found[0]
        raise Failure(
            "a link of the change log neither begins with ./, for a file of the repository, "
            f"nor with https://: {target}"
        )

    # What is shown as code is no link.
    pieces = CODE.split(part)
    pieces[::2] = [LINK.sub(written, piece) for piece in pieces[::2]]
    return "".join(pieces)


def change_log_part(log: str, version: str) -> str:
    """The part of the change log for a version, or "Unreleased"."""
    heading = re.compile(rf"^## {re.escape(version)}(?: - .*)?$", re.MULTILINE)
    found = heading.search(log)
    if found is None:
        raise Failure(f"the change log has no part for version {version}")
    after = re.compile(r"^## ", re.MULTILINE).search(log, found.end())
    return log[found.end():after.start() if after else len(log)].strip() + "\n"


# The commands.


def target_folder(metadata: dict) -> Path:
    return Path(metadata["target_directory"])


def libraries_of(triple: str) -> Path:
    """The folder of the libraries of a target, which has to be installed."""
    libraries = Path(said(["rustc", "--print", "target-libdir", "--target", triple]).strip())
    if not any(libraries.glob("*.rlib")):
        raise Failure(
            f"the target {triple} is not installed. Add it to the toolchain of the repository, "
            f"in its folder:\n\n  rustup target add {triple}"
        )
    return libraries


def build(machine: str, out: Path) -> None:
    """Builds the program and writes its archive and its list of contents."""
    committed(ROOT)
    triple = TARGETS[machine]
    libraries = libraries_of(triple)
    brought = toolchain()
    musl = musl_release(libraries)
    # Before anything is built: what would end it ends it here.
    musl_notice(musl)
    standard_library_texts(brought.folder)
    version = workspace_version()
    commit, time = commit_of()
    packages, metadata = linked_packages(triple)
    target = target_folder(metadata)
    licenses_of(packages, rust=brought.release, musl=musl)

    environment = {**os.environ, "CARGO_TARGET_DIR": str(target)}
    words = {
        "the checkout": "/satorom",
        "the home of cargo": "/cargo",
        "the home of rustup": "/rustup",
        "the target folder": "/target",
    }
    places = machine_places(target)
    remaps = [(way, word) for what, word in words.items() for way in places[what]]
    # Where two of them fit one path, the compiler takes the later one.
    remaps.sort(key=lambda each: len(each[0]))
    environment["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(
        f"--remap-path-prefix={way}={word}" for way, word in remaps
    )
    command = [
        "cargo", "build", "--release", "--locked", "--package", PACKAGE, "--bin", PROGRAM, "--target", triple,
    ]
    if not gate.ON_BUILD_SERVER:
        command = [sys.executable, str(ROOT / "tools" / "heavy.py"), "--", *command]
    print(f"release: $ {' '.join(command)}", flush=True)
    with gate.started(command, cwd=ROOT, env=environment) as running:
        if running.wait() != 0:
            raise Failure("the program did not build")

    name = f"satorom-{version}-linux-{machine}"
    files = archive_contents(
        target / triple / "release" / PROGRAM, packages, version=version, commit=commit, machine=machine,
        brought=brought, musl=musl,
    )
    out.mkdir(parents=True, exist_ok=True)
    written = {
        out / f"{name}.tar.gz": compressed(tar_of(name, files, time)),
        out / f"{name}.spdx.json": contents_list(
            packages, version=version, machine=machine, commit=commit, time=time, rust=brought.release, musl=musl,
        ),
    }
    for path, data in written.items():
        path.write_bytes(data)
        print(f"release: wrote {path}, {len(data)} bytes, SHA-256 {hashlib.sha256(data).hexdigest()}")


def check(path: Path) -> bool:
    """Checks an archive against this checkout and says what it found."""
    named = ARCHIVE_NAME.fullmatch(path.name)
    if not named:
        raise Failure(f"{path.name} is not the name of an archive of a release")
    if not path.is_file():
        raise Failure(f"there is no file {path}")
    machine = named["machine"]
    version = workspace_version()
    if named["version"] != version:
        raise Failure(
            f"the archive is of version {named['version']}, and this checkout is of {version}: "
            "check an archive from a checkout of its commit"
        )
    commit, time = commit_of()
    packages, metadata = linked_packages(TARGETS[machine])
    # The release of musl is that of the record: `build` ends where the
    # toolchain holds another, and a check needs no target installed.
    expected = archive_contents(
        b"", packages, version=version, commit=commit, machine=machine,
        brought=toolchain(), musl=musl_record()[0],
    )
    here = platform.machine() if sys.platform == "linux" else None
    problems, notes = check_archive(
        path, expected=expected, time=time, places=machine_places(target_folder(metadata)), here=here,
    )
    for note in notes:
        print(f"check: left out: {note}")
    for problem in problems:
        print(f"check: {problem}")
    if problems:
        print(f"check: {path.name} fails ({len(problems)} found)")
    else:
        print(f"check: {path.name} is as a release has it ({len(expected)} files)")
    return not problems


def notes(out: Path) -> None:
    """Writes the part of the change log for the version of the workspace. A
    version between two releases has what is not released yet."""
    version = workspace_version()
    part = "Unreleased" if version.endswith("-dev") else version
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    written = with_addresses(
        change_log_part((ROOT / "CHANGELOG.md").read_text(encoding="utf-8"), part),
        repository=manifest["workspace"]["package"]["repository"],
        commit=commit_of()[0],
    )
    out.write_text(written, encoding="utf-8")
    print(f"release: wrote {out}, the part {part} of the change log")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    building = commands.add_parser("build", help="build the archive and the list of contents")
    building.add_argument("--target", required=True, choices=sorted(TARGETS), help="the kind of machine")
    building.add_argument("--out", required=True, type=Path, metavar="DIRECTORY")
    checking = commands.add_parser("check", help="check a finished archive")
    checking.add_argument("archive", type=Path, metavar="ARCHIVE")
    noting = commands.add_parser("notes", help="write the part of the change log for this version")
    noting.add_argument("--out", required=True, type=Path, metavar="FILE")
    arguments = parser.parse_args()
    gate.end_in_order()
    try:
        if arguments.command == "build":
            build(arguments.target, arguments.out)
        elif arguments.command == "check":
            return 0 if check(arguments.archive) else 1
        else:
            notes(arguments.out)
    except Failure as failure:
        print(f"release: {failure}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
