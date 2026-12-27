# RFC 001 — Foundation

**Status.** Accepted (2026-12-28)
**Tracks.** Milestone M1 of the roadmap: requirements FR-101 to FR-114 and the quality requirements that name M1 ([Requirements](../../docs/src/project/requirements.md)).
**Touches.** The whole repository: the workspace, four crates and a fifth to come, the gates, the build server, the book, and this RFC process.

**Who accepted it.** The architect, on 2026-12-28, under the brief that
started the project, which asked for a foundation to be established and for
implementation to begin. The owner approved the roadmap that names M1 on
2026-12-28, with M1 as planned work, and gave units 07 and 08 to the
development team.
A handoff exists: [handoffs/001-foundation](../handoffs/001-foundation/README.md).

## 1. Problem and motivation

The project begins with research and proposals and no code. Before anybody
can contribute an observation, three things have to exist and be right,
because everything later rests on them:

1. a model of information that people can trust: dated, attributed, never
   overwritten, honest about what is not known;
2. a way to read what public bodies already publish, so that a site is
   useful on its first day;
3. public pages that everybody can use, in the three languages of the site.

They are built first, with public data only, so that the model, the pages
and the process are proven before personal data makes mistakes expensive.

## 2. Goals

1. Open data of a real municipality is imported, stored and served as
   accessible pages in Japanese, Easy Japanese and English.
2. What is known about a place is derived from observations by rules that
   are written down and tested, without a score.
3. The public side can read only what the publication step returns, in the
   program and in the database.
4. The project has its process: gates, a build server, RFCs, handoffs,
   decision records, and a book that says what is built and what is not.

## 3. Non-goals

- Accounts, contributions, review, issues, organisations: M4 and M5.
- A map inside a page, search by name, routes.
- Any personal data. M1 handles none, and nothing in it needs any.
- A claim of conformance to an accessibility standard.
- Installation and deployment: packaging, TLS, backups, upgrades. That is M3.
- More than one dataset layout.

## 4. Scope

Eight units. The first six are built; their content is described by the
book and the code. Units 07 and 08 are handed over, and this RFC holds
their design.

| Unit | Delivers | Requirements |
|---|---|---|
| 01 | The workspace, lints, gates and build server | QR-M1, QR-S1, QR-S4 |
| 02 | `satorom-domain`: model, rules, vocabulary, publication, the `Catalog` port | FR-104, FR-105, FR-106, FR-114 (what is published), QR-P1, QR-P5, QR-M4 |
| 03 | `satorom-import`: manifests and the adapter for the list of public toilets | FR-101, FR-102, QR-M4 |
| 04 | `satorom-web`: the pages, the three languages, the audit | FR-107 to FR-110, FR-112, QR-A1 to QR-A5, QR-P2, QR-P3, QR-S2, QR-S3, QR-R1, QR-R2, QR-M6 |
| 05 | `satorom`: `demo`, `import check` | FR-103, FR-111, QR-M5 |
| 06 | The book, the RFC process, the decision records | QR-M2, QR-M3, QR-M6 |
| 07 | `satorom-store`: PostgreSQL, the projection, database roles; `serve`, `import apply`, `db`, `publication` | FR-113, FR-114 (the store and the refusal), QR-S5; completes FR-106 and QR-M5 |
| 08 | Checks of rendered pages in a browser | QR-A3 |

## 5. Behaviour that people see

**A visitor** sees the pages that [Architecture](../../docs/src/design/architecture.md)
lists under "The website". Units 07 and 08 change nothing that a visitor
sees, except that a site without the demonstration banner can exist.

**An operator** has these commands. Those of unit 07 are new.

| Command | Does | Database role |
|---|---|---|
| `satorom demo [--listen A]` | Serves the demonstration from memory | none |
| `satorom import check MANIFEST DATA` | Reports what an import would bring in. Stores nothing | none |
| `satorom db status` | Lists the migrations that are applied and those that wait | owner |
| `satorom db migrate` | Applies the migrations that wait | owner |
| `satorom import apply MANIFEST DATA [--allow-withdrawals]` | Imports a file and publishes the result, in one transaction | keeper |
| `satorom publication rebuild` | Makes the projection again from the records | keeper |
| `satorom serve [--listen A]` | Serves the published data | web |

Rules of these commands that an operator must be able to rely on:

- `import apply` prints the report of `import check`, and then exactly one
  of: `Stored as batch <id>.`, or `This file was imported before. Nothing was
  changed.`
