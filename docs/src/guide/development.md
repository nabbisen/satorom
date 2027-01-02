# Development

This page is for people who change the code. Read
[Architecture](../design/architecture.md) for how the parts fit, and
`CONTRIBUTING.md` in the repository for how a change is proposed.

## What you need

- `rustup`. The file `rust-toolchain.toml` names the release of Rust, and
  `rustup` installs it with `rustfmt` and `clippy` on first use.
- Python 3, for the scripts under `tools/`. They are run with 3.14 here, and
  with the Python of the build server's image there.
- `cargo-deny` and `mdbook`, for the gates `deny` and `docs`:
  `cargo install --locked cargo-deny mdbook`.
- `podman` or `docker`, usable without administrative rights, for the gate
  `db`. No database has to be installed: the gate starts its own.
- Chromium and the ChromeDriver of the same version, for the gate `e2e`, and
  a font for Japanese. The `chromium` package of Arch Linux holds both
  programs; on Debian they are `chromium` and `chromium-driver`.

No Node.js is needed.

## The gates

A change passes the gates before it is pushed. The build server runs the same
script.

```sh
python3 tools/gate.py            # every gate
python3 tools/gate.py fmt rules  # only the gates that are named
```

| Gate | Passes when |
|---|---|
| `fmt` | `cargo fmt --all --check` finds nothing to change |
| `clippy` | `cargo clippy` finds nothing in any target, with warnings as errors |
| `test` | Every test of the workspace that needs no database passes |
| `db` | The tests that need a database pass (below) |
| `e2e` | The pages pass their checks in a real browser (below) |
| `deny` | No dependency has a known vulnerability, an unlisted license or an unknown origin |
| `docs` | This book builds, and so does the API documentation, with warnings as errors; every link between files of the repository leads somewhere |
| `rules` | The rules of the repository hold that a machine can check (below) |

The gate `rules` checks that no file names a private working folder or a home
directory, that every file is UTF-8 text, that a module is `name.rs` beside
`name/` and never `mod.rs`, that tests live in `tests.rs` files or, for a
test of a built program, in the folder `tests` of its crate, that English
is in American spelling, that every RFC states the status of the folder
it is in and is listed in the index, and that no code and no configuration
holds a switch that starts a browser without its sandbox or with less of
it: the browser of the tests runs a downloaded script, and a document may
name such a switch only to say so. The same gate runs the tests of the
tools, in `tools/tests/`. They build nothing: they work on small archives
and texts that they make, and ask `cargo` about a small workspace of their
own. The gate also holds that the folder of notices, below, has nothing in
it but what it is for; its other rules do not read that folder.

### The gate `db`

The gate builds the tests, starts PostgreSQL with PostGIS in a container,
creates the three roles with a password made for the run, runs the tests
that need a database, and removes the container, also when a test fails.
The image is pinned by its digest in `tools/gate.py`. It is downloaded
once. The database listens on this machine only, on a free port.

A test that needs a database is marked
`#[ignore = "needs a database: run the gate db"]`, so that `cargo test`
alone passes without one. Each test makes a database of its own from a
template. A test that changes a role, which all databases share, takes the
server for itself.

On a developer's machine the guard can stop the tests, and the program that
they started, while the database runs on and every clock goes on. A limit
can then pass with nothing wrong. So a test that needs a database, or that
starts the built program, runs inside `again_if_stopped`
(`crates/satorom-test-support`): the test process sees that it
was stopped, because a short sleep took far longer than asked, and a test
that failed during such a stop is run again from its beginning. It says so,
also when it then passes: look for `RUN AGAIN`. A test that fails in a run
without a stop fails, and so does one that has failed thirty times, stops
or not.

On a machine that does stop the tests, a fault that shows only now and then
can be hidden by a second run. So the gate counts the second runs and
names their number in its last lines, beside `pass`, as
`tests run again after a stop: 2`: read above what each `RUN AGAIN` says
it failed with. The build server never stops a test, and a
second run there fails the gate. Its result is the one that counts.

When you write such a test, or one in a browser, put its body inside
`again_if_stopped`, so that it can run a second time: make what it needs
inside. What it changes on the database server itself, such as a role, it
changes with `change_for_a_while`, which takes the change back also when the
test fails. A change that cannot be taken back fails the test that made it.

