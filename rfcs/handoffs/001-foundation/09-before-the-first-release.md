# Unit 001/09 — Before the first release

**RFC.** [RFC 001](../../accepted/001-foundation.md), section 6 "Unit 09",
and sections 8, 14 and 15.
**Requirements.** None new. Part 1 is the review that the
[quality plan](../../../docs/src/project/quality-plan.md) asks of every
unit, for the six that never had one. Part 3 prepares FR-705.
**Depends on.** Units 01 to 08, which are on `main`.

## After the third review (2026-12-30)

**The corrections of the third round are approved.** They are on `main`
at `39e098c`. The unit is not complete: part 1 goes on.

**What the four findings were**, now that they are corrected. All four
were in units that the architect built and nobody else had read:

| | Class | What was so | Corrected by |
|---|---|---|---|
| F1 | Fault | A connection that sent half a request, or nothing, was waited on without a limit. One such connection kept the program from ending when it was told to, and a few dozen silent ones could use up what the program may hold open | Every wait on a connection has a limit, and so has the end (`4395cc0`) |
| F2 | Fault | A setting of the log that was no level switched the log off, failures included, without a word | One of four words, or refused at start (`7fa1103`) |
| F3 | Fault | A data file or a manifest that is no ordinary file was read without a limit | Read up to its limit (`6d1f822`, `39e098c`) |
| F4 | Unclear | The page on running gave one of two reasons for a column that appears as "not stated" | Both reasons (`38455b2`) |

**Two limits are accepted and recorded**, on the page of open questions,
for the design of M3: a wrong setting is refused with a message that
names the argument also when the value came from the environment; and
where the program may open fewer files than it holds connections, its
bound on connections does not protect it.

**Next, in this order.**

1. **One commit: the program is built from nothing that it does not
   use.** Your two open points, both accepted:
   - The workspace names for `hyper` what every user of it needs. The
     client of HTTP is asked for by the crate that is a client,
     `satorom-e2e`, and no longer by the workspace.
   - The feature `env-filter` of `tracing-subscriber` goes: nothing uses
     it.

   `Cargo.toml`, the manifests of the crates that this touches and
   `Cargo.lock` are yours for this commit. Evidence: `cargo tree -p
   satorom --edges features,normal` before and after, for `hyper` and for
   `tracing-subscriber`; the packages that leave `Cargo.lock`, by name,
   or that none does; every gate.
2. **Part 1 goes on** where your table of the first request ends: 1a, the
   rest of 1b, 1c, the rest of 1d. The code that the third round wrote
   is part of what you read. Its findings come in a fourth request. The
   rule for a fault that could be used against a site holds as before.

## After the first review (2026-12-30)

Two requests came in: part 1, stopped at its first findings as the unit
asks, and parts 2 and 3.

**Parts 2 and 3 are approved.** They are on `main` at `4f7784f`, and
nothing is asked of them.

**Part 1 stays open, and stopping was right.** Four findings are
answered: all four are accepted. The architect's answers, with what each
finding is, are in the review, and stay there until the corrections are
on `main`. The design was changed first: RFC 001, section 6, "What the
second reading changed in the design".

**The third round owes the corrections, before part 1 goes on.** In this
order, each a commit of its own, each with tests that fail without it:

1. **Every wait on a connection has a limit** (finding F1). As the RFC
   says it, limit by limit. In `serving.rs`: the program accepts
   connections itself.
   - `hyper` and `hyper-util` become direct dependencies of the program,
     with the features that a server needs. **`Cargo.lock` gains no
     package.** If it would, stop and ask.
   - HTTP/1.1 only, as today.
   - The limits are one value that `serve` is given; `demo` and `serve`
     give the constants of the RFC.
   - Tests, with short limits, and none that waits for a constant of the
     RFC. Each of these is closed or ended within its limit: a connection
     that sends nothing; one that sends half a head; one that is kept
     open after an answer; one whose client does not take a large answer.
     A request with a body is answered and not waited for. With the most
     connections open, a further client is answered once one of them is
     closed, and the log has said so once. Told to stop with half a head
     on a connection, the program ends within the limit of its end, with
     success, and says how many connections it closed unfinished; with
     only silent connections it ends at once, as it does today.
   - A test that depends on time is run again when the process was
     stopped during it: `satorom-test-support` is there for that.
