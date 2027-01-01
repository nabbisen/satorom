# Changelog

What changed, for people who run or build on satorom. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Tags have no
letter before the number.

## Unreleased

Nothing to set, and releases that can be trusted: units 003/01 and 003/06 of
[RFC 003](./rfcs/accepted/003-operate.md).

### Changed

**What can stop a site that ran before**

- `serve` and `demo` no longer listen at an address that other machines can
  reach, `0.0.0.0` and `::` among them, unless they are told that they may:
  add `--reachable-from-other-machines`, or set
  `SATOROM_REACHABLE_FROM_OTHER_MACHINES=yes`.
- They no longer run as the user `root`. Run them as a user that has no
  rights of its own.
- They no longer start where the process may open fewer than 64 files.

**The rest**

- Where the process may open fewer than 304 files, `serve` and `demo` hold
  that number less 48 connections instead of 256, and say so.
- A variable that is not understood, `SATOROM_LOG` or `SATOROM_LISTEN`, is
  refused with its own name and other words than before, and ends the program
  with code 1 instead of 2.
- The line of the log of a site that cannot read its catalog says the cause
  in words, in the field `cause`, and no longer has the field `error`.
  `/readyz` says the cause as the pages do.
- A command without `SATOROM_DATABASE_URL` no longer ends with "is not set":
  it goes to the local socket in `/var/run/postgresql`, to the database
  `satorom`.
- An address that names no user signs in as the role of the command. Before,
  it signed in by the name of the system user.
- The words of `db migrate` on a database that is not set up no longer ask for
  a password for each role.

### Added

- A command that cannot sign in says what to do, with the line to type where
  another system user has to run it. The line keeps
  `SATOROM_DATABASE_URL` through `sudo` where that is set.
- `--reachable-from-other-machines` and
  `SATOROM_REACHABLE_FROM_OTHER_MACHINES`.
- A page of the book that lists every setting, and the help of each command
  that names its variables.
- `tools/release.py` builds the archive of a release for x86-64 and for
  64-bit ARM: the program as one file that needs no library of the system,
  the licenses of everything that is in it, the standard library of Rust and
  musl among them, and a list of its contents (SPDX 2.3). It checks a
  finished archive.
- A workflow of the build server builds those archives for a tag, has the
  build server sign where the archives and their lists were built, and
  writes a draft of the release with their checksums. A person publishes.

## 0.1.0 - 2026-12-31

The foundation, units 01 to 09 of [RFC 001](./rfcs/done/001-foundation.md).
The first release. It is a release of the source, for trying: it is not
ready to run a public site, and no built program comes with it.

What it promises: a database that this version made is brought to every
later version by `satorom db migrate`. Commands, settings, the addresses of
pages and the formats that an operator writes may still change, and this
file names each such change.

### Added

**The repository is a Cargo workspace** (unit 01)

- Four crates: `satorom-domain`, `satorom-import`, `satorom-web` and the
  program `satorom`. Rust 2024, toolchain 1.101.0, `unsafe` forbidden, lints
  as errors.
- `tools/gate.py`: the gates `fmt`, `clippy`, `test`, `deny`, `docs` and
  `rules`, the same on a developer's machine and on the build server.
  `tools/heavy.py`: a guard that keeps a developer's machine usable during a
  heavy run.
- A workflow that runs the gates on every push to `main` and on every pull
  request, and one that publishes the book.

**The domain** (unit 02)

- Places, observations and conditions. A condition is derived from the
  observations of one attribute of one place by five rules, and is agreed or
  disputed, current or stale. Nothing is scored, and no observation is
  overwritten.
- A vocabulary as a data file: one kind of place (`toilet`) with five
  attributes.
- Sources with license and credit; areas by the national code of local
  governments; identifiers without timestamps.
- Publication as an explicit step, and a catalog in memory that the public
  side reads through. A source speaks through the newest edition of its
  dataset: a place that it no longer lists and a statement that it no
  longer makes are no longer published, and older editions are history.
- An edition is a data file as its manifest describes it, and what was
  read in last about a file holds: a manifest that was wrong, its date
  included, is corrected by reading the file in again under the right one,
  and a publisher's return to an earlier file can be shown
  ([ADR 0013](./docs/src/adr/0013-a-batch-is-a-file-with-its-manifest.md)).

**Import** (unit 03)

- Manifests that state the source, license, credit and date of a data file.
- An adapter for the list of public toilets of the standard open dataset for
  local governments and its predecessor, in UTF-8 or Shift_JIS. It reads
  strictly: an empty cell is never "no", and a record that cannot be read is
  set aside with its reason.
- Two invented datasets for the demonstration.

**The website** (unit 04)

- Pages for the start, the list of places with filters, a place, the
  sources, about, and accessibility, in Japanese, Easy Japanese and English.
- Plain HTML from the server: no script, no cookie, no request to a third
  party. Security headers on every answer that the site makes, and a log that holds nothing
  about visitors.
- Easy Japanese with a reading on every kanji of the site's own text. Names
  and addresses from a dataset are shown as their source wrote them.
- The page of a place names each of its sources with the credit that the
  source asks for and with its license.
