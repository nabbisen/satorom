# Quality plan

How the project makes sure that what it builds is right, stays right, and
can be operated for many years. The [testing strategy](../design/testing-strategy.md)
is the part of this plan that concerns tests.

Parts of this plan are in force today and parts are proposed for later
milestones. Each section says which.

## What quality means here

The quality requirements (`QR`) on the page [Requirements](requirements.md)
are the measure. In short, and in this order when they conflict:

1. **Nobody is harmed.** No personal data leaks, no page sends a person
   somewhere on wrong information that the platform could have marked.
2. **Everybody can use it.** Accessibility is not traded for a feature.
3. **It says what is true.** About places, and about itself: the
   documentation and the site claim only what was verified.
4. **It can be kept running** by people who did not write it.

## The controls

### Before code: design (in force)

- A milestone has an **RFC** that is accepted before it is built. The RFC
  states goals, non-goals, behavior, data, security, operations, tests,
  alternatives, risks and acceptance criteria.
- A decision that shapes the design has a **decision record**.
- Work is cut into **units** in a handoff. A unit states its scope, what it
  must not touch, the tests it needs and the evidence it owes.
- A question that the design does not answer goes to the architect. It is
  not answered by deciding in code.

### In every change: gates (in force)

Every change passes the same script on the developer's machine and on the
build server. A gate is never switched off to let a change pass.

| Gate | Catches |
|---|---|
| `fmt` | Formatting that differs |
| `clippy` | Lints, as errors: no `unsafe`, no `unwrap` outside tests, no undocumented public item, the pedantic set |
| `db` | A store that answers otherwise than the catalog in memory; a role of the database that may do what it must not; a command that starts when it should refuse |
| `e2e` | A page that scrolls sideways when narrow; a link or control that the keyboard does not reach in order, that does not show its focus, or that is too small; a finding of axe-core; a browser of the tests that is not sandboxed |
| `test` | A rule of the design that no longer holds; a page that fails the audit of accessibility; a message that is missing in a language |
| `deny` | A dependency with a known vulnerability, an unlisted license or an unknown origin |
| `docs` | Documentation that does not build |
| `rules` | A private path or a home directory in a file; a module or a test in the wrong place; an RFC whose status and folder disagree; a switch in code that starts a browser without its whole sandbox |


### After code: review (in force)

- Every unit is reviewed by the architect against the RFC and the handoff,
  not only against its tests. A review ends with one of six outcomes:
  approved; conditionally approved; corrections required; design revision
  required; requirements clarification required; decision of the owner
  required.
- A finding states the problem, why it matters, its severity, the evidence,
  the action, and the tests that have to be added.
- A review request states what was run and what was not. **Nothing is
  reported as passed that was not executed** on the commit that is named.
- Work is not approved because its tests pass, and not refused because it
  differs from what the reviewer expected, if it conforms to the design.

### A unit is done when

1. it does what the handoff asks, and nothing that the handoff excludes;
2. its tests state the rules of the design, and fail when the rule is broken;
3. every gate passes on the commit that is named;
4. the documentation that it makes untrue is corrected in the same change;
5. its review request lists the evidence, the known limits and the open
   points;
6. the architect has approved it.

### A release is made when (proposed; used for 0.1.0 on 2026-12-31)

1. every unit of the milestone is approved and on `main`;
2. the gates pass on the build server for the commit of the release;
3. the [threat model](../design/security.md) has been reviewed against the
   changes, and the review is recorded in it;
4. the page on [privacy](../design/privacy.md) and the data inventory of
   [Data lifecycle](../design/data-lifecycle.md) are true for the release;
5. the evidence of [accessibility](../design/accessibility.md) is brought up
   to date, and the site's own statement claims no more than it;
6. the change log says what changed for an operator, including migrations;
7. the licenses of the dependencies that are shipped are listed with the
   release, made by the build server. A release of the source alone ships
   none, and says so;
8. an upgrade from the previous release has been tried with data;
9. the owner approves.

### How a release is made (authorized by the owner on 2026-12-30; used for 0.1.0 on 2026-12-31)

1. **One commit of the release**, on `main`. In it the change log's
   "Unreleased" becomes the version with its date, and a new, empty
   "Unreleased" stands above it; the README, the roadmap and the plan say
   what is released; an RFC that the release completes moves to `done/`
   with the version in its status; and each migration that the release
   contains is entered in the list that keeps a released migration
   unchanged (RFC 001, unit 09).
2. The gates pass for that commit on the build server.
3. **A signed tag** with the version, without a letter before the number,
   is put on that commit.
4. **A release on GitHub** is published from the tag, with the section of
   the change log, its known limits first. Until the release that the
   roadmap names as fit for a public site, every release is marked there
   as not ready for production.
5. **The next commit gives `main` the next version with `-dev`.** A
   program that is built from `main` never calls itself by the name of a
   release.
6. A tag that was published is never moved, a release is never replaced,
   and the history of `main` is never rewritten. A fault is corrected by a
   further commit and a further release.

### What a release promises (authorized by the owner on 2026-12-30)

Until version 1.0:

