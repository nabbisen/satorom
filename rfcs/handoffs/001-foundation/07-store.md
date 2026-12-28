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
6. [ADR 0004](../../../docs/src/adr/0004-publication-projection.md) and
   [ADR 0013](../../../docs/src/adr/0013-a-batch-is-a-file-with-its-manifest.md).
7. [Domain model](../../../docs/src/design/domain-model.md), the section
   "Publication": the rule for a history of files.
8. In the code: `satorom-domain` `catalog.rs` with `catalog/memory.rs` (the
   catalog that yours must equal, for every history) and `catalog/tests.rs`,
   `publication.rs`, `ingest.rs`; and `satorom` `check.rs` (the report that
   `import apply` prints).

## What changes

- A new crate `crates/satorom-store`, added to the workspace.
- `satorom`: the commands `db status`, `db migrate`, `import apply`,
  `publication rebuild`, `serve`. In `check.rs` the report may be split, so
  that `import apply` prints it without its last line; what `import check`
  prints stays the same, byte for byte.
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
in your review request. No other crate that is new to the workspace without
asking; a crate that the workspace has already may be used. `satorom-import`
may be a dependency of the tests of the store (a dev-dependency), for the
datasets of the demonstration, and of nothing else in the crate.
`cargo deny` must stay clean without a new exception.

**Migrations.** SQL files under `crates/satorom-store/migrations/`, named
`0001_name.sql`, built into the program. A runner applies those that wait,
each in a transaction, in order, and records version, name and SHA-256 in
`meta.migration`. Before applying, it compares the checksums of those
already applied and stops if one differs. Two runners do not run at once,
and no import or rebuild works while a migration is applied.
A database without the table `meta.migration` is one to which no migration
was applied: `db status` says so and creates nothing. The schema is *the
expected one* when exactly the migrations that are built into the program
are applied, with the same checksums: not fewer and not more.

**Migration 0001** creates the schemas `meta`, `core` and `pub`, the tables
of the data model, and the rights of the three roles exactly as the page
on roles states them. It revokes everything from `PUBLIC` on the three
schemas. If a role, the PostGIS extension or the owner's right to create
schemas in the database is missing, it stops with a message that contains
the statements an operator has to run. A database that is not encoded in
UTF-8 is refused, by `db migrate` and by every command that checks the
schema: the order of lists rests on the encoding.

**Columns.** The tables and keys are those of the data model. The columns
mirror the fields of the domain types. Give the mapping, field by column, in
your review request. Fixed points:

- text is `text`; a date is `date`; an instant is `timestamptz`; an
  identifier is `uuid`; an area code is `char(5)`;
- a position in `core.batch_place` is `geography(Point, 4326)`; in
  `pub.place` it is two `double precision` columns;
- a value is `jsonb` with exactly one key that names its type:
  `{"boolean": true}`, `{"count": 2}`, `{"quantity": 850}`,
  `{"choice": "key"}`, `{"choices": ["a", "b"]}`. Reading back a value that
  does not have this shape is an error, never a guess;
- every foreign key is declared, and every column that the domain type
  requires is `NOT NULL`;
- **every table of `core` is only ever inserted into.** The keeper has the
  rights to read and to insert there, and no right to update, delete or
  truncate, with the one exception of `core.writing` below;
- `core.reading` has a number that the database counts up (an identity
  column). It is the order of readings, and nothing else is: not
  `recorded_at`, which comes from a clock;
- `core.batch` holds what the manifest states: the description of the
  source and the date. `core.source` holds the key and the kind, and
  nothing that a later manifest could state otherwise;
- `core.place` holds that a place exists. How a batch describes it is a
  row of `core.batch_place`;
- which batch speaks for a source, and whether a place is listed, is
  stored nowhere in `core`. It is worked out from the batches and their
  readings. No column says it a second time;
- `core.writing` has no rows and one purpose: its lock;
- `pub.place` has the sort key of the name. Lists are ordered by
  `sort_key COLLATE "C", id`, which is the order of the catalog in memory.

