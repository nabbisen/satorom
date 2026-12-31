# Unit 003/06 — Releases that can be trusted

**RFC.** RFC 003 (`rfcs/accepted/003-operate.md`), sections 5 ("A release"), 6 ("Release builds"), 9, 11 and 15
**Requirements.** FR-702
**Depends on.** Nothing. It is built after unit 01, and needs no release to exist.

## Purpose

When the unit is done, the build server can build a release: for each of
the two kinds of machine one archive that holds the program as one file
which needs no library of the system, the licenses of everything in it,
and a list of what it contains; the checksums; and a signed statement, kept
in a public log, that the workflow of this repository built each archive
from the commit of the tag. The workflow writes all of it into the draft of
a release. A person looks and publishes.

It matters because an operator installs what a release offers without
having built it. Until now a release is source alone, and the only program
that exists was built on a developer's machine: on 2026-12-31 such a build
held 280 paths of that machine, the name of an account among them.

## Background

- The trial of 2026-12-31 (ADR 0014): `cargo build --release --locked
  --target x86_64-unknown-linux-musl -p satorom` gave one static file of
  4.6 MB that ran on Debian 13. The program links no code that is not Rust.
- Counted on the same day, on a developer's machine: 149 packages are
  linked into the program. 145 bring a license text of their own. Four
  bring none (`fluent-langneg`, `intl_pluralrules`, `maud`, `maud_macros`),
  and each of the four offers Apache-2.0.
- The workflows of today are `.github/workflows/ci.yml` and `docs.yml`.
  Each action is pinned to a commit, with the release in a comment, and
  `ci.yml` may read the repository and nothing else.
- The repository does not let a tag be moved or deleted, and a published
  release cannot be changed. A draft can.
- How a release is made today is in the quality plan
  (`docs/src/project/quality-plan.md`), which is the architect's page.

## What changes

### 1. One script builds an archive

`tools/release.py`, for the build server and for a developer alike. It
needs nothing but Python and the Rust toolchain of the repository.

```text
python3 tools/release.py build --target x86_64 --out DIRECTORY
python3 tools/release.py build --target aarch64 --out DIRECTORY
python3 tools/release.py check ARCHIVE
```

`build` makes, in the directory:

```text
satorom-VERSION-linux-x86_64.tar.gz
satorom-VERSION-linux-x86_64.spdx.json
```

- The version is that of the workspace. The target of Rust is
  `x86_64-unknown-linux-musl` or `aarch64-unknown-linux-musl`. Where the
  target is not installed, the script ends and says how it is added; it
  does not add it. The target is not entered in `rust-toolchain.toml`: a
  developer's toolchain is changed by that developer only.
- The program is built with `--release --locked`, with the paths of the
  build machine taken out: the folder of the checkout, the home of cargo
  and the home of rustup are each written as a fixed word.
- The build goes through the guard, as every heavy run.

**What an archive holds**, under one top folder that is named like the
archive without `.tar.gz`:

| Path | What |
|---|---|
| `satorom` | The program |
| `LICENSE` | The license of the project |
| `README.txt` | The version, the commit, the kind of machine, where the guide is, and how the archive is verified. Its words are in `deploy/README.txt` in the repository, with the three values filled in |
| `licenses/README.txt` | Which package is under which license, and which text stands for a package that brings none |
| `licenses/NAME-VERSION/…` | For each package that is linked into the program: every file of the package whose name begins with `LICENSE`, with the British spelling of that word, or with `COPYING`, `NOTICE` or `UNLICENSE`, in capital or small letters, as the package has it |
| `deploy/…` | The folder `deploy/` of the repository as it is. Unit 05 fills it with the unit of the service and the files of the proxy. In this unit it holds `README.txt` only |

**A package that brings no license text:** when its license offers
Apache-2.0, the `LICENSE` of the archive is that text, and
`licenses/README.txt` says so for that package. When it does not offer
Apache-2.0, the script ends with a failure that names the package. Nobody
adds a license text from elsewhere to the repository to make it pass: that
is a question.

**"Linked into the program"** is what the build tool reports for the
package `satorom`, for the target, with the dependencies of a normal build
only: no package that only tests use, none that only a build script uses,
and no procedural macro, whose code is not in the program.

**The same input gives the same bytes.** In the archive: the names in
order; for every file the time of the commit; no owner and no group, by
name or by number; the mode `0755` for the program and for folders, `0644`
for everything else. The compressed file carries no name and no time.

