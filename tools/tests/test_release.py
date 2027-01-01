"""The rules of `tools/release.py`, on small archives and texts made here.

No test builds the program. The test of the list of contents makes a small
workspace of Rust and asks the build tool what is linked into it, without a
network."""

from __future__ import annotations

import hashlib
import io
import json
import os
import struct
import subprocess
import sys
import tarfile
import tempfile
import unittest
from collections.abc import Callable
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import gate  # noqa: E402  (the folder of the tools is added above)
import release  # noqa: E402  (the folder of the tools is added above)

TIME = 1_800_000_000
TOP = "satorom-1.2.3-linux-x86_64"
CHECKOUT = "/srv/builder/checkout"
PLACES = {"the checkout": [CHECKOUT], "the home of cargo": ["/srv/builder/cargo"]}


def program(*, holds: bytes = b"", interpreter: bytes | None = None, library: bytes | None = None,
            machine: int = 62) -> bytes:
    """A program of Linux of 64 bits as far as `check` looks at one."""
    headers: list[tuple[int, int, int, int]] = []  # kind, offset, address, length
    count = 1 + (interpreter is not None) + (library is not None)
    at = 64 + 56 * count
    body = b""

    def place(data: bytes) -> int:
        nonlocal at, body
        start = at
        body += data
        at += len(data)
        return start

    if interpreter is not None:
        headers.append((3, place(interpreter + b"\0"), 0, len(interpreter) + 1))
    if library is not None:
        names = place(b"\0" + library + b"\0")
        dynamic = struct.pack("<qQqQqQ", 1, 1, 5, names, 0, 0)
        headers.append((2, place(dynamic), 0, len(dynamic)))
    body += holds
    headers.insert(0, (1, 0, 0, at + len(holds)))
    head = bytearray(64)
    head[:6] = b"\x7fELF\x02\x01"
    struct.pack_into("<H", head, 18, machine)
    struct.pack_into("<Q", head, 32, 64)
    struct.pack_into("<HH", head, 54, 56, len(headers))
    table = b"".join(
        struct.pack("<IIQQQQQQ", kind, 0, offset, address, 0, length, length, 0)
        for kind, offset, address, length in headers
    )
    return bytes(head) + table + body


def files() -> dict[str, bytes]:
    return {
        "satorom": program(),
        "LICENSE": b"the license\n",
        "README.txt": b"read me\n",
        "licenses/README.txt": b"which\n",
        "licenses/some-1.0.0/LICENSE-MIT": b"text\n",
        "deploy/README.txt": b"words\n",
    }


def rewritten(data: bytes, change: Callable[[tarfile.TarInfo], None]) -> bytes:
    """A compressed archive with each of its members changed."""
    out = io.BytesIO()
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as old:
        with tarfile.open(fileobj=out, mode="w", format=tarfile.USTAR_FORMAT) as new:
            for member in old.getmembers():
                held = old.extractfile(member) if member.isreg() else None
                change(member)
                new.addfile(member, held)
    return release.compressed(out.getvalue())


class Archive(unittest.TestCase):
    """What a test needs to write an archive and to have it checked."""

    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)

    def archive(self, held: dict[str, bytes] | None = None) -> bytes:
        return release.compressed(release.tar_of(TOP, held or files(), TIME))

    def problems(self, data: bytes, expected: dict[str, bytes] | None = None, time: int = TIME) -> list[str]:
        path = self.folder / f"{TOP}.tar.gz"
        path.write_bytes(data)
        found, _ = release.check_archive(
            path, expected=expected or files(), time=time, places=PLACES, here=None,
        )
        return found

    def assert_refused(self, data: bytes, words: str) -> None:
        found = self.problems(data)
        self.assertTrue(any(words in each for each in found), f"no problem says {words!r}: {found}")


class TheSameBytes(Archive):
    def test_the_same_files_give_the_same_bytes_whatever_the_disk_says(self) -> None:
        written = []
        for order, mode, mtime in [(1, 0o600, 1_000_000), (-1, 0o777, 2_000_000_000)]:
            folder = self.folder / str(mtime)
            held: dict[str, Path] = {}
            for name, data in list(files().items())[::order]:
                path = folder / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
                path.chmod(mode)
                os.utime(path, (mtime, mtime))
                held[name] = path
            written.append(release.compressed(release.tar_of(TOP, held, TIME)))
        self.assertEqual(written[0], written[1])

        self.assertEqual(written[0][3], 0, "the compressed file carries a name")
        self.assertEqual(written[0][4:8], bytes(4), "the compressed file carries a time")
        with tarfile.open(fileobj=io.BytesIO(written[0]), mode="r:gz") as archive:
            members = archive.getmembers()
        self.assertEqual([each.name for each in members], sorted(each.name for each in members))
        for member in members:
            with self.subTest(member=member.name):
                self.assertEqual((member.uid, member.gid, member.uname, member.gname), (0, 0, "", ""))
                self.assertEqual(member.mtime, TIME)
                wanted = 0o755 if member.isdir() or member.name == f"{TOP}/satorom" else 0o644
                self.assertEqual(member.mode, wanted)


