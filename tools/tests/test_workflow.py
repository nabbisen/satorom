"""The steps of the workflow of a release that guard what is signed and what is
written into a draft, and that need no service.

Each test takes the text of a step from `.github/workflows/release.yml`, by the
name of the step, and runs it with the shell of the workflow in a folder that
it makes. No step is copied here: a test that runs a copy passes whatever the
workflow says. The service of the build server is a stand-in for `gh`, which
writes down what it was asked.
"""

import hashlib
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

WORKFLOW = Path(__file__).resolve().parents[2] / ".github" / "workflows" / "release.yml"

CHECKSUMS = "Write the checksums"
HOLD = "Hold the files against the checksums"
DRAFT = "Write the draft of the release"

MACHINES = ["x86_64", "aarch64"]


def step_text(name: str) -> str:
    """The shell text of the one step of this name: the block under its `run:`,
    taken by its indentation."""
    lines = WORKFLOW.read_text(encoding="utf-8").splitlines()
    found = [number for number, line in enumerate(lines) if line.strip() == f"- name: {name}"]
    if len(found) != 1:
        raise AssertionError(f"the workflow has {len(found)} steps named “{name}”, and a test takes one")
    indent = len(lines[found[0]]) - len(lines[found[0]].lstrip())
    text: list[str] = []
    block = None
    for line in lines[found[0] + 1 :]:
        depth = len(line) - len(line.lstrip())
        if line.strip() and depth <= indent:
            break
        if block is None:
            if line.strip() == "run: |":
                block = depth + 2
        elif line.strip() and depth < block:
            break
        else:
            text.append(line[block:])
    if not text:
        raise AssertionError(f"the step “{name}” of the workflow runs no block of shell text")
    return "\n".join(text) + "\n"


def run_step(name: str, folder: Path, **environment: str) -> subprocess.CompletedProcess[str]:
    """Runs a step as the workflow does, with nothing of the environment of the
    test but the path."""
    return subprocess.run(
        ["bash", "--noprofile", "--norc", "-eo", "pipefail", "-c", step_text(name)],
        cwd=folder,
        env={"PATH": os.environ["PATH"], "GITHUB_REPOSITORY": "someone/project", **environment},
        capture_output=True,
        text=True,
        timeout=60,
    )


def names(version: str, machine: str) -> list[str]:
    return [f"satorom-{version}-linux-{machine}.spdx.json", f"satorom-{version}-linux-{machine}.tar.gz"]


def four(version: str) -> list[str]:
    """The files that are signed, in the order of their names."""
    return sorted(name for machine in MACHINES for name in names(version, machine))


def builds(folder: Path, version: str, other: str | None = None) -> None:
    """What the two jobs of the build hand over; `other` is the version of the
    files for 64-bit ARM where it differs."""
    for machine, of in [("x86_64", version), ("aarch64", other or version)]:
        (folder / machine).mkdir(parents=True)
        for name in names(of, machine):
            (folder / machine / name).write_text(f"{name}\n", encoding="utf-8")
    (folder / "x86_64" / "notes.md").write_text("notes\n", encoding="utf-8")


class InAFolder(unittest.TestCase):
    def setUp(self) -> None:
        made = tempfile.TemporaryDirectory()
        self.addCleanup(made.cleanup)
        self.folder = Path(made.name)

    def fresh(self, name: str) -> Path:
        shutil.rmtree(self.folder / name, ignore_errors=True)
        (self.folder / name).mkdir()
        return self.folder / name