**The writer.** A function that takes a batch and does what section 7 of the
RFC lists, in one transaction, and returns what happened: whether the
batch was stored or was on record; which batch speaks for the source
afterwards, with its date, and whether that is another than before; how
many places are new, described otherwise, withdrawn; how many statements
the batch that spoke until now made that the one that speaks now does not
make. Without `--allow-withdrawals`, a transaction that would withdraw a
place or take a statement from the public pages is rolled back, the
reading included, and the result names what section 5 of the RFC lists:
the numbers, and the first ten names of each kind in the order of the
public list (sort key, then identifier).

**Which batch speaks** is worked out in one place of the crate, from
`core.batch` and `core.reading`, by the three rules: the batch of each
file that was read in last; of those, the one with the latest date; among
equal dates, the one that was read in last. This choice is the only rule
of publication that SQL may hold. The batch that speaks after an import
need not be the one that was imported: a manifest that moves the date of
its file back can make an edition between the two dates speak again. The
store publishes that edition from the record, without its file.

**One writer at a time.** Every writer, an import or a rebuild, takes the
same lock at the start of its transaction and checks the schema after it
has the lock. The lock must be one that `satorom_web` cannot take: a lock
on a table of `core`, not an advisory lock, which every role can take. The
table is `core.writing`, locked in the mode `share row exclusive`. The
development team tried this mode on a table of `core` on 2026-12-28: a
second writer and the owner wait, a reader does not, and the role of the
website is refused, also when it was wrongly given the right to read. The
database asks of whoever takes this lock the right to update the **whole**
table: the keeper has that right on `core.writing` and on no other table.
How the runner of migrations keeps writers out is yours to propose in the
review request.

**A rebuild empties `pub` with `DELETE`, not with `TRUNCATE`.** The role of
the website can hold a lock on what it reads, and a `TRUNCATE` that waits
for it would keep the writers' lock meanwhile, and so hold up every
import. A migration that alters a table of `pub` can be made to wait in
the same way: take that into your proposal for the runner.

**Publication.** For each place that the batch which speaks for its source
lists: take its description from `core.batch_place`, load the observations
that this batch makes of it, call `satorom_domain::publication::publish`,
replace its rows in `pub`. Write no rule of publication in SQL beyond
choosing that batch. The name of an area is the one that the newest of the
batches which speak and name it gives, read from `core.batch_area`: by the
date, and between batches of one date, that of the source whose key comes
first. The order of readings decides nothing between sources (question
24), so an import after which the same batch speaks as before changes
nothing in `pub`. A
source for which a batch speaks has a row in `pub.source`, described as
that batch's manifest states, also with no places.

**`PgCatalog`.** Implements `Catalog` over `pub` and nothing else. Every
statement has parameters. An error of the database becomes a `CatalogError`;
the pages already answer it with "cannot answer" and log the cause.

**Connection.** From `SATOROM_DATABASE_URL`. Refuse any host that is not a
local socket, `localhost`, `127.0.0.1` or `::1`, with the sentence that the
RFC gives. This holds for every host that the address names, in whatever
form it names it (a list of hosts, `hostaddr`), and an address without a
host is refused as well. A pool of at most eight connections; give up after
5 seconds. Never print or log the address.

**One role for each command.** Before it reads or writes anything else, a
command asks the database which role it is connected as, and refuses any
but its own: `satorom_owner` for `db`, `satorom_keeper` for `import apply`
and `publication rebuild`, `satorom_web` for `serve`. The refusal names the
role that the command needs and the role that it was given. The names of
the roles are not secret; the address and the password are.

**`serve` at start.** The checks of the RFC, section 6. Each failure has
its own message that says what to do. An administrator is a role with one
or more of: superuser, creating roles, creating databases, replication,
bypassing row security. A right on `core` is any right on the schema or on
anything in it: ask the database both ways, and refuse on either.

