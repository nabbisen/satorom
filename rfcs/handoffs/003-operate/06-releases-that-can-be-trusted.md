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
- Counted on 2027-01-01 with the script of this unit: 133 packages are
  linked into the program for x86-64, and 132 for 64-bit ARM. Three bring
  no license text of their own (`fluent-langneg`, `intl_pluralrules`,
  `maud`), and each of the three offers Apache-2.0. The count of
  2026-12-31, 149 and four, was the architect's and was wrong by this
  unit's own definition: it included the procedural macros.
- The toolchain links two more things into the program that the build tool
  does not report: the standard library of Rust, and musl, the C library
  of the target (1.2.5 in Rust 1.101.0, read from the library itself). The
  toolchain brings a document about the licenses of the first, in the
  folder `share/doc/rust/` of its own folder. It brings nothing about the
  second: the package of the standard library for a musl target holds the
  library and no notice of it.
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
python3 tools/release.py notes --out FILE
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
  build machine taken out: the folder of the checkout, the home of cargo,
  the home of rustup and the folder of the build are each written as a
  fixed word.
- **An archive is built from a commit.** Where the checkout has a change
  that is not committed, or a file that git does not know and does not
  ignore, `build` ends and says so. An archive names its commit, and that
  has to be true.
- The build goes through the guard, as every heavy run.

**What an archive holds**, under one top folder that is named like the
archive without `.tar.gz`:

| Path | What |
|---|---|
| `satorom` | The program |
| `LICENSE` | The license of the project |
| `NOTICE` | The notice of the project, as the repository has it |
| `README.txt` | The version, the commit, the kind of machine, where the guide is, and how the archive is verified. Its words are in `tools/archive/README.txt` in the repository, with the three values filled in. They are given below |
| `licenses/README.txt` | Which package is under which license, which text stands for a package that brings none, and what the two folders are that are no package. Its first words are given below |
| `licenses/NAME-VERSION/…` | For each package that is linked into the program: every file of the package, in any of its folders, whose name begins with `LICENSE`, with the British spelling of that word, or with `COPYING`, `NOTICE` or `UNLICENSE`, in capital or small letters, as the package has it |
| `licenses/rust-standard-library/…` | What the toolchain that built the program brings about the licenses of the standard library of Rust: the file `COPYRIGHT-library.html` and the folder `licenses/`, both from `share/doc/rust/` in the folder of the toolchain, as they are. Where one of the two is not there, the script ends and says which |
| `licenses/musl/COPYRIGHT` | The notice of musl, the C library that the toolchain links into the program: the file that the repository keeps as `tools/archive/notices/musl/COPYRIGHT`, byte for byte. The owner allowed it on 2027-01-01 (decision 21). The folder of notices is described below |
| `deploy/…` | The folder `deploy/` of the repository as it is, with no exception. Unit 05 creates it, with the unit of the service and the files of the proxy. Until then the repository has no such folder, and an archive has none |

**The words of `README.txt`,** as `tools/archive/README.txt` has them:

```text
satorom {version}
built from commit {commit}
for Linux on a machine of the kind {machine}

The file satorom is the program. It needs no library of the system.

The guide is at https://nabbisen.github.io/satorom/

Before you install it, verify the archive that you downloaded. With the
archive and the file SHA256SUMS of the same release in one folder:

  sha256sum --check --ignore-missing SHA256SUMS
  gh attestation verify satorom-{version}-linux-{machine}.tar.gz \
    --repo nabbisen/satorom \
    --signer-workflow nabbisen/satorom/.github/workflows/release.yml \
    --source-ref refs/tags/{version}

The first command says that the file is the one that the release lists. The
second says that the workflow of releases of the repository built it for the
tag {version}. It needs gh, the command-line program of GitHub, in release
2.102.0 or later, signed in to GitHub.

LICENSE and NOTICE are the license and the notice of satorom. The folder
licenses/ holds the licenses of everything else that is in the program.
```

The second command names the workflow and the tag on purpose: with the
repository alone, a statement by any workflow of the repository, for any
branch, would pass. So the command of an archive that a rehearsal built
does not pass, and that is right: such an archive is no release. Release
2.102.0 is the first in which `gh` compares both of these values exactly.

**The first words of `licenses/README.txt`,** before the list of the
packages, which stays as it is built:

```text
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
```

They go on, after an empty line:

```text
The folder musl/ is the notice of musl {musl}, the C library that the
toolchain links into the program.
```

`{rust}` is the release of Rust that built the program, and `{musl}` the
release of musl that the script read from the toolchain.

**The folder of notices.** `tools/archive/notices/` is the one folder of
the repository for a file that the project did not write: a notice that a
license asks to be passed on with the program, and nothing else. The owner
allowed this folder, for such notices, on 2027-01-01. It is no leave for
any other file that is not ours. Today it holds two files, in `musl/`:

- `COPYRIGHT`: the file `COPYRIGHT` of musl's release 1.2.5, byte for
  byte. Its SHA-256 is
  `f9bc4423732350eb0b3f7ed7e91d530298476f8fec0c6c427a1c04ade22655af`.
  It is fetched once, on a developer's machine, as data, from musl's own
  release: `https://musl.libc.org/releases/musl-1.2.5.tar.gz`, whose
  SHA-256 was
  `a9a118bbe84d8764da0ea0d28b3ab3fae8477fc7e4085d90102b8596fc7c75e4`
  when the architect fetched it on 2027-01-01, and in which the file is
  `musl-1.2.5/COPYRIGHT`. Where your fetch gives another checksum for
  either, stop and ask: do not commit the file.
- `README.txt`, which says whose file the other is, and from where:

```text
The file COPYRIGHT in this folder is the notice of musl. It is not a file
of this project, and nobody changes it here. It is kept because the
program of a release has musl inside it, and the license of musl asks
that its notice go with every copy. An archive of a release carries it as
licenses/musl/COPYRIGHT.

release: 1.2.5
fetched from: https://musl.libc.org/releases/musl-1.2.5.tar.gz
sha256 of that archive: a9a118bbe84d8764da0ea0d28b3ab3fae8477fc7e4085d90102b8596fc7c75e4
the file in it: musl-1.2.5/COPYRIGHT
sha256 of COPYRIGHT: f9bc4423732350eb0b3f7ed7e91d530298476f8fec0c6c427a1c04ade22655af
```

The script reads two lines of that record, `release:` and `sha256 of
COPYRIGHT:`. `build` ends, before anything is built, where:

- the file does not have the checksum of the record:
  `release: tools/archive/notices/musl/COPYRIGHT is not the file that the record beside it names: its SHA-256 is CHECKSUM`
- the musl of the toolchain is another release than that of the record:
  `release: the toolchain holds musl X, and the notice in tools/archive/notices/musl/ is of Y. Fetch the notice of X from musl's release, and change the record beside it`

The gate `rules` does not read the files of this folder for spelling or
for its other rules of text: they are not ours to correct. It holds
instead that the folder contains nothing but what this section names.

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

It also lists the two things that the toolchain links in, each as a package
that the program contains, without a checksum, because the lock file has
none for them:

| Name | Version | License declared | Remark |
|---|---|---|---|
| `rust-standard-library` | The release of Rust that built the program | `MIT OR Apache-2.0` | That it stands for the standard library and the packages inside it, which the folder `licenses/rust-standard-library/` of the archive lists |
| `musl` | The release of musl in the toolchain, as its library states it | `MIT` | That it is the C library which the toolchain brings for the target and links into the program |

**The script reads the release of musl from the toolchain itself:** from
the C library of the target in the folder of the toolchain
(`lib/rustlib/TARGET/lib/self-contained/libc.a`), whose member
`version.lo` holds the text of musl's release: `1.2.5` in Rust 1.101.0
for x86-64. The same member holds a remark of the compiler that built it,
which also looks like a version (`9.4.0`): the script takes the constant
of musl, not that remark. Where the library is not there, or states no
release, `build` ends and says so. Nobody keeps a table of which Rust
brings which musl: a table is looked up by hand at each change of the
toolchain, and a step that is done by hand each time is one day done
without looking.

`check ARCHIVE` is what the build server and a developer run on a finished
archive, from a checkout of the commit of the archive. It fails when:

- the program holds a path of the machine that runs the check. The script
  looks for the folder of the checkout, the home of cargo, the home of
  rustup, the folder of the build and the home of the user, each as text
  in the file. This means something on the machine that built the archive,
  and the build server checks there on every run. On another machine it
  says nothing about the paths of the machine that built, and the guide
  says so;
