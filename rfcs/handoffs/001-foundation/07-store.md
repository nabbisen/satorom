# Unit 001/07 — The store

**RFC.** [RFC 001](../../accepted/001-foundation.md), sections 5 to 11.
**Requirements.** FR-113, FR-114, QR-S5; completes FR-106.
**Depends on.** Units 01 to 06, which are on `main`.

## Purpose

When this unit is done, an operator can import a dataset into PostgreSQL and
serve it, and the website can read only what was published: not by care in
its queries, but because its database role has no right to read anything
else. This is the first place where the project's central promise of
privacy is enforced by a system and not by a sentence.

## Background

Read, in this order:

1. RFC 001, whole.
2. [Data model](../../../docs/src/design/data-model.md), the section "The
   store".
3. [Roles and permissions](../../../docs/src/design/roles-and-permissions.md),
   the section "Programs and the database".
4. [Data lifecycle and correlation](../../../docs/src/design/data-lifecycle.md),
   "A dataset and its batches" and "A place".
5. [Threat model](../../../docs/src/design/security.md), T-30 to T-37.
6. [ADR 0004](../../../docs/src/adr/0004-publication-projection.md).
7. [Domain model](../../../docs/src/design/domain-model.md), the section
   "Publication": the rule for a history of files.
8. In the code: `satorom-domain` `catalog.rs` with `catalog/memory.rs` (the
   catalog that yours must equal, for every history) and `catalog/tests.rs`,
   `publication.rs`, `ingest.rs`; and `satorom` `check.rs` (the report that
   `import apply` prints).

## What changes

- A new crate `crates/satorom-store`, added to the workspace.
- `satorom`: the commands `db status`, `db migrate`, `import apply`,
  `publication rebuild`, `serve`.
- `satorom-domain`: `Place` gains the identifier that the publisher gave the
  record, as an optional field, set by `Batch::assemble`. Nothing else.
- `tools/gate.py`: a gate `db`. `.github/workflows/ci.yml`: a database for
  that gate. These two files are yours **for this change only**.
- Documentation: see below.

## What does not change

- The rules of the domain: `condition.rs`, `publication.rs`, the vocabulary.
- `satorom-web`. It reads through `Catalog`, and your catalog fits the port
  as it is. If the port seems to need a change, stop and ask.
- `satorom-import`.
- What a visitor sees. `serve` shows the same pages as `demo`, without the
  banner of the demonstration.
- The commands `demo` and `import check`, and the text of the report.

## Required implementation

**Dependencies.** `tokio-postgres`, `deadpool-postgres`, `postgres-types`
with its features for `uuid`, `time` and JSON, and `serde_json`. Add them to
the workspace dependencies in their newest releases and record the versions
in your review request. No other new dependency without asking. `cargo deny`
must stay clean without a new exception.

**Migrations.** SQL files under `crates/satorom-store/migrations/`, named
`0001_name.sql`, built into the program. A runner applies those that wait,
each in a transaction, in order, and records version, name and SHA-256 in
`meta.migration`. Before applying, it compares the checksums of those
already applied and stops if one differs. Two runners do not run at once.
A database without the table `meta.migration` is one to which no migration
was applied: `db status` says so and creates nothing. The schema is *the
expected one* when exactly the migrations that are built into the program
are applied, with the same checksums: not fewer and not more.

**Migration 0001** creates the schemas `meta`, `core` and `pub`, the tables
of the data model, and the rights of the three roles exactly as the page
on roles states them. It revokes everything from `PUBLIC` on the three
schemas. If a role or the PostGIS extension is missing, it stops with a
message that contains the statements an operator has to run.

**Columns.** The tables and keys are those of the data model. The columns
mirror the fields of the domain types. Give the mapping, field by column, in
your review request. Fixed points:

- text is `text`; a date is `date`; an instant is `timestamptz`; an
  identifier is `uuid`; an area code is `char(5)`;
- a position in `core.place` is `geography(Point, 4326)`; in `pub.place` it
  is two `double precision` columns;