2. **The setting of the log is one of four words** (finding F2). `--log`
   or `SATOROM_LOG`, on every command, refused like a wrong argument.
   Tests with the built program: each of the four words is accepted and
   shows what it should; `warning`, `verbose`, an empty value and the
   name of a part of the program are each refused, and the message names
   the four words.
3. **A file is read up to its limit** (finding F3, which you saw and the
   architect ran: both files can be read without an end). In `check.rs`,
   for `import check` and `import apply` alike. Tests: a data file of one
   byte more than the limit and a manifest of one byte more than its
   limit are refused; so is each when it comes through a pipe, where the
   file system reports no size; a file of exactly the limit is read.
   The limit of the test is not 64 MiB of real data: the reading function
   is given its limit.
4. **The sentence of the page on running** about a column that appears as
   "not stated" for every place (finding F4): it says both reasons, not
   recognized, or recognized and empty in every row.
5. **Documentation:** the page on running says the limits of a
   connection, what happens at the end and after how long, and `--log`
   with its four words; the change log says each of the three for an
   operator.

**Evidence that the third request owes, besides the usual:** the probes
that showed finding F1, run again against the new program, with what they
show now; and the same for F2 and F3.

**Then part 1 goes on** where your table ends: 1a, the rest of 1b, 1c,
the rest of 1d. Its findings come in a fourth request. The rule for a
fault that could be used against a site holds as before.

**Not yours:** the requirement QR-R1 and the threats T-04, T-09 and T-10
of the threat model. They are the architect's and follow the third
round.

## Purpose

A tag cannot be taken back, and a release is never replaced. When this
unit is done, three things are so before the first one:

1. units 01 to 06 have been read by somebody who did not write them, and
   every finding has an answer;
2. the program says, at the moment when an operator does it, that other
   machines can reach it and what that means;
3. a change of the tables that was released cannot be edited later without
   a test failing.

Nothing of this changes what a visitor sees.

## Background

The architect built units 01 to 06 as the foundation. The handoff has said
since then that nobody else has reviewed them. Units 07 and 08 went
through three rounds each, and the one fault of the program that was found
in that time was in unit 05: it showed only when the tests of unit 07 ran
against it. That is why a second reader is asked for, and not as a
formality.

**The roles are turned round in part 1.** You find; the architect, who
wrote the code, answers. In parts 2 and 3 they are as always: you build,
the architect reviews.

Read:

1. RFC 001, whole. Sections 5 and 7 say what the program does; section 6,
   "Unit 09", is the design of this unit.
2. [Requirements](../../../docs/src/project/requirements.md): the tables of
   M1 and of the quality requirements, with their column "Verified by".
3. [Domain model](../../../docs/src/design/domain-model.md) and
   [Threat model](../../../docs/src/design/security.md), T-01 to T-14.
4. [Running](../../../docs/src/guide/running.md) and
   [Development](../../../docs/src/guide/development.md).
5. The quality plan, "After code: review": what a finding states.

## What changes

- **Part 2:** `crates/satorom/src/serving.rs` and its tests;
  `docs/src/guide/running.md`.
- **After the first review, besides:** `crates/satorom/src/main.rs` and
  `check.rs` with their tests, the tests of the built program, the two
  manifests `Cargo.toml` and `crates/satorom/Cargo.toml` for the direct
  dependencies that step 1 names, and `Cargo.lock` if it changes without
  gaining a package.
- **Part 3:** `crates/satorom-store/src/schema.rs` and its tests.
- `CHANGELOG.md`, for parts 2 and 3.
- **Part 1, in the first round: nothing.** It is a report. In the second
  round: what the architect's answers name, and nothing else.

## What does not change

- Units 07 and 08: `satorom-store` but for part 3, `database.rs` of the
  program, `satorom-e2e`, `satorom-test-support`, the gates `db` and
  `e2e`. They were reviewed. A fault that you meet there by the way is a
  note in your review request.
- The design. Part 1 holds what is built against what was designed. Where
  you think that the design itself is wrong, that is one line under
  "Recommendations", and no change.
- Any code of units 01 to 06, before the architect has answered the
  finding that the change corrects.

## Required implementation

### Part 1: a second reading of units 01 to 06

