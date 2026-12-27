# Roadmap

**State: Proposed.** A roadmap of this project needs the agreement of its
owner and its architect. This one is not agreed yet: it is the architect's
proposal of 2026-12-28. Work on milestone M1 goes on under the brief that
started the project, and everything after M1 waits for the owner's
approval.

The full plan, with its assumptions, dependencies, risks and the calendar of
decisions, is in the book:
[Implementation plan and schedule](./docs/src/project/implementation-plan.md).

## Where the project stands (2026-12-28)

- **Milestone M1 Foundation is in progress.** Six of its eight units are
  built; two are handed over.
- The program serves a demonstration with invented data, as accessible
  pages in three languages, and it checks whether it can read a
  municipality's list of public toilets. Behind both: it derives what is
  known about each place from dated statements, without a score.
- Nothing is stored yet, so no real list can be served, and people cannot
  contribute yet.
- The gates pass on the developer's machine and on the build server.

## Milestones

| | Milestone | What exists at its end | Release | Target |
|---|---|---|---|---|
| Phase 1: Read | **M1 Foundation** | Open data of a real municipality, stored in a database and served as accessible pages in three languages | 0.1.0 | mid-February 2027 |
| Phase 2: Take part | **M2 Contribute** | People contribute observations; review, withdrawal and deletion work. A closed test site | 0.2.0 | end of May 2027 |
| | **M3 Respond** | Issues are referred and answered; organisations and owners of places take part | 0.3.0 | end of August 2027 |
| Phase 3: Sustain | **M4 Understand** | Evidence for planning: overviews by area, open data to download, printed material | 0.4.0 | end of October 2027 |
| | **M5 Pilot readiness** | A site can be run for the public: operations, legal texts, reviews of accessibility and of security | 0.5.0 | end of January 2028 |
| | *Pilot* | A public pilot in one area with its partners | | from April 2028 |

Dates are targets for planning. Where a date and quality conflict, scope is
cut or the date moves, and the owner decides which.

**Not on the roadmap:** route planning, tracks of movement, automatic
publication by a model, photographs, an application to install, coverage of
the whole country.

## M1 Foundation

Design: [RFC 001](./rfcs/accepted/001-foundation.md). Work:
[its handoff](./rfcs/handoffs/001-foundation/README.md).

| Unit | Work | State |
|---|---|---|
| 01 | Workspace, lints, gates, build server | Built |
| 02 | Domain: model, rules, vocabulary, publication | Built |
| 03 | Import of the standard list of public toilets | Built |
| 04 | Website: pages, three languages, audit of accessibility | Built |
| 05 | Program: `demo`, `import check` | Built |
| 06 | Documentation, RFC process, decision records | Built |
| 07 | Store: PostgreSQL, the published projection, database roles | Handed over |
| 08 | Checks of rendered pages in a browser | Handed over |

M1 is complete when all eight units are on `main`, every gate passes on the
build server, the open data of a real municipality has been served from the
store, and the owner has approved release 0.1.0.

## What comes back to the owner

The critical path of this roadmap is not code. It runs through decisions
and partners.

| By | Decision |
|---|---|
| mid-January 2027 | This roadmap; the name and the tagline |
| end of January 2027 | The first scope and the direction of the pilot; the licence of contributions |
| mid-February 2027 | Release 0.1.0, with the risks that are left at M1 |
| February 2027 | Who operates a site; how co-designers are found; the mandate of a legal review |
| spring 2027 | A contact that does not need the web; hosting; accounts for people under 16 |
| autumn 2027 | The pilot area, with the municipality |

Their state is kept in the book:
[Open questions and decisions](./docs/src/project/open-questions.md).

## How this file changes

The roadmap is looked at again whenever an RFC is accepted, built, deferred
or replaced, and at the end of each milestone. A change of milestones is a
decision of the owner.