class TheChecksums(InAFolder):
    """Job 3."""

    def signing(self, folder: Path, *, tag: str | None = None) -> subprocess.CompletedProcess[str]:
        if tag is None:
            return run_step(CHECKSUMS, folder, GITHUB_EVENT_NAME="workflow_dispatch", GITHUB_REF_NAME="main")
        return run_step(CHECKSUMS, folder, GITHUB_EVENT_NAME="push", GITHUB_REF_NAME=tag)

    def test_it_passes_for_a_rehearsal_and_for_a_tag_and_writes_the_four_lines_in_order(self) -> None:
        for version, tag in [("0.2.0-dev", None), ("0.2.0", "0.2.0")]:
            with self.subTest(version=version):
                folder = self.fresh("run")
                builds(folder, version)
                done = self.signing(folder, tag=tag)
                self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
                written = (folder / "files" / "SHA256SUMS").read_text(encoding="utf-8")
                self.assertEqual(
                    written,
                    "".join(f"{hashlib.sha256(f'{name}\n'.encode()).hexdigest()}  {name}\n" for name in four(version)),
                )
                self.assertEqual(
                    sorted(each.name for each in (folder / "files").iterdir()),
                    sorted([*four(version), "SHA256SUMS"]),
                )

    def assert_refused(self, folder: Path, words: str, *, tag: str | None = None) -> None:
        done = self.signing(folder, tag=tag)
        self.assertNotEqual(done.returncode, 0, done.stdout)
        self.assertIn(words, done.stdout + done.stderr)

    def test_a_rehearsal_signs_no_file_with_the_name_of_a_release(self) -> None:
        builds(self.folder, "0.2.0")
        self.assert_refused(self.folder, "A rehearsal signs no file with the name of a release")

    def test_it_refuses_files_of_another_version_than_the_tag(self) -> None:
        builds(self.folder, "0.2.0")
        self.assert_refused(self.folder, "The files are not those of the version 0.3.0", tag="0.3.0")

    def test_it_refuses_what_is_not_the_files_of_the_two_builds_and_nothing_else(self) -> None:
        version = "0.2.0-dev"
        spdx, archive = names(version, "aarch64")
        arm = "The build for aarch64 did not hand over"
        x86 = "The build for x86_64 did not hand over"

        def link(folder: Path) -> None:
            (folder / "x86_64" / "notes.md").unlink()
            (folder / "x86_64" / "notes.md").symlink_to(folder / "aarch64" / spdx)

        cases = {
            "a file too many": (lambda f: (f / "aarch64" / "more").write_text("x"), arm),
            "a file that is named like an option": (lambda f: (f / "x86_64" / "-rf").write_text("x"), x86),
            "a folder": (lambda f: (f / "x86_64" / "inner").mkdir(), x86),
            "a link": (link, x86),
            "a file missing": (lambda f: (f / "aarch64" / spdx).unlink(), arm),
            "a name with a line break": (lambda f: (f / "aarch64" / "one\ntwo").write_text("x"), arm),
            "no archive for x86-64": (
                lambda f: (f / "x86_64" / names(version, "x86_64")[1]).unlink(),
                "There is not one archive for x86_64",
            ),
            "two archives for x86-64": (
                lambda f: (f / "x86_64" / names("0.3.0-dev", "x86_64")[1]).write_text("x"),
                "There is not one archive for x86_64",
            ),
        }
        for label, (change, words) in cases.items():
            with self.subTest(label):
                folder = self.fresh("run")
                builds(folder, version)
                change(folder)
                self.assert_refused(folder, words)

    def test_one_file_whose_name_reads_as_two_lines_of_the_listing_is_refused(self) -> None:
        # The listing of such a folder is the one that is expected. No checksum
        # can be written, since neither file is there under its own name.
        version = "0.2.0-dev"
        builds(self.folder, version)
        spdx, archive = names(version, "aarch64")
        (self.folder / "aarch64" / spdx).unlink()
        (self.folder / "aarch64" / archive).rename(self.folder / "aarch64" / f"{spdx}\nf {archive}")
        self.assert_refused(self.folder, "No such file or directory")

    def test_it_refuses_two_kinds_with_a_version_each(self) -> None:
        builds(self.folder, "0.2.0-dev", other="0.3.0-dev")
        self.assert_refused(self.folder, "The build for aarch64 did not hand over")

    def test_it_refuses_a_version_that_does_not_have_the_form(self) -> None:
        for version in ["0.2.0 dev", "0.2.0-$(id)-dev", "0.2.0*-dev"]:
            with self.subTest(version=version):
                folder = self.fresh("run")
                builds(folder, version)
                self.assert_refused(folder, "does not have the form of a version")


