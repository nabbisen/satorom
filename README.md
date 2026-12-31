# satorom

[![CI](https://github.com/nabbisen/satorom/actions/workflows/ci.yml/badge.svg)](https://github.com/nabbisen/satorom/actions/workflows/ci.yml)
[![Documentation](https://img.shields.io/badge/documentation-book-informational)](https://nabbisen.github.io/satorom/)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](./LICENSE)

**Accessibility information for our towns, made together, and made to lead somewhere.**

A participatory platform for accessibility and inclusive town co-creation in Japan.

## Overview

satorom connects residents, people with disabilities, community
organizations, businesses and municipalities, so that what people know and
experience locally turns into improvements of the places they share.

One foundation serves two needs:

- **Before going out.** Find what is known about the accessibility of a
  place: each statement with its date, its method and its source, and "not
  known" said plainly.
- **For the town.** What people observe is collected, checked, brought to
  whoever can act on it, and followed up.

**State of the project (2026-12-31): the first milestone is released, as
0.1.0, for trying.** The
program reads the list of public toilets that a Japanese municipality
publishes as open data, checks it, stores it in a database, and serves it
as a website in Japanese, Easy Japanese (やさしい日本語) and English. It also
serves a demonstration with invented data that needs no database. Release
0.1.0 is the source alone, and it is not ready to run a public site.
Contributions by people, referral of issues, and what an
operator needs to run a public site are designed or planned, not built. See
the [roadmap](./ROADMAP.md).

## Why, and when

Three things go wrong with accessibility information, and satorom is built
against each:

| What goes wrong | What satorom does |
|---|---|
| One mark, "accessible", without a date, a source, or "for whom" | Every statement shows its date, method and source. No score. Reports that differ are shown as differing |
| Reports that lead nowhere | An issue has a visible course, from receipt to follow-up *(planned)* |
| Services that end and take the knowledge with them | Open code, open data with its origin and license, one small program that a community group can run |

Use it today to **try the idea** with the built-in demonstration, to
**check whether it can read your municipality's dataset**, or to try it
with that dataset on your own machine. It is not ready to run a public
site.

## Quick start

You need [Rust](https://rustup.rs/); the repository names the toolchain.

```sh
git clone https://github.com/nabbisen/satorom
cd satorom

# A demonstration with invented data, at http://127.0.0.1:8080/
cargo run -p satorom -- demo

# What would an import of a real dataset bring in? Nothing is stored.
cargo run -p satorom -- import check MANIFEST.toml public_toilet.csv
```

Storing a dataset and serving it needs PostgreSQL with PostGIS.

[Running satorom](https://nabbisen.github.io/satorom/guide/running.html)
explains the manifest, the report, and how to set up a database.

## Design notes

- **Place, observation, condition.** A place is a thing, an observation is
  the event of somebody stating something, a condition is what the
  observations say together. An observation is never overwritten.
- **"Not known" is not "no".** An empty cell of a dataset is never read as
  "no facility".
- **The map is not the platform.** Every page is plain HTML from the server:
  no script, no cookie, no request to a third party. It is built from links
  and form controls only, so that a keyboard is enough, and it is designed
  for JIS X 8341-3:2016 level AA. The gates check its pages in one browser;
  it has not been tested with assistive technology yet, and no conformance is
  claimed until it has been.
- **Easy Japanese is a language of the site**, not a translation that comes
  later. Every kanji of the site's own text has its reading; names and
  addresses from a dataset are shown as their source wrote them.
- **Privacy by design.** No profile of anybody's disability, ever. The public
  reads a projection that holds no data about persons.
- **Provenance and licenses.** Every record keeps its source, its license
  and its credit line.
- **One program.** Rust, one binary, and PostgreSQL. `unsafe` is forbidden.

## More detail

- **[The book](https://nabbisen.github.io/satorom/)**: charter, requirements,
  schedule, design, threat model, quality plan (sources in [`docs/`](./docs/src/SUMMARY.md))
- [ROADMAP.md](./ROADMAP.md): where the project stands and what comes next
- [rfcs/](./rfcs/README.md): the designs that are built
- [CONTRIBUTING.md](./CONTRIBUTING.md), [SECURITY.md](./SECURITY.md), [CHANGELOG.md](./CHANGELOG.md)

## License

The software is licensed under the [Apache License 2.0](./LICENSE). Data is
not the software: every record that a site imports keeps the license of
its publisher, and what people will state about places on a site is given
to the public domain under CC0 1.0. See
[Licenses](./docs/src/reference/data-sources.md#licenses).