**Added after the first review (finding F1): the website can change
nothing.** `serve` also refuses to start when `satorom_web` has any right
but to read on the schemas `pub` and `meta` or on anything in them: to
insert, update, delete or truncate, to reference, to add a trigger, to
maintain, to create in the schema; or when it may create a schema in the
database; or when it owns anything in the three schemas. The rights that
PostgreSQL gives to everybody on a new database (to connect, to make
temporary tables) are not refused in this unit: closing them belongs to
the installation, in M3. One message for the case, which names what to
revoke. Tests, beside those of test 12: a right to insert into a table of
`pub`, a right to create in `pub`, the right to create in the database,
each given to `satorom_web` and once to everybody. The running guide then
says again that `serve` does not start when the website's role could do
more than read the public places: until this is built, it names the checks
that exist.

**Words.** Where the RFC gives the words of a message, use them. Where it
gives none (`db status`, `db migrate`, `publication rebuild`, the refusals
of `serve`, the refusal of a withdrawal, the refusal of an encoding), word
it yourself: say what is wrong and what to do, name the role or the
setting, never the address. List every such message in your review
request; they are reviewed as part of what an operator sees.

**The commands** behave as section 5 of the RFC says, word for word where it
gives words.

## Required tests

Tests that need a database are marked
`#[ignore = "needs a database: run the gate db"]`. The gate `test` then
reports them as ignored. The gate `db` starts a throw-away PostgreSQL with
PostGIS in a container, creates a fresh database with the three roles, sets
the address for the tests, runs them with `--ignored`, and removes the
container. Each test below is required, and its name is its sentence.

**The gate and the container.**

- The gate starts its own container on a developer's machine and on the
  build server alike: one path. It uses `podman` where it finds it, and
  `docker` otherwise, and prints which.
- **No container command runs through the guard.** The guard pauses what it
  runs when the machine is hot, and a paused container tool keeps a lock
  that every other session of the machine waits for. Only the build and the
  tests go through the guard. No test calls a container tool.
- The image is `docker.io/postgis/postgis:18-3.7`, pinned in the gate by
  the digest that the development team found on 2026-12-28
  (`sha256:5444531ee802df86c55f9c9b36f95b1c56b99768278c48105e9e927fe8359a7a`).
  A change of the pin is a change for review.
- Roles belong to the whole server. The tests that change a role, or a
  right of one (tests 3 and 12), do not run at the same time as any other
  test on that server, and each leaves the roles as it found them.

Where a test has to meet a command as an operator does, by its exit status
and by what it writes to standard error, it starts the built program as
`crates/satorom/tests/process.rs` does: alone, in an empty directory, with
an environment that holds only what the test puts there.

1. The migrations apply to an empty database, and a second run applies
   nothing.
2. A migration that was applied and then changed stops the runner.
3. A missing role stops the migration with the statements to create it.
4. Importing a file stores its batch, places and observations, and records
   the reading; importing it again under the same manifest stores a
   reading and nothing else, and both answers are those of the RFC. The
   same file under a corrected manifest is a new batch, and the source is
   described by it.
5. A newer edition speaks for its source, and its places are described as
   it describes them. An older edition, imported afterwards, is stored and
   changes nothing that is published. A file that comes back under a later
   date speaks for its source again. A file whose date is corrected to an
   earlier one is described by the correction; and when an edition lies
   between the two dates, that edition speaks again, with its own
   descriptions of its places.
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
   that comes later, a newest file that no longer makes a statement, a
   file that comes back at a later date, a batch that is read in again, a
   date that is corrected to an earlier one, a source whose newest file
   lists nothing, an area that two sources name,
   an area that takes the name of another source when the last one no
   longer names it), imported in the order of the history with withdrawals
   allowed. A history is a list of readings, and a batch can stand in it
   more than once. Build each history in the tests of the store, from
   public items of the domain; give the same readings to a `MemoryCatalog`;
   and compare every answer of the two catalogs, so that the test holds no
   expected answer of its own. The fixtures of the domain's tests are
   private to that crate and stay so.
9. A value that was stored is read back equal, for each of the five types;
   a value of another shape is an error.
10. **The role of the website is refused** when it selects from a table of
    `core`.
