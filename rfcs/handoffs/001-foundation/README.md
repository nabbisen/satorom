# Handoff of RFC 001 — Foundation

The companion of [RFC 001](../../done/001-foundation.md): how its design
is built and verified, unit by unit. The RFC decides; this handoff carries
out. Where the two disagree, the RFC is right and this handoff has a defect.

**RFC 001 is built and released**, as 0.1.0 on 2026-12-31. This page is kept
as the record of how it was built, and its rules for every unit are those
that the handoffs of the later RFCs point to.

**This handoff is the assignment.** Whoever builds a unit works from three
things as they stand on `main`: the RFC, this page, and the file of the
unit. What a builder needs and does not find there is a question to the
architect, and an answer that changes how a unit is built is written here
or into the RFC, not kept in a note beside the work.

## The units

| Unit | Title | Built by | State | Review |
|---|---|---|---|---|
| 01 | Workspace, lints, gates, build server | Architect | On `main` | Second reading in unit 09: every gate broken on purpose, the two scripts read |
| 02 | `satorom-domain` | Architect | On `main` | Second reading in unit 09: its rules broken on purpose, its code read |
| 03 | `satorom-import` | Architect | On `main` | Second reading in unit 09: its rules broken on purpose, its code read, used wrongly. Tried with three real files, again after the corrections |
| 04 | `satorom-web` | Architect | On `main` | Second reading in unit 09: its rules broken on purpose, its code and its messages read. Every kind of page is checked in a browser by unit 08 |
| 05 | `satorom` (the program) | Architect | On `main` | Second reading in unit 09: its code read, run from a fresh checkout by the guide, used wrongly |
| 06 | The book, the RFC process, the decision records | Architect | On `main` | Second reading in unit 09 of the guide on running, which was followed from a fresh checkout. **The other pages of the book have had no second reader** |
| [07](./07-store.md) | `satorom-store`: PostgreSQL, the projection, database roles | Development team | **Complete.** On `main` at `6424ca1` (2026-12-29) | Round 1, 2026-12-28, on `6212488`: conditionally approved. Round 2, 2026-12-28, on `5618f0a`: **conditionally approved**. Both conditions of round 1 are met: the website can change nothing, and the list of a real municipality was imported and served. One condition was left, on the tests (findings F3 and F4). Round 3, 2026-12-29, on `6424ca1`: **approved**. No stop of the test run fails a test, and what a test changes on the server is taken back when it fails |
| [08](./08-rendered-pages.md) | Checks of rendered pages in a browser | Development team | **Complete.** On `main` at `8f2754f` (2026-12-29) | Round 1, 2026-12-29, on `1eddaf8`: conditionally approved. Round 2, 2026-12-29, on `3bed063`: conditionally approved. Round 3, 2026-12-29, on `8f2754f`: **approved**. The end of a browser looks again until nothing of it is left, and nothing was left after stops of minutes |
| [09](./09-before-the-first-release.md) | Before the first release: a second reading of units 01 to 06; a line at start when other machines can reach the program; released migrations kept | Development team | **Complete.** On `main` at `5238f48` (2026-12-31). The second reading brought 33 findings and its corrections three more; all are corrected | Seven rounds, 2026-12-30 to 2026-12-31. Round 7, on `5238f48`: **approved**, and the unit with it |

Units 01 to 06 have no file of their own: they were built together as the
foundation, and the book, the change log and the code describe them. The
honest state of their review is in the table: **the architect built them and
nobody else has reviewed them.** A reader who finds a defect in them finds
it for the first time, and a question about them is welcome. Unit 09 gives
them their second reader, before the first release.

Order: 07, then 08, then 09, one at a time. Unit 08 does not depend on 07.
A unit starts when the owner says so, from the newest commit of `main`.

## What holds for every unit

1. **Read first**: RFC 001; the file of your unit; the page
   [Development](../../../docs/src/guide/development.md); the pages of the
   book that your unit names.
2. **Build what the unit names, and nothing else.** A unit lists what
   changes and what does not. An improvement outside the unit is a note in
   your review request, not a change.