class Check(Archive):
    def test_an_archive_as_it_is_made_passes(self) -> None:
        self.assertEqual(self.problems(self.archive()), [])

    def test_a_program_that_holds_the_path_of_the_checkout_fails(self) -> None:
        held = {**files(), "satorom": program(holds=f"{CHECKOUT}/crates/x.rs".encode())}
        self.assert_refused(self.archive(held), f"holds the path of the checkout: {CHECKOUT}")

    def test_a_file_too_many_fails(self) -> None:
        held = {**files(), "notes.txt": b"x"}
        self.assert_refused(self.archive(held), f"{TOP}/notes.txt: is in the archive")

    def test_a_missing_file_fails(self) -> None:
        held = files()
        del held["licenses/some-1.0.0/LICENSE-MIT"]
        self.assert_refused(self.archive(held), f"{TOP}/licenses/some-1.0.0/LICENSE-MIT: is missing")

    def test_an_archive_with_an_owner_fails(self) -> None:
        for field, value in [("uid", 1000), ("gid", 1000), ("uname", "somebody"), ("gname", "some")]:
            with self.subTest(field=field):
                data = rewritten(self.archive(), lambda member: setattr(member, field, value))
                self.assert_refused(data, "has an owner or a group")

    def test_an_archive_whose_times_differ_fails(self) -> None:
        def one_second_later(member: tarfile.TarInfo) -> None:
            if member.name == f"{TOP}/LICENSE":
                member.mtime += 1

        self.assert_refused(rewritten(self.archive(), one_second_later), f"{TOP}/LICENSE: its time is")

    def test_a_file_that_differs_from_the_checkout_in_one_byte_fails_by_name(self) -> None:
        for name in ["LICENSE", "README.txt", "licenses/some-1.0.0/LICENSE-MIT", "deploy/README.txt"]:
            with self.subTest(name=name):
                held = {**files(), name: files()[name][:-1] + b"!"}
                self.assertEqual(
                    self.problems(self.archive(held)),
                    [f"{TOP}/{name}: does not hold what the checkout gives for it"],
                )
        # The program is what was built: nothing of the checkout says its bytes.
        self.assertEqual(self.problems(self.archive({**files(), "satorom": program(holds=b"x")})), [])

    def test_an_archive_of_another_commit_is_said_in_one_line(self) -> None:
        found = self.problems(
            self.archive({**files(), "LICENSE": b"another\n", "notes.txt": b"x"}), time=TIME + 60,
        )
        self.assertEqual(len(found), 1, found)
        self.assertIn(f"another commit than that of this checkout ({TIME} and not {TIME + 60})", found[0])

    def written(self, names: list[str], *, form: int = tarfile.USTAR_FORMAT, after: bytes = b"") -> bytes:
        """The files as a release has them, in the order and the form given."""
        out = io.BytesIO()
        with tarfile.open(fileobj=out, mode="w", format=form) as archive:
            for name in names:
                below = name.removeprefix(f"{TOP}/")
                member = tarfile.TarInfo(name)
                member.mtime = TIME
                if below in files():
                    member.size = len(files()[below])
                    member.mode = 0o755 if below == "satorom" else 0o644
                    archive.addfile(member, io.BytesIO(files()[below]))
                else:
                    member.type, member.mode = tarfile.DIRTYPE, 0o755
                    archive.addfile(member)
        return release.compressed(out.getvalue() + after)

    def names(self) -> list[str]:
        return sorted([*release.folders_of(TOP, list(files())), *(f"{TOP}/{name}" for name in files())])

    def test_an_archive_whose_names_are_not_in_order_fails(self) -> None:
        self.assertEqual(self.problems(self.written(self.names())), [], "the helper writes it as a release does")
        names = self.names()
        names[-1], names[-2] = names[-2], names[-1]
        self.assert_refused(self.written(names), "the names in the archive are not in order, each once")

    def test_an_archive_written_in_another_form_of_tar_fails(self) -> None:
        self.assert_refused(
            self.written(self.names(), form=tarfile.GNU_FORMAT), "not written in the way that gives the same bytes",
        )

    def test_an_archive_with_bytes_after_its_end_fails(self) -> None:
        self.assert_refused(self.archive() + b"more", "has bytes after its end")
        self.assert_refused(
            self.written(self.names(), after=b"more"), "not written in the way that gives the same bytes",
        )

    def test_a_name_that_the_form_cannot_hold_fails_by_name(self) -> None:
        with self.assertRaisesRegex(release.Failure, "is too long for the archive"):
            self.archive({**files(), "x" * 200: b""})

    def test_an_archive_with_another_mode_fails(self) -> None:
        def for_all(member: tarfile.TarInfo) -> None:
            member.mode = 0o755

        self.assert_refused(rewritten(self.archive(), for_all), "its mode is 0755 and not 0644")

    def test_a_compressed_file_with_a_time_fails(self) -> None:
        data = bytearray(self.archive())
        data[4] = 1
        self.assert_refused(bytes(data), "carries a name, a time or a remark")

    def test_a_program_that_needs_the_system_fails(self) -> None:
        for held, words in [
            (program(interpreter=b"/lib64/ld-linux-x86-64.so.2"), "needs an interpreter to start: /lib64/ld"),
            (program(library=b"libc.so.6"), "needs a library of the system: libc.so.6"),
            (program(machine=183), "is not for x86_64"),
            (b"#!/bin/sh\n", "cannot be looked at"),
        ]:
            with self.subTest(words=words):
                self.assert_refused(self.archive({**files(), "satorom": held}), words)

    def test_a_program_that_says_another_version_fails(self) -> None:
        path = self.folder / f"{TOP}.tar.gz"
        path.write_bytes(self.archive())
        for said, problems in [("satorom 1.2.3", 0), ("satorom 1.2.4", 1), ("", 1)]:
            with self.subTest(said=said), mock.patch.object(release, "version_of", return_value=said):
                found, notes = release.check_archive(
                    path, expected=files(), time=TIME, places=PLACES, here="x86_64",
                )
                self.assertEqual((len(found), notes), (problems, []), found)

    def test_a_program_of_another_kind_of_machine_is_not_asked_and_that_is_said(self) -> None:
        path = self.folder / f"{TOP}.tar.gz"
        path.write_bytes(self.archive())
        found, notes = release.check_archive(
            path, expected=files(), time=TIME, places=PLACES, here="aarch64",
        )
        self.assertEqual(found, [])
        self.assertEqual(len(notes), 1, notes)
        self.assertIn("was not asked for its version", notes[0])