- An audit of twenty checks of accessibility that runs in the tests over
  every page in every language, and tests of the contrast of the stylesheet.

**The program** (unit 05)

- `satorom demo`: a demonstration with invented data.
- `satorom import check MANIFEST DATA`: what an import would bring in,
  without storing anything.
- A test that starts the built program alone, in an empty directory with an
  empty environment: it serves the demonstration from what is compiled into
  it, writes nothing, and stops when it is told to.

**Documentation** (unit 06)

- The book: charter, requirements, implementation plan and schedule, quality
  plan, architecture, domain and data model, data lifecycle, roles and
  permissions, networking, threat model, privacy, accessibility, testing
  strategy, operations, twelve decision records, and reference pages.
- The RFC process, RFC 001 and its handoff.

**The store** (unit 07)

- A crate `satorom-store`: PostgreSQL with PostGIS. Records are only ever
  added. The public places are kept apart from them, made by the rules of
  the domain, and can be made again from the records.
- `satorom db status` and `satorom db migrate`: the changes of the tables,
  applied by their own role and checked against what was applied before.
- `satorom import apply MANIFEST DATA [--allow-withdrawals]`: stores a
  dataset. An import that would take something away from the public pages is
  refused, and says what, until it is allowed.
- `satorom publication rebuild`.
- `satorom serve`: the website on the database, with a role that can read
  the public places and nothing else. It does not start when that role could
  do more, and it then gives the statements that take away what is too much.
- The setting `SATOROM_DATABASE_URL`, for a database on the same machine.
- The gate `db`, which runs the tests against a PostgreSQL that it starts in
  a container.
- A place keeps the identifier that its publisher gave the record.

**Checks of rendered pages** (unit 08)

- The gate `e2e`: every kind of page, in every language, in the light and
  the dark theme, in a real browser. It checks that a narrow page does not
  scroll sideways, that the keyboard reaches every link and control in order
  and shows where it is, that targets are 24 by 24 pixels, and asks a second,
  independent set of rules (axe-core). Every check has a page that it has to
  report.
- A crate `satorom-e2e`, which holds these tests only and is no part of the
  program. The browser of the tests keeps its sandbox, and a test sees that
  it does.
- A crate `satorom-test-support`, for what the tests of several crates
  share. It is no part of the program either.

**Before the first release** (unit 09)

- `satorom demo` and `satorom serve` warn when they start at an address that
  other machines can reach: the program speaks plain HTTP and does not limit
  requests, and a site that others use needs a proxy with TLS in front of it.
  It serves as before.
- A test holds the changes of the tables against the list of those that have
  been released, and fails when a released one is missing, renamed or changed.
  This release enters the first, `0001_schema`.
- Every wait on a connection has a limit: 15 seconds for the head of a
  request, 30 seconds from its beginning until the client has taken the
  answer. At most 256 connections are held at a time, and further ones wait.
  Told to stop, the program ends after 20 seconds at the latest and says how
  many connections it closed unfinished.
- `--log` or `SATOROM_LOG` takes `error`, `warn`, `info` or `debug`, and
  refuses anything else at start, so that a mistyped word cannot silence the
  log.
- A data file of more than 64 MiB and a manifest of more than 1 MiB are
  refused, also when they come through a pipe.
- A file is read more strictly. A record with a line break inside a cell, or
  with more or fewer cells than the header row, is set aside; a header row
  with a line break, or not separated by commas, refuses the file. A name of
  an area is taken only from where its code is.
- A line of text needs at least one letter or digit; where a cell may be
  empty, a sign alone, such as a dash, is read as an empty cell. A manifest is
  refused when its area is a whole prefecture; a date without quotation marks and a
  file of another format are refused with a reason that says so.
- What a command prints that cannot be written is a failure with its reason
  and code 1, no longer a panic. After a change of the database the message
  says that it was changed.
- The program does not wait for its log. A line of the log that cannot be
  written, or that finds 1024 lines still waiting, is lost and counted; the
  site goes on, and the log says how many lines are missing, at the place
  where they are missing.
  At its end the program waits 2 seconds at most for the log.
- A record that is set aside for a reading, an English name or an address
  names the column or columns that hold it.
- `--listen` says which form it needs. The log has color codes in a terminal
  only, and names a method that HTTP names, or `other`.
- The site does not choose a language that the browser refuses with the
  weight 0.
- The interface says "confirmed" only where somebody looked: a date from a
  published dataset is the date of the data. Easy Japanese says what the
  other languages say about tracking, sources and credit.
- The audit of pages requires the link to the sources on every page, and
  refuses what would make a browser connect to another host.
- The gates and the guard end in order when a terminal closes. The gates
  `rules` and `docs` refuse forms that they passed, and `rules` names the
  line.

### Known limits

- A database on another machine is refused: there is no TLS to it yet.
- Nothing backs the database up or watches the site.
- Rendered pages are tested in one browser only, Chromium. No person who uses
  assistive technology has tested the site, and nothing was tried with a
  screen reader. No conformance to an accessibility standard is claimed.
- One dataset layout is read, without opening hours.