- a value is `jsonb` with exactly one key that names its type:
  `{"boolean": true}`, `{"count": 2}`, `{"quantity": 850}`,
  `{"choice": "key"}`, `{"choices": ["a", "b"]}`. Reading back a value that
  does not have this shape is an error, never a guess;
- every foreign key is declared, and every column that the domain type
  requires is `NOT NULL`;
- `pub.place` has the sort key of the name. Lists are ordered by
  `sort_key COLLATE "C", id`, which is the order of the catalog in memory.

**The writer.** A function that takes a batch and does what section 7 of the
RFC lists, in one transaction, and returns what happened: stored, or
imported before; how many places are new, described again, withdrawn; how
many statements the batch before made that this one no longer makes. A
lock on the source makes a second import of the same source wait.
Without `--allow-withdrawals`, a transaction that would withdraw a place
or take a statement from the public pages is rolled back, and the result
names how many places, the first ten of them, and how many statements.

**Publication.** For each place that is listed: load the observations that
the newest batch of its source makes of it, call
`satorom_domain::publication::publish`, replace its rows in `pub`. Write no
rule of publication in SQL beyond choosing that batch.

**`PgCatalog`.** Implements `Catalog` over `pub` and nothing else. Every
statement has parameters. An error of the database becomes a `CatalogError`;
the pages already answer it with "cannot answer" and log the cause.

**Connection.** From `SATOROM_DATABASE_URL`. Refuse any host that is not a
local socket, `localhost`, `127.0.0.1` or `::1`, with the sentence that the
RFC gives. A pool of at most eight connections; give up after 5 seconds.
Never print or log the address.

**One role for each command.** Before it reads or writes anything else, a
command asks the database which role it is connected as, and refuses any
but its own: `satorom_owner` for `db`, `satorom_keeper` for `import apply`
and `publication rebuild`, `satorom_web` for `serve`. The refusal names the
role that the command needs and the role that it was given. The names of
the roles are not secret; the address and the password are.

**`serve` at start.** The checks of the RFC, section 6. Each failure has
its own message that says what to do.

**The commands** behave as section 5 of the RFC says, word for word where it
gives words.

## Required tests

Tests that need a database are marked
`#[ignore = "needs a database: run the gate db"]`. The gate `test` then
reports them as ignored. The gate `db` starts a throw-away PostgreSQL with
PostGIS in a container, creates a fresh database with the three roles, sets
the address for the tests, runs them with `--ignored`, and removes the
container. Each test below is required, and its name is its sentence.

Where a test has to meet a command as an operator does, by its exit status
and by what it writes to standard error, it starts the built program as
`crates/satorom/tests/process.rs` does: alone, in an empty directory, with
an environment that holds only what the test puts there.

1. The migrations apply to an empty database, and a second run applies
   nothing.
2. A migration that was applied and then changed stops the runner.
3. A missing role stops the migration with the statements to create it.
4. Importing a file stores its batch, places and observations; importing it
   again changes nothing.
5. A newer edition describes its places again. An older edition, imported
   afterwards, is stored and changes nothing that is published.
6. A newer edition that no longer lists a place, or no longer makes a
   statement that the edition before it made, is refused without the
   option, and stores nothing. With the option the place is withdrawn and
   has no page, and the attribute is shown as not known; an edition that
   lists the place again publishes it again.
7. An import that fails half-way leaves nothing behind.
8. **`PgCatalog` answers exactly as `MemoryCatalog` does**: the areas; the
   sources; every place; and the list for every area (and none), every set
   of filters, and every page, including one beyond the last. This holds
   for the two datasets of the demonstration, and for each history that the
   tests of `MemoryCatalog` use (`catalog/tests.rs` of the domain: a later
   file, the same files in the other order, two files of one date, a place
   that is no longer listed, a place that is listed again, an older file
   that comes later, a newest file that no longer makes a statement, an
   area that two sources name), imported in the order of the history with
   withdrawals allowed. Build each history in the tests of the store, from
   public items of the domain; give the same batches to a `MemoryCatalog`;
   and compare every answer of the two catalogs, so that the test holds no
   expected answer of its own. The fixtures of the domain's tests are
   private to that crate and stay so.
9. A value that was stored is read back equal, for each of the five types;
   a value of another shape is an error.
