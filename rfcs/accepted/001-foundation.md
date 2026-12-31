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

- Accounts, contributions, review, issues, organizations: M4 and M5.
- A map inside a page, search by name, routes.
- Any personal data. M1 handles none, and nothing in it needs any.
- A claim of conformance to an accessibility standard.
- Installation and deployment: packaging, TLS, backups, upgrades. That is M3.
- More than one dataset layout.

## 4. Scope

Nine units. The first six were built by the architect; their content is
described by the book and the code. Units 07 and 08 were built by the
development team, and this RFC holds their design. Unit 09 was added on
2026-12-30, by a decision of the owner, when the milestone was checked
before its release: it holds what has to be so before a first version
exists for good.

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
| 09 | Before the first release: a second reader for units 01 to 06; a line at start when other machines can reach the program; released migrations kept as they were released | None new. The review that the quality plan asks of every unit; prepares FR-705 |

## 5. Behavior that people see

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

- `import apply` prints the report of `import check` without its last
  line, which says that nothing was stored, and then two sentences. The
  first says what was recorded, and is one of:
  - `Stored as batch <id>.`
  - `Read in again as batch <id>: this file was imported before with this
    manifest.`

  The second says what speaks for the source afterwards, and is one of:
  - `This batch speaks for its source now.`
  - `This batch spoke for its source already. Nothing that is published has
    changed.`
  - `Batch <id>, as of <date>, speaks for this source as before. Nothing
    that is published has changed.`
  - `Batch <id>, as of <date>, speaks for this source now: it is newer than
    this file as its manifest dates it.`
- **A batch is a file with its manifest, and what was read in last about a
  file holds**
  ([ADR 0013](../../docs/src/adr/0013-a-batch-is-a-file-with-its-manifest.md)).
  A manifest is corrected by importing the file again under the right one:
  a credit line, a license, a date, also a date that moves back.
- **`import apply` takes nothing away silently.** When an import changes
  which batch speaks for a source, and the one that speaks afterwards no
  longer lists places or no longer makes statements that are published, the
  command stores nothing, prints what would leave the public pages, and
  ends with a failure, unless `--allow-withdrawals` is given. It prints:
  how many places would be withdrawn, with the names of the first ten; and
  how many statements would no longer be made about places that both
  batches list, on how many places, with the names of the first ten of
  those. A statement is one attribute of one place; a value that changes is
  not one that is taken away. Names come in the order of the public list.
  A file that is empty, cut off or short of a column therefore cannot empty
  a site by accident.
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
[Data sources and licenses](../../docs/src/reference/data-sources.md),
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
  The operator sets the database up once: the three roles, the PostGIS
  extension, and for the owner's role the right to create schemas in the
  database. A migration that does not find one of them stops with the
  statements to run.
- **A database in UTF-8.** The order of lists rests on it. `db migrate`
  refuses a database in another encoding, and so does every command that
  checks the schema.
- **Local database only.** The program accepts a local socket, `localhost`,
  `127.0.0.1` or `::1`, for every host that the address names, and refuses
  any other host with the sentence that a database on another machine needs
  TLS, which is not supported yet.
- **`serve` checks itself at start**: it is connected as `satorom_web`;
  that role is not an administrator of the database server, is a member of
  no other role, and has no right on the schema `core` or on anything in
  it; it can change nothing, which is to say that it has no right but to
  read on the schemas `pub` and `meta` and on what they hold, no right to
  create a schema in the database, and owns neither the database nor
  anything in the three schemas; the schema is the expected one; the
  projection can be read. What an administrator is, the page on roles
  says. If one check fails, or the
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
  drive Chromium through its WebDriver, `chromedriver`, with a small client
  for the WebDriver protocol that belongs to the test crate.
- **A second opinion.** Every page is examined with axe-core, limited to its
  rules for WCAG 2.0, 2.1 and 2.2 at levels A and AA. axe-core is not
  committed to the repository: the gate downloads one named version, checks
  its SHA-256, and keeps it under `target/`.
- **What only a browser can show**: that no page scrolls sideways in a
  window 320 pixels wide; that the tab key reaches every link and control in
  the order of the document, starting with the skip link, and that each one
  shows its focus; that every link and control outside running text is at
  least 24 by 24 pixels. The last is stricter than WCAG 2.2 on purpose: it
  does not excuse a small target for the space around it.
