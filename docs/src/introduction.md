# satorom

satorom is an open-source platform for making towns in Japan more accessible
and inclusive, together. It connects residents, people with disabilities,
community organizations, businesses and municipalities, so that what people
know and experience locally turns into improvements of the places they share.

It is public-interest technology. It is not a rating site, and it is not, first
of all, a map.

## What it does

One foundation serves two needs.

- **Before going out.** A person finds what is known about the accessibility
  of a place: each statement with its date, its method and its source. Where
  nothing is known, the page says so, because "no information" does not mean
  "no facility".
- **For the town.** What people observe is collected, checked, brought to
  whoever can act on it, and followed up, so that taking part leads somewhere.

## The state of the project

The project is at its first milestone, *Foundation*. As of 2026-12-28 the
program does three things:

- **It serves a demonstration** with invented data: a website in Japanese,
  Easy Japanese (やさしい日本語) and English, in plain HTML that needs no
  script, no cookie and no service of a third party.
- **It checks a dataset**: it reads the list of public toilets that a
  Japanese municipality publishes as open data, strictly, and reports what
  an import would bring in, without storing anything.
- **It stores a dataset and serves it**: it keeps the records in PostgreSQL,
  and serves the public places from a part of the database that holds
  nothing else.

Behind all of them is the same code: it keeps the license and the credit of each
source, and it derives what is known about a place from the observations of
it, by rules that a reader can follow, without a score.

**Release 0.1.0 is for trying, and it is not ready to run a public site.** Not
built yet: what an operator needs to run one, contributions by people,
review and moderation, referral of issues to those who can act, and what
follows from them. The [roadmap](https://github.com/nabbisen/satorom/blob/main/ROADMAP.md)
gives their order, which the owner of the project approved on 2026-12-28.

No conformance to an accessibility standard is claimed. The site is designed
for JIS X 8341-3:2016 level AA, and it has not been tested by people who use
assistive technology. [Accessibility](design/accessibility.md) says what has
been checked and how.

## Where to read on

| You want to | Read |
|---|---|
| understand why the project exists, its goals and non-goals | [Charter](project/charter.md) |
| know what it has to do, and how well | [Requirements](project/requirements.md) |
| know what comes when | [Implementation plan and schedule](project/implementation-plan.md) |
| know how quality is kept | [Quality plan](project/quality-plan.md), [Testing strategy](design/testing-strategy.md) |
| see what is undecided | [Open questions and decisions](project/open-questions.md) |
| try the program, check a dataset, or store and serve one | [Running satorom](guide/running.md) |
| plan to run a site | [Operations](guide/operations.md) |
| publish data that satorom can read | [Data sources and licenses](reference/data-sources.md) |
| understand the data | [Domain model](design/domain-model.md), [Data model](design/data-model.md), [Data lifecycle and correlation](design/data-lifecycle.md) |
| understand who may do what, and what talks to what | [Roles and permissions](design/roles-and-permissions.md), [Networking](design/networking.md) |
| understand the risks | [Threat model](design/security.md), [Privacy](design/privacy.md) |
| change the code | [Development](guide/development.md), then [Architecture](design/architecture.md) |
| know why a design is as it is | [Decision records](adr/README.md) |
| look up a word | [Glossary](reference/glossary.md) |

## How to read a statement in this book

The book describes things that exist and things that are planned, and says
which is which with four words:

| Word | Means |
|---|---|
| **Built** | In the repository, and verified by tests or checks that are named |
| **Designed** | Decided and written down. Not built |
| **Proposed** | A proposal of the architect. It waits for an RFC, or for a decision of the owner |
| **Open** | Nobody has decided |

The words in this book are used as the [glossary](reference/glossary.md)
defines them. Three of them carry the design: a **place** is a thing in the
town, an **observation** is the event of somebody stating something about it,
and a **condition** is what the observations say when they are read together.