LISTED = {"version": "1.2.3", "machine": "x86_64", "commit": "ab12", "time": TIME, "rust": "9.8.7", "musl": "6.5.4"}


def licenses_of(packages: list[release.Package]) -> dict[str, Path | bytes]:
    return release.licenses_of(packages, rust="9.8.7", musl="6.5.4")


def package(folder: Path, name: str, license: str | None) -> release.Package:
    return release.Package(
        name=name, version="1.0.0", source=release.CRATES_IO, checksum="0" * 64, license=license,
        folder=folder / name,
    )


class Licenses(Archive):
    def made(self, name: str, license: str | None, *texts: str) -> release.Package:
        (self.folder / name).mkdir()
        for text in texts:
            path = self.folder / name / text
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("text\n", encoding="utf-8")
        return package(self.folder, name, license)

    def test_a_package_without_a_text_that_offers_apache_is_listed_as_such(self) -> None:
        held = licenses_of([
            self.made("with", "MIT", "LICENSE"),
            self.made("without", "MIT OR Apache-2.0"),
        ])
        listing = held["licenses/README.txt"].decode()
        self.assertIn(
            "without 1.0.0: MIT OR Apache-2.0\n  It brings no license text of its own. It offers Apache-2.0", listing,
        )
        self.assertIn("with 1.0.0: MIT\n", listing)
        self.assertEqual(listing.count("no license text of its own"), 1)
        self.assertEqual(sorted(held), ["licenses/README.txt", "licenses/with-1.0.0/LICENSE"])

    def test_a_package_without_a_text_that_does_not_offer_apache_fails_by_name(self) -> None:
        for license in ["MIT", "Apache-2.0 AND MIT", "Apache-2.0 WITH LLVM-exception", None]:
            with self.subTest(license=license):
                name = f"bare{abs(hash(license))}"
                with self.assertRaisesRegex(release.Failure, f"the package {name} 1.0.0 brings no license text"):
                    licenses_of([self.made(name, license)])

    def test_apache_is_offered_where_it_alone_meets_the_expression(self) -> None:
        for expression, offered in [
            ("Apache-2.0", True),
            ("MIT OR Apache-2.0", True),
            ("Apache-2.0/MIT", True),
            ("Zlib OR Apache-2.0 OR MIT", True),
            ("(MIT OR Apache-2.0) AND Apache-2.0", True),
            ("MIT", False),
            ("(MIT OR Apache-2.0) AND Unicode-3.0", False),
            ("Apache-2.0 AND MIT", False),
            ("Apache-2.0 WITH LLVM-exception", False),
            ("Apache-2.0 OR", False),
            ("(Apache-2.0", False),
            ("", False),
        ]:
            with self.subTest(expression=expression):
                self.assertEqual(release.offers_apache(expression), offered)

    def test_every_text_and_notice_of_a_package_is_taken_along(self) -> None:
        texts = [
            "LICENSE-APACHE", "license.md", "Lice" + "nce", "COPYING", "Notice.txt", "UNLICENSE",
            "src/inner/LICENSE",
        ]
        held = licenses_of([self.made("full", "MIT", *texts, "src/lib.rs", "README.md")])
        self.assertEqual(
            sorted(held), sorted(["licenses/README.txt", *(f"licenses/full-1.0.0/{text}" for text in texts)]),
        )

    def test_a_notice_or_a_text_inside_is_not_the_license_of_the_package(self) -> None:
        held = licenses_of([self.made("noted", "Apache-2.0", "NOTICE", "vendor/LICENSE")])
        self.assertIn("no license text of its own", held["licenses/README.txt"].decode())
        self.assertIn("licenses/noted-1.0.0/NOTICE", held)
        self.assertIn("licenses/noted-1.0.0/vendor/LICENSE", held)


