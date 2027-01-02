# Handoff of RFC 003 — Operate

The companion of [RFC 003](../../accepted/003-operate.md): how its design is
built and verified, unit by unit. The RFC decides; this handoff carries out.
Where the two disagree, the RFC is right and this handoff has a defect.

**This handoff is the assignment.** Whoever builds a unit works from three
things as they stand on `main`: the RFC, this page, and the file of the
unit. What a builder needs and does not find there is a question in
[questions.md](./questions.md), and an answer that changes how a unit is
built is written here or into the RFC.

## The units

| Unit | Title | Built by | Needs | State |
|---|---|---|---|---|
| [01](./01-nothing-to-set.md) | Nothing to set: the database at the local socket, the role from the command, refusals in plain words | Development team | Nothing | **Complete**, approved on 2027-01-01 in its third round, on `3e3bea1`. One thing is not proven and is said in the unit's file: why one test failed once on the build server. The weakness that fits it is gone |
| [02](./02-reading-again-and-sources.md) | Reading again, and sources: the rules of reading and their number, the second change of the tables, `source list`, `withdraw`, `republish` | Development team | Release 0.1.0, which exists since 2026-12-31 | File written on 2027-01-02. Not begun: it follows unit 06 |
| [03](./03-knowing-the-state.md) | Knowing the state: `check`, `publication status`, `db status`, and sessions that say which program holds them | Development team | Unit 02 | File written on 2027-01-02, before unit 02 was built: it is read again against unit 02 as built before it is given out. Not begun |
| 04 | PostgreSQL 17 and 18 in the gate `db`, and the upgrade from every release | Development team | Release 0.1.0, which exists since 2026-12-31 | File not written yet |
| 05 | The service, the proxy, and the gate `install` | Development team | Units 01 to 03 | File not written yet |
| [06](./06-releases-that-can-be-trusted.md) | Releases that can be trusted: the archives, the list of contents, the workflow of a release, a rehearsal | Development team | Nothing | **Being built.** Round 1 was reviewed on 2027-01-02, on `3127606`: the thirteen points of the first reading are built, and the workflow was read before it signs. Three points are added (14 to 16, in the unit's file). The workflow may sign with point 14 built, as the unit's file says, and the rehearsal is next. The owner gave the word for the rehearsals of this unit on 2027-01-01, and allowed the repository to keep the notice of the C library |
| 07 | Capacity: the size of a page as a test, the times measured | Development team | Unit 06: what is measured is the program as a release builds it | File not written yet |
| 08 | The operator's guide in English and Japanese; the threat model of the deployment | Architect | Unit 05, side by side | Not begun |
| 09 | The trial by somebody who did not write the guide; then the release | Architect, with a person whom the owner finds | Units 01 to 08 | Not begun |

**Order.** One unit at a time. Unit 01 is complete. Release 0.1.0 exists since
2026-12-31, so nothing waits for it any more, and the order is that of the
numbers. A unit is never begun without its file: where the file of the
next unit is not written yet, a later unit that has its file and needs
nothing of the missing ones is built first. Today that is unit 06, and
unit 02, which has its file since 2027-01-02, follows it. A unit starts
when the owner says so, from the newest commit of `main`.

**Kept for later units,** so that it is not lost before their files are
written:

- Unit 05: its gate runs a printed line to type through `sudo` for real,
  with and without `SATOROM_DATABASE_URL`. Until then that the line works
  rests on one trial by hand.
- Unit 07: the words for a request that finds no free connection to the
  database in time. Today they say that the program cannot connect.
- Unit 08: how an operator verifies an archive. The command needs `gh` in
  release 2.102.0 or later and a sign-in to GitHub; Debian 13 packages
  2.46.0, which does not have the command. The guide says where the
  operator verifies and with what, and the gate `docs` holds that its
  commands are those of the archive's `README.txt`.

The file of a unit is written by the architect before the unit is given
out, and not earlier than it can be exact: a unit file names messages word
for word, and those of a later unit depend on what the earlier ones became.
Where a file is written before a unit that it needs is built, it says so at
its head, and it is read again against that unit before it is given out.

## What holds for every unit

The rules of the [handoff of RFC 001](../001-foundation/README.md) hold here
as they stand there, under "What holds for every unit" and "How the work
reaches `main`": read first; build what the unit names and nothing else;
the design is not yours to change; no lint switched off; tests state the
design; documentation in the same unit; evidence, with nothing reported as
passed that was not run; the repository is public; heavy runs through the
guard, one at a time, and a container tool never through it; every gate
before a push; whoever pushes watches the build server to the end.

Added for this RFC:

1. **A message is part of the design.** Where a unit file gives the words
   of a message, those are the words. Where you think that other words are
   clearer, ask; do not change them by yourself. Where a unit file gives no
   words for something that the program has to say, that is a question.
2. **What is said to an operator** says what is wrong, then what to do, and
   gives the line to type where there is one. It never shows the database's
   own words alone, and never a password. A text that came from outside is
   shown between quotation marks, with every character that could move or
   hide text on a screen written out, and nothing of it dropped.
3. **The first migration is not touched.** `0001_schema.sql` stays byte for
   byte what it is. Only unit 02 adds a migration.
4. **No unit changes a workflow of the build server** but unit 06, and what
   unit 06 needs of the settings of the repository goes to the owner first,
   as a question.
5. **Nobody tags, and nobody publishes a release.**
6. **A fault that somebody could use against a site** is written in the
   review request only. It is named in no commit message, no committed file
   and no question of this handoff before it is corrected.
7. **No test listens where other machines can reach.** Not for a moment,
   and not with invented data. What a unit has to show about such an
   address is shown without a listener.
8. **Each rule is broken on purpose once.** For every required test, the
   review request names how the rule was broken and that the test failed
   then.

## What the review looks at

The architect reviews each unit by running it, not by reading alone: the
gates on the commit that is handed in; each message of the unit brought
about by hand; each refusal tried with what an operator would really type
wrongly. A unit is complete when its review says "approved", and what lasts
of a review is written into the table above.