- **`import apply` takes nothing away silently.** When the file is the
  newest edition of its source, and it no longer lists places or no longer
  makes statements that are published, the command stores nothing, prints
  how many places and how many statements would leave the public pages,
  with the names of the first ten places, and ends with a failure, unless
  `--allow-withdrawals` is given. A file that is empty, cut off or short of
  a column therefore cannot empty a site by accident.
- A command that needs the database reads `SATOROM_DATABASE_URL` from the
  environment. There is no option for it on the command line, because a
  command line can be seen by other users of the machine.
- **Each of these commands accepts one database role**, the one that the
  table names, and refuses any other with a sentence that names the role it
  needs and the role it was given. An operator who mixes up the three
  addresses is told so before anything is read or written.
- `serve`, `import apply` and `publication rebuild` refuse to run when the
  schema of the database is not the one that the program expects. When
  migrations wait, they say to run `satorom db migrate`. When the database
  holds a migration that the program does not know, they say that the
  database is newer than the program.
- Every refusal says what is wrong and what to do, and never prints the
  address or the password of the database.

## 6. Architecture and design

The design of units 01 to 06 is the following pages of the book, as they
stand in the commit that accepts this RFC. They are binding for M1:
[Architecture](../../docs/src/design/architecture.md),
[Domain model](../../docs/src/design/domain-model.md),
[Data model](../../docs/src/design/data-model.md),
[Accessibility](../../docs/src/design/accessibility.md),
[Vocabulary](../../docs/src/reference/vocabulary.md),
[Data sources and licences](../../docs/src/reference/data-sources.md),
and decision records 0001 to 0004 and 0007 to 0012.

### Unit 07: the store

- **A new crate, `satorom-store`.** It depends on `satorom-domain` and on
  nothing else of the workspace. It offers: the migrations; a writer that
  stores a batch and publishes; `PgCatalog`, which implements the `Catalog`
  port over the projection; and the checks that `serve` makes at start.
- **Driver.** `tokio-postgres` with the pool `deadpool-postgres`. Statements
  are written as SQL text with parameters. No statement is ever put
  together from a value.
- **Three schemas.** `meta` holds the record of migrations and can be read
  by every role. `core` holds the records. `pub` holds the projection. The
  tables are those of [Data model](../../docs/src/design/data-model.md).
- **Three roles**, with the rights of
  [Roles and permissions](../../docs/src/design/roles-and-permissions.md).
  The operator creates the roles and the PostGIS extension once; a migration
  that does not find them stops with the commands to create them.
- **Local database only.** The program accepts a local socket or an address
  of the machine itself, and refuses any other host with the sentence that a
  database on another machine needs TLS, which is not supported yet.
- **`serve` checks itself at start**: it is connected as `satorom_web`;
  that role is not an administrator of the database server, is a member of
  no other role, and has no right on the schema `core`; the schema is the
  expected one; the projection can be read. If one check fails, or the
  database cannot be reached, it does not start. The checks are made at
  start, not again while it runs.
- **The expected schema.** The schema is the expected one when exactly the
  migrations that are built into the program are applied, with the same
  checksums: not fewer and not more.
- **The publication step stays in the domain.** The store loads the
  observations of a place, calls `publish`, and writes what it returns. No
  rule of publication is written in SQL.

### Unit 08: rendered pages

- **A new crate, `satorom-e2e`**, with tests only. They start the website
  of the demonstration inside the test, on a free port of the machine, and
  drive Chromium through its WebDriver, `chromedriver`, with the crate
  `fantoccini`.
- **A second opinion.** Every page is examined with axe-core, limited to its
  rules for WCAG 2.0, 2.1 and 2.2 at levels A and AA. axe-core is not
  committed to the repository: the gate downloads one named version, checks
  its SHA-256, and keeps it under `target/`.
- **What only a browser can show**: that no page scrolls sideways at a width
  of 320 pixels; that the tab key reaches every link and control in the
  order of the document, starting with the skip link, and that each one
  shows its focus; that every link and control outside running text is at
  least 24 by 24 pixels.
- **Both themes.** Everything runs once with the light and once with the
  dark theme.
- **A new gate, `e2e`.** Like `db`, it is part of the full set of gates and
  of the build server.

## 7. Data, state and lifecycle

The lifecycles are those of
[Data lifecycle and correlation](../../docs/src/design/data-lifecycle.md).
What unit 07 must implement of them:

**An import is one transaction.** Either everything below happens, or
nothing.

1. The file and the manifest are read as `import check` reads them. A file
   that cannot be read stores nothing.
2. If a batch with this source and this fingerprint exists, nothing is
   changed.
3. The batch and the records set aside are stored.
4. **A source speaks through its newest batch.** A batch is newer than
   another when its date (`as_of`) is later, or equal and it was recorded
   later. The newest batch of a source describes the source, lists its
   places and makes its statements. An older batch is history: it is kept,
   and nothing of it is published. The store keeps, for each source, which
   batch is its newest.
5. If this batch is the newest of its source: its places are inserted or
   described again; every place of the source that it does not name is
   marked as withdrawn, and every place that it names is marked as listed.
   If it would withdraw a place, or no longer makes a statement that the
   batch before it made about a place that both name, the whole import is
   subject to `--allow-withdrawals`.
6. If this batch is not the newest of its source, it is history from the
   start: a place that it brings for the first time is stored as withdrawn,
   and no description changes.
7. Observations are inserted. They are never updated or deleted.
8. If this batch is the newest of its source, the projection of every place
   of the source is made again, from the observations of this batch. A
   withdrawn place has no row in `pub`. The names of areas follow the
   newest of the newest batches that name them. The counts of areas and
   sources are made again.

Two imports of the same source do not run at the same time: the second
waits for the first.

**An older edition, imported later**, is stored, and changes nothing that
is published.