def crate(folder: Path, name: str, rest: str = "") -> None:
    (folder / "src").mkdir(parents=True)
    (folder / "src" / "lib.rs").write_text("", encoding="utf-8")
    (folder / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\nlicense = "MIT"\n{rest}',
        encoding="utf-8",
    )


def uses(*names: str, table: str = "dependencies") -> str:
    return f"\n[{table}]\n" + "".join(f'{name} = {{ path = "../../outside/{name}" }}\n' for name in names)


class TheListOfContents(Archive):
    def listed(self) -> tuple[list[release.Package], dict]:
        """The list of a small workspace of one program."""
        outside = self.folder / "outside"
        crate(outside / "transitive", "transitive")
        crate(outside / "normal", "normal", '\n[dependencies]\ntransitive = { path = "../transitive" }\n')
        crate(outside / "only-tests", "only-tests", '\n[dependencies]\nnormal = { path = "../normal" }\n')
        crate(outside / "only-build", "only-build")
        crate(outside / "only-macro", "only-macro")
        crate(
            outside / "macro", "macro",
            '\n[lib]\nproc-macro = true\n\n[dependencies]\nonly-macro = { path = "../only-macro" }\n',
        )
        crate(outside / "only-windows", "only-windows")
        workspace = self.folder / "workspace"
        crate(
            workspace / "satorom", "satorom",
            uses("normal", "transitive", "macro")
            + uses("only-tests", table="dev-dependencies")
            + uses("only-build", table="build-dependencies")
            + uses("only-windows", table="target.'cfg(windows)'.dependencies"),
        )
        manifest = workspace / "Cargo.toml"
        manifest.write_text('[workspace]\nmembers = ["satorom"]\nresolver = "3"\n', encoding="utf-8")
        triple = release.TARGETS["x86_64"]
        with mock.patch.dict(os.environ, {"CARGO_NET_OFFLINE": "true"}):
            release.said(["cargo", "generate-lockfile", "--manifest-path", str(manifest)])
            names = release.linked(triple, manifest)
            metadata = release.metadata_of(triple, manifest)
        # A package from a folder has no checksum, so the lock file is made up.
        lock = "".join(
            f'[[package]]\nname = "{each["name"]}"\nversion = "0.1.0"\nchecksum = "sum-of-{each["name"]}"\n'
            for each in metadata["packages"]
        )
        packages = release.packages_of(names, metadata, lock)
        document = release.contents_list(packages, **LISTED)
        return packages, json.loads(document)

    def test_it_holds_each_linked_package_once_and_nothing_else(self) -> None:
        packages, document = self.listed()
        self.assertEqual([each.name for each in packages], ["normal", "transitive"])
        entries = document["packages"]
        self.assertEqual(
            [each["name"] for each in entries], ["satorom", "normal", "transitive", "rust-standard-library", "musl"],
        )
        self.assertEqual(
            [each["checksums"][0]["checksumValue"] for each in entries[1:3]], ["sum-of-normal", "sum-of-transitive"],
        )
        self.assertEqual(entries[0]["sourceInfo"], "built from commit ab12")
        contained = [
            each["relatedSpdxElement"] for each in document["relationships"]
            if each["relationshipType"] == "CONTAINS"
        ]
        self.assertEqual(contained, [each["SPDXID"] for each in entries[1:]])
        self.assertEqual(document["documentDescribes"], ["SPDXRef-satorom"])
        self.assertEqual(document["creationInfo"]["created"], "2027-01-15T08:00:00Z")

    def test_a_package_without_a_checksum_fails_by_name(self) -> None:
        metadata = {"workspace_members": [], "packages": [
            {"id": "bare", "name": "bare", "version": "1.0.0", "source": None},
        ]}
        with self.assertRaisesRegex(release.Failure, "no checksum for the package bare 1.0.0"):
            release.packages_of([("bare", "1.0.0")], metadata, '[[package]]\nname = "bare"\nversion = "1.0.0"\n')

    def test_it_names_no_path_of_the_machine(self) -> None:
        held = package(self.folder, "normal", "MIT/Apache-2.0")
        document = release.contents_list([held], **LISTED)
        self.assertNotIn(str(self.folder).encode(), document)
        for ways in release.machine_places(release.ROOT / "target").values():
            for way in ways:
                self.assertNotIn(way.encode(), document)
        self.assertIn(b'"licenseDeclared": "MIT OR Apache-2.0"', document)