3. **The design is not yours to change.** You do not change, by yourself:
   the pages under `docs/src/design/`, `docs/src/project/` and
   `docs/src/adr/`; anything under `rfcs/`; `ROADMAP.md`; the gates and
   workflows under `tools/` and `.github/`; the lints of the workspace,
   `clippy.toml` and `deny.toml`. A unit says where one of these is yours.
   The documentation that a unit asks of you is yours to write.
4. **No lint is switched off.** No `#[allow]`. An `#[expect]` with its reason
   only where a unit names the place. Where a lint or a check stands in your
   way, that is a question.
5. **Tests state the design.** Each required test is a sentence of the RFC or
   of the unit. Do not weaken a test, a check of the audit or a gate to make
   work pass.
6. **Documentation in the same unit.** Correct every page that your unit
   makes untrue, and say in the change log what the unit brought.
7. **Evidence.** Hand in a review request in the form of
   [the template](../../templates/review-request.md). Report exactly what you
   ran, on which commit, and what you did not run. Nothing is reported as
   passed that was not executed.
8. **The repository is public.** No real dataset, no data about a person, no
   secret, no name of a machine, no path of a home directory.
9. **Heavy runs** go through the guard, one at a time. See the page for
   contributors. A container tool never runs through the guard: paused, it
   keeps a lock that other work on the machine waits for.

## How the work reaches `main`

Everybody in the team shares one branch, `main`: the owner schedules the
work so that no two workers change the repository at the same time. The
owner confirmed this for units 07 and 08 on 2026-12-28. It is looked at
again when somebody runs a site from this repository.

1. **Commit in steps that each leave `main` working.** Every commit that is
   pushed passes the gates.
2. **Run every gate before you push**, on the commit that you push:
   `python3 tools/gate.py`, and the gate of your unit.
3. **Whoever pushes watches the build server** until the runs of that
   commit have ended. A red `main` is that person's only work until it is
   green again: correct it, or revert the commit.
4. **Review follows integration.** A unit that is on `main` is not approved
   until its review says so, and the table above says which it is. Nothing
   is released from `main` before every unit of the milestone is approved.
5. **A branch where it earns its place**: when a change cannot be made in
   steps that each leave `main` working, or when the work may be thrown
   away. Say so in the review request.
6. **History is never rewritten, and a push is never forced.**
7. **A commit says what changed and why**, in sentences, in English.

## Not part of any unit

Not done by whoever builds a unit, whichever document seems to ask for it:
creating a tag or a release; publishing a crate; changing a setting of the
repository or of the build server's host; deleting a branch on the host;
using a service outside the project that the owner has not authorized.

Authorized by the owner, on 2026-12-28:

- the build server, which starts by itself with each push;
- for the gate `db` of unit 07, a container image of PostgreSQL with
  PostGIS, pinned by its digest;
- for the gate `e2e` of unit 08, axe-core from the public package registry,
  in one named version, checked by its SHA-256.

Nothing about the project or its people is sent to any service. The real
dataset for the trial of unit 07 comes from the architect: do not fetch
one yourself.

## When to stop and ask

Stop that part of the work, write the question to the architect, and go on
with what does not depend on the answer, when:

- the RFC and the unit disagree, or either disagrees with the code on `main`;
- something that the unit marks as *not tried* does not work as written;
- you would have to change something that rule 3 above protects;
- a required test cannot be written as stated;
- you need a dependency that the unit does not name;
- a choice would change what a visitor or an operator sees, and the RFC does
  not make it;
- you find a defect in units 01 to 06 that your unit would have to work
  around.

Do not answer such a question by deciding. Where the design cannot be built
as written, the design changes first, and the architect changes it.

## Questions and reviews

**Questions go into [questions.md](./questions.md)**, in this folder. It
says how to ask. The architect answers there, and writes an answer that
changes how a unit is built into the unit or the RFC as well. Nothing that
belongs to the work on a unit is kept only in a working paper.

Review requests and reviews are files that the team exchanges among its
members and are not committed. What lasts of them enters the repository
through the architect: the outcome of each review, in the table above.

A review request has the form of
[the template](../../templates/review-request.md) and is not edited after
it is handed over: a further round is a new request. A review has the form
of [its template](../../templates/review.md) and ends with one of six
outcomes: approved; conditionally approved; corrections required; design
revision required; requirements clarification required; decision of the
owner required. The outcome of each round is written into the table above
by the architect, with the date and the commit.
