# Changelog

What changed, for people who run or build on satorom. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Tags have no
letter before the number.

## Unreleased

The foundation, units 01 to 06 of [RFC 001](./rfcs/accepted/001-foundation.md).
Nothing has been released yet.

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
- An edition is a data file as its manifest describes it. The same file
  under the same manifest is read in once; under a manifest of a later
  date, or a corrected one, it is a new edition that can speak for its
  source, so that a publisher's return to an earlier file can be shown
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
  party. Security headers on every response, and a log that holds nothing
  about visitors.
- Easy Japanese with a reading on every kanji of the site's own text. Names
  and addresses from a dataset are shown as their source wrote them.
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

### Known limits

- Nothing is stored: there is no database yet (unit 07).
- No rendered page has been tested in a browser by the gates, and no person
  who uses assistive technology has tested the site. No conformance to an
  accessibility standard is claimed.
- One dataset layout is read, without opening hours.