def toolchain_folder(folder: Path, *, document: bool = True, texts: bool = True) -> release.Toolchain:
    """A folder of a toolchain as far as an archive takes from it."""
    brought = folder / "toolchain" / "share" / "doc" / "rust"
    brought.mkdir(parents=True)
    if document:
        (brought / "COPYRIGHT-library.html").write_text("<p>the standard library</p>\n", encoding="utf-8")
    if texts:
        (brought / "licenses").mkdir()
        for name in ["MIT.txt", "Apache-2.0.txt"]:
            (brought / "licenses" / name).write_text(f"{name}\n", encoding="utf-8")
    return release.Toolchain("9.8.7", folder / "toolchain")


def held_in(brought: release.Toolchain, musl: str = "6.5.4") -> dict[str, Path | bytes]:
    """The files of an archive of this repository, with no package."""
    return release.archive_contents(
        program(), [], version="1.2.3", commit="ab12", machine="x86_64", brought=brought, musl=musl,
    )


class WhatTheToolchainLinksIn(Archive):
    def test_the_archive_holds_the_notice_and_what_the_toolchain_brings(self) -> None:
        brought = toolchain_folder(self.folder)
        held = held_in(brought)
        below = "licenses/rust-standard-library"
        for name in [
            "NOTICE", "LICENSE", "README.txt", "licenses/README.txt", "licenses/musl/COPYRIGHT",
            f"{below}/COPYRIGHT-library.html", f"{below}/licenses/MIT.txt", f"{below}/licenses/Apache-2.0.txt",
        ]:
            self.assertIn(name, held)
        self.assertEqual(held["NOTICE"], release.ROOT / "NOTICE")
        self.assertEqual(
            held[f"{below}/licenses/MIT.txt"], brought.folder / "share" / "doc" / "rust" / "licenses" / "MIT.txt",
        )

    def test_a_toolchain_without_the_document_or_the_texts_fails_by_name(self) -> None:
        for missing, words in [("document", "COPYRIGHT-library.html"), ("texts", "in the folder .*licenses")]:
            with self.subTest(missing=missing):
                brought = toolchain_folder(self.folder / missing, **{missing: False})
                with self.assertRaisesRegex(release.Failure, words):
                    held_in(brought)

    def test_the_list_holds_both_once_and_the_program_contains_each(self) -> None:
        document = json.loads(release.contents_list([], **LISTED))
        entries = {each["name"]: each for each in document["packages"]}
        self.assertEqual(len(entries), len(document["packages"]))
        for name, version, license in [
            ("rust-standard-library", "9.8.7", "MIT OR Apache-2.0"),
            ("musl", "6.5.4", "MIT"),
        ]:
            with self.subTest(name=name):
                entry = entries[name]
                self.assertEqual((entry["versionInfo"], entry["licenseDeclared"]), (version, license))
                self.assertNotIn("checksums", entry)
                self.assertTrue(entry["comment"])
                self.assertIn(
                    {
                        "spdxElementId": "SPDXRef-satorom", "relationshipType": "CONTAINS",
                        "relatedSpdxElement": entry["SPDXID"],
                    },
                    document["relationships"],
                )

    def test_the_first_words_of_the_licenses_say_what_the_two_folders_are(self) -> None:
        words = release.licenses_of([], rust="9.8.7", musl="6.5.4")["licenses/README.txt"].decode()
        self.assertEqual(words, """\
The licenses of what is in the program, besides satorom itself.

Each package that is linked into the program is named below with its
version and with the license as it declares it. Its own license texts and
notices are in the folder of that name. Where a package offers a choice of
licenses, satorom uses it under one of them that the project accepts; which
those are is in the file deny.toml of the repository.

The toolchain links more into the program, which is in no package of the
list. The folder rust-standard-library/ is what Rust 9.8.7 brings about
the licenses of its standard library: one document, and the license texts
that the toolchain names. Some of those texts are for parts of the
toolchain that are not in the program.

The folder musl/ is the notice of musl 6.5.4, the C library that the
toolchain links into the program.

""")