**The list of contents** is a document of SPDX 2.3 in JSON: the program as
the package that the document describes, with its version and the commit;
each linked package with its name, its version, where it was fetched from,
its checksum as the lock file of the workspace has it, and its license as
the package declares it; and that the program contains each of them. The
time of the document is the time of the commit. It names no machine and no
person.

`check ARCHIVE` is what the build server and a person run on a finished
archive. It fails when:

- the program holds a path of the machine that built it. The script looks
  for the folder of the checkout, the home of cargo, the home of rustup and
  the home of the user, each as text in the file;
- the program needs a library of the system, or an interpreter to start;
- a file is in the archive that the table above does not name, or one is
  missing;
- the archive is not in the form that "the same bytes" asks for;
- the program in it does not say the version of the archive when it is
  asked for its version. This last check is left out, and said to be left
  out, where the archive is for another kind of machine than the one that
  checks.

### 2. The workflow of a release

`.github/workflows/release.yml`. It starts in two ways:

- **when a tag is pushed** whose name is three numbers with dots between;
- **by hand, as a rehearsal**, on `main`.

It has three jobs, and they are kept apart on purpose.

**Job 1, "May this be released?"** It may read the repository and the runs
of its workflows, and nothing else. For a tag it fails unless all of this
holds, and says which did not:

1. the commit of the tag is on `main`;
2. the name of the tag is the version of the workspace;
3. the tag is an annotated tag whose signature GitHub reports as verified;
4. the workflow `CI` has ended with success for that commit.

For a rehearsal it checks nothing of this and says that it is a rehearsal.

**Job 2, "Build".** Once on a machine of each kind. It may read the
repository and nothing else, and its checkout keeps no credential. It:

1. installs the toolchain of the repository and adds the one target;
2. runs `tools/release.py build` twice, into two directories, from two
   checkouts at different paths, and fails when the two archives or the two
   lists differ in a byte;
3. runs `tools/release.py check` on the archive;
4. starts the program from the archive as the demonstration and asks it
   for a page;
5. hands the archive and the list to the next job, and with them the part
   of the change log for this version.

**Job 3, "Sign and write the draft".** It may write to the releases of the
repository, ask for the token that proves which workflow runs, and write
attestations. **It checks out nothing and runs no file of the repository.**
It uses only what the image of the build server brings, the files of job 2,
and the action of GitHub that attests. It:

1. writes `SHA256SUMS` over the two archives and the two lists;
2. has the build server attest where each of the two archives was built;
3. **for a tag only:** writes the draft of a release for that tag, marked
   as not ready for production, with the part of the change log as its
   text and the five files attached. It does not publish.

A rehearsal ends after step 2 and writes no draft. It keeps its files with
the run for seven days.

Every action is pinned to a commit, as in `ci.yml`. No secret is used, and
none is added to the repository.

### 3. A rehearsal, done

The unit is not finished when the workflow is written. It is finished when
a rehearsal has run on `main` to its end, and the review request shows it:
the run, the two archives that did not differ, the checks, and the
statement verified by somebody with nothing but the file and the name of
the repository.

**A rehearsal signs.** Its statement goes into the public log and stays
there: it says that this workflow built a file with that checksum from that
commit, which is true and names nothing that the repository does not show
already. This is known and accepted, so that the first real release is not
the first time that the signing runs.

## What does not change

- `ci.yml` and `docs.yml`.
- `rust-toolchain.toml`.
- The gates. `tools/release.py check` is no gate: a release is not built
  on every change.
- The procedure of a release in the quality plan. It is the architect's
  page: give in your review request the steps that the workflow adds, in
  your words, and the architect writes them in.
- Nobody tags. The first tag that starts this workflow is pushed by the
  architect, after the owner has approved that release.

## Required tests

The tools have no tests of their own today. The tests of the script are
in `tools/tests/`, written with the test library that Python brings, and
the gate `rules` gains one step that runs them. They need no build of the
program: they work on small archives and on texts that the test makes.

1. The archive of the same files is the same bytes, whatever their times,
   owners and modes on the disk, and in whatever order they are found.
2. `check` fails for: a file that holds the path of the checkout; a file
   too many; a file missing; an archive with an owner; an archive whose
   times differ.
3. A package without a license text that offers Apache-2.0 is listed as
   the unit says; one that does not offer it fails the script, by name.
4. The list of contents, from a small set of packages: every package is
   there once, with its checksum from the lock file; a package that only
   tests use is not; a procedural macro is not.
5. The list names no path of the machine.
6. The part of the change log for a version is found, and a version that
   the change log does not have fails by name.

In the workflow, on every run: the two builds that must not differ, the
`check`, and the program that starts.