class AfterSigning(InAFolder):
    """Job 4: the folders that it takes, with the checksums that job 3 wrote."""

    VERSION = "9.9.9"

    def taken(self) -> Path:
        signing = self.fresh("sign")
        builds(signing, self.VERSION)
        done = run_step(CHECKSUMS, signing, GITHUB_EVENT_NAME="push", GITHUB_REF_NAME=self.VERSION)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        folder = self.fresh("draft")
        builds(folder, self.VERSION)
        (folder / "signed").mkdir()
        shutil.copy(signing / "files" / "SHA256SUMS", folder / "signed")
        return folder

    def holding(self, folder: Path) -> subprocess.CompletedProcess[str]:
        return run_step(HOLD, folder, TAG=self.VERSION)


class TheFilesAgainstTheChecksums(AfterSigning):
    def test_it_passes_for_what_job_3_wrote(self) -> None:
        folder = self.taken()
        done = self.holding(folder)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertEqual(done.stdout.count(": OK"), 4)
        self.assertEqual(
            sorted(each.name for each in (folder / "files").iterdir()),
            sorted([*four(self.VERSION), "SHA256SUMS", "notes.md"]),
        )

    def assert_refused(self, folder: Path, words: str) -> None:
        done = self.holding(folder)
        self.assertNotEqual(done.returncode, 0, done.stdout)
        self.assertIn(words, done.stdout + done.stderr)

    def test_a_file_changed_in_a_byte_fails(self) -> None:
        folder = self.taken()
        with (folder / "aarch64" / names(self.VERSION, "aarch64")[1]).open("ab") as changed:
            changed.write(b"x")
        self.assert_refused(folder, "did NOT match")

    def test_a_file_that_is_missing_fails(self) -> None:
        folder = self.taken()
        (folder / "x86_64" / names(self.VERSION, "x86_64")[0]).unlink()
        self.assert_refused(folder, "No such file or directory")

    def test_a_list_that_names_other_than_the_four_files_fails(self) -> None:
        # Each line that is added holds the right checksum of a file that is
        # there, so that nothing but the names stops it.
        notes = f"{hashlib.sha256(b'notes\n').hexdigest()}  notes.md\n"
        first = four(self.VERSION)[0]
        cases = {
            "a fifth file": (lambda lines: [*lines, notes], "< notes.md"),
            "one file twice": (lambda lines: [*lines, lines[0]], f"< {first}"),
            "three files": (lambda lines: lines[1:], f"> {first}"),
        }
        for label, (change, words) in cases.items():
            with self.subTest(label):
                folder = self.taken()
                listing = folder / "signed" / "SHA256SUMS"
                listing.write_text("".join(change(listing.read_text().splitlines(True))), encoding="utf-8")
                done = self.holding(folder)
                self.assertNotEqual(done.returncode, 0, done.stdout)
                self.assertIn(words, done.stdout)
                self.assertNotIn(": OK", done.stdout)


# It writes each call down, an argument to a line, and answers what the test
# says. Anything that it was not made for it refuses.
STAND_IN = """#!/bin/sh
{ printf '%s\\n' "$@"; printf '\\n'; } >> "$ASKED"
case "$1 $2" in
  "api --paginate") [ "$FAILS" != api ] || exit 1; printf '%s' "$DRAFTS" ;;
  "release view") [ "$FAILS" != view ] || exit 1; printf '%s' "$HELD" ;;
  "release create" | "release upload") ;;
  *) exit 9 ;;
esac
"""