def compiled(constants: dict[str, bytes]) -> bytes:
    """A compiled file of 64 bits with those constants, and with the remark of
    a compiler that looks like a release of something."""
    data, names, symbols = b"", b"\0", bytes(24)
    for name, value in constants.items():
        symbols += struct.pack("<IBBHQQ", len(names), 0x11, 0, 1, len(data), len(value) + 1)
        names += name.encode() + b"\0"
        data += value + b"\0"
    # Nothing, the constants, the remark, the symbols, their names.
    bodies = [(0, b"", 0), (1, data, 0), (1, b"GCC: (GNU) 9.4.0\0", 0), (2, symbols, 4), (3, names, 0)]
    at = 64
    body, headers = b"", b""
    for kind, held, link in bodies:
        headers += struct.pack("<IIQQQQIIQQ", 0, kind, 0, 0, at + len(body), len(held), link, 0, 1, 0)
        body += held
    head = bytearray(64)
    head[:6] = b"\x7fELF\x02\x01"
    struct.pack_into("<Q", head, 40, 64 + len(body))
    struct.pack_into("<HH", head, 58, 64, len(bodies))
    return bytes(head) + body + headers


def library(folder: Path, members: dict[str, bytes]) -> Path:
    """The folder of the libraries of a target, with one C library."""
    written = b"!<arch>\n"
    for name, data in members.items():
        written += f"{name + '/':<16}{0:<12}{0:<6}{0:<6}{'644':<8}{len(data):<10}`\n".encode() + data
        written += b"\n" * (len(data) % 2)
    (folder / "self-contained").mkdir(parents=True)
    (folder / "self-contained" / "libc.a").write_bytes(written)
    return folder


class TheReleaseOfMusl(Archive):
    def test_it_is_the_constant_of_musl_and_not_the_remark_of_the_compiler(self) -> None:
        held = library(self.folder, {
            "versionsort.lo": compiled({"versionsort": b"9.9.9"}),
            "version.lo": compiled({"other": b"8.8.8", "__libc_version": b"6.5.4"}),
        })
        self.assertEqual(release.musl_release(held), "6.5.4")

    def test_a_library_that_states_none_fails_by_name(self) -> None:
        for case, members in [
            ("no member", {"other.lo": compiled({"__libc_version": b"6.5.4"})}),
            ("no constant", {"version.lo": compiled({"other": b"6.5.4"})}),
            ("no release", {"version.lo": compiled({"__libc_version": b"unknown"})}),
            ("no file of a compiler", {"version.lo": b"6.5.4"}),
        ]:
            with self.subTest(case=case):
                held = library(self.folder / case, members)
                with self.assertRaisesRegex(release.Failure, "libc.a states no release of musl"):
                    release.musl_release(held)

    def test_a_folder_without_the_library_fails_by_name(self) -> None:
        with self.assertRaisesRegex(release.Failure, "no C library at .*libc.a"):
            release.musl_release(self.folder)


NOTICE_SHA256 = "f9bc4423732350eb0b3f7ed7e91d530298476f8fec0c6c427a1c04ade22655af"