- the program needs a library of the system, or an interpreter to start, or
  is not for the kind of machine that the name of the archive says;
- a file is in the archive that the table above does not name, or one is
  missing;
- a file other than the program does not hold, byte for byte, what the
  checkout gives for it;
- the archive is not in the form that "the same bytes" asks for;
- the program in it does not say the version of the archive when it is
  asked for its version. This last check is left out, and said to be left
  out, where the archive is for another kind of machine than the one that
  checks.

Where the files of the archive carry the time of another commit than that
of the checkout, `check` says that in one line and looks no further: every
other finding would follow from it.

`check` starts the program of the archive to ask for its version. It is for
an archive that a developer built, or that the workflow built. The guide
says so.

`notes --out FILE` writes the part of the change log for the version of the
workspace: for a version that ends in `-dev`, the part "Unreleased"; for
any other, the part of that version, and a failure that names the version
where the change log has none. A link of that part that begins with `./`
is written with the address of the file at the commit, so that it works in
the text of a release and the person who publishes repairs nothing by hand.
A link that is neither of that form nor begins with `https://` ends the
command, with the link.

### 2. The workflow of a release

`.github/workflows/release.yml`. It starts in two ways:

- **when a tag is pushed** whose name is three numbers with dots between;
- **by hand, as a rehearsal**, on `main`.

It has four jobs, and they are kept apart on purpose.

**Job 1, "May this be released?"** It may read the repository and the runs
of its workflows, and nothing else. For a tag it fails unless all of this
holds, and says which did not:

1. the commit of the tag is on `main`;
2. the name of the tag is the version of the workspace;
3. the tag is an annotated tag whose signature GitHub reports as verified;
4. the workflow `CI` has ended with success for that commit.

For a rehearsal it checks nothing of this. It fails unless the run is on
`main` and the version of the workspace ends in `-dev`, and it says that it
is a rehearsal. So no file of a rehearsal carries the name of a release.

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

**Job 3, "Sign".** It may ask for the token that proves which workflow
runs, and write attestations, and nothing else: it cannot write to the
repository. **It checks out nothing and runs no file of the repository.**
It uses only what the image of the build server brings, the files of job 2,
and the actions of GitHub that hand files from job to job and that attest.
It:

1. takes the files of job 2 by the names of its two artifacts, and holds
   them against what has to be there: two archives, two lists and the
   notes, each a plain file whose name has the form of its kind, and
   nothing else. For a tag the version in the names is the tag, and for a
   rehearsal it ends in `-dev`;
2. writes `SHA256SUMS` over the two archives and the two lists;
3. has the build server attest **one statement whose subjects are the four
   files of `SHA256SUMS`**, so that a list of contents can be verified like
   an archive;
4. keeps `SHA256SUMS` and the statement as a file with the run, and hands
   both to job 4.

**Job 4, "Write the draft".** The job runs **for a tag only**: the
condition is on the job, not on a step. It may write to the contents of
the repository, which the draft of a release needs, and nothing else. It
checks out nothing and runs no file of the repository. It:

1. takes the files of jobs 2 and 3 by the names of their artifacts;
2. holds the four files against `SHA256SUMS`, and fails where one differs
   or is missing;
3. writes the draft of a release for the tag, marked as not ready for
   production, with the part of the change log as its text and the five
   files attached. It does not publish. A draft for the tag that is there
   already is filled, and its text is left as it is. A draft that holds
   another file than the five is left to a person, since no checksum and no
   statement speaks for that file. A published release is never changed.

A rehearsal ends with job 3 and holds, in no job, a right to write to the
repository. It keeps its files with the run for seven days.

**A job that failed for a reason of the moment can be run again.** A tag
cannot be moved or deleted, so a release must not be lost to a service
that did not answer once. Jobs 3 and 4 are written so that running one of
them again works, and the rehearsal shows it for job 3.

Every action is pinned to a commit, as in `ci.yml`. No secret is used, and
none is added to the repository.

### 3. A rehearsal, done

