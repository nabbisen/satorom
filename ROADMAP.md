# Roadmap

**State: Approved by the owner on 2026-12-28**, as the architect
recommended:

- **M1 to M3 are planned work.** Each is built when its RFC is accepted.
- **M4 to M7 are the direction.** Their order and their purpose are agreed.
  What each contains is defined again, by the owner and the architect
  together, when M2 has shown what people need. Until then their sections
  below are the best description that we have, and no more.

This is the architect's second proposal: the owner read the first and asked
for milestones in more detail, without dates, with a phase for the
environments of use, the interface and accessibility, and with the work of
deployment and installation.

The roadmap gives an **order** and, for each milestone, **what has to be
true before it starts and before it ends**. It gives no dates. A milestone
ends when its conditions are met.

The plan behind it, with the work of each milestone, the dependencies, the
risks and the decisions, is in the book:
[Implementation plan](./docs/src/project/implementation-plan.md).

## Where the project stands (2026-12-31)

- **Milestone M1 Foundation is complete, and released as 0.1.0 on
  2026-12-31.** Nine units are complete. The ninth
  gave the six units that the architect had built a second reader: the
  development team broke 92 of their rules on purpose, followed the
  guide and used the program wrongly, broke every gate, and read the
  code. That brought 33 findings, and their correction three more. All
  are corrected, each with a test. The gravest: a list could be read so
  that the site stated what its publisher had not; and a connection, and
  later the program's own log, could hold the program without end.
  After the corrections the list of public toilets of a real
  municipality was imported and served again. The six conditions below
  are met: the owner approved release 0.1.0 on 2026-12-31. One limit of
  the first condition is stated: of the book, the second reader read the
  guide on running and no other page.
- **The designs of M2 Experience and M3 Operate are accepted**, as RFC 002
  and RFC 003, by the owner on 2026-12-31. Nothing of them is built. RFC
  002 is accepted for its design and its building; who checks by hand, and
  the sessions with people, wait for the co-design group. Four of the nine
  units of M3 needed release 0.1.0 to exist, and can be built now.
- The program reads a municipality's list of public toilets, checks it,
  stores it in a database, and serves it as accessible pages in three
  languages. It also serves a demonstration with invented data that needs
  no database. Behind both: it derives what is known about each place from
  dated statements, without a score.
- Release 0.1.0 is a release of the source, for trying, and not for a
  public site. People cannot contribute yet, and the program
  has nothing yet for running a public site over time.
- The gates pass on the developer's machine and on the build server.

## The milestones in order

| | Milestone | In one sentence | Release |
|---|---|---|---|
| **M1** | **Foundation** | Open data of a municipality is read, stored and served as accessible pages in three languages | 0.1.0 |
| **M2** | **Experience** | It is settled for whom the interface is, on which devices and with which assistive technology it must work, how its pages and words are built, and how its accessibility is proven | The next number |
| **M3** | **Operate** | Somebody who is not a developer can install a site, run it, update it and bring it back from a backup | The next number |
| **M4** | **Contribute** | People state what they observed, and what they state is reviewed, can be taken back and can be deleted | The next number |
| **M5** | **Respond** | A barrier that should change is brought to whoever can act on it, and the answer and what follows are public | The next number |
| **M6** | **Understand** | What is known becomes evidence: overviews by area, open data to download, material on paper | The next number |
| **M7** | **Pilot readiness** | A site with contributions can be run for the public: legal texts, the handling of people's data and of abuse, reviews from outside | The next number |
| | *Pilot* | A public pilot in one area with its partners | |

```text
 M1 Foundation ──┬──▶ M2 Experience ──┐
                 │                    ├──▶ M4 Contribute ──▶ M5 Respond ──▶ M6 Understand ──▶ M7 Pilot readiness ──▶ Pilot
                 └──▶ M3 Operate ─────┘
```

Each milestone ends with a release. Release 0.1.0 closes M1. A later
release gets the next number when it is made, whichever milestone it
closes: a version has to rise with time, and M3 may end before M2. An
earlier form of this table gave each milestone a number, 0.2.0 to 0.7.0;
the owner decided this on 2026-12-31, with RFC 003.

M2 and M3 do not depend on each other and can be worked on side by side:
M2 is mostly design and work with people, M3 is mostly engineering.

**After M2 and M3 a read-only site could open to the public.** It would
show open data only, hold no data about any person, and need no account.
Whether to open one, and who operates it, is a decision of the owner.

## What each milestone is

Each milestone names what it is for, what it contains, what it leaves out,
what has to exist before it starts, and when it is done. "Done" is written
so that somebody can check it.

### M1 Foundation