Four pieces of work. Each has a method, so that the result is more than an
opinion. Work in a copy of the repository that is never pushed, as in the
rounds before, and take every breakage out again.

**1a. Does each test state its rule?** For each of these requirements,
take the tests that the page of requirements names in "Verified by":
FR-101 to FR-112; QR-A1, QR-A4, QR-A5; QR-P2, QR-P3, QR-P5; QR-S2, QR-S3;
QR-R1, QR-R2; QR-M4.

- Read the requirement and the tests. Do the tests say what the
  requirement says, or less?
- Break the rule in the code, in the copy: the smallest change that makes
  the program do what the requirement forbids. Run the tests of that
  crate. **A test has to fail.** Record the change in one line, and which
  test failed, or that none did.
- A requirement whose rule can be broken without a test failing is a
  finding of the class *gap in tests*.

**1b. Is the page on running true?** Do what
[Running](../../../docs/src/guide/running.md) says for the demonstration
and for the check of a dataset, in order, from a fresh checkout, as
somebody who did not write it. Then do it wrong on purpose: a file that is
not there, a manifest with an unknown license, one with a date in the
future, a data file in another encoding, a data file that is no table, an
address that cannot be listened on, a setting of the log that means
nothing. For each: is the message true, does it say what to do, and could
an operator misunderstand it? The part of the page on the database was
tried in unit 07 and is not yours.

**1c. Does each gate fail when it should?** For `fmt`, `clippy`, `test`,
`docs` and for each rule of `rules` that the page on development lists:
one breakage in the copy, and the gate has to fail and to name the place.
`deny`, `db` and `e2e` are not yours.

**1d. Reading.** Read the code that is not a test of `satorom-domain`,
`satorom-import`, `satorom-web`, and of the program `main.rs`, `demo.rs`,
`check.rs` and `serving.rs`; and `tools/gate.py` and `tools/heavy.py`.
About 9,000 lines. Read with these questions, and no others:

1. Can anything from outside, a file, a manifest, a request, a setting, an
   argument, make the program fail in an uncontrolled way, wait for ever,
   or take memory without a limit?
2. Is a failure dropped, or reported as a success?
3. Does a value from outside reach a page, a header, the log or the name
   of a file without having been parsed into a type or escaped?
4. Does "not known" become "no" anywhere? Is anything given a score?
5. Does an item do what its name and its documentation say? Could its
   name be misunderstood?
6. Is a rule of the page on development broken?
7. Does a message of the site mean the same in Japanese, in Easy Japanese
   and in English? Say with each such finding that a model read it, not a
   native reader.

**What a finding is.** One of three classes:

| Class | Is |
|---|---|
| *Fault* | The program does something else than the RFC, a requirement or its own documentation says |
| *Gap in tests* | A rule can be broken without a test failing |
| *Unclear* | A name, a message or a sentence of a page that a reader can misunderstand, with the reading that you think is wrong |

What is not a finding: another way of writing the same thing; a pattern
that you like better; anything about units 07 and 08.

Each finding states: a number; the class; the file and line; what is so;
why it matters; **how you know it, ran or read**; and what you would
change. Findings go into the review request, under a heading of their own.

**A fault that somebody could use against a site** is written in the
review request only. It is named in no commit message, no committed file
and no question in the handoff before it is corrected.

**Then the architect answers each finding:** accepted, to be corrected by
you in the second round with a test that fails without the correction;
accepted, corrected by a change of the design first; or not accepted,
with the reason. The answers come in this file, under "After the first
review".

### Part 2: the program says when other machines can reach it

In `serving.rs`. When the address that the program listens on is not an
address of the machine itself, it writes one line more to the log, once,
straight after the line that says what is served, at the level of a
warning:

```text
this address can be reached from other machines. The program speaks plain HTTP and does not limit requests: a site that others use needs a proxy with TLS in front of it
```

- "An address of the machine itself" is a loopback address: `127.0.0.0/8`
  and `::1`, and the same written as IPv4 inside IPv6. Every other address
  gets the line, `0.0.0.0` and `::` among them.
- It is judged from the address that the listener really has, not from
  what was asked for.
- The program serves as before. Nothing is refused.
- For `demo` and for `serve` alike: both go through `serving::serve`.
- **What is said at start is the result of one function of the address**,
  and `serve` writes what that function returns and nothing of its own.
  So the function is tested, and no test has to listen on an open
  address.