11. **The writing role is refused** when it updates, deletes or truncates
    in any table of `core` that holds a record: one case for each table.
12. `serve` refuses to start: as the keeper; as the owner; when
    `satorom_web` was made an administrator, once for each of the five
    attributes; when `satorom_web` was given a right on the schema `core`,
    and when it was given a right on a table of it without one on the
    schema; when `satorom_web` was made a member of the keeper's role; when
    a migration waits; when the database holds a migration that the program
    does not know; when the database is not encoded in UTF-8.
13. A host that is not local is refused before any connection is made.
    (This test needs no database.)
14. `publication rebuild` on an emptied `pub` gives the same projection as
    before, for each history of test 8.
15. When the database goes away while the website runs, pages answer that
    the site cannot answer and `/readyz` says not ready; when it comes back,
    both recover. The test takes the database away with a relay of its own
    on the machine itself, through which the website connects: the relay
    closes the connections that are open and accepts no new one, and later
    accepts again. It does not stop the container.
16. `import apply` refuses the role of the website and the role of the
    owner, and `db migrate` refuses every role but the owner's. Each refusal
    names the role that is needed and the role that was given, and nothing
    of the address.
17. `db status` on an empty database lists every migration as waiting and
    creates nothing.
18. Two writers do not work at the same time: a second import, of another
    source, waits until the first has ended. And the role of the website
    cannot take the writers' lock.

## Required documentation

- [Running satorom](../../../docs/src/guide/running.md): setting up the
  database (the statements for the roles and the extension), the new
  commands, the setting.
- [Development](../../../docs/src/guide/development.md): the gate `db` and
  what it needs.
- [Requirements](../../../docs/src/project/requirements.md): the state and
  the evidence of FR-106, FR-113, FR-114, QR-S5, QR-M5 and QR-R2.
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

## After the third review (2026-12-29)

**The unit is approved and complete**, on `6424ca1`. What the two sections
below asked for is done; they stay as the record.

Where the third round went beyond their wording, and was right to:

- A test that failed while the run was stopped is run again from its
  beginning, **as often as each failed run had a stop, up to thirty runs**,
  and not "once more" as the section below says. A machine that stays hot
  stops a test again and again, and "a stop of any length, at any moment,
  fails no test" asks for this.
- Any failure in a run with a stop is run again, an assertion too. On a
  machine that stops tests, that can hide a fault that shows only now and
  then. Against this the architect added to the gate tool (unit 01): the
  last lines of a gate name the number of second runs, and on the build
  server, where nothing stops a test, a second run fails the gate.

For whoever writes a test that needs a database or starts the program: the
page for contributors, under "The gate `db`", says how.

One thing is left as a recommendation, with the next change of that file: a
change of the server that cannot be taken back fails the test that made it,
when that test is not failing already, and does not only say so.

## After the second review (2026-12-28)

The second round was conditionally approved on `5618f0a`. Both conditions
of the first round are met, and nothing in the store is asked to change.
What the section below asked for is done; it stays as the record.

**One condition is left, and it is about the tests.** The architect's run
of the gate `db` failed in four tests after the guard had stopped it for
eleven minutes. A third review request, round 3, owes:

1. **A stop of any length, at any moment, fails no test** (finding F3).
   The tests of the built program wait with deadlines of the clock on the
   wall, and the program does too (5 s for a connection, 10 s for a lock).
   The guard stops the tests and the program together. The way is the one
   that the team proposed: something in the test run sees that the process
   was stopped, because a short sleep took far longer than asked; what
   failed while that was so is run once more, and only then.
   - Each second run is said in the output of the test, with its reason.
   - On a machine that never stops a test, nothing is ever run twice: the
     build server must not be able to hide a fault this way.
   - No setting in the program that only tests use.
   - The part that sees a stop has a test of its own.
2. **What a test changes that other tests share is put back also when the
   test fails** (finding F4). Today a test that gives `satorom_web` an
   attribute of an administrator leaves it there when a call in between
   panics, and every later test that starts `serve` fails for it. The same
   holds for the other tests that run alone. The means are the team's.