class TheNoticeOfMusl(Archive):
    def kept(self, notice: bytes = b"the notice\n", *, of: str = "6.5.4") -> Path:
        """A repository as far as the notice and its record go."""
        folder = self.folder / "repository" / release.MUSL_NOTICES
        folder.mkdir(parents=True)
        (folder / "COPYRIGHT").write_bytes(notice)
        (folder / "README.txt").write_text(
            f"words\n\nrelease: {of}\nsha256 of that archive: 00\n"
            f"sha256 of COPYRIGHT: {hashlib.sha256(b'the notice' + bytes([10])).hexdigest()}\n",
            encoding="utf-8",
        )
        return self.folder / "repository"

    def test_the_file_of_the_repository_is_the_one_that_the_unit_names(self) -> None:
        notice = (release.ROOT / release.MUSL_NOTICES / "COPYRIGHT").read_bytes()
        self.assertEqual(hashlib.sha256(notice).hexdigest(), NOTICE_SHA256)
        self.assertEqual(release.musl_record(), ("1.2.5", NOTICE_SHA256))

    def test_the_archive_holds_it_byte_for_byte_and_says_which_release(self) -> None:
        held = held_in(toolchain_folder(self.folder), musl="1.2.5")
        with tarfile.open(fileobj=io.BytesIO(release.tar_of(TOP, held, TIME)), mode="r:") as archive:
            notice = archive.extractfile(f"{TOP}/licenses/musl/COPYRIGHT").read()
            words = archive.extractfile(f"{TOP}/licenses/README.txt").read().decode()
        self.assertEqual(notice, (release.ROOT / release.MUSL_NOTICES / "COPYRIGHT").read_bytes())
        self.assertIn("The folder musl/ is the notice of musl 1.2.5, the C library", words)

    def test_build_ends_before_it_builds_where_the_notice_is_not_the_right_one(self) -> None:
        release.musl_notice("6.5.4", self.kept())
        for held, root, words in [
            ("6.5.4", "changed", "is not the file that the record beside it names: its SHA-256 is [0-9a-f]{64}$"),
            ("6.5.5", "kept", (
                "^the toolchain holds musl 6.5.5, and the notice in tools/archive/notices/musl/ is of 6.5.4. "
                "Fetch the notice of 6.5.5 from musl's release, and change the record beside it$"
            )),
        ]:
            with self.subTest(root=root):
                if root == "changed":
                    (self.folder / "repository" / release.MUSL_NOTICES / "COPYRIGHT").write_bytes(b"other\n")
                else:
                    (self.folder / "repository" / release.MUSL_NOTICES / "COPYRIGHT").write_bytes(b"the notice\n")
                with self.assertRaisesRegex(release.Failure, words):
                    release.musl_notice(held, self.folder / "repository")

    def test_build_asks_for_the_notice_before_anything_is_built(self) -> None:
        with (
            mock.patch.object(release, "committed"),
            mock.patch.object(release, "libraries_of", return_value=self.folder),
            mock.patch.object(release, "musl_release", return_value="9.9.9"),
            mock.patch.object(gate, "started", side_effect=AssertionError("something was built")),
            self.assertRaisesRegex(release.Failure, "the toolchain holds musl 9.9.9"),
        ):
            release.build("x86_64", self.folder / "out")


class TheFolderOfNotices(unittest.TestCase):
    def passes(self, *further: str) -> tuple[bool, str]:
        """The gate `rules` on the notices as they are, and further files."""
        files = [gate.ROOT / name for name in [*sorted(gate.NOTICES), *further]]
        said = io.StringIO()
        with (
            mock.patch.object(gate, "tracked_files", return_value=files),
            mock.patch.object(gate, "rfc_problems", return_value=[]),
            mock.patch.object(gate, "run", return_value=True),
            mock.patch("sys.stdout", said),
        ):
            return gate.gate_rules(False), said.getvalue()

    def test_it_holds_nothing_but_what_the_unit_names(self) -> None:
        self.assertEqual(self.passes(), (True, ""))
        for name in ["tools/archive/notices/musl/other.c", "tools/archive/notices/README.txt"]:
            with self.subTest(name=name):
                passed, said = self.passes(name)
                self.assertFalse(passed)
                self.assertIn(f"{name}: the folder of notices holds nothing but", said)