### Part 3: a migration that was released stays as it was released

In `schema.rs` of the store.

- A list of the released migrations: for each, the release, the number,
  the name and the checksum, as `Migration::checksum` gives it. **In this
  unit the list is empty.** The commit of the first release, which is the
  architect's, enters `0001`. A comment at the list says exactly what such
  a commit adds.
- A function that holds the migrations of the program against such a list
  and returns, in words, what is wrong: a released migration that is
  missing, that has another name, or that has another checksum. Each
  sentence names the release and the migration.
- It is a function of two lists, so that it is tested with lists that the
  test makes up.

## Required tests

- **Part 2.** Loopback addresses of both families, and IPv4 loopback
  written inside IPv6, give the line that says what is served and no
  other. `0.0.0.0`, `::`, `192.0.2.1` and `2001:db8::1` give the warning
  as well, once, after it, with the words above.
- **Part 3.** With made-up lists: a migration that is as released gives
  nothing; one that is missing, one that is renamed and one whose text
  changed are each reported, naming the release and the migration. And
  one test over the real lists: no released migration has changed.
- **Part 1, second round.** Each correction has a test that fails without
  it. For a *gap in tests*, the test is the correction.

## Required documentation

- `docs/src/guide/running.md`: where it says that the demonstration is not
  meant for the internet, what the program now says by itself and when.
- `CHANGELOG.md`, under "Unreleased": parts 2 and 3, for an operator.
- Nothing else. The threat model and the requirements are the
  architect's, and follow the review.

## Acceptance criteria

1. The review request holds, for part 1: a table of 1a with one row for
   each requirement named there; what was done and found in 1b and 1c;
   the findings of 1a to 1d in the form above. "Nothing found" is a
   result, and is said for each piece of work by itself.
2. Parts 2 and 3 do what this file says, with the tests named.
3. Every gate passes on the build server on the commit that is named.
4. After the second round: every finding that the architect accepted is
   corrected, with its test.

## Prohibited shortcuts

- Changing code of units 01 to 06 in the first round, however small the
  correction looks.
- Reporting a breakage as tried that was not run. "Read, not run" is an
  honest entry in the table of 1a; say why it could not be run.
- Leaving a breakage in. Before the review request is written,
  `git status` of the pushed work shows nothing of part 1.
- Rewriting for taste, and reporting taste as a finding.
- A test that listens on an address which other machines can reach.
- Putting `0001` into the list of released migrations. Nothing has been
  released.

## Boundaries in the code

- Part 2 adds no dependency and changes no other file of the program.
- Part 3 stays inside `satorom-store`, and adds nothing to what the crate
  offers to others.

## Compatibility

Nothing changes for a visitor or for a database. An operator who listens
on another address than the machine itself sees one line more in the log.

## Security

- Part 2 answers T-09 of the threat model with something that the program
  does, where there were only words in other places.
- Part 3 keeps the promise that a release makes about its database.
- Part 1 may find a fault that matters for security. See above for where
  it is written, and where not.

## Known risks, and what was not tried

- Part 1 can find much. That is its purpose, and it is better known
  before a tag than after. It can also find little: then say what was
  done, so that "little" can be believed.
- A model reads the Japanese messages. It can miss what a native reader
  sees at once, and it can object to what is fine. People read them in
  milestone M2.
- Whether the program should refuse an open address without an explicit
  setting is not decided here. It belongs to the design of M3.

## Evidence that the review request owes

- The table of 1a: requirement, the change that broke the rule, the test
  that failed, or "none".
- For 1b and 1c: each thing tried, and what the program or the gate said.
- The findings.
- For parts 2 and 3: the gates on your machine and on the build server,
  as always. For part 3 besides: the real list with a made-up entry for
  `0001` and a wrong checksum makes the test fail; taken out again.

## When to stop and ask

- You find a fault that somebody could use against a site. Stop part 1,
  write it into the review request, and hand that in at once, with what
  you have.
- A breakage of 1a cannot be made without changing more than a few lines:
  the rule may not be where the page of requirements says. Say so in the
  table and go on.
- The words of part 2 do not fit what you find in the code.
- Part 1 grows beyond what you can report well in one round. Hand in what
  is done, piece by piece, and say what is left.
