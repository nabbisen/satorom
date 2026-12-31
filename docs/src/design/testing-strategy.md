# Testing strategy

What is tested, how, and what is not. This page belongs to the
[quality plan](../project/quality-plan.md); the practical side, how to run
the tests, is on the page [Development](../guide/development.md).

## What a test is for

1. **A test states a rule of the design.** It is written in words that a
   reader of the design would recognize, and its name is a sentence:
   `a_source_has_one_voice_and_it_is_its_latest`.
2. **A failing test has two possible meanings**: the code is wrong, or the
   design has to change first. A test is never adjusted to make it pass.
3. **A check that cannot fail proves nothing.** Each of the 22 checks
   of the audit has a test that shows it failing on a page that is broken
   in that way. The checks of the gate script have no tests of their own
   yet: each was tried once by hand on something broken.
4. **Every claim names its evidence.** Three levels are distinguished, and
   no level stands in for a higher one:

| Level | Evidence | Can show | Cannot show |
|---|---|---|---|
| 1 | Rules and state, tested as functions | That a rule is implemented as designed | That a page is usable |
| 2 | Pages rendered in the tests and read as HTML and CSS, without a browser | Structure, languages, labels, contrast of tokens, headers | Layout, focus, what a screen reader says |
| 3 | Pages in a real browser, and people who use them | What a person meets | — |

## Kinds of test

| Kind | States that | Where | State |
|---|---|---|---|
| **Rules** | Each rule of the model holds: how a condition is derived, when values agree, how identifiers are made, what text is kept, what is published | `satorom-domain`, beside each module | Built |
| **Properties** | A rule holds for inputs that nobody thought of. Today: every area code survives the round trip through its six-digit form; the order of statements does not change a condition | `satorom-domain` | Built, for two rules |
| **Adapters** | A file is read as its layout defines: both encodings, both generations of headers, strictness, what is set aside and why | `satorom-import` | Built |
| **Reports as text** | The report of a check reads exactly as documented | `satorom` | Built |
| **Requests in process** | Every route answers as designed: statuses, redirects, headers, errors, languages. The router is called directly; no socket is opened | `satorom-web`: `app/tests.rs`, `guard/tests.rs` | Built |
| **The program as a process** | The built program, started alone in an empty directory with an empty environment, serves the demonstration over a socket from what is compiled into it, writes no file, logs to standard error only, and stops with success when it is told to. A failure is reported on standard error and by the exit status | `satorom`: `tests/process.rs` | Built, for `demo` and for one failure of `import check` |
| **The audit of pages** | Every page of the demonstration and of a place in every state, in every language, passes 22 checks: twenty of accessibility, that it loads nothing from another host, and that it links to the sources | `satorom-web`: `audit` | Built |
| **Checks of the checks** | Each check of the audit fails on a page that is broken in that way | `satorom-web`: `audit/tests.rs` | Built |
| **The stylesheet** | Colors meet their contrast in both themes; the focus is visible; nothing moves; colors are tokens | `satorom-web`: `assets/tests.rs` | Built |
| **The catalogs** | Three languages have the same messages and variables; every kanji of Easy Japanese has a reading; every message is used, and every message used exists | `satorom-web`: `messages/tests.rs`, `view/tests.rs`, `terms/tests.rs` | Built |
| **Hostile input** | Markup inside data is shown as text on every page that shows text from data, in every language; the log holds nothing that a visitor sent; no cookie is set; nothing can be changed over the network | `satorom-web` | Built |
| **Two implementations agree** | The catalog over the database answers every question as the catalog in memory does | `satorom-store`: `catalog/tests.rs`, in the gate `db` | Built |
| **The database** | Migrations apply to an empty database and are checked; importing a file twice changes nothing; a later edition takes away what it no longer lists or states, and only when the operator allows it; the role of the website is refused when it reads a record | `satorom-store`; `satorom`: `tests/db.rs`; in the gate `db` | Built |
| **Rights, tested by refusal** | The website's role is refused when it reads a record; the writing role is refused when it changes anything on record | `satorom-store`: `owner/tests.rs`, in the gate `db` | Built |
| **Rendered pages** | Keyboard order and visible focus; no sideways scrolling at 320 pixels; the size of targets; a second opinion from an established rule set (axe-core); in Chromium, in both themes. Each check has a page that it has to report | `satorom-e2e`, in the gate `e2e` | Built |
| **Rendered pages, further** | Text spacing and enlargement; forced colors; another browser | | Proposed |
| **Real data** | An adapter reads what publishers really publish | By hand, recorded on the page of data sources. The files are not committed | Practiced |
| **Upgrades** | A site of each released version can be upgraded with its data | | Proposed, from the second release |
| **Random input** | An adapter, the parser of manifests and the parser of queries never fail in an uncontrolled way | | Proposed |
| **Changed rules** | When a rule of the domain is altered at random, some test notices | | Proposed |
| **Load** | The targets of response time and page size are met | | Proposed. Nothing is measured today |
| **Every right against every act** | Each capability allows exactly what the table of permissions says, and no more | | Proposed, with accounts (M4) |
| **People** | Users of assistive technology, and readers of Easy Japanese, can do what the site is for | | Proposed. Needs partners |