class TheCommit(Archive):
    """`build` takes a checkout that its commit holds, on a small repository
    made here."""

    def setUp(self) -> None:
        super().setUp()
        # Nothing of the settings of whoever runs the test.
        environment = {"GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}
        patched = mock.patch.dict(os.environ, environment)
        patched.start()
        self.addCleanup(patched.stop)
        self.git("init", "--quiet")
        (self.folder / ".gitignore").write_text("ignored\n", encoding="utf-8")
        (self.folder / "held").write_text("held\n", encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "--quiet", "--message", "first")

    def git(self, *arguments: str) -> None:
        subprocess.run(
            ["git", "-c", "user.name=test", "-c", "user.email=test@example.invalid", *arguments],
            cwd=self.folder, check=True, capture_output=True,
        )

    def test_a_clean_checkout_passes_and_so_does_a_file_that_git_ignores(self) -> None:
        release.committed(self.folder)
        (self.folder / "ignored").write_text("x", encoding="utf-8")
        release.committed(self.folder)

    def test_a_change_that_is_not_committed_ends_it(self) -> None:
        (self.folder / "held").write_text("changed\n", encoding="utf-8")
        with self.assertRaisesRegex(release.Failure, "(?s)changes that are not committed.* M held"):
            release.committed(self.folder)
        self.git("add", "held")
        with self.assertRaisesRegex(release.Failure, "(?s)not committed.*M  held"):
            release.committed(self.folder)

    def test_a_file_that_git_does_not_know_ends_it(self) -> None:
        # Also where the settings would not show it.
        self.git("config", "status.showUntrackedFiles", "no")
        (self.folder / "new").write_text("x", encoding="utf-8")
        with self.assertRaisesRegex(release.Failure, "(?s)git does not know.*[?][?] new"):
            release.committed(self.folder)

    def test_build_asks_first(self) -> None:
        with (
            mock.patch.object(release, "committed", side_effect=release.Failure("not committed")),
            mock.patch.object(release, "libraries_of", side_effect=AssertionError("it went on")),
            self.assertRaisesRegex(release.Failure, "not committed"),
        ):
            release.build("x86_64", self.folder / "out")


class TheLinksOfTheNotes(unittest.TestCase):
    def written(self, part: str) -> str:
        return release.with_addresses(part, repository="https://example.invalid/project", commit="ab12")

    def test_a_link_to_a_file_gets_the_address_of_the_file_at_the_commit(self) -> None:
        self.assertEqual(
            self.written("See [RFC](./rfcs/x.md#part) and\n[the guide](./docs/guide.md \"title\").\n[r]: ./a.md\n"),
            "See [RFC](https://example.invalid/project/blob/ab12/rfcs/x.md#part) and\n"
            "[the guide](https://example.invalid/project/blob/ab12/docs/guide.md \"title\").\n"
            "[r]: https://example.invalid/project/blob/ab12/a.md\n",
        )

    def test_a_link_with_https_stays_and_so_does_what_is_shown_as_code(self) -> None:
        part = "[a](https://example.invalid/a) <https://example.invalid/b> `[c](d)`\n```\n[e](f)\n```\n"
        self.assertEqual(self.written(part), part)

    def test_any_other_link_ends_the_command_with_the_link(self) -> None:
        for part, link in [
            ("[a](../a.md)", "../a.md"),
            ("[a](docs/a.md)", "docs/a.md"),
            ("[a](#part)", "#part"),
            ("[a](http://example.invalid/)", "http://example.invalid/"),
            ("<mailto:somebody>", "mailto:somebody"),
            ("[a]: /a.md", "/a.md"),
        ]:
            with self.subTest(link=link):
                with self.assertRaisesRegex(release.Failure, f"nor with https://: {link}$"):
                    self.written(part)

    def test_the_part_that_is_not_released_yet_is_written(self) -> None:
        log = (release.ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
        written = self.written(release.change_log_part(log, "Unreleased"))
        self.assertNotIn("](./", written)


LOG = """# Changelog

## Unreleased

Not yet.

## 1.2.3 - 2027-01-15

What changed.

### Added

- A thing.

## 1.2.2 - 2027-01-01

Before.
"""


class TheChangeLog(unittest.TestCase):
    def test_the_part_of_a_version_is_found(self) -> None:
        self.assertEqual(release.change_log_part(LOG, "1.2.3"), "What changed.\n\n### Added\n\n- A thing.\n")
        self.assertEqual(release.change_log_part(LOG, "1.2.2"), "Before.\n")
        self.assertEqual(release.change_log_part(LOG, "Unreleased"), "Not yet.\n")

    def test_a_version_that_it_does_not_have_fails_by_name(self) -> None:
        for version in ["1.2.4", "1.2", "1.2.3-dev", "1x2x3"]:
            with self.subTest(version=version):
                with self.assertRaisesRegex(release.Failure, f"no part for version {version}"):
                    release.change_log_part(LOG, version)


class TheWordsOfTheArchive(unittest.TestCase):
    def test_the_three_values_are_filled_into_the_words_of_the_repository(self) -> None:
        template = (release.ROOT / release.WORDS).read_text(encoding="utf-8")
        words = release.readme(template, version="1.2.3", commit="ab12", machine="aarch64").decode()
        for found in ["satorom 1.2.3", "commit ab12", "satorom-1.2.3-linux-aarch64.tar.gz"]:
            self.assertIn(found, words)
        self.assertNotIn("{", words)
        with self.assertRaisesRegex(release.Failure, "does not hold"):
            release.readme("satorom {version}", version="1", commit="2", machine="3")


if __name__ == "__main__":
    unittest.main()