3. **Evidence**: the gate `db` passes with the tests and the program
   stopped for at least two minutes at each of a login, a start of
   `serve`, a stop of `serve`, and the wait for a lock. How that is
   arranged is the team's choice; the request says what was run.
4. The page for contributors: the paragraph on what a pause can do goes,
   or says what is left.

Place what sees a stop so that unit 08 can use it for its browser.

Not part of this round: the program said that it serves before it listened
for the signal to stop (finding F5). That was a fault of unit 05, and the
architect corrected it with the review; pull `main` first.

Left open on purpose, for the installation in M3: the schema `public` of a
database that was upgraded from an old PostgreSQL, rights on types, and the
rights that everybody has on a new database.

Added to the check of F1 by the team, and accepted: `serve` also refuses a
role of the website that owns the database, that may run a function or use
a sequence in `pub` or `meta`, or that may pass on its right to read.

## After the first review (2026-12-28)

The first round was conditionally approved on `6212488`. A second review
request, round 2, owed:

1. **Finding F1**: the check that the website can change nothing, with its
   tests and its sentence in the running guide. See "`serve` at start".
2. **Acceptance criterion 3**: the trial with the real dataset that the
   architect gave, with the commands and their output.
3. The last line of every gate on the commit of the request.

Changed by the architect with the review, and not yours to do again: the
rule for the name of an area between sources of one date (question 24), in
the reference and in `speaking.rs` and `keeper.rs` together; wording of
the running guide; the pages of the book that called the store planned.

## Prohibited shortcuts

- A statement put together from a value, in any form.
- A rule of publication, or of deriving a condition, in SQL.
- Reading `core` from `PgCatalog`, or giving the web role any right on it,
  "for a join".
- A test that passes when no database is there.
- Giving the writing role a right to update or delete a record because a
  test, or a step of the writer, is easier that way.
- A column or a table in `core` that stores what can be worked out from
  the record: the batch that speaks, a mark on a place.
- A program under test that connects as a superuser, except where the
  test is that it refuses to. A test may use a superuser to arrange its
  case: to make the fresh database, to take a role away, to give a right
  that must be refused.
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

The architect designed this unit without building it. The development team
tried the five points on 2026-12-28, before building:

| Point | Result |
|---|---|
| 1. An image of PostgreSQL 18 with PostGIS 3.7 can be pulled and started without administrative rights | It can: PostgreSQL 18.7 and PostGIS 3.7.0, with rootless `podman` |
| 2. The drivers pass `cargo deny` | They do: `tokio-postgres` 0.7.19, `deadpool-postgres` 0.15.0, `postgres-types` 0.2.15, `serde_json` 1.0.157. Resolved and checked, not compiled |
| 3. `COLLATE "C"` gives the order of the catalog in memory for Japanese sort keys | It does in a database in UTF-8, and not in one in EUC-JP: hence the rule on the encoding. Test 8 decides |
| 4. The build server can give the gate its database | **Open.** The gate starts its own container there. Only the first run on the build server can answer |
| 5. A role without the right to create extensions can use PostGIS once an administrator has created the extension | It can, once the owner's role may create schemas in the database: hence the statement in the message of migration 0001 |

The writers' lock was tried by the development team on 2026-12-28, on
another table of `core` than the one that is used now; see "One writer at
a time".

Not tried by anybody yet: publishing a batch that speaks again from the
record alone, without its file (test 5, its last case). The reference does
it in memory. If the tables as the data model lists them cannot give it,
stop and ask.

## Evidence that the review request owes

- The last line of every gate, with the commit.
- The mapping of fields to columns.
- The versions of the new dependencies and the digest of the image.
- Every message that you worded, and where it is printed.
- How the runner of migrations and the writers keep out of each other's
  way.
- The output of the trial with a real dataset.
- What the first run on the build server showed for point 4.

## When to stop and ask

The cases of the handoff's README, and in particular: if `Catalog` or
`publish` would have to change; if a role needs a right that the page on
roles does not give it; if withdrawal has a case that the RFC does not
decide.