### The gate `e2e`

The gate shows the pages of the demonstration, in every language, to
Chromium without a screen, which `chromedriver` drives. The tests are in
`crates/satorom-e2e`. Each test serves the site itself, on a free port of
this machine, and the browser resolves no name, so it can reach nothing
else by name.

Four checks run on every kind of page, in the light theme and in the dark
one, each in windows of 320 and of 1280 pixels in width, but reflow, which
is about the narrow one:

| Check | Passes when |
|---|---|
| A second opinion | [axe-core](https://github.com/dequelabs/axe-core), limited to the rules of WCAG, finds no violation. What it cannot decide is printed |
| Reflow | The narrow page does not scroll sideways |
| Keyboard | The skip link takes the focus first and leads past the header; the tab key then reaches every link and control once, in the order of the document, and leaves the last one; each shows an outline with a contrast of 3 to 1 that can be seen |
| Targets | Every link and control is at least 24 by 24 pixels, except a link inside running text |

Each check also runs on a small page that is broken in its way, and has to
report it. The list of pages is in `tests/rendered/pages.rs`; a link that
stays on the site and leads to a kind of page that the list does not hold
fails the gate.

axe-core is not part of the repository. The gate downloads one version of it
from the registry of npm, once, checks its SHA-256 against the value in
`tools/gate.py`, and keeps it under `target/`.

The gate prints which browser ran and which fonts it drew with. Sizes depend
on the fonts, so a developer's machine and the build server can disagree;
that is a finding about the page, not something to adjust in the check. A
finding of any check on a page of the site is fixed in the site, or decided
by the architect: a check is not loosened for it.

No check here says that the site works with a screen reader. Only people
can say that.

#### When the browser cannot start

Before any test, the gate starts the browser once by itself. When no page
comes out within 60 seconds, the gate fails and shows the last lines of what
the browser said.

The usual cause is the sandbox of the browser. On Ubuntu 23.10 and later a
Chromium that does not come from a package needs an AppArmor profile: the one
that the step "Let Chromium use its sandbox" of `.github/workflows/ci.yml`
writes, with the path of your program in it. A switch that takes the sandbox
away is never the answer: the browser of the tests runs a downloaded script.

### Heavy runs on your own machine

Outside the build server, the gates that build run through `tools/heavy.py`.
It gives the command the lowest priority and at most half of the cores, waits
until no other heavy work is running, pauses the command while the CPU is
hotter than 85 °C until it is below 70 °C, and reports the duration and the
highest temperature. When the machine is busy for a long time,
`python3 tools/gate.py --beside test` runs beside the other work, with an
eighth of the cores and at least one.

Run one heavy command at a time, and only the gates that your change touches
while you work. Run all of them before you push.

**Do not run a container tool through the guard**, nor anything else that
holds a lock which other work on the machine needs. The guard pauses what
it runs, and a paused `podman` keeps its lock: on 2026-12-28 this held up
the containers of every session on a machine for some minutes. Put only
the build or the tests under the guard, and end a guard that is paused with
an ordinary signal, which it passes on after waking its command.

## Building an archive of a release

A release has, for each kind of machine, one archive of the program and a
list of what the program is built from. `tools/release.py` makes both, and
checks an archive:

```sh
python3 tools/release.py build --target x86_64 --out DIRECTORY
python3 tools/release.py check DIRECTORY/satorom-VERSION-linux-x86_64.tar.gz
```

The target is `x86_64` or `aarch64`. The program is built for Linux with musl
in it, so that it needs no library of the system, and the Rust toolchain
needs that target. The script does not add it; where it is missing, the
script says how:

```sh
rustup target add x86_64-unknown-linux-musl
```

- The build is a heavy run, and goes through the guard.
- An archive is built from a commit: `build` ends where the checkout has a
  change that is not committed, or a file that git does not know and does not
  ignore.
- The folder of the checkout, the homes of cargo and of rustup, and the
  folder of the build are each written into the program as a fixed word, so
  that it names nothing of the machine that built it.
- The same commit gives the same bytes on one image of the build server.
  Another machine may compress otherwise.
- A package that the program is built from and that brings no license text
  ends the build, unless it offers Apache-2.0.
- The archive also carries what the toolchain links in: the documents about
  the licenses of the standard library of Rust, from the folder of the
  toolchain, and the notice of musl (below).

`check` compares an archive with the checkout that it runs in, so run it
from the commit of the archive. It compares every file but the program byte
for byte. Two things it does that you could take otherwise:

- The paths that it looks for in the program are those of the machine that
  **runs the check**. On the machine that built, and on the build server,
  that means something. On another machine it says nothing about the paths
  of the machine that built.
- It **starts the program** of the archive, to ask for its version, where the
  machine is of the kind that the archive is for. Run it on an archive that
  you built or that the workflow built.

`check` also holds `licenses/rust-standard-library/` against the toolchain of
the machine that checks. The toolchains of Rust 1.101.0 for the two kinds of
machine bring the same files, byte for byte. A later release of Rust may not,
and then check an archive on a machine of its own kind, as the build server
does.

`python3 tools/release.py notes --out FILE` writes the part of the change
log for the version of the workspace: "Unreleased" while the version ends in
`-dev`. A link to a file of the repository is written with the address of
the file at the commit, so that it works in the text of a release. Write
links of the change log as `./path` or as `https://`; any other ends the
command.

### The notice of musl

The program of a release has musl inside it, the C library of the target,
and the toolchain brings no notice of it. So the repository keeps that one
file, `tools/archive/notices/musl/COPYRIGHT`, byte for byte as musl released
it, with a record beside it of where it is from. That folder is for notices
that a license asks to be passed on, and for nothing else: the gate `rules`
fails for a further file in it.

`build` reads the release of musl from the C library of the toolchain, and
ends where it is not the release of the kept notice. A newer toolchain can
bring a newer musl. Then fetch musl's release of that number from
`https://musl.libc.org/releases/`, as data into an empty folder, replace
`COPYRIGHT` with the one of its top folder, and change the record beside it.
The tests hold the checksum of the notice too (`NOTICE_SHA256` in
`tools/tests/test_release.py`): change it with the record. The review then
fetches musl's release again and compares.
A file that is not ours is the owner's to allow: ask before anything else is
put there.

## The workflow of a release, and its rehearsal

`.github/workflows/release.yml` builds a release on the build server. It
starts when a tag is pushed whose name is three numbers with dots between,
or by hand on `main`, as a rehearsal:

```sh
gh workflow run release.yml --ref main
```

| Job | What it does | What it may do |
|---|---|---|
| May this be released? | For a tag: the commit is on `main`, the tag is the version of the workspace, it is an annotated tag whose signature GitHub reports as verified, and the workflow `CI` has ended with success for the commit. For a rehearsal: it runs on `main`, and the version ends in `-dev` | Read the repository and its runs |
| Build | On a machine of each kind: builds twice, from two folders, and fails when a byte differs; checks the archive; starts the program from it and asks it for a page | Read the repository |
| Sign | Writes `SHA256SUMS` and has the build server attest one statement of where the four files were built. It keeps both with the run. It checks nothing out | Sign; it cannot write to the repository |
| Write the draft | For a tag only: holds the files against `SHA256SUMS` and writes a draft of a release, marked as not ready for production. It checks nothing out | Write to the repository |

A rehearsal ends after signing. It keeps its files with the run for seven
days. **It signs:** its statement goes into a public log and stays there. It
says that the workflow built a file with that checksum from that commit,
which the repository shows already. It runs only between two releases, so
that no file of a rehearsal has the name of a release.

Where a job of a release fails for a reason of the moment, run that job
again: signing again makes one more statement, and a draft that was begun is
filled. A draft that holds another file than the five is left to a person,
and a published release is never changed.

Nothing in the workflow publishes a release. A person looks at the draft and
publishes it. Who starts a release, and when, is in the
[Quality plan](../project/quality-plan.md).

A file of a release is verified with the repository, the workflow of
releases and the tag. It needs `gh` in release 2.102.0 or later, signed in:

```sh
gh attestation verify satorom-VERSION-linux-x86_64.tar.gz \
  --repo nabbisen/satorom \
  --signer-workflow nabbisen/satorom/.github/workflows/release.yml \
  --source-ref refs/tags/VERSION
```

A file of a rehearsal does not pass this, since no tag started its run:
`--source-ref refs/heads/main` is what it passes with.

## Conventions

The gate `clippy` turns every warning of the workspace's lints into an
error. A plain `cargo clippy` shows the same findings as warnings, and
`unsafe` code does not compile anywhere. The main lints:

- No `unsafe`.
- No `unwrap`, `expect` or `panic!` outside tests: a failure is a value.
- No `#[allow]`. Where a lint is wrong for a line, `#[expect]` with the
  reason; expect to be asked about it in review.
- Every public item and every module has documentation.

Layout:

- Rust 2024. A module is `foo.rs`, with its children in `foo/`.
- The tests of `foo.rs` are in `foo/tests.rs`, declared as
  `#[cfg(test)] mod tests;`. There are no test modules inside a source file.
- A test that needs the built program is in the folder `tests` of its
  crate: `crates/satorom/tests/process.rs` starts the program alone, in an
  empty directory with an empty environment, and
  `crates/satorom/tests/db.rs` does so with a database.
- The tests in a browser are in `crates/satorom-e2e/tests/rendered/`, a
  crate that holds tests only.
- Names of tests are sentences: `a_source_has_one_voice_and_it_is_its_latest`.

Everything in the repository is written in English: code, comments,
documentation, messages of commits. The spelling is American, in prose and
in names alike: `color`, `license`, `organization`, `center`, `meter`. The
gate `rules` refuses the British forms that it knows. The interface is in
Japanese, Easy Japanese and English.

## Tests

A test states a rule of the design, in words that a reader of the design
would recognize. When a test fails, either the code is wrong or the design
has to change first; a test is not adjusted to make it pass.

| Level | What | Where |
|---|---|---|
| 1 | Rules and state: derivation of conditions, parsing, negotiation of languages | Beside each module |
| 2 | Pages without a browser: every page in every language through the audit; the stylesheet; the catalogs | `crates/satorom-web` |
| Database | The records, the public places, the rights of the roles, and the commands that need them | `crates/satorom-store`, `crates/satorom/tests/db.rs` |
| 3 | Rendered pages in one real browser. No person and no screen reader yet | `crates/satorom-e2e`, in the gate `e2e` |

Every change says which level supports which of its claims. See
[Accessibility](../design/accessibility.md) for the audit.

Wherever a rule depends on the day, the test fixes the day. No test uses a
network beyond this machine, or a file outside the repository.

## Words of the interface

Messages are [Fluent](https://projectfluent.org/) files, one per language,
under `crates/satorom-web/locales/`.

1. Add the message to **all three** files in the same change. A test fails
   when the files do not have the same messages with the same variables.
2. In `ja-simple`, separate words by spaces and give every kanji its
   reading: `場所《ばしょ》`. Where a base is not only kanji, mark its start
   with `｜`: `｜お知らせ《おしらせ》`. A test fails on a kanji without a
   reading.
3. Fill only numbers into a message. Text from a dataset is never passed
   through a message: it is placed beside it, marked with its language.
4. Name a message after what it is for: `place-latitude-label`, not
   `label-3`. A name of an attribute of the vocabulary is
   `attribute-` followed by its key with `.` replaced by `-`.

A message that a language lacks is taken from Japanese, and the test of
the catalogs fails, because the three files no longer have the same
messages. A message that no file has is shown as `⟦its-name⟧`, and the
audit fails the page.

## Adding to the vocabulary

The vocabulary is `crates/satorom-domain/vocabulary/satorom.toml`. Adding a
kind of place or an attribute is a change of design: it needs a reason, the
names in three languages, and review by people who would use the
information. See [Vocabulary](../reference/vocabulary.md).

## Adding a dataset layout

An adapter is a function from the bytes of a file and a manifest to a batch.
It lives in `crates/satorom-import`, finds columns by their headers, and
reads strictly: what it cannot read as the layout defines it is set aside
with a reason. Add the layout to `Layout`, test it with a small invented
file, and describe it on
[Data sources and licenses](../reference/data-sources.md). Do not commit a
real dataset to the repository.

## Documentation

This book is built with `mdbook build docs`. A design decision gets a
[record](../adr/README.md); a larger piece of work gets an RFC under `rfcs/`,
whose `README.md` explains the process.
