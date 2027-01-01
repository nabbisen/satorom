"""The rules of `tools/release.py`, on small archives and texts made here.

No test builds the program. The test of the list of contents makes a small
workspace of Rust and asks the build tool what is linked into it, without a
network."""

from __future__ import annotations

import io
import json
import os
import struct
import sys
import tarfile
import tempfile
import unittest
from collections.abc import Callable
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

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

    def problems(self, data: bytes, expected: set[str] | None = None) -> list[str]:
        path = self.folder / f"{TOP}.tar.gz"
        path.write_bytes(data)
        found, _ = release.check_archive(
            path, expected=expected or set(files()), time=TIME, places=PLACES, here=None,
        )
        return found

    def assert_refused(self, data: bytes, words: str, **more: set[str]) -> None:
        found = self.problems(data, **more)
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
                    path, expected=set(files()), time=TIME, places=PLACES, here="x86_64",
                )
                self.assertEqual((len(found), notes), (problems, []), found)

    def test_a_program_of_another_kind_of_machine_is_not_asked_and_that_is_said(self) -> None:
        path = self.folder / f"{TOP}.tar.gz"
        path.write_bytes(self.archive())
        found, notes = release.check_archive(
            path, expected=set(files()), time=TIME, places=PLACES, here="aarch64",
        )
        self.assertEqual(found, [])
        self.assertEqual(len(notes), 1, notes)
        self.assertIn("was not asked for its version", notes[0])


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
        held = release.licenses_of([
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
                    release.licenses_of([self.made(name, license)])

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
        held = release.licenses_of([self.made("full", "MIT", *texts, "src/lib.rs", "README.md")])
        self.assertEqual(
            sorted(held), sorted(["licenses/README.txt", *(f"licenses/full-1.0.0/{text}" for text in texts)]),
        )

    def test_a_notice_or_a_text_inside_is_not_the_license_of_the_package(self) -> None:
        held = release.licenses_of([self.made("noted", "Apache-2.0", "NOTICE", "vendor/LICENSE")])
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
        document = release.contents_list(packages, version="1.2.3", machine="x86_64", commit="ab12", time=TIME)
        return packages, json.loads(document)

    def test_it_holds_each_linked_package_once_and_nothing_else(self) -> None:
        packages, document = self.listed()
        self.assertEqual([each.name for each in packages], ["normal", "transitive"])
        entries = document["packages"]
        self.assertEqual([each["name"] for each in entries], ["satorom", "normal", "transitive"])
        self.assertEqual(
            [each["checksums"][0]["checksumValue"] for each in entries[1:]], ["sum-of-normal", "sum-of-transitive"],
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
        document = release.contents_list([held], version="1.2.3", machine="x86_64", commit="ab12", time=TIME)
        self.assertNotIn(str(self.folder).encode(), document)
        for ways in release.machine_places(release.ROOT / "target").values():
            for way in ways:
                self.assertNotIn(way.encode(), document)
        self.assertIn(b'"licenseDeclared": "MIT OR Apache-2.0"', document)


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
        template = (release.ROOT / "deploy" / "README.txt").read_text(encoding="utf-8")
        words = release.readme(template, version="1.2.3", commit="ab12", machine="aarch64").decode()
        for found in ["satorom 1.2.3", "commit ab12", "satorom-1.2.3-linux-aarch64.tar.gz"]:
            self.assertIn(found, words)
        self.assertNotIn("{", words)
        with self.assertRaisesRegex(release.Failure, "does not hold"):
            release.readme("satorom {version}", version="1", commit="2", machine="3")


if __name__ == "__main__":
    unittest.main()