- **Both themes, two windows.** Everything runs with the light and with the
  dark theme, in a narrow window of 320 by 800 pixels and in a wide one of
  1280 by 800.
- **A new gate, `e2e`.** Like `db`, it is part of the full set of gates and
  of the build server.
- **The browser keeps its sandbox**, on every machine. A browser that runs
  a downloaded script is the last program to run without one. The build
  server's Ubuntu lets a program create a user namespace only when an
  AppArmor profile allows it, and its image brings Chromium without a
  profile, so that the browser ends as soon as it starts. The workflow
  loads a profile that allows that one program that one thing, and then
  starts the browser once to show it. The gate `e2e` starts the browser
  once too, on every machine, before any test, and says in plain words
  what is wrong when it does not start. A test looks from outside the
  browser that the processes which draw pages run under a filter of system
  calls and in a namespace of their own. The gate `rules` refuses, in any
  code or configuration of the repository, a switch that takes the sandbox
  away or weakens it. Not chosen: `--no-sandbox`; lifting
  the restriction for every program of the job; another browser on the
  build server than on a developer's machine. Shown on the build server on
  2026-12-29: with the profile, Chromium starts.
- **What tests of several crates share is a crate of its own**,
  `satorom-test-support`, with nothing but support for tests: today the part
  that sees that a test run was stopped (unit 07, third round). The crates
  whose tests need it have it as a development dependency, and it is no
  part of the program. A file of one crate is not compiled into the tests
  of another by its path once a crate that may not depend on the first
  needs it: that is so for `satorom-e2e`.

### Unit 09: before the first release

A tag cannot be taken back, and a release is never replaced. Three things
are therefore settled before the first one. None changes what the program
does for a visitor.

- **Units 01 to 06 get a second reader.** The architect built them, and
  nobody else had read them when units 07 and 08 were approved. The
  development team reads them against this RFC, the requirements and the
  rules for code, and reports what it finds. The roles are turned round
  for this once: the team finds, and the architect, who wrote the code,
  answers each finding before anything is changed. A finding that is
  accepted is corrected by the team and reviewed by the architect, so that
  every correction has two readers as well.
  - The review has a method, so that it is more than an opinion: for each
    requirement of units 02 to 05, the rule is broken in a copy and the
    test that the page of requirements names has to fail; the commands are
    run as the page on running describes them, by somebody who did not
    write it; each gate is shown to fail when it should; and the code is
    read with a fixed list of questions.
  - It is a review of what is built against what was designed. It does not
    design again: another way of doing the same thing is a recommendation
    at most, and nothing is rewritten for taste.
  - A fault that somebody could use against a site is written only where
    the public cannot read it until it is corrected.
- **The program says when other machines can reach it.** It speaks plain
  HTTP and does not limit requests; a proxy on the same machine is what
  the threat model relies on. When the address that it listens on is not
  an address of the machine itself, the program says so in the log, once,
  at start, at the level of a warning, with what it means and what belongs
  in front. It goes on to serve: a proxy on another machine and a
  container are honest uses, and whether the program should refuse without
  an explicit setting is decided with the proxy, in the design of M3.
  - What is said at start is the result of a function of the address, so
    that it is tested without opening anything to a network. No test
    listens on an address that other machines can reach.
- **A migration that was released stays as it was released.** The store
  already stops when a migration that a database has applied was changed
  afterwards. That protects the database and leaves its operator unable
  to upgrade. From the first release on, the workspace holds a list of the
  released migrations with their checksums, and a test fails when the
  program's migration of that number is missing, renamed or changed. The
  list is empty until the commit of the first release enters `0001`.

**What the second reading changed in the design (2026-12-30).** Three
places where the design said less than it has to. Each is corrected in
unit 09.