The unit is not finished when the workflow is written. It is finished when
a rehearsal has run on `main` to its end, and the review request shows it:
the run, the two archives that did not differ, the checks, and the
statement verified with the file, the name of the repository, the workflow
and the branch, and refused where one of these is another.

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
- `tools/archive/README.txt`: the words that the archive carries.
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
5. The statement of a rehearsal was verified for an archive and for a list
   of contents, with the file, the name of the repository, the workflow and
   `refs/heads/main`; and it was refused with the ref of a tag, with the
   name of another workflow, and for a file that differs in one byte.
6. Jobs 3 and 4 check out nothing and run no file of the repository; job 2
   may write nothing; job 3 cannot write to the repository; and a rehearsal
   does not run job 4. The review reads the workflow for exactly this.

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
- `tools/archive/README.txt`: new. The repository has no folder `deploy/`
  before unit 05.
- `tools/archive/notices/musl/`: new, the two files that "The folder of
  notices" names.
- `tools/gate.py`: the one step of the gate `rules` that runs the tests
  under `tools/tests/`; and that the folder of notices is not read for the
  rules of text and holds nothing but what this unit names. Nothing else.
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

## After the first reading (2027-01-01)

The architect read and ran the unit on `f10c164`, before the rehearsal that
signs: nothing had been signed yet, and what follows changes the workflow
that signs. **Not approved and not refused: the unit is not handed in.**
What was run is in the review. The text above is changed where a point
changes the design, so it is the design as it stands; this section says
what changed and why.

**The order.** Build the points, pass every gate, push, and see the build
server green. **Then hand the unit in, without the rehearsal.** The
architect reviews the points and reads the workflow that will sign. The
rehearsal follows when that review says that the workflow may sign, and
the owner has given the word for it. Its evidence is a short round of its
own.

**The owner gave that word on 2027-01-01,** and it has this extent: the
development team may start the workflow by hand, as a rehearsal, on `main`
of this repository, as often as this unit needs and until the unit is
approved; each run is named in the review request; and none runs before
the review has said in writing that the workflow may sign. It is no word
for a tag, a draft or a release, and none for a rehearsal after this unit.

This order was changed on the day that it was written, and so were points
5 and 13, when the architect held the two decisions that are asked of the
owner against what the project wants of a design. The first order let the
workflow sign before anybody but its builder had read it, which is the
one thing that this reading was made to prevent.

### 1. Four jobs: the one that signs cannot write, and a rehearsal runs no job that can

Question 5, and the builder's proposal. With three jobs, a rehearsal held
the right to write to the repository, and one condition on one step kept
it from a draft. Now the job that signs may ask for the token and write
attestations, and the job that writes the draft may write to the contents
of the repository and runs for a tag only. Each takes its files by the
names of the artifacts: a pattern takes whatever a run holds under a like
name, the checksums of an earlier try of the same job among them.

### 2. One statement, for the four files of `SHA256SUMS`

The statement named the two archives. The lists of contents were covered by
`SHA256SUMS` alone, which nothing signs. The action that attests takes a
file of checksums as its subjects (`subject-checksums`, read in its
`action.yml` at the pinned commit).

### 3. The command of verification names the workflow and the tag

The builder's finding, and a fault of the RFC and of this unit: with the
repository alone, the command passes for a statement of any workflow of
the repository, on any branch. The words of `README.txt` above are the
design now, and acceptance criterion 5 says what the rehearsal shows. In
the review request, also show what the statement holds, as the command
prints it with `--format json`: the fields of the certificate and the
predicate.

Read in the notes of the releases of `gh`, not tried: `--signer-workflow`
exists since 2.51.0 and `--source-ref` since 2.68.0; 2.97.0 and 2.102.0
each corrected a comparison of these values that let a like name pass.
Tried by the architect: the command is refused without a sign-in to
GitHub, and Debian 13 packages `gh` 2.46.0, which has no such command.
Both matter to the guide (unit 08) and change nothing here but the words.

### 4. The statement is kept as a file, and tried without a sign-in

The action gives the statement as a file (`bundle-path`). Job 3 keeps it
with the run beside `SHA256SUMS`. In the rehearsal, try the command of
point 3 with `--bundle` and that file, signed out: with an empty folder as
`GH_CONFIG_DIR` and no token in the environment. Say what it answers.
**A release keeps its five files.** Whether the statement becomes a sixth,
so that an operator can verify without an account, is decided on that
answer, by the architect, in the RFC.