## Rules for writing tests

- **In its place.** The tests of `foo.rs` are in `foo/tests.rs`. A test
  that needs the built program is in the folder `tests` of its crate. A
  gate refuses a test anywhere else.
- **The same every time.** A test fixes the day wherever a rule depends on
  it, uses no network beyond the machine itself and no file outside the
  repository and its build folder, and does not depend on which tests ran
  before it or beside it. A test that fails sometimes is a defect: it is
  fixed, not run again.
- **Invented data only.** No real dataset and no data about a person is
  committed. The two datasets of the demonstration serve as fixtures, and
  constructed data covers the states that real data does not reach yet, such
  as a dispute.
- **Both directions.** For a rule that refuses something, test what it
  refuses and what it lets pass.
- **A defect gets a test first**, which fails, and then the fix.
- **`unwrap` and `expect` are for tests.** Outside tests a failure is a
  value.

## From a requirement to its test

- The page [Requirements](../project/requirements.md) names, for each
  requirement that is built, the files of the tests that verify it.
- An RFC lists acceptance criteria, and a unit lists the tests that it owes.
- A review request lists the tests that were added and the commands that
  were run, with their results.

A requirement marked *Built* without named evidence is a defect of the
documentation.

## Where tests run

| Place | What runs | Note |
|---|---|---|
| A developer's machine | The gates, through a guard that keeps the machine usable | Linux |
| The build server | The same gates, on every push to `main` and on every pull request | Ubuntu, x86-64. Running since the first push, on 2026-12-28 |
| A database for tests | A throw-away PostgreSQL in a container, for the gate `db` | PostgreSQL 18 with PostGIS 3.7, on a developer's machine and on the build server |
| A browser for tests | Chromium with its driver, for the gate `e2e`. It keeps its sandbox, which a test sees from outside; it can reach the site under test and nothing else | Whatever Chromium the machine has: 159 on a developer's machine and 158 on the build server, on 2026-12-29 |

Only Linux on x86-64 is tested. Nothing in the code is known to depend on
it, and nothing proves that it does not.

**A test never passes by being run again, with one exception that is
counted.** On a developer's machine the guard stops the tests while the
machine is hot, for minutes, and the clocks of the program and of the
database go on. A test that needs a database, a browser or the built
program sees
that it was stopped, and when it failed during a stop it runs again from
its beginning and says so. Nothing else is ever run twice. The gate names
the number of such second runs in its last lines, and on the build server,
where nothing stops a test, one second run fails the gate: the result that
counts cannot come from a second run. See
[The gate `db`](../guide/development.md#the-gate-db).

## The numbers today

As of 2026-12-31: 503 tests. 440 of them need nothing but the repository;
37 need a database, which the gate `db` starts; 26 need a browser, which
the gate `e2e` drives, and are the tests of level 3.

| Crate | Tests |
|---|---|
| `satorom-domain` | 152 |
| `satorom-import` | 67 |
| `satorom-web` | 142 |
| `satorom-store` | 35, of which 23 need a database |
| `satorom` | 66, of which 14 need a database |
| `satorom-e2e` | 37, of which 26 need a browser |
| `satorom-test-support` | 4 |

## Not tested

Stated so that nobody assumes otherwise.

- Any browser but Chromium, any screen reader, any person.
- Speed, size of pages, and behavior under load.
- The program behind a real proxy, and over days of running.
- Any platform other than Linux on x86-64.
- The workflow of the build server itself.
- Whether Easy Japanese is easy.

## For the long run

- **Formats are kept readable.** A sample of every version of the manifest
  and of the vocabulary stays in the tests for good. A later program reads
  it, or refuses it with a reason; it never misreads it.
- **Migrations go forward** and are tested from every released version, with
  data.
- **What a review finds becomes a check.** A barrier found by a person, or
  a defect found in operation, is turned into a test wherever a machine can
  test it. The suite grows from experience, not from a wish for coverage.
- **Restoring a backup is a test** of the operation, done on a calendar. See
  [Operations](../guide/operations.md).
- **An update of a dependency or of the toolchain** passes every gate like
  any other change.