- **Every wait on a connection has a limit.** The design named one limit:
  15 seconds for making an answer. A program that waits for anybody must
  bound each of its waits itself. On every connection the program waits
  at most
  - 15 seconds for the whole head of a request, counted from the moment
    it begins to wait for one: when the connection is accepted, and again
    after each answer. A connection on which none has arrived by then is
    closed, whether it sent a part of one or nothing;
  - 15 seconds for its own answer, as before, after which the visitor
    gets the page that says so;
  - 30 seconds from the beginning of a request until the client has taken
    the answer, after which the connection is closed.

  It holds at most 256 connections at a time. Further ones wait until one
  is closed, and the log says so, once each time it begins. A request with
  a body gets its answer; the body is neither read nor waited for. An
  error of accepting a connection is written to the log, once until
  accepting works again, and the program goes on.

  When the program is told to stop, it takes no new connection, answers
  the requests that are under way, and ends after 20 seconds at the most,
  whatever is still open. It then says in the log how many connections it
  closed unfinished, and ends with success.

  These are constants and no settings: settings are designed in M3. They
  are the program's own bounds. The rate of requests stays the proxy's
  (T-04). The program accepts connections itself, with the libraries that
  `axum` is built on, `hyper` and `hyper-util`, which the workspace has
  already: the ready-made server of `axum` offers none of these limits.
  The limits are values that the serving function is given, so that a
  test uses short ones and none waits 15 seconds.
- **The setting of the log is one of four words.** `--log LEVEL` or
  `SATOROM_LOG`, read as every other setting is: `error`, `warn`, `info`
  or `debug`, and `info` when it is not set. Anything else, an empty
  value among it, is refused at start as a wrong argument is, with the
  four words. The setting is no longer handed to the filter language of
  the logging library, in which a word that is no level means something
  else.
- **A file is read up to its limit, whatever the file system says of its
  size.** 64 MiB for a data file, as before, and 1 MiB for a manifest.
  Reading stops at the limit and the file is refused. The size that the
  file system reports is not what decides: a pipe reports none.

**What the rest of the second reading changed in the design
(2026-12-30).** The reading went on through units 01 to 06. Where it
found that the design said too little, or said what is not so, the
design is this from now on. Each point is built in unit 09.

*Reading a list.* The requirement is that nothing is guessed (FR-102).
The library that reads the cells of a file forgives more than that
allows, so the adapter adds three rules of its own.

- **A record lies on one line.** A record with a line break inside a
  cell is set aside, and the reason names the lines of the file that it
  covers. A header row with one refuses the file. The format lets a cell
  in quotation marks run over lines, and a mark that is never closed is
  then a cell that runs to the end of the file: the rows in it would be
  gone without a word. With this rule every line of a file is a record
  that is read, a record that is set aside, or part of one that is set
  aside.
- **A record has as many cells as the header row.** One with more or
  with fewer is set aside, and the reason gives both numbers. A cell too
  many or too few moves every answer after it to another column, and the
  site would state what the publisher did not. There is no exception for
  empty cells at the end: a spreadsheet writes as many for the header.
  A row of nothing but empty cells is passed over, as before.
- **A name of an area is taken only from where its code is.** A list
  names an area in pairs of a code and a name: where the place lies
  (`所在地_全国地方公共団体コード`, `所在地_市区町村`); the body that
  manages it (`全国地方公共団体コード`, `地方公共団体名`); in the older
  layout the municipality (`都道府県コード又は市区町村コード`,
  `市区町村名`). The first of these pairs whose code the row states gives
  the code, as before. The name for it is, in this order: the name in
  the manifest, where the manifest names the same code; the name of the
  pair itself; the name of another pair of the row that states the same
  code. A row that gives a code and no name for it in one of these ways
  is set aside. A name whose pair states no code decides nothing: an
  area is known by its code.

A file whose header row is one cell that holds tabs or semicolons is
refused with the reason that its cells are not separated by commas, and
not with the name of a column that is missing.

Tried on 2026-12-30 against the three published lists that the adapter
read on 2026-12-27, fetched again and measured by a script that does not
use the adapter: in all three every row has as many cells as the header
row, no cell holds a line break, and every row states both codes, equal,
with both names. The rules set aside nothing of them.

*Text.* **A line of text holds at least one letter or digit.** A name
or a credit of characters that nobody can see, or of signs alone, says
nothing. Where the text is required, a record with it is set aside and a
manifest with it is refused; the reason says that the text holds no
letter and no digit, and does not call it missing. **Where a cell may be
empty, such text is read as an empty cell** (changed on 2026-12-30,
after the fifth round: the rule first set the record aside there too).
Lists write `－` for "none" in a reading or an address, and a place must
not be lost for a dash. Nothing is stated by reading it so: no text is
shown. In a column of answers, `有` or `無` or a number, a sign is still
no answer, and the record is set aside as before. Letters and digits are
those of Unicode, so every script counts.

