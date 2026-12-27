# Implementation plan and schedule

**State: Proposed on 2026-12-28.** A roadmap of this project needs the
agreement of its owner and its architect. This plan is not agreed yet: it
is the architect's proposal. Work on milestone M1 goes on under the brief
that started the project, and everything after M1 waits for the owner's
approval.

`ROADMAP.md` in the repository is the short form of this page and says where
the project stands today.

## In brief

- **Three phases, five milestones.** Each milestone ends with a release.
- **Four tracks side by side**: engineering; partners and governance; law
  and privacy; evidence of accessibility.
- **The critical path is not code.** It runs through decisions and through
  partners: an operator, a lawyer, a group of people who co-design, and a
  municipality. These take months and can start now.

## What the plan assumes

If one of these is wrong, the dates are wrong.

1. The architect designs and reviews. One development team builds one unit
   at a time. A unit takes one to two weeks from its start to its approval,
   review rounds included.
2. The owner answers a request for a decision within about a week.
3. Arranging a group of co-designers and a pilot area takes months, not
   weeks.
4. A municipality plans by fiscal years that begin in April and prepares its
   budget in the autumn before. A pilot that needs a municipality to take
   part in a fiscal year has to be agreed in the autumn before it. *To be
   confirmed with the first partner.*
5. A legal review needs a lawyer whom the operator engages, so it needs an
   operator first.
6. A date is a target for planning and not a promise. Where a date and the
   quality plan conflict, scope is cut or the date moves, and the owner
   decides which. Quality does not move.

## Phases and milestones

| Phase | Milestone | What exists at its end | Release | Target |
|---|---|---|---|---|
| 1 Read | **M1 Foundation** | Open data of a real municipality, stored in a database and served as accessible pages in three languages | 0.1.0 | mid-February 2027 |
| 2 Take part | **M2 Contribute** | People contribute observations; review, withdrawal and deletion work. A closed test site, by invitation | 0.2.0 | end of May 2027 |
| | **M3 Respond** | Issues are referred and answered; organisations and owners of places take part | 0.3.0 | end of August 2027 |
| 3 Sustain | **M4 Understand** | Evidence for planning: overviews by area, downloads of open data, printed material | 0.4.0 | end of October 2027 |
| | **M5 Pilot readiness** | A site can be run for the public: operations, legal texts, a review of accessibility by experts and users, a review of security | 0.5.0 | end of January 2028 |
| | *Pilot* | A public pilot in one area with its partners | | from April 2028, with fiscal year 2028 |

The requirements that each milestone covers are on the page
[Requirements](requirements.md): `FR-1xx` for M1 up to `FR-5xx` for M5.

**Not on this roadmap**: route planning, tracks of movement, automatic
publication by a model, photographs, an application to install, coverage of
the whole country. See the non-goals of the [charter](charter.md).

## The tracks and their dependencies

```text
              Jan 2027      Mar          Jun          Sep          Dec      Apr 2028
 Engineering  M1 ──▶ RFC 002 ─▶ M2 ────▶ M3 ────────▶ M4 ─────▶ M5 ─────┐
                        ▲                                               │
 Decisions    scope, licence of contributions                           │
              (before RFC 002 is accepted)                              ▼
 Partners     find co-designers ─▶ they review the designs ─▶ ─▶ ─▶  PILOT
              find a pilot area ───▶ agree with the municipality        ▲
                                      (autumn 2027)                     │
 Law          name an operator ─▶ lawyer ─▶ impact assessment ─▶ notices┤
 Accessibility rendered checks (M1) ─▶ users try M2 ─▶ expert review ───┘
```

**The critical path** is the lower three tracks. Naming an operator comes
before the lawyer, the lawyer before the privacy impact assessment, and the
assessment before any personal data. Finding co-designers comes before the
design of contributions can be reviewed by the people it is for. If these
start in January 2027 they fit the plan. If they start later, the pilot moves
by the same time, and the engineering waits finished.

**What engineering needs, and when**

| Needs | Before | Why |
|---|---|---|
| Nothing | M1 is completed | Units 07 and 08 depend on no open decision |
| The first scope, and the licence of contributions | RFC 002 (M2) is accepted | They shape the data model of contributions |
| A first round with co-designers | The interface of M2 is fixed | Principle 1 of the charter |
| An operator, a lawyer's answers, an impact assessment | Anybody outside the project uses a site with accounts | [Privacy](../design/privacy.md) |
| A pilot area and its partners | M5 | Operations and legal texts are written for a real site |

## M1 in detail

RFC 001 is the design of M1. It is accepted, and its handoff has eight units.