*Planned work.*

**For.** A foundation that later work does not have to undo: the model of
places, observations and conditions; the import of open data with its
origin and license; pages that anybody can read.

**Contains.** The domain and its rules. The import of the standard list of
public toilets. The website in Japanese, Easy Japanese and English, without
script, cookie or third party. A store in PostgreSQL in which the public
side can read only what is published. Checks of rendered pages in one
browser. The gates, the book, the RFC process.

**Leaves out.** Accounts and contributions. Packaging and installation.
More than one layout of data. A review by people.

**Before it starts.** Nothing: it started with the brief.

**Done when.**

1. units 01 to 09 are reviewed and on `main`. Unit 09 is the review of
   units 01 to 06 by somebody who did not build them;
2. every gate, including those for the database and for the browser, passes
   on the build server;
3. the open data of at least one real municipality has been imported into
   the store and served from it, and the run is on record;
4. every requirement of M1 is *Built* with its evidence;
5. the threat model, the page on privacy and the evidence of accessibility
   are true for the release;
6. the owner approves release 0.1.0. It is a release for trying, not for a
   public site.

All six are met, and release 0.1.0 was made on 2026-12-31.

Design: [RFC 001](./rfcs/done/001-foundation.md). Work:
[its handoff](./rfcs/handoffs/001-foundation/README.md).

| Unit | Work | State |
|---|---|---|
| 01 | Workspace, lints, gates, build server | Built |
| 02 | Domain: model, rules, vocabulary, publication | Built |
| 03 | Import of the standard list of public toilets | Built |
| 04 | Website: pages, three languages, audit of accessibility | Built |
| 05 | Program: `demo`, `import check` | Built |
| 06 | Documentation, RFC process, decision records | Built |
| 07 | Store: PostgreSQL, the published projection, database roles | Built |
| 08 | Checks of rendered pages in a browser | Built |
| 09 | Before the first release: a second reading of units 01 to 06, and two safeguards | Built |

### M2 Experience

*Planned work.*

**For.** Deciding, before any interface for contributions is designed, who
uses the platform, with what, and how, and proving that the pages of M1
work for them. An interface that is designed first and tested with people
afterwards is rebuilt.

**Contains.**

1. **The environments of use.** Which devices, operating systems, browsers
   and assistive technologies the platform supports: screen readers that
   are used in Japan, magnification, voice control, switches, keyboards,
   touch; small and large screens; enlarged text; forced colors; slow and
   metered connections; old devices; paper. Each is given one of three
   levels: checked in the gates, checked by hand at every release, or
   expected to work. This is the definition against which every later
   milestone is tested.
2. **People and tasks.** Who the platform is for, described with the
   co-design group and not about it, and the tasks that each has to be able
   to finish. The tasks become acceptance tests.
3. **The interface as a system.** How the site is laid out and navigated.
   The patterns of its pages: list, detail, form, error, confirmation, a
   state that changes. How a form, a mistake, signing in and a time limit
   work without script. The words: one term for one thing in Japanese, in
   Easy Japanese and in English. When a map helps, and what stands beside
   it for those who cannot use one. The patterns are built as pages of the
   program, so that the audit and the browser check them.
4. **The plan of accessibility.** The target (JIS X 8341-3:2016, level AA,
   with WCAG 2.2 as a goal), the method of testing that the standard
   defines, which pages are tested, by whom, at which milestone, and what
   is published of the result. A statement of accessibility for the site,
   and a way to report a barrier of the site itself.
5. **Sessions with people.** Users of assistive technology and readers of
   Easy Japanese use the pages of M1 and prototypes of contributing. What
   they find is recorded, and each finding is fixed or decided.
6. **The pages of M1 brought up to this.**

**Leaves out.** Building contributions. A map of our own. An application to
install.

**Before it starts.** M1 is done. Its parts 1, 3 and 4 need nothing else.
Parts 2 and 5 need the co-design group, which is the owner's to convene.

**Done when.**

1. the environments, the patterns, the words and the plan of accessibility
   are pages of the book, and the owner has approved the environments;
2. every pattern is a page that passes the audit, and the checks in every
   browser of the first level;
3. every environment of the second level has been checked by hand once, and
   the result is on record;
4. sessions with people have taken place for every group of people that
   part 2 names, and every finding has an answer on record;
5. the pages of M1 follow the patterns;
6. the owner approves the release.

### M3 Operate

*Planned work.*

**For.** A small operator, such as a community group with one person who
looks after a server, can run a site without reading the source code. A
platform that only its authors can install is not sustainable.

**Contains.**