- **The data.** A database of a released version is brought to every later
  version by `satorom db migrate`. A migration that was released is never
  changed, and a test keeps it so.
- **Nothing else.** Commands, settings, the addresses of pages and the
  formats that an operator writes may change from one version to the
  next. The change log says each such change where an operator looks for
  it. The manifest and the vocabulary carry the number of their format,
  and the program refuses one that it does not know.

## Defects

| Severity | Means | Handling |
|---|---|---|
| Critical | Personal data exposed; wrong information shown as current; a site cannot serve | Stop other work. Fix, release, and report to the owner the same day. A security defect follows `SECURITY.md` |
| Major | A requirement of a released version is not met; a barrier for a group of users | Fix before the next release |
| Minor | Anything else that is wrong | Planned with other work |

- **A defect gets a test first.** The test fails, then the fix makes it pass.
  This is how a defect stays fixed.
- A barrier that a user reports is at least major, whatever its size in code.
- Defects are tracked in the issue tracker of the repository; a
  vulnerability is never reported or discussed in public before it is fixed.

## Dependencies and tools (in force, except where marked)

- The toolchain is pinned, and the lock file is committed. A build server
  and a developer build the same thing.
- A dependency is added only where writing the code ourselves would be
  worse. Each one is a risk that somebody else can introduce.
- Licenses are allowed by a list. Adding a license to the list is a
  decision, not a side effect of an update.
- Actions of the build server are pinned to commits.
- *Proposed:* the gate `deny` also runs on a schedule, weekly, so that a new
  advisory is found without a change; dependencies and the toolchain are
  reviewed monthly, and a security fix is taken at once.

## Documentation (in force)

- Documentation is a deliverable. It is reviewed like code, and a change
  that makes a page untrue is incomplete.
- Every page says what is built, designed, proposed or open, in the words
  that the page [Requirements](requirements.md) defines.
- A statement about the law or a standard names its date and whether it was
  checked against the text.
- A decision record is not rewritten. A new decision is a new record.
- Words are used as the [glossary](../reference/glossary.md) defines them.

## Accessibility (partly in force)

| Control | When | State |
|---|---|---|
| The audit of every page in every language | Every change | In force |
| Tests of the stylesheet and of the catalogs of messages | Every change | In force |
| Checks of rendered pages in a browser | Every change | In force: the gate `e2e` |
| The environments of use, the patterns of the interface and the plan of accessibility are defined | M2 | Proposed |
| Users of assistive technology try the site | M2, and each later milestone that changes the interface | Proposed |
| Review by an expert, by the method of the Web Accessibility Infrastructure Committee | Before the pilot, then yearly | Proposed |
| Every barrier found becomes a check where a machine can check it | Always | In force as a rule |

## Security and privacy (partly in force)

| Control | When | State |
|---|---|---|
| The threat model is reviewed | Each release, and each change of a boundary of trust | In force |
| A change of a schema is reviewed for personal data | Each such change | In force as a rule |
| A privacy impact assessment | Before personal data is collected; then yearly | Proposed |
| A review by somebody outside the project | Before the pilot | Proposed |
| A drill of the procedure for a leak | Before the pilot; then yearly | Proposed |

## Data (in force)

- An adapter reads strictly, and what it cannot read is set aside and
  listed. `satorom import check` shows the result before anything is stored.
- A dataset is tried with real files before its adapter is called done, and
  the result is recorded in the documentation without the files.

## Operation over the years (proposed, for M3 and M7)

The plan for running a site is the page
[Operations](../guide/operations.md). Its controls of quality:

| Control | How often |
|---|---|
| A backup is restored to another machine | Twice a year |
| An upgrade is tried on a copy of the data before the site | Each release |
| The rights of people and of database roles are reviewed | Quarterly |
| The share of statements that are current, by area, is looked at | Monthly |
| The retention of logs and backups is checked against the privacy notice | Yearly |

## Keeping it maintainable

- **Formats have versions.** The manifest and the vocabulary say their
  format; a later program reads an older file or refuses it with a reason.
  A change of the database is a migration that only goes forward and is
  tested from every released version.
- **One way to do a thing.** One layout of modules, one place for tests, one
  script for gates, one process for decisions. A newcomer learns it once.
- **Nothing in one head.** What a successor needs is in the repository: the
  design, the reasons, the open questions, and how to run a site.
- **Plain code.** No clever types, and no macros beyond two small ones that
  stamp out the identifier types and the key types. Rules are functions
  with tests beside them.

## Measures

A few numbers, looked at when a milestone ends. They are for finding
problems, not for judging people.

| Measure | Now (2026-12-28) |
|---|---|
| Tests, and at which level | 511: 485 at levels 1 and 2, of which 37 need a database; 26 at level 3, in a browser |
| Gates on the build server | All six pass, since the first push |
| Open defects by severity | None recorded |
| Known vulnerabilities in dependencies | None (`cargo deny`) |
| Requirements that are built without named evidence | None. For three the evidence is a review and not a test: QR-A2, QR-P1 and QR-M1 |
| Pages of the site outside the audit | None |
