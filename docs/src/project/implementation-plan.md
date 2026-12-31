# Implementation plan and schedule

**State: Approved by the owner on 2026-12-28**, with the roadmap, as the
architect recommended: milestones M1 to M3 are planned work, and M4 to M7
are the direction. What M4 to M7 contain is defined again, by the owner and
the architect together, when M2 has shown what people need. This is the
second form of the plan, revised after the owner's first reading.

**The schedule is an order with conditions, not a calendar.** It says what
comes before what, what a milestone needs before it starts, and what has to
be true before it ends. It estimates no dates.

[`ROADMAP.md`](https://github.com/nabbisen/satorom/blob/main/ROADMAP.md) in
the repository defines the milestones: what each is for, what it contains
and leaves out, and when it is done. This page is the plan behind it: the
work, the dependencies, the decisions and the risks.

## In brief

- **Seven milestones, then a pilot.** Each milestone ends with a release.
- **Two milestones were added to the first proposal.** *Experience* settles
  the devices, the interface and the proof of accessibility before
  contributions are designed. *Operate* makes a site easy to install and to
  run before anybody is invited to one.
- **Four tracks run beside the code**: partners, operator and law, evidence
  of accessibility, languages.
- **The critical path is not code.** It runs through decisions and through
  partners: a group of people who co-design, an operator, a lawyer, and a
  municipality.

## The milestones

| | Milestone | Ends with | Requirements |
|---|---|---|---|
| M1 | **Foundation** | Open data of a real municipality, stored and served as accessible pages in three languages | FR-101 to FR-114 |
| M2 | **Experience** | The environments of use, the patterns and words of the interface, and the plan of accessibility, each tried with the people concerned | FR-601 to FR-606 |
| M3 | **Operate** | A site that somebody who is not a developer can install, run, update and restore | FR-501, FR-701 to FR-709 |
| M4 | **Contribute** | Contributions by people, with review, withdrawal and deletion, on a closed test site | FR-201 to FR-208 |
| M5 | **Respond** | Issues that are referred, answered and followed up | FR-301 to FR-305 |
| M6 | **Understand** | Overviews by area, downloads of open data, material on paper | FR-401 to FR-404 |
| M7 | **Pilot readiness** | Legal texts, the handling of people's data and of abuse, reviews from outside | FR-502, FR-503 |
| | *Pilot* | A public pilot in one area with its partners | |

```text
 M1 ──┬──▶ M2 Experience ──┐
      │                    ├──▶ M4 ──▶ M5 ──▶ M6 ──▶ M7 ──▶ Pilot
      └──▶ M3 Operate ─────┘
```

The requirements are on the page [Requirements](requirements.md).

## What the plan assumes

If one of these is wrong, the plan is looked at again.

1. The architect designs and reviews. One development team builds one unit
   at a time.
2. M2 and M3 can be worked on side by side, because M2 is mostly the
   architect's work with people and M3 is mostly the team's engineering.
3. Arranging a group of co-designers and a pilot area takes long, and
   cannot be made faster by the project.
4. A municipality plans by fiscal years that begin in April and prepares its
   budget in the autumn before. A pilot that needs a municipality follows
   that calendar, not ours. *To be confirmed with the first partner.*
5. A legal review needs a lawyer whom the operator engages, so it needs an
   operator first.
6. Where the conditions of a milestone and the wish to finish it conflict,
   scope is cut by a decision of the owner. Quality does not move.

## The work of each milestone

A milestone is designed by one RFC and built in units. Only RFC 001 is
written. The units of later milestones below are the architect's first
cut, and the RFC of each milestone replaces them.

### M1 Foundation

RFC 001 is accepted, and its handoff has eight units.

| Unit | Work | State on 2026-12-28 |
|---|---|---|
| 01 | Workspace, lints, gates, build server | Built by the architect |
| 02 | Domain: model, rules, vocabulary, publication | Built by the architect |
| 03 | Import of the standard list of public toilets | Built by the architect; tried with three real files |
| 04 | Website: pages, three languages, audit | Built by the architect |
| 05 | Program: `demo`, `import check` | Built by the architect |
| 06 | Documentation, RFC process, decision records | Built by the architect |
| 07 | Store: PostgreSQL, the projection, database roles, `serve`, `import apply` | Complete: built by the development team, approved in its third review on 2026-12-29. The list of a real municipality was imported and served |
| 08 | Checks of rendered pages in a browser | Complete: built by the development team, approved in its third review on 2026-12-29. The gate `e2e` passes on the build server and on a developer's machine, with another version of the browser and another font |
| 09 | Before the first release: a second reading of units 01 to 06; a line at start when other machines can reach the program; released migrations kept | Complete on 2026-12-31, in seven rounds of review |

Sequence: 07, then 08, then 09. Unit 08 does not depend on 07. Unit 09
was added on 2026-12-30, before the first release.

**M1 is complete when**

1. units 07 to 09 are approved and on `main`, and units 01 to 06 have been
   reviewed by somebody who did not build them (unit 09);
2. every gate passes on the build server;
3. the open data of at least one real municipality has been imported into
   the store and served from it, and the run is on record;
4. every requirement that RFC 001 names is *Built* on the page of
   requirements, with its evidence;
5. the threat model, the privacy page and the evidence of accessibility have
   been brought up to date;
6. the owner has approved release 0.1.0.

### M2 Experience

| Work | Who | Needs |
|---|---|---|
| The environments of use: devices, systems, browsers, assistive technologies, conditions; three levels of support; the matrix of tests | Architect | Research of what is used in Japan; the owner's approval of the list |
| People and tasks: who the platform is for and what each must be able to finish | Architect, with the co-design group | The group |
| The patterns of the interface, as pages of the program: list, detail, form, error, confirmation, a changing state, signing in | Architect designs; the team builds | — |
| The words: one term for one thing in three languages; the guide for Easy Japanese | Architect, with readers of both | Readers who review |
| The plan of accessibility: target, method of testing, pages, who tests, what is published; the statement and the way to report a barrier | Architect | A contact that can be named |
| The checks in a browser extended to the browsers of the first level | Team | Unit 08 |
| Sessions with users of assistive technology and with readers of Easy Japanese, on the pages of M1 and on prototypes of contributing | Architect prepares; people take part; the owner convenes | The group; a site that they can reach |
| The pages of M1 brought up to the findings | Team | The findings |

Without the co-design group, the desk work can be done and reviewed, and
the milestone cannot end: its conditions need the sessions.

### M3 Operate

| Work | Who | Needs |
|---|---|---|
| The deployment strategy, as a decision record | Architect | — |
| Release builds on the build server: the supported machines, checksums, a signature, a list of contents; the release procedure | Team | The owner, for the first release and its keys |
| Settings in one place, with a reference; a command that checks an installation | Team | — |
| The program as a service, and the proxy in front: reference configurations that a test starts | Team | — |
| Upgrade from every released version, as a gate | Team | Release 0.1.0 |
| Backup and restore, as a procedure and as a gate | Team | — |
| Capacity: the targets measured on the reference machine | Team | — |
| The operator's guide, in English and in Japanese | Architect | The decision on documents in Japanese |
| The trial: somebody who did not write the guide installs a site | A person outside the team | The owner finds that person |

### M4 to M7

Their work is cut when their RFCs are written. What is known now:

| Milestone | Its design needs first |
|---|---|
| M4 Contribute | M2 and M3; the first scope of the pilot; the license of what people observe; whether people under 16 can have an account; the answers of a lawyer, if an operator is named by then |
| M5 Respond | A body that is willing to answer issues in a test |
| M6 Understand | What the closed tests of M4 and M5 have shown that partners need |
| M7 Pilot readiness | The pilot area and its partners; the operator |

## The tracks and their dependencies

```text
 Engineering    M1 ─┬─▶ M3 ─┐
                    └─▶ M2 ─┴─▶ M4 ───▶ M5 ───▶ M6 ───▶ M7 ───┐
                         ▲       ▲                            │
 Decisions      environments   scope, license                 ▼
 Partners       co-design group ─▶ sessions ─▶ closed tests ─▶ PILOT
                a pilot area ─────▶ agreed with the municipality ▲
 Operator, law  operator ─▶ lawyer ─▶ impact assessment ─▶ notices┤
 Accessibility  plan (M2) ─▶ sessions ─▶ every release ─▶ formal test (M7)
 Languages      interface (M2) ─▶ operator's guide (M3) ─▶ legal texts (M7)
```

**The critical path** is the lower tracks. Naming an operator comes before
the lawyer, the lawyer before the privacy impact assessment, and the
assessment before any personal data. Finding co-designers comes before M2
can end. Each of these can begin now, and none can be made faster by
engineering. If they begin late, the engineering waits finished.

**What engineering needs, and before what**

| Needs | Before | Why |
|---|---|---|
| Nothing | M1 is completed | Units 07 and 08 depend on no open decision |
| The co-design group | M2 can end | Principle 1 of the charter |
| Nothing from outside | M3 | It concerns open data only |
| The first scope, and the license of what people observe: decided on 2026-12-28 | The RFC of M4 is accepted | They shape the data model of contributions |
| An operator, a lawyer's answers, an impact assessment | Anybody outside the project uses a site with accounts | [Privacy](../design/privacy.md) |
| A pilot area and its partners | M7 | Operations and legal texts are written for a real site |

## Decisions, by the point at which they are needed

| Needed before | Decision of the owner | Otherwise |
|---|---|---|
| The first conversation with a partner | A working wording of the name and the tagline in Japanese | Partners meet a wording that changes afterwards |
| M1 is released | The risks that are left at release 0.1.0 | M1 is built and not released |
| M2 can end | The co-design group, and how its work is paid | The interface is designed without the people it is for |
| M3 ends | Documents in Japanese for operators; whether the project runs a demonstration site, and where | The guide exists in English only |
| M4 starts | What M4 to M7 contain, defined again after M2 | M4 is designed from a description that M2 may have overtaken |
| The design of M4 is accepted | Accounts for people under 16; photographs | The RFC of M4 cannot be accepted |
| Anybody outside the project uses an account | Who operates; a legal review and a privacy impact assessment as a gate | The closed test of M4 cannot begin |
| Contributions to the code from outside | A code of conduct; how the project says that AI models build it | Outside contributors meet no stated rules |
| M7 starts | The pilot area, with its municipality; a contact that does not need the web; where the site is hosted | M7 is written for no real site |

Decided on 2026-12-28: this plan and the roadmap, the name and the tagline
in English, the direction of the first pilot, and the license of
contributions. The other requests, with options and a recommendation for
each, are with the owner. What was decided and what is open is on the page
[Open questions and decisions](open-questions.md).

## Releases

- One release for each milestone. Release 0.1.0 closes M1; a later release
  gets the next number when it is made, whichever milestone it closes. A
  tag has no letter before the number.
- A release for a defect (0.1.1) is made when a released version needs it,
  with the owner's confirmation.
- Version 1.0.0 is a decision of the owner. Nothing in this plan implies it:
  not the number of RFCs that are done, and not M7.

**A milestone may begin when** the roadmap is approved for it, its RFC is
accepted, its handoff is written, and the decisions that it needs are made.

**A milestone is complete when** its conditions in `ROADMAP.md` are met:
its units are approved and on `main`, the gates pass on the build server,
what it has to show with people or partners has been shown and recorded,
the release checklist of the [quality plan](quality-plan.md) is done, and
the owner approves the release.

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
   audit does not reach `main`. From M2 on, a change of the interface
   follows the patterns and is checked in the environments of the first
   two levels.
7. **The roadmap is looked at again** whenever an RFC is accepted, built,
   deferred or replaced: are the assumptions still true, is the order still
   right, is a new RFC needed?

## Risks to the plan

| Risk | What it would do | Answer |
|---|---|---|
| The co-design group is found late | M2 cannot end, and M4 waits | Start now; the desk work of M2 and all of M3 do not wait for it |
| Sessions find a problem of structure | The pages are reworked | That is what M2 is for: it comes before the interface of contributions exists |
| The legal review finds a problem in the design of contributions | M4 is reworked | The questions for the lawyer exist now; ask them before the RFC of M4 is accepted, if an operator is named by then |
| Installation proves harder than "one documented way" | M3 grows | The trial with a person from outside is a condition of M3, so the difficulty shows before anybody depends on it |
| The revised JIS X 8341-3 appears during the project | The target changes | Its criteria are goals already, and the plan of accessibility of M2 names the edition |
| The amended Act on the Protection of Personal Information comes into force in steps | Duties change | A legal review belongs to M4 and to M7 in any case |
| Decisions wait | The milestone that needs them waits | The table above; requests come with a recommendation and say what delay costs |
| M4 grows: photographs, comments, messages | M4 does not end | They are left out of M4, and adding one is a decision of the owner |
| One development team | A hard unit delays all | Units are small; the architect may build a unit where the owner agrees |

## Looking at the plan again

The plan is reviewed at the end of each milestone, and when one of these
happens: every planned RFC is done; an assumption above proves wrong; a
decision of the owner changes the scope; a condition of a milestone proves
impossible to meet. The review is reported to the owner, and a change of
the plan is the owner's decision.
