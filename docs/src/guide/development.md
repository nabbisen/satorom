# Development

This page is for people who change the code. Read
[Architecture](../design/architecture.md) for how the parts fit, and
`CONTRIBUTING.md` in the repository for how a change is proposed.

## What you need

- `rustup`. The file `rust-toolchain.toml` names the release of Rust, and
  `rustup` installs it with `rustfmt` and `clippy` on first use.
- Python 3, for the two scripts under `tools/`. They are run with 3.14.
- `cargo-deny` and `mdbook`, for the gates `deny` and `docs`:
  `cargo install --locked cargo-deny mdbook`.
- `podman` or `docker`, usable without administrative rights, for the gate
  `db`. No database has to be installed: the gate starts its own.

No Node.js and no browser are needed for the gates of today.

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
name such a switch only to say so.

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
(`crates/satorom-store/src/testing/stops.rs`): the test process sees that it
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

When you write such a test, put its body inside `again_if_stopped`, so that
it can run a second time: make what it needs inside. What it changes on the
server itself, such as a role, it changes with `change_for_a_while`, which
takes the change back also when the test fails.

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
| 3 | Rendered pages | Not yet (RFC 001, unit 08) |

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