**The catalog in memory is the reference.** The rule above is the rule
of [publication](../../docs/src/design/domain-model.md#publication),
which `MemoryCatalog` implements and its tests state. For every history of
imports, `PgCatalog` answers what `MemoryCatalog` answers for the same
batches in the same order.

**The projection holds nothing of its own**, and `publication rebuild`
makes all of it again from the records.

## 8. Compatibility and migration

- Nothing has been released, so nothing has to stay compatible with an
  earlier version.
- The manifest and the vocabulary declare `format = 1`. A program refuses a
  format that it does not know, with a reason.
- A change of the database is a migration: a numbered SQL file that is
  built into the program, applied once, in order, in a transaction. Its
  checksum is recorded, and a migration that was applied and then changed
  stops every later run. Migrations only go forward.
- The identifiers of places are derived from the key of a source. Changing
  that key makes every place a new one; the documentation tells operators.

## 9. Security considerations

The [threat model](../../docs/src/design/security.md) is part of this
design. Unit 07 is accepted only when the controls of T-30 to T-37 exist and
are tested, among them two that are tested by refusal: the role of the
website is refused when it reads a record, and the writing role is refused
when it updates or deletes an observation. Unit 08 adds no surface: its
crate is not part of the program.

No personal data is handled by M1. A change that would add any is outside
this RFC.

## 10. Operational considerations

- Settings come from the environment: `SATOROM_LISTEN`, `SATOROM_LOG`,
  `SATOROM_DATABASE_URL`.
- `/healthz` answers while the program runs; `/readyz` answers when the
  projection can be read. When the database is away, pages say that the site
  cannot answer, the program keeps running, and it recovers by itself.
- The website waits at most 5 seconds for a connection to the database.
- Setting up the database, and everything else about running a public site,
  is described for operators when it exists; the plan is the page
  [Operations](../../docs/src/guide/operations.md).

## 11. Testing and verification

By the [testing strategy](../../docs/src/design/testing-strategy.md).

- Units 01 to 06: the gates `fmt`, `clippy`, `test`, `deny`, `docs`, `rules`.
  The gate `test` includes a test of the built program as a process: alone,
  in an empty directory with an empty environment.
- Unit 07 adds the gate **`db`**. Its tests are marked as ignored, with the
  reason, so that the gate `test` reports them as not run and never as
  passed; the gate `db` provides a database and runs them. They include: the
  migrations on an empty database; importing twice; a newer and an older
  edition; withdrawal and its refusal without the option; **the catalog over
  the database against the catalog in memory, for every question that the
  website can ask, of the demonstration data and of histories with several
  editions**; the refusals of rights; the checks of `serve` at start.
- Unit 08 adds the gate **`e2e`**, with the checks of section 6.
- A trial with a real dataset is run by hand and recorded.

## 12. Alternatives considered

| Instead of | We considered | And chose not to, because |
|---|---|---|
| One program | Services and a separate application in the browser | [ADR 0001](../../docs/src/adr/0001-modular-monolith.md), [ADR 0002](../../docs/src/adr/0002-html-first-interface.md) |
| A projection in its own schema | Filtering the records by a setting of the session | A setting that the application gives itself does not protect against a mistake of the application ([ADR 0004](../../docs/src/adr/0004-publication-projection.md)) |
| `tokio-postgres` | `sqlx` | `sqlx` brings drivers for other databases into the lock file, and with them advisories that do not concern us; its checks at compile time need a database during the build. Plain SQL with parameters is enough here |
| Publication in Rust | Views or triggers in SQL | The rules would exist twice and could differ. They are tested once, in the domain |
| PostGIS from the first migration, for one column type | Adding it with the first query that needs it | An operator sets up the database once. An extension that appears with an upgrade is a step that can fail on a running site |
| One address setting, and each command checks its role | One setting for each role | A file of settings would then hold all three passwords, and the website would carry the two that it must never use |
| Refusing withdrawals without an option | Withdrawing silently; never withdrawing | Silent withdrawal lets a broken file empty a site; never withdrawing sends people to toilets that are gone |
| A source speaks through its newest edition alone | Every observation of every edition counts, so that a statement which an edition no longer makes stands until it is stale | What a site shows would depend on which older files it happens to hold; a reader would take a statement of last year for one of the edition shown; and a row that is dropped would be treated otherwise than a cell that is emptied. "Not known" is the safe answer |
| WebDriver from Rust tests | A test framework from the Node.js world | It would bring a second toolchain and its dependencies into the repository. WebDriver is a standard, and the driver comes with the browser |
| axe-core downloaded and checked | Committing it | The repository holds only what is ours |

## 13. Risks and unresolved questions

| Risk or question | Handling |
|---|---|
| The rules that derive a condition have met no real dispute: every place has one source | They are tested with constructed data. A pilot has to calibrate them |
| A place that a source no longer lists is hidden, although people may know it | Right for M1, where no person has contributed. To be revisited in the RFC of contributions |
| Whether injecting axe-core works under the policy of the pages, which allows no script | Not tried. Unit 08 tries it first and asks before choosing another way |
| Whether `chromedriver` and the database image behave on the build server as on the developer's machine | Not tried. Each unit tries it in its first step |
| Opening hours are not read | Deferred. A wrong reading would send somebody to a closed door |
| A statement that the newest edition no longer makes disappears from the public pages, although the fact may still hold | The program cannot tell a retraction from an omission, and "not known" is the answer that sends nobody to a facility that is gone. The operator sees the number before it happens and has to allow it. The statement stays on record; whether to show such history is an open question |
| No command takes a batch or a source down again | For M1 an operator makes the database again from the files that stay. A command for it is planned with operations, and the RFC of contributions decides what withdrawal means once people have contributed |
| Roles belong to a database server, so two sites on one server would share the three roles | Operators are told to give each site a database server of its own |
| Forced colours and overridden text spacing are not checked by unit 08 | Deferred to a later unit, and listed as not checked on the page about accessibility |
| The roadmap was approved after this RFC was accepted | The owner approved it on 2026-12-28 with M1 as it stands here. Nothing in this RFC had to change |

## 14. Acceptance criteria

M1 is accepted when:

1. units 01 to 08 are approved by review and on `main`;
2. every gate, including `db` and `e2e`, passes on the build server for the
   commit of the release;
3. the open data of at least one real municipality has been imported with
   `import apply` and served with `serve`, and the run is on record;
4. every requirement that section 4 names is *Built* on the page of
   requirements, with its evidence;
5. the threat model, the page on privacy and the evidence of accessibility
   are true for the release;
6. the owner approves release 0.1.0.

## 15. Implementation boundaries

- Units 01 to 06 were built by the architect. The owner's brief asked for
  it, and a foundation is easier to review as a whole than in pieces.
- Units 07 and 08 are built by the development team, one at a time, 07
  first, each from its file in the handoff.
- A unit changes what its file names. The design pages, the decision
  records, the RFCs, the roadmap, the gates and the lints are changed by the
  architect. Where building shows that the design is wrong, the design is
  changed first.
- Unit 07 may change `satorom-domain` in the ways its file names, and in no
  other.

## 16. Release implications

M1 ends with release 0.1.0, the first. It is a release for operators who
want to try the platform with open data. It is not for a public site: it
has no packaging, no limit of rate and no review by anybody outside the
project. The owner decides the release.