*The manifest and the vocabulary.*

- `format` is read first and by itself. A file of another format is
  refused for its format, whatever else it holds.
- The date is written in quotation marks, as before. A date without them
  is valid in the language of the file and is still refused, with a
  reason that says how it is written: one form for one thing, and
  a second form can be allowed later without breaking a file.
- **The area of a manifest is a municipality.** A code of a whole
  prefecture is refused there, with the reason. In a row such a code
  gives no area, as before.

*The site.*

- **The security headers are on every answer that the site makes**
  (QR-S3). The library answers what is no request by itself (400, 414,
  431), with no body and without them, and nothing in it lets the site
  add them. A test holds that these answers have no body.
- The choice of language follows RFC 9110 in two corners: the name of
  the weight is read in either case, and a language with the weight 0 is
  refused, also by `*`.
- **A line of the log has a bounded length.** The method of a request is
  logged as one of the methods that HTTP names, or as `other`.

*The program.*

- **What a command prints is written through one way, and a failure of
  writing is a failure that the program reports**, with the reason and
  code 1. It does not end in a panic. A command that has changed the
  database says so in that report: whoever reads it must not take the
  change for undone.
- `--listen` refuses what is no IP address with a port by saying that
  form, with an example. A name such as `localhost` is not taken: it can
  stand for several addresses.
- The log holds the color codes of a terminal only when it is written to
  one.

*The words.* **The site says "confirmed" only where somebody looked.**
The date of a statement from a published dataset is the date of the
data; nobody may have looked at the place that day. The label of the
method is "How it is known", `情報を得た方法`, and the page about the
site says in a sentence what the date of a dataset is. The two methods
on site keep their names. Inside the program a statement still confirms
another one that says the same: that word is not shown.

*The tools.* The guard passes on the signal of a terminal that closes,
as it passes on the other two, and the gates end in order on it. The
gates `rules` and `docs` refuse the forms that they were found to pass,
and `rules` names the line.

**Not changed, and known.** A change of how a file is read does not
reach a batch that is on record: the same file under the same manifest
is not read in again (section 7). Until the first release no site has a
record. After it, how a site reads its files again is a question for the
design of M3.

**What the fifth round changed in the design (2026-12-30).**

**The program does not wait for its log, and does not fail with it.**
The log is one more party that the program writes to, and the rule of
this unit holds for it: no wait without a limit.

- Everything that the program writes to the standard error stream after
  its arguments are read, the lines of the log and the last message of a
  failure, is handed to a writer of the program's own. The writer holds
  a bounded number of lines, 1024, and a thread of its own writes them
  to the stream. Handing a line over never waits.
- A line that finds the writer full, or that the stream does not take,
  is lost and counted. The site goes on: a request is answered, and the
  program starts and ends, whether or not a line of the log could be
  written.
- **The log says how many lines are missing, at the place where they are
  missing** (changed on 2026-12-31, after the sixth round: the rule
  first put the notice before the next line that the stream takes,
  wherever the loss was). Lines that the stream did not take are missing
  before the next line that it takes, and the notice stands there. Lines
  that found the writer full are missing after the lines that the writer
  held then: the notice stands before the first line that was handed
  over after them, and where none follows, after the last line that was
  held. A notice in another place would mark a gap where there is none
  and leave the gap unmarked. The notice is one line,
  `satorom: 386 lines of the log are missing here`, at every level of
  the log.
- At its end the program waits at most 2 seconds for the lines that the
  writer holds and for a notice that is still to be written, and then
  ends with the code that it would have ended with. Told to stop, the
  program so ends after 22 seconds at the most: 20 for the requests
  that are under way, and 2 for its log where the stream does not take
  it.
- The message of a panic is a line like any other, and goes through the
  writer.
- The logging library's own report of a line that it could not write is
  switched off: it writes to the same stream.

A constant and no setting, as the other limits are. The writer is built
from the standard library; no package is added.