class TheDraft(AfterSigning):
    def setUp(self) -> None:
        super().setUp()
        taken = self.taken()
        done = self.holding(taken)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.files = taken / "files"
        self.stand_in = self.fresh("stand-in")
        (self.stand_in / "gh").write_text(STAND_IN, encoding="utf-8")
        (self.stand_in / "gh").chmod(0o755)

    def writing(
        self, *, drafts: str = "", held: tuple[str, ...] | list[str] = (), fails: str = "",
    ) -> tuple[subprocess.CompletedProcess[str], list[list[str]]]:
        """Runs the step, and says what it asked of the service."""
        asked = self.folder / "asked"
        asked.write_text("", encoding="utf-8")
        done = run_step(
            DRAFT, self.files,
            PATH=f"{self.stand_in}{os.pathsep}{os.environ['PATH']}",
            TAG=self.VERSION, ASKED=str(asked), DRAFTS=drafts, FAILS=fails,
            HELD="".join(f"{name}\n" for name in held),
        )
        calls = [call.splitlines() for call in asked.read_text(encoding="utf-8").split("\n\n") if call]
        return done, calls

    def five(self) -> list[str]:
        return [*four(self.VERSION), "SHA256SUMS"]

    @staticmethod
    def written(calls: list[list[str]]) -> list[list[str]]:
        return [call for call in calls if call[:2] in (["release", "create"], ["release", "upload"])]

    def test_where_there_is_no_release_one_draft_is_created(self) -> None:
        done, calls = self.writing()
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        [call] = self.written(calls)
        self.assertEqual(call[:3], ["release", "create", self.VERSION])
        for option in ["--draft", "--prerelease", "--verify-tag"]:
            self.assertIn(option, call)
        self.assertEqual(call[call.index("--notes-file") + 1], "notes.md")
        self.assertEqual(sorted(each for each in call if each.startswith("./")), sorted(f"./{n}" for n in self.five()))

    def test_a_draft_with_none_some_or_all_of_the_files_is_filled(self) -> None:
        for held in [[], self.five()[:2], self.five()]:
            with self.subTest(held=len(held)):
                done, calls = self.writing(drafts="true\n", held=held)
                self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
                [call] = self.written(calls)
                self.assertEqual(call[:3], ["release", "upload", self.VERSION])
                self.assertIn("--clobber", call)
                self.assertEqual(
                    sorted(each for each in call if each.startswith("./")), sorted(f"./{n}" for n in self.five()),
                )

    def test_everything_else_fails_and_nothing_is_created_or_written(self) -> None:
        published = "is published already"
        many = "more than one release"
        other = "a person has to look"
        cases = {
            "another file": ({"drafts": "true\n", "held": ["SHA256SUMS", "setup.sh"]}, other),
            "a file of another version": ({"drafts": "true\n", "held": names("9.9.8", "x86_64")}, other),
            "a published release": ({"drafts": "false\n"}, published),
            "two drafts": ({"drafts": "true\ntrue\n"}, many),
            "a draft and a published release": ({"drafts": "true\nfalse\n"}, many),
            "neither true nor false": ({"drafts": "null\n"}, many),
            "a service that does not answer": ({"fails": "api"}, ""),
            "a service that does not show the draft": ({"drafts": "true\n", "fails": "view"}, ""),
        }
        for label, (answers, words) in cases.items():
            with self.subTest(label):
                done, calls = self.writing(**answers)
                self.assertNotEqual(done.returncode, 0, done.stdout)
                self.assertIn(words, done.stdout)
                self.assertTrue(calls, "the service was asked")
                self.assertEqual(self.written(calls), [])


class TheStepsOfTheWorkflow(unittest.TestCase):
    def test_a_step_that_the_workflow_does_not_have_fails_by_its_name(self) -> None:
        with self.assertRaisesRegex(AssertionError, "0 steps named “Write the checksum”"):
            step_text("Write the checksum")