1. **A deployment strategy**, as a decision record: the one supported way
   to run a site (one machine, the program as a service, PostgreSQL beside
   it, a proxy with TLS in front), what else may work, and what is not
   supported.
2. **Releases that can be trusted.** The program built by the build server
   for the supported machines, with checksums, a signature and a list of
   what it contains. The release procedure, written and rehearsed.
3. **Easy installation.** One documented way from an empty machine to a
   site that shows a municipality's data. A command that checks an
   installation and says in plain words what is wrong. A reference of every
   setting.
4. **Upgrade.** A site of every released version can be upgraded with its
   data, and this is tested in the gates.
5. **Backup and restore.** A procedure, and a test that restores into an
   empty database and compares what is published.
6. **Watching a site.** What the program reports about itself, what its log
   holds and does not hold, and what an operator should look at.
7. **Protection in front.** A tested configuration of the proxy: TLS,
   limits on requests, the headers.
8. **Capacity.** The targets of response time and size, measured on the
   reference machine.
9. **The operator's guide**, in English and in Japanese.

**Leaves out.** Running many sites as a service. Orchestration of
containers. Everything that concerns personal data in operation: that is
M7, because there is none before M4.

**Before it starts.** M1 is done.

**Done when.**

1. a person who did not write the guide installs a site from it, with real
   open data, and the trial is on record with the time it took and every
   point at which the person had to ask;
2. the upgrade from release 0.1.0 and the restore from a backup pass in the
   gates;
3. a release was made by the written procedure, and its files were verified
   by somebody who did not make them;
4. the threat model covers the deployment, and the owner has decided the
   risks that are left;
5. the capacity targets are measured, and met or changed by a decision;
6. the owner approves the release.

### M4 Contribute

*Direction. Its order and purpose are agreed; what follows is defined again
after M2, and is not yet a commitment.*

**For.** The first half of the loop: local knowledge enters the platform
from the people who have it.

**Contains.** An account that needs no password to remember and no puzzle
to solve. Stating what one observed at a place, with its date and method,
and under which circumstances. Reporting a barrier that belongs to no known
place. Entering an observation for somebody else, and observations that
arrived on paper. Review before publication where the rules say so.
Seeing, taking back and deleting what one gave, and deleting the account.
Reporting content as wrong or harmful. Places that need confirmation,
offered as tasks. The vocabulary for the first scope of the pilot. A closed
test site, by invitation.

**Leaves out.** Photographs. Comments, discussion and messages between
people. Public profiles, points and rankings.

**Before it starts.** M2 and M3 are done, and M4 to M7 are defined again.
The first scope and the license of what people observe are decided (they were, on
2026-12-28). **Before anybody outside the
project uses an account**: an operator is named, a lawyer has answered the
open questions of law, and a privacy impact assessment has been reviewed.

**Done when.**

1. its units are reviewed and on `main`, and the gates pass;
2. every right has been tested against every act, and deletion has been
   followed to the end, backups included;
3. invited people have contributed on the closed site, among them users of
   assistive technology and a helper who enters for somebody else, and
   every finding has an answer on record;
4. the threat model and the page on privacy are true for accounts and
   contributions, and the findings of the impact assessment are handled;
5. the owner approves the release.

### M5 Respond

*Direction. Its order and purpose are agreed; what follows is defined again
after M2, and is not yet a commitment.*

**For.** The second half of the loop: taking part leads somewhere. A
report that nobody answers teaches people not to report.

**Contains.** Observations of a barrier gathered into an issue with a
visible course: received, checked, referred, answered, followed up, closed.
Referral to the body that can act. Organizations with representatives who
answer for them. Statements of the owner of a place, shown as such. After
an answer that announces an improvement, a request for a new observation.
Plain words, before anybody has written anything, where a matter is an
emergency or belongs to an official procedure.

**Leaves out.** Deciding for a municipality. Legal procedures. Handling
emergencies.

**Before it starts.** M4 is done. At least one body is willing to receive
and to answer issues in a test.

**Done when.**

1. its units are reviewed and on `main`, and the gates pass;
2. in a test with a real partner, an issue has gone the whole course, and
   an improvement was confirmed by a new observation;
3. the threat model covers organizations and their representatives;
4. the owner approves the release.

### M6 Understand

*Direction. Its order and purpose are agreed; what follows is defined again
after M2, and is not yet a commitment.*

**For.** What people contributed becomes evidence that a council, a
planner or a group of residents can use, and a commons that outlasts the
site.

**Contains.** For an area: how much is known, how current it is, and the
course of issues, as counts that cannot point to a person. Downloads of the
published data, with the origin and the license of every record, and with
sources under different terms kept apart. Lists, forms for town walks and
summaries on paper. A summary of evidence for a council or a plan.