**What the sixth round changed in the design (2026-12-31).** Beside the
place of the notice, above: **a reason names the column that holds what
it refuses.** A reading or an English name that is refused was reported
under the column of the name, and an address under a column that the
file may not have. The reason of a record that is set aside names the
column of the file from which the text was read, and for an address
that was put together, every column from which it was.

## 7. Data, state and lifecycle

The lifecycles are those of
[Data lifecycle and correlation](../../docs/src/design/data-lifecycle.md).
What unit 07 must implement of them:

**An import is one transaction.** Either everything below happens, or
nothing.

1. The file and the manifest are read as `import check` reads them. A file
   that cannot be read stores nothing.
2. If the batch is not on record, it is stored: what its manifest states,
   the names that it gives to areas, the places that it lists as it
   describes them, its observations, and the records set aside. A place
   that no batch has named before is recorded as a place. If the batch is
   on record, the same file of the same source under a manifest that states
   the same, nothing of it is stored again.
3. **The reading is recorded.** The store numbers the readings in their
   order.
4. **What speaks for the source is worked out**, by the three rules of
   [publication](../../docs/src/design/domain-model.md#publication): what
   was read in last about a file holds for that file; a source speaks
   through its newest file, by the date (`as_of`) of its description and,
   among files of one date, by the number of its reading; everything else
   is history.
5. If another batch speaks for the source than before, and a place that
   was listed is withdrawn by it, or it no longer makes a statement that
   the batch which spoke until now made about a place that both list, the
   whole import is subject to `--allow-withdrawals`. Without it nothing is
   stored, the reading included.
6. If another batch speaks for the source than before, the projection of
   the source is made again from that batch: the source and the places as
   it describes them, and the conditions from its observations. A place
   that it does not list has no row in `pub`. The name of an area is the
   one that the newest of the newest files which name it gives: by the
   date, and between files of one date, that of the source whose key comes
   first. The counts of areas and sources are made again.
7. If the same batch speaks for the source as before, nothing that is
   published changes, whatever was read in.

**The record is never changed.** Every step above inserts into `core`, and
none updates or deletes. The role that writes has no right to. Which batch
speaks, and whether a place is listed, is not stored in `core`: it is
worked out from the record, so there is nothing in it that could disagree
with itself.

**One writer at a time.** An import and a rebuild of the projection wait
for one another, whatever their sources, because areas and counts are
shared between sources. The lock is one that the role of the website
cannot take: that of a table of `core` which has no rows and no other
purpose. No writer works while a migration is applied, and the check of
the schema that a writer makes holds for the whole of its transaction.

**An older edition, imported later**, is stored, and changes nothing that
is published.

**The catalog in memory is the reference.** The rules above are the rules
of [publication](../../docs/src/design/domain-model.md#publication),
which `MemoryCatalog` implements and its tests state. For every history of
imports, `PgCatalog` answers what `MemoryCatalog` answers for the same
readings in the same order.

**The projection holds nothing of its own**, and `publication rebuild`
makes all of it again from the records.

## 8. Compatibility and migration

- Nothing has been released yet. From the first release on, and until
  version 1.0, a release promises one thing: a database of a released
  version is brought to every later version by `satorom db migrate`. A
  migration that was released is never changed, and a test keeps it so
  (unit 09). Commands, settings, the addresses of pages and the formats
  that an operator writes may change from one version to the next, and the
  change log says each such change. The
  [quality plan](../../docs/src/project/quality-plan.md) states this for
  every release.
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
when it updates or deletes anything on record. Unit 08 adds no surface: its
crate is not part of the program.

No personal data is handled by M1. A change that would add any is outside
this RFC.

## 10. Operational considerations

- Settings come from the environment: `SATOROM_LISTEN`, `SATOROM_LOG`,
  `SATOROM_DATABASE_URL`. The first two can be given as arguments as
  well, `--listen` and `--log`. A value that a setting does not know is
  refused at start.
- The program bounds every wait on a connection, and its own end: section
  6, unit 09.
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
  passed; the gate `db` starts a database in a container of its own, on a
  developer's machine and on the build server alike, and runs them. They
  include: the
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
| A WebDriver client of our own in the test crate | The crates `fantoccini` and `thirtyfour` | When the development team tried them on 2026-12-28, the first could not be had without a dependency under a security advisory, and an exception in a gate is not made for convenience; the second brings a large tree of dependencies for the few calls that the checks need. The protocol is a standard over HTTP and JSON |
| A batch is a file with its manifest | A batch is a file | A file that a publisher puts up again, and a manifest that an operator corrects, could not be imported ([ADR 0013](../../docs/src/adr/0013-a-batch-is-a-file-with-its-manifest.md)) |
| The record is only ever added to: each batch keeps how it describes its places and its source, and every reading is recorded | One row for each place and each source, described again by each import, and a mark for the newest batch | A correction can make an earlier edition speak again, and the store has to be able to publish it without the file at hand. A row that is described again has lost what the earlier edition said. And a role that may update nothing cannot be misused to change a record |
| What was read in last about a file holds | The later date decides between two batches of one file | A date that was typed too late could never be corrected: the wrong batch would have spoken until the publisher's next edition, and the site would have shown data as fresher than it is |
| Between sources of one date, the key of the source decides the name of an area | The file that was read in last decides, as it does within one source | Reading in again a batch that speaks already would then change a name on the public pages, although every source says what it said. Found by the development team while building unit 07 |
| The names of areas are kept for each batch | One row for each area, described again by each import | Areas are shared between sources. When the source that named an area last no longer names it, the name that another source gives has to be there still |
| axe-core downloaded and checked | Committing it | The repository holds only what is ours |

## 13. Risks and unresolved questions

| Risk or question | Handling |
|---|---|
| The rules that derive a condition have met no real dispute: every place has one source | They are tested with constructed data. A pilot has to calibrate them |
| A place that a source no longer lists is hidden, although people may know it | Right for M1, where no person has contributed. To be revisited in the RFC of contributions |
| Whether injecting axe-core works under the policy of the pages, which allows no script | It does: tried by the development team on 2026-12-28, in both themes, with the inline script of a page still refused |
| Reading a batch in again can change what is published: among files of one date the one that was read in last speaks, and the last reading of a file takes back its other descriptions | It is what makes a mistake correctable. The command says each time what speaks for the source afterwards, and takes nothing away without `--allow-withdrawals` |
| A site shows sizes of text that depend on the fonts of the machine, so a check of sizes can pass on one machine and fail on another | The gate prints the fonts that the browser used. A difference between the machines is a finding about the page, which should not depend on a font |
| Whether `chromedriver` and the database image behave on the build server as on the developer's machine | Not tried. Each unit tries it in its first step |
| Opening hours are not read | Deferred. A wrong reading would send somebody to a closed door |
| A statement that the newest edition no longer makes disappears from the public pages, although the fact may still hold | The program cannot tell a retraction from an omission, and "not known" is the answer that sends nobody to a facility that is gone. The operator sees the number before it happens and has to allow it. The statement stays on record; whether to show such history is an open question |
| No command takes a batch or a source down again | For M1 an operator makes the database again from the files that stay. A command for it is planned with operations, and the RFC of contributions decides what withdrawal means once people have contributed |
| Roles belong to a database server, so two sites on one server would share the three roles | Operators are told to give each site a database server of its own |
| Forced colors and overridden text spacing are not checked by unit 08 | Deferred to a later unit, and listed as not checked on the page about accessibility |
| The roadmap was approved after this RFC was accepted | The owner approved it on 2026-12-28 with M1 as it stands here. Nothing in this RFC had to change |

## 14. Acceptance criteria

M1 is accepted when:

1. units 07 to 09 are approved by review and on `main`, and units 01 to 06
   have been reviewed by somebody who did not build them (unit 09), with
   every finding answered;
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
- Unit 09 is built by the development team. In units 01 to 06 it changes
  nothing before the architect has answered the finding that the change
  corrects.

## 16. Release implications

M1 ends with release 0.1.0, the first. It is a release for operators who
want to try the platform with open data. It is not for a public site: it
has no packaging, no limit of rate and no review by anybody outside the
project. The owner decides the release. How a release is made, and what it
promises, is in the
[quality plan](../../docs/src/project/quality-plan.md); the owner
authorized both on 2026-12-30, with unit 09 before the first tag.