10. **The role of the website is refused** when it selects from a table of
    `core`.
11. **The writing role is refused** when it updates or deletes a row of
    `core.observation` or `core.observation_value`.
12. `serve` refuses to start: as the keeper; as the owner; as an
    administrator of the server; when `satorom_web` was given a right on
    `core`; when `satorom_web` was made a member of the keeper's role; when
    a migration waits; when the database holds a migration that the program
    does not know.
13. A host that is not local is refused before any connection is made.
    (This test needs no database.)
14. `publication rebuild` on an emptied `pub` gives the same projection as
    before.
15. When the database goes away while the website runs, pages answer that
    the site cannot answer and `/readyz` says not ready; when it comes back,
    both recover.
16. `import apply` refuses the role of the website and the role of the
    owner, and `db migrate` refuses every role but the owner's. Each refusal
    names the role that is needed and the role that was given, and nothing
    of the address.
17. `db status` on an empty database lists every migration as waiting and
    creates nothing.

## Required documentation

- [Running satorom](../../../docs/src/guide/running.md): setting up the
  database (the statements for the roles and the extension), the new
  commands, the setting.
- [Development](../../../docs/src/guide/development.md): the gate `db` and
  what it needs.
- [Requirements](../../../docs/src/project/requirements.md): the state and
  the evidence of FR-106, FR-113, FR-114, QR-S5.
- `CHANGELOG.md`: what the unit brought.
- Tell the architect which sentences of the data model, the threat model
  and the page on networking are now built. You do not edit those pages.

## Acceptance criteria

1. Every required test exists, is named as its sentence, and passes in the
   gate `db` on the developer's machine and on the build server.
2. The gates `fmt`, `clippy`, `test`, `deny`, `docs` and `rules` pass.
3. A real dataset has been imported with `import apply` and served with
   `serve`, and the commands and their output are in the evidence. The
   architect gives you the file and its manifest when you ask for them. The
   dataset is not committed.
4. The documentation above is written.

## Prohibited shortcuts

- A statement put together from a value, in any form.
- A rule of publication, or of deriving a condition, in SQL.
- Reading `core` from `PgCatalog`, or giving the web role any right on it,
  "for a join".
- A test that passes when no database is there.
- Giving the writing role the right to update or delete observations
  because a test is easier that way.
- A superuser in any test except to set up the fresh database.
- Catching an error of the database and answering with an empty list.

## Boundaries in the code

`satorom-store` depends on `satorom-domain` only. `satorom-web` does not
depend on `satorom-store`: the program `satorom` joins them. No type of the
database driver appears in a public item of the crate except where a caller
needs it to build the pool.

## Compatibility

There is no earlier schema. Migration 0001 is the first, and from the first
release on, a migration is never edited.

## Security

T-30 to T-37 of the threat model. Tests 10, 11, 12 and 16 are the evidence
for T-31 and T-33; review them with special care. The address of the database
holds a password: it must not reach a log, a message of an error, or the
output of a command.

## Known risks, and what was not tried

The architect designed this unit without building it. **Try these first, in
a scratch folder, and report before you build on them:**

1. That an image of PostgreSQL 18 with PostGIS 3.7 can be pulled and
   started without administrative rights, with the container tool that this
   machine has. Pin the image by its digest.
2. That `deadpool-postgres` and `tokio-postgres` in their newest releases
   pass `cargo deny` with the list of licenses as it stands.
3. That `COLLATE "C"` gives the order of the catalog in memory for Japanese
   sort keys. Test 8 decides.
4. That the build server offers a service container with PostGIS to the
   job.
5. That a role without the right to create extensions can use PostGIS once
   an administrator has created the extension.

## Evidence that the review request owes

- The last line of every gate, with the commit.
- The mapping of fields to columns.
- The versions of the new dependencies and the digest of the image.
- The output of the trial with a real dataset.
- The results of the five trials above.

## When to stop and ask

The cases of the handoff's README, and in particular: if `Catalog` or
`publish` would have to change; if a role needs a right that the page on
roles does not give it; if withdrawal has a case that the RFC does not
decide.