**Leaves out.** Ranking of places or areas. Prediction. Analysis of
persons.

**Before it starts.** M5 is done.

**Done when.**

1. its units are reviewed and on `main`, and the gates pass;
2. a download can be read back by the program, and no count below the
   threshold is published, each shown by a test;
3. a partner has used a summary or a printed form for a real purpose, and
   what they found is on record;
4. the owner approves the release.

### M7 Pilot readiness

*Direction. Its order and purpose are agreed; what follows is defined again
after M2, and is not yet a commitment.*

**For.** Everything that a site with people's contributions owes the
public and the law before it opens.

**Contains.** A privacy notice, terms of use and a statement of
accessibility in three languages. A contact that does not need the web.
Granting and withdrawing powers on a site, with a record of every such act.
Handling requests about personal data. Procedures for incidents, for abuse
and for moderation, each rehearsed. A test of accessibility by the method
of the standard, with users of assistive technology, and its published
result. A review of security by somebody outside the project. Material for
partners, and the questions by which the pilot will be judged.

**Leaves out.** The pilot itself.

**Before it starts.** M6 is done. The pilot area and its partners are
agreed, and the operator is in place.

**Done when.**

1. its units are reviewed and on `main`, and the gates pass;
2. the reviews of accessibility and of security have taken place, and every
   finding is fixed or accepted by the owner in writing;
3. an incident and a request about personal data have been rehearsed on a
   site that was installed as M3 describes;
4. the operator, the partners and the owner agree that the site may open;
5. the owner approves the release.

### Pilot

A public pilot in one area with its partners. When it ends, what was
learned is written down, and the roadmap after it is planned with it.
Version 1.0.0 is a decision of the owner, and nothing above implies it.

## Work that runs beside the milestones

Four things are not units of code, and they decide more than code does.

| Track | What it is | Which milestones wait for it |
|---|---|---|
| **Partners** | A group of people with disabilities and of organizations who co-design, and how their work is paid. Later, a pilot area and its municipality | M2 cannot end without the group. M5 needs a body that answers. M7 needs the pilot area |
| **Operator and law** | Who operates a site and answers for personal data; a lawyer; a privacy impact assessment; the legal texts | Nobody outside the project uses an account (M4) before the first three. M7 needs the texts |
| **Evidence of accessibility** | What has been checked, how, and by whom, at each release | Every milestone. It is planned in M2 and proven before the pilot in M7 |
| **Languages** | Japanese and Easy Japanese that readers of both have reviewed; documents in Japanese for operators and partners | M2 for the interface, M3 for the operator's guide, M7 for the legal texts |

## Not placed yet

Work that the project will probably need and that has no milestone yet.
Each is the owner's to place, or to leave out.

| Candidate | Where it would fit |
|---|---|
| More layouts of open data: other standard datasets of municipalities | With the first scope of the pilot, before or within M4 |
| Search for a place by its name | M2, if the sessions show that people need it to find a place |
| A demonstration site that the project itself runs in public | After M3 |
| A read-only public site of a first municipality | After M2 and M3 |
| Notice of changes: "tell me when this place is confirmed again" | After M4 |
| An interface for other programs | After M6, when the downloads have shown what is wanted |
| Data under licenses that ask for sharing alike | With the downloads of M6 that keep sources apart |

**Not on the roadmap at all:** route planning, tracks of movement,
automatic publication by a model, photographs, an application to install,
coverage of the whole country. See the non-goals of the
[charter](./docs/src/project/charter.md).

## What comes back to the owner

| Needed before | Decision |
|---|---|
| The first conversation with a partner | A working wording of the name and the tagline in Japanese |
| M2 can end | The co-design group, and how its work is paid |
| M3 ends | Documents in Japanese for operators; whether the project runs a demonstration site, and where |
| M4 starts | What M4 to M7 contain, defined again after M2 |
| The design of M4 is accepted | Accounts for people under 16; photographs |
| Anybody outside the project uses an account | Who operates a site; a legal review and a privacy impact assessment as a gate |
| Contributions to the code from outside | A code of conduct; how the project says that AI models build it |
| M7 starts | The pilot area, with its municipality; a contact that does not need the web; where the site is hosted |

Decided on 2026-12-28, beside this roadmap: the name and the tagline in
English, the direction of the first pilot, and the license under which
people contribute. What was decided, and the state of what is open, is kept
in the book:
[Open questions and decisions](./docs/src/project/open-questions.md).

## How this file changes

The roadmap is looked at again whenever an RFC is accepted, built, deferred
or replaced, and at the end of each milestone. A change of milestones is a
decision of the owner.