**Break on purpose, and show in the review request:** a build without the
paths taken out fails `check`; an archive made with the times of the disk
fails the comparison.

## Required documentation

- `docs/src/guide/development.md`: how a developer builds an archive, and
  what a rehearsal is and does.
- `deploy/README.txt`: the words that the archive carries.
- `CHANGELOG.md`, under "Unreleased".
- In the review request, for the architect's pages: the steps that the
  workflow adds to the procedure of a release, and the two commands by
  which an operator verifies an archive, as you ran them.

## Acceptance criteria

1. Every required test exists, passes, and fails when its rule is broken.
2. Every gate passes on the commit that is handed in.
3. A rehearsal has run on `main` to its end, on both kinds of machine.
4. On each kind of machine, two builds gave the same bytes. If that cannot
   be reached, the review request says why, with what differs, and the
   unit is decided again: the comparison is not weakened to make it pass.
5. The statement of a rehearsal was verified with the file and the name of
   the repository alone.
6. Job 3 checks out nothing and runs no file of the repository, and job 2
   may write nothing. The review reads the workflow for exactly this.

## Prohibited shortcuts

- One job that builds and writes.
- A tool from elsewhere to make the archive, the list of contents or the
  license texts. Where you think that one is needed, ask first: every
  program in this workflow is one more that a release trusts.
- An action that is not pinned to a commit, or one that is not from GitHub
  itself or already used by `ci.yml`, without a question first.
- A secret, a key of the project, or a token with a longer life than the
  run.
- Writing a draft in a rehearsal, or creating a tag for one.
- Publishing a release from the workflow.
- Taking the version from the name of the tag. The workspace says the
  version; the tag has to agree, and job 1 checks it.

## Boundaries in the code

- `tools/release.py` and its tests: new.
- `.github/workflows/release.yml`: new. This is the one unit that changes
  what the build server may do. What it needs of the settings of the
  repository goes to the owner first, as a question, before it is used.
- `deploy/README.txt`: new.
- `tools/gate.py`: the one step of the gate `rules` that runs the tests
  under `tools/tests/`, and nothing else.
- The pages that "Required documentation" names.
- Nothing in `crates/`.

## Compatibility

Nothing that exists changes. A release gains files; release 0.1.0, which
is source alone, stays as it is.

## Security

- **The job that may write runs no code of the build.** A package that the
  program is built from can run code when it is built. It can then spoil
  the archive, which the comparison of two builds does not catch, but it
  cannot write a release, sign, or read a token that may.
- **What job 3 takes from job 2 are files.** It reads them as bytes: it
  computes their checksums and attaches them. It does not unpack them, and
  it runs nothing of them.
- **The text of the release** comes from the change log through job 2. Job
  3 gives it to the tool as a file, never as a part of a command.
- **The name of a tag** is text from outside. It is checked against the
  form of a version before it is used anywhere, and it is never put into a
  command as text of the shell.
- **A rehearsal can be started by whoever may write to the repository.**
  It cannot write a release.
- A fault that you find in the workflow which somebody could use is
  written in the review request only.

## Known risks, and what was not tried

Try these first, in this order, and ask at once when one does not hold:

1. Whether the build server offers a machine with a 64-bit ARM processor
   to this repository, and whether the program is built and started there.
2. Whether two builds of the program give the same bytes on one image of
   the build server. Compression can differ between versions of its
   library; the promise is for the build server, not for every machine.
3. Whether taking the paths out leaves the program without any of them. On
   2026-12-31 a plain build held 280.
4. Whether GitHub reports the signature of a tag in a form that job 1 can
   ask for with the rights that it has.
5. Whether job 3 can attest files that another job built, and what the
   statement then says about where they were built.

Not tried by anybody: all five. The architect knows the commands of
verification from the documentation only: `gh attestation verify` with the
file and the repository, and `gh release verify-asset` for a published
release.

## Evidence that the review request owes

- The commit, and for each gate what was run and how it ended.
- The run of the rehearsal, and for each of its steps what it showed.
- The two commands of verification as you ran them, with their output.
- What `check` says for a build without the paths taken out.
- The answer to each of the five risks.
- What the workflow asks of the settings of the repository, if anything.
- The steps for the procedure of a release, for the architect.
- What was not run. The draft of a release is written for a tag only, so
  that step runs for the first time at the first real release: say so.

## When to stop and ask

- One of the five risks does not hold.
- Something is needed from outside: an action, a tool, a download.
- A setting of the repository has to change.
- The rules of the repository on tags or releases stand in the way of a
  step.
- You find that a rehearsal would leave anything public behind but its
  statement in the log.