### 5. The licenses of what the toolchain links in, and the notice of the project

Questions 1 and 2. The table, the words of `licenses/README.txt` and the
two packages of the list of contents are above.

- `NOTICE` of the project: built now.
- `licenses/rust-standard-library/`: built now, from the folder of the
  toolchain that builds. Nothing is added to the repository for it.
- The two packages in the list of contents, and the release of musl read
  from the library of the toolchain: built now.
- `licenses/musl/COPYRIGHT`: **built now.** The document of the toolchain
  does not hold the notice of musl: it names musl only inside the notices
  of two packages that took code from it. So the repository keeps the
  notice, in the folder of notices, which the owner allowed on 2027-01-01
  (decision 21). "The folder of notices" above says what the folder holds,
  from where, and when `build` ends.

### 6. The words of the archive move out of `deploy/`

Question 6. The archive would hold its `README.txt` twice, once with the
marks still in it, and leaving one file out of "the folder as it is" is an
exception that the next reader has to know. The words are the tool's, not
a file of an installation: `tools/archive/README.txt`. `deploy/` is then
what unit 05 makes it.

The folder of the build as a fifth fixed word (`/target`), which the
builder added, stays.

### 7. `check` compares the files, and says one thing where one thing is wrong

- It compared names, and the form. It now compares the bytes of every file
  but the program with what the checkout gives. Then "is as a release has
  it" is true of the licenses and of the commit that `README.txt` names.
- Run from a checkout of another commit, it printed one line for each of
  385 members, and none said what was wrong. It says it in one line.
- The guide says two things that a developer could take otherwise: the
  paths that `check` looks for are those of the machine that runs it, and
  `check` starts the program of the archive.

### 8. `build` refuses a checkout with changes that are not committed

It said so and went on, and the archive then named a commit that it was
not built from.

### 9. Nothing in the script that no command reaches

`paths_taken_out` showed once that `check` finds the paths of a build that
keeps them. That is shown, and is in the review request. The argument goes:
a way to build a release with the paths of the machine in it is not kept
where a later change could reach it.

### 10. The notes of a release need no repair by hand

`notes` stays, and is part of the unit now. It writes the links as part 1
of "What changes" says. The builder's warning for the procedure, that such
links do not work in the text of a release, then has nothing left to warn
of.

### 11. Two small points of the workflow

- Job 1 takes the number of successful runs of `CI` as passed only when it
  is a number of one or more. As written, an answer that is no number
  fails the comparison itself, and the shell goes on as if the check had
  passed.
- In job 3 the names of the four files have the form of their kind in a
  rehearsal too: the text between `satorom-` and `-linux-` is made of
  letters, digits, dots, `+` and `-`. The names come from the job that ran
  the code of the build, and the statement carries them into a public log.

### 12. A job that failed for a reason of the moment can be run again

A tag stays for good, so a release whose signing failed once has to be
finished by running the job again, and not by a further version. Write
jobs 3 and 4 so that a second run of one of them works: what the first run
kept with the run must not stand in the way of the second. In the
rehearsal, run job 3 a second time for the same run and show what it did.
Each run of it signs one more statement, which is as true as the first.

### 13. A rehearsal runs only while the version ends in `-dev`

At the commit of a release the version of the workspace is that of the
release. A rehearsal there would build files with the names of the
release and sign them from a branch: two statements for one name, and,
on another image of the build server, two files for one name. Job 1
refuses such a rehearsal. It reads the version as it does for a tag.

### What stays as the builder added it

The failures of `check` for a program of another kind of machine and for a
wrong mode; the link among the license files that ends the build; the look
at the five files before signing; the tests beyond the six; the license
texts taken from every folder of a package; and that a notice alone, or a
text in an inner folder, does not count as the license text of a package.

### Required tests of this round

7. `check` fails for an archive in which a file other than the program
   differs in a byte from what the checkout gives, and names the file.
8. `check`, for an archive whose files carry the time of another commit,
   says that in one line and nothing else.
9. `build` ends for a checkout with a change that is not committed, and
   for one with a file that git does not know; it does not for a file that
   git ignores. The test makes a small repository of its own and builds
   nothing.
10. `notes`: a link that begins with `./` is written with the address of
    the file at the commit; a link that begins with `https://` stays; any
    other ends the command, with the link.