| Unit | Work | State on 2026-12-28 |
|---|---|---|
| 01 | Workspace, lints, gates, build server | Built by the architect |
| 02 | Domain: model, rules, vocabulary, publication | Built by the architect |
| 03 | Import of the standard list of public toilets | Built by the architect; tried with three real files |
| 04 | Website: pages, three languages, audit | Built by the architect |
| 05 | Program: `demo`, `import check` | Built by the architect |
| 06 | Documentation, RFC process, decision records | Built by the architect |
| 07 | Store: PostgreSQL, the projection, database roles, `serve`, `import apply` | Handed over |
| 08 | Checks of rendered pages in a browser | Handed over |

Sequence: 07, then 08. Unit 08 does not depend on 07, and comes second
because the design of M2 has to see the store first.

**M1 is complete when**

1. units 01 to 08 are approved and on `main`;
2. every gate passes on the build server;
3. the open data of at least one real municipality has been imported into
   the store and served from it, and the run is on record;
4. every requirement that RFC 001 names is *Built* on the page of
   requirements, with its evidence;
5. the threat model, the privacy page and the evidence of accessibility have
   been brought up to date;
6. the owner has approved release 0.1.0.

## Decisions on the calendar

| By | Decision of the owner | Otherwise |
|---|---|---|
| mid-January 2027 | This plan and the roadmap; the name and the tagline | Planning after M1 stands still |
| end of January 2027 | The first scope and the direction of the pilot; the licence of contributions | RFC 002 cannot be accepted, and M2 starts late |
| mid-February 2027 | Release 0.1.0, with the risks that are left at M1 | M1 is built and not released |
| February 2027 | Who operates; how co-designers are found and paid; the mandate of a legal review | The critical path starts late |
| spring 2027 | A way to reach the project that does not need the web; hosting; accounts for people under 16 | The closed test of M2 has no notice and no contact |
| autumn 2027 | The pilot area, with the municipality | The pilot misses fiscal year 2028 |

The requests, with options and a recommendation for each, are with the
owner. Their state is on the page
[Open questions and decisions](open-questions.md).

## Releases

- One release for each milestone: 0.1.0 to 0.5.0. A tag has no letter before
  the number.
- A release for a defect (0.1.1) is made when a released version needs it,
  with the owner's confirmation.
- Version 1.0.0 is a decision of the owner. Nothing in this plan implies it:
  not the number of RFCs that are done, and not M5.

**A milestone may begin when** the roadmap is approved for it, its RFC is
accepted, its handoff is written, and the decisions that it needs are made.

**A milestone is complete when** its units are approved and on `main`, the
gates pass on the build server, the release checklist of the
[quality plan](quality-plan.md) is done, and the owner approves the release.

## What holds for every milestone

1. **Design first.** An RFC is accepted before code is written for it. Where
   building shows that the design is wrong, the design is changed first, by
   the architect, in a commit that says why.
2. **Units.** Work is handed over in units that can be reviewed alone. A
   unit names what it changes, what it must not change, its tests and its
   evidence.
3. **Evidence.** A review request says exactly what was run and what was
   not. Nothing counts as passed that was not executed.
4. **Documentation in the same change.** A unit updates the pages that it
   makes untrue.
5. **Security and privacy at each release.** The threat model and the page
   on privacy are reviewed, and the review is recorded.
6. **Accessibility at each change of the interface.** A page that fails the
   audit does not reach `main`.
7. **The roadmap is looked at again** whenever an RFC is accepted, built,
   deferred or replaced: are the assumptions still true, is the order still
   right, is a new RFC needed?

## Risks to the schedule

| Risk | What it would do | Answer |
|---|---|---|
| Partners take longer than planned | The pilot moves | Start in January; keep a second candidate area; the closed test of M2 needs one organisation, not a municipality |
| The legal review finds a problem in the design of contributions | M2 is reworked | The questions for the lawyer exist now; ask them before RFC 002 is accepted, if an operator is named by then |
| The review with users finds a problem of structure | The interface is reworked late | Rendered checks in M1; users try the closed site of M2, not only the finished one |
| The revised JIS X 8341-3 appears during the project | The target changes | Its criteria are goals already |
| The amended Act on the Protection of Personal Information comes into force in steps until 2028 | Duties change | A legal review belongs to M5 in any case |
| Decisions wait | Each waiting week is a week of the plan | The calendar above; requests come with a recommendation and say what delay costs |
| M2 grows: photographs, comments, messages | The date of M2 is lost | They are non-goals of M2, and adding one is a decision of the owner |
| One development team | A hard unit delays all | Units are small; the architect may build a unit where the owner agrees |

## Looking at the plan again

The plan is reviewed at the end of each milestone, and when one of these
happens: every planned RFC is done; a major assumption above proves wrong;
a decision of the owner changes the scope; a date is missed by more than
two weeks. The review is reported to the owner, and a change of the plan is
the owner's decision.