11. The archive holds `NOTICE`; it holds the document and the license
    texts of a toolchain folder that the test makes; a toolchain folder
    without the document fails by name.
12. The list of contents holds the two packages of the toolchain, each
    once, and the program contains each.
13. The release of musl is read from a library that the test makes, which
    holds the remark of a compiler beside it; a library whose member
    states no release fails by name, and so does a folder without the
    library.
14. The first words of `licenses/README.txt` are those of this file, with
    the release of Rust filled in.
15. `check` fails for an archive whose names are not in order, for one
    that is written in another form of tar than the script writes, and for
    one with bytes after its end. The architect took out the comparison of
    an archive with its own rewriting, and then the look at the order of
    the names: all 23 tests passed each time. Required test 2 named five
    failures and not these, so the gap is the unit's; the rule is the
    unit's too, and a rule has a test that fails without it.
16. The archive holds `licenses/musl/COPYRIGHT`, byte for byte the file
    of the repository, and the sentence about it with the release filled
    in. `build` ends with the words of this file where the notice does not
    have the checksum of its record, and where the library of the
    toolchain states another release than the record. The file of the
    repository has the checksum that this file names.
17. The gate `rules` fails for a further file in the folder of notices.

In the workflow, shown in the review request: job 3 run a second time for
the same run (point 12), and what it did.

### Evidence that the review request owes for this round

As the list of the unit, and:

- for each point, the commit;
- the rehearsal that signs: the run, each job, and that no job of it held
  a right to write to the repository, as the run shows its permissions;
- acceptance criterion 5, each command as it was run, with its output;
- point 4: the command with the file of the statement, signed out;
- what the statement holds, printed;
- the release of musl as the script read it on each of the two kinds of
  machine, so that it is shown for 64-bit ARM as well;
- job 1 of a rehearsal, tried by hand against a commit whose version is
  that of a release (the commit of release 0.1.0 is one): refused;
- the list of contents of each kind read by a tool that the project did
  not write. The architect did this for the two lists of run 53126014484,
  with the tools of the SPDX project for Python, 0.8.5, in a container
  that was thrown away: nothing was found wrong, and a copy that was
  broken on purpose was refused. Do it again for the lists with the two
  new packages, or say that it was not done.

### For the procedure of a release

The steps that the builder gave are taken, and go into the quality plan
when the unit is approved. Point 2 of "Points to decide" is right and is
in the RFC now (section 9): the first job guards against a mistake, not
against somebody who may write to the repository.

### Answers to the questions

Questions 1 to 6 are answered in `questions.md`, under "Unit 06".

## After the first review (2027-01-02)

Round 1 was reviewed on `3127606`. The thirteen points are built, every
gate passes, and the workflow was read and tried for what acceptance
criterion 6 asks. **Not approved yet: the rehearsal is owed.** Three
points are added, and the text above is changed where they change the
design. **The workflow may sign,** as "The rehearsal" below says.

### 14. Job 3 holds the `-dev` of a rehearsal itself

Point 13 was held in job 1 alone, which reads the version from the
repository. Job 3 takes the names of the files from job 2, the job that
runs the code of the build, and in a rehearsal it took any version of the
right form: run by hand, its step wrote checksums for files named
`satorom-0.2.0-linux-…`. That no file of a rehearsal carries the name of a
release is then true where the version is read and not where the names are
signed. It is held a second time, in the job that signs. In the step
"Write the checksums", after the comparison with the tag:

```bash
          # What no tag started is a rehearsal, and it signs no name of a release.
          if [ "$GITHUB_EVENT_NAME" != push ] && [[ "$version" != *-dev ]]; then
            no "A rehearsal signs no file with the name of a release, and these are of the version $version"
          fi
```

These four lines, and no other change of the file. `release.yml` then has
the SHA-256

`d9d412b2bfedf4db615735edbbbced37cd3e0e7854debcd7d2d6f003be8c315f`

and that file is the one that the architect read and tried.

### 15. The rules of jobs 3 and 4 that need no service have tests

Three steps guard what is signed and what is written into a draft: they
hold names, folders and checksums, and decide what happens to a draft that
is there. The builder and the architect each tried them by hand. Nothing
fails when one of them is changed later, which is how point 14 was missed.
The tests of `tools/tests/` gain these. Each takes the text of the step
from the workflow file, by the name of the step, and runs it with the shell
of the workflow (`bash --noprofile --norc -eo pipefail`) in a folder that
the test makes:

18. Job 3, "Write the checksums". It passes for the files of a rehearsal
    and for those of a tag, and writes the four lines in the order of the
    names. It fails for: files named as a release in a rehearsal; files of
    another version than the tag; the two kinds with a version each; a file
    too many; a folder; a link; a name with a line break; a file missing; a
    version that does not have the form.
19. Job 4, "Hold the files against the checksums". It passes for what job 3
    wrote. It fails for: a file changed in a byte; a file missing; a list
    that names a fifth file; a list that names one file twice.
20. Job 4, "Write the draft of the release", with a stand-in for `gh` that
    writes down what it was asked. No release: one draft is created, with
    `--draft`, `--prerelease` and `--verify-tag`. A draft with none, some
    or all of the five: the files are written again, and nothing is
    created. A draft with another file; a published release; two releases
    for the tag; an answer that is neither `true` nor `false`; a service
    that does not answer: the step fails, and nothing is created or
    written.
21. A step that a test names and the workflow does not have fails the
    test by the name of the step.

They use what Python brings, and the programs that the steps themselves
use. Nothing is installed for them, and no step is copied into a test: a
test that runs a copy passes whatever the workflow says. The two steps of
job 1 ask the service, and stay tried by hand.

Break each rule once, as for the other tests. This changes no line of the
workflow.

### 16. Two sentences in the guide

- `check` holds `licenses/rust-standard-library/` against the toolchain of
  the machine that checks. The toolchains of Rust 1.101.0 for the two kinds
  of machine bring the same thirteen files, byte for byte: the architect
  compared them. A later release of Rust may not, and then an archive is
  checked on a machine of its own kind, as the build server does.
- Where a newer toolchain brings a newer musl, the checksum that the test
  holds changes with the record, and the review fetches musl's release
  again and compares. The guide names the first and not the second.

### What stays as the builder added it, in round 1

Job 4 leaves a draft that holds another file to a person: it is in the
text above now. `check` takes the release of musl from the record beside
the notice, so that it needs no target installed: `build` ends where the
toolchain holds another. Each job of the matrix may write its files again.

### What the architect tried, and the request no longer owes

- **The release of musl, read by the script from the libraries of Rust
  1.101.0:** `1.2.5` for x86-64 and for 64-bit ARM, from the two packages
  of the standard library for musl, fetched from the site of Rust as data.
- **The lists of contents with the two new packages,** put together on
  `3127606` for both kinds without a build, and read by the tools of the
  SPDX project for Python, 0.8.5: nothing wrong, and a copy with a broken
  license expression was refused.
- **Job 1 of a rehearsal,** its step run against the repository: `main`
  passes; the commit of release 0.1.0, another branch and a tag are
  refused.

### The rehearsal

**The workflow may sign** at a commit of `main` where all of this holds,
and the builder checks each before starting a run:

1. `sha256sum .github/workflows/release.yml` gives the checksum of point
   14. **A file with another checksum may not sign:** where a fault asks
   for another change of the workflow, stop, and hand in the change to be
   read first. A change of the script, of the tests or of the pages needs
   no new reading before a run.
2. Every gate passes on the commit, and the build server is green for it.
3. The run is started by hand on `main`. When it has started, hold the
   commit that the run names against the one that you checked. Where
   `main` had moved in between, check 1 and 2 for the commit of the run,
   and say so in the request.

Then, in this order:

1. Build point 14, with points 15 and 16 now or after the run. All three
   are owed for approval.
2. One run of the rehearsal. Where a job fails before anything is signed,
   correct what failed and run again. Where the step that attests fails, or
   a step after it, run that job again and count it as the second run of
   step 3.
3. Run job 3 a second time for the same run (point 12).
4. Hand in the evidence, as "Evidence that the review request owes for this
   round" lists it, without what the architect tried. Name every run and
   every attempt of job 3, with what it signed.

Two statements are expected in the public log, one for each time that job 3
signs. More than that needs a reason, and the request says it.

The owner gave the word for these runs on 2027-01-01. It ends when the unit
is approved.
