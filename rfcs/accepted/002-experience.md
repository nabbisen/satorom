# RFC 002 — Experience

**Status.** Accepted (2026-12-31)
**Tracks.** Milestone M2 of the roadmap: requirements FR-601 to FR-606 and QR-A6 ([Requirements](../../docs/src/project/requirements.md)).
**Touches.** Four pages of the book that are new, and the page on accessibility; the checks in a browser; the demonstration, which gains pages of patterns; the pages of M1; the site's own page on accessibility.

**Accepted** by the owner on 2026-12-31, for its eight units of design and
building (units 01 to 08), and with them the environments of use as their
page lists them. Two of the eight need a reader or a contact to be
finished. The three points of section 13 that concern people are decided
with the co-design group, and units 09 to 11 wait for it. The milestone
cannot end without them. The owner asked that each point be held against
what the project wants of a design before anything is built: three points
did not hold, and section 13 lists them.

## 1. Problem and motivation

M1 built pages that pass every check a machine can make in one browser.
Nobody has used them with a screen reader, on a telephone, with a contrast
theme, or as a reader of Easy Japanese. The page on accessibility lists
this as not checked, and a page can pass every check and still be hard to
use.

M4 will add the first pages on which people give something: forms,
mistakes, signing in, a state that changes. If those are designed first and
tried with people afterwards, they are built twice, and the people they are
for are asked to approve what is finished instead of shaping it. The
charter's first principle is that the platform is made with the people it
is for.

Three things are therefore settled before any page of M4 is designed: where
the site has to work and how the project knows that it does; the patterns
that every page is built from, and the words; and how accessibility is
tested, by whom, and what is published of it.

## 2. Goals

1. For every environment in which people use a site, the project says what
   it does to know that the site works there, and does it.
2. Every page is built from patterns that are defined once, built once, and
   checked by the audit and in the browsers.
3. One thing has one name, in each of the three languages.
4. People who use assistive technology and readers of Easy Japanese have
   used the pages, and what they found is answered on record.
5. The site says truthfully what was tested, how, and how to report a
   barrier.

## 3. Non-goals

- Building contributions, accounts or signing in. M2 builds their patterns
  as pages of the demonstration that store nothing.
- A claim of conformance. The test by the method of the standard comes
  before a public pilot (M7).
- A map of our own, and an application to install.
- A new look. M2 makes the interface consistent and usable; it does not
  restyle it.
- A form on the site for reporting a barrier. That needs a place to keep
  what people send, which is M4. M2 names a contact.

## 4. Scope

Eleven units, in three groups.

| Unit | Delivers | Who | Requirements |
|---|---|---|---|
| **Design** | | | |
| 01 | The environments of use: the page [Environments of use](../../docs/src/design/environments.md), which is drafted with this RFC, approved | Architect; the owner approves | FR-601 |
| 02 | The words: a glossary with one term for one thing in Japanese, Easy Japanese and English, and the rules of writing for each language | Architect; a reader of each language reviews | FR-604 |
| 03 | The interface: how the site is laid out and navigated, and the patterns, each with its states, its words and its rules | Architect | FR-603 |
| 04 | The plan of accessibility: target, method of testing, pages, who tests, what is published; the text of the site's statement; how a barrier is reported | Architect; needs a contact that can be named | FR-605 |
| **Building** | | | |
| 05 | The checks of level 1: Firefox and WebKit beside Chromium; forced colors, text at 200 %, wider spacing, no stylesheet, paper | Team | FR-601, QR-A1, QR-A3, QR-A5 |
| 06 | A screen reader on the build server: a trial, with a report and a recommendation | Team | Prepares QR-A6 |
| 07 | The patterns as pages of the demonstration | Team | FR-603 |
| 08 | The pages of M1 brought to the patterns and the words; the site's page on accessibility as the plan says | Team | FR-603, FR-604, FR-605 |
| **With people** | | | |
| 09 | People and tasks: who the platform is for and what each has to be able to finish, written with the co-design group; the lists of steps for the checks by hand | Architect, with the group | FR-602 |
| 10 | The checks by hand of level 2, done once, on record | People | FR-601 |
| 11 | Sessions on the pages of M1 and on the patterns; every finding fixed or decided | Architect prepares; people take part; the team fixes | FR-606, QR-A6 |

## 5. Behavior that people see

**A visitor** sees the same site, more consistent: the same place for the
same thing on every page, one word for one thing, and a page on
accessibility that says what was tested, with which browsers and assistive
technologies, by whom and when, what is known not to work, and whom to
tell about a barrier, with a way that does not need the web.

**A person who tries the demonstration** finds a section of patterns: each
pattern as a page that can be used, in the three languages. A form can be
filled in wrongly and says what is wrong; a step can be confirmed; a state
changes. Nothing that is typed is kept after the answer, and every page of
the section says so, and says that it is a demonstration.

**A reader of the book** finds four new pages: the environments, the
interface, the glossary, and the plan of accessibility.

**The patterns** that unit 03 defines:

| Pattern | Decides |
|---|---|
| The frame of a page | Header, navigation, main content, footer; the skip link; where the language is changed; the title |
| A list | Order, pages of a list, a filter, what is said when nothing is found |
| A detail | Names and values; a state in words; source and date |
| A form | Labels, hints, required fields, groups; one question after another or all on one page |
| A mistake | Where it is said, in which words, how the focus gets there without script, what stays filled in |
| A confirmation | What was done, what happens next, how to take it back |
| A state that changes | How a page says that something is waiting, answered or closed, and since when |
| Signing in | Without a password, by something that is sent to the person: a link or a short code. The pattern shows both, and what a person sees at each step; which of them a site uses, and how it is kept safe, is decided by the RFC of M4, after people have tried both. The one cookie that signing in needs, and what is said about it |
| A time limit | When there is one, how it is said beforehand, and how more time is asked for without script |
| An error of the site | Not found, cannot answer, too many requests |
| A map | When one helps, and what stands beside it for those who cannot use one |

Each pattern has its rules for the three languages, and for Easy Japanese
in particular.

## 6. Architecture and design

**Levels of environments (unit 01).** Three levels, as the roadmap asks:
checked in the gates, checked by hand at every release, expected to work.
The page of environments gives the list, the reasons, and what is not
known. It says "expected to work" and never "not supported".

**The patterns are pages of the demonstration, and of nothing else (unit
07).** `satorom demo` serves them under an address of their own, in every
language. `satorom serve` does not have them: a site does not gain a form
before M4 designs what happens to what people send. The pages of patterns
go through the audit and the browsers like every other page, and a pattern
that is not a page there does not exist.

- A form of the demonstration is sent and answered by the program. It
  reads at most a few kilobytes, of a form and nothing else, and keeps
  nothing after its answer.
- **What a person types never travels in an address.** An address stays in
  the history of a browser, in what a person copies to somebody else, and
  in the log of a proxy. A form is sent in the body of a request. A mistake
  is answered at once, with the form as it was filled in. Where a later
  step needs an earlier answer, the page carries it in the form and sends
  it again. The page that confirms repeats nothing that was typed.
- Every page of patterns says at its top that it is a demonstration and
  that nothing typed there is kept or sent on, in the language of the page.
- The pattern of signing in shows every step and sends nothing.
- No pattern needs a script. Where a script would add comfort, the pattern
  says what the page does without it, and M2 adds no script.

**The checks of level 1 (unit 05)** extend the gate `e2e`. The checks are
written once and run in each browser. A condition, such as forced colors
or text at 200 %, is set in the browser by the means that the browser
offers for testing. Each new check has, as in M1, a page that is broken in
that one way and that it has to report.

**A screen reader on the build server (unit 06)** is a trial with a fixed
question: can NVDA, which is free, read pages of the demonstration on a
Windows machine of the build server, so that what it says is compared with
what it should say, on every change? If it can, dependably, the architect
proposes it as a check of level 1, and it answers continuously what M1
could not: how readings above kanji are spoken. If it cannot, the unit
says why, and NVDA stays at level 2. The unit builds nothing that the
gates depend on before that decision.

**The words (unit 02).** The glossary is a file that the program reads,
beside the catalogs of messages. A test holds the messages against it: a
term of the glossary is written as the glossary writes it, in each
language.

**Checks by hand (units 09 and 10).** For each environment of level 2
there is a list of steps, which follow the tasks. A record of a check
names the person's role, the date, the versions, and what happened at each
step. It is kept in the repository, without anything that identifies the
person unless they ask to be named.

## 7. Data, state and lifecycle

No data of the platform changes. M2 stores nothing that people type.

Notes of sessions are personal data of the people who take part. They are
not kept in the repository. What goes on record is each finding, in words
that do not point to a person, and its answer. How the notes themselves are
kept, and for how long, is agreed with the participants before a session,
in writing.

## 8. Compatibility and migration

- Addresses of pages do not change. Where a pattern needs another address,
  the old one leads to the new.
- Messages change where the glossary changes a term. The change log names
  the terms.
- The database does not change.

## 9. Security considerations

- **The forms of the demonstration** are the first thing in the program
  that reads what a visitor sends. They exist in `demo` only, read a
  bounded size, keep nothing, and what they show of it is text and never
  markup (T-05, QR-S2). The threat model gains this entry, with the rule
  that `serve` has no such address.
- **What a person types** is shown back to that person in the answer to
  the same request, as text, and goes nowhere else: not into an address,
  not into the log, which names the kind of page and nothing of a request,
  and not into a later request unless the person sends it again.
- **The pattern of signing in** sets no cookie and sends no mail in M2. It
  states what M4 will have to hold: one cookie, for the session only, that
  script cannot read.
- **A screen reader on the build server** is a program from elsewhere that
  runs there. It is fetched from its makers, pinned by its checksum, and
  runs in a job that can write nothing to the repository (as T-19).
- **Sessions with people** concern health and disability. Nothing of them
  is committed, and the privacy page says how notes are handled.

## 10. Operational considerations

A release gains a step: the checks by hand of level 2. Somebody has to do
them each time, and the release says which were done. This is a cost for
every release from now on, and section 13 asks who bears it.

## 11. Testing and verification

| What | How |
|---|---|
| Every kind of page in three browsers, and under each condition of level 1 | The gate `e2e` |
| Every pattern | Is a page; the audit and the gate `e2e` |
| The words | A test of the catalogs against the glossary |
| The pages of M1 follow the patterns | The audit gains the rules of the frame; review against the page of the interface |
| Level 2 | By hand, once in M2 and then at every release, on record |
| Whether people can finish the tasks | The sessions |
| The statement of the site | Review at each release: it says what was done, and nothing more (QR-A2) |

## 12. Alternatives considered

| | Why not |
|---|---|
| Design the pages of M4 and test them with people afterwards | Section 1 |
| A library of patterns as a site of its own, or as pictures | It would drift from the program. A pattern that the audit does not check is a promise |
| "Supported" and "not supported" browsers | It tells people that they are wrong. And it would be untrue: a page of HTML works in places that nobody listed |
| Only automated checks | They found nothing on the pages of M1, and nobody has yet used those pages with a screen reader |
| A service that tests with many browsers and devices | A third party that sees every page under test, for environments that are mostly not the ones the people of the survey use. Looked at again if level 2 proves too costly by hand |
| Script for the comfort of forms now | Every function has to work without it first. Whether comfort is added is decided when people have used the patterns |

## 13. Risks and unresolved questions

**Decided by the owner with this RFC, on 2026-12-31:** the environments
and their levels, as the page of environments lists them; and that the
eight units of design and building begin.

**Still the owner's, decided with the co-design group:**

| | Proposed |
|---|---|
| Who does the checks by hand, at every release | People of the co-design group, paid for it, with the owner as the fallback for what the owner can do. Without somebody, level 2 is empty and the page of environments has to say so |
| The devices and the license that level 2 needs | A license of PC-Talker, or a participant who has one; an iPhone and an Android telephone |
| The co-design group, and how its work is paid (D6) | As recommended before: a small paid group and one partner organization. Units 09 to 11 wait for it |
| A contact for reporting a barrier (D8) | A role address for mail now, named on the site's page on accessibility; a way without the web with the operator of a site |

**Corrected on 2026-12-31, after the acceptance and before anything was
built.** The owner asked for each point to be held against what the
project wants of a design. These did not hold:

| | What did not hold | Now |
|---|---|---|
| 1 | "What a later page has to know travels in the address." What a person types would then stay in the history of the browser, in a copied link and in the log of a proxy. The patterns are the model for the forms of M4, where what is typed is personal | What a person types never travels in an address (section 6) |
| 2 | A person who tries a form of the demonstration could believe that what they type is sent somewhere | Every page of patterns says that it is a demonstration and that nothing is kept |
| 3 | The pattern of signing in named one way, a link that is sent, in a cell of a table. That is a decision about security and about what people can use, taken without either | The pattern shows a link and a code. The RFC of M4 decides, after people have tried both |

**Risks:**

| Risk or question | Handling |
|---|---|
| The group does not exist when the desk work is done | The design and the building are reviewed and merged; the milestone stays open, and says so. Nothing of M4 is designed on patterns that people have not used |
| WebKit cannot be driven on the build server | Unit 05 tries it first. If not, Safari stays at level 2 alone, and the page of environments says that level 1 has two engines |
| A screen reader cannot be run dependably on the build server | Unit 06 is a trial, and nothing depends on it |
| Most screen readers may read a word with a reading twice | Not known for today's versions. The first check of level 2 records it. If so, unit 03 decides how the pages of Easy Japanese are listened to, with readers |
| Readings above kanji help some readers and disturb others | Decided with readers in the sessions, not at a desk |
| The numbers about use come from a survey that sampled nobody, and from 2024 | Said on the page. The fifth survey is not published yet; the page is looked at again when it is |
| The patterns for M4 are designed before M4 is defined again | They are the patterns that any contribution needs: a form, a mistake, a confirmation, signing in. What M4 contains is defined after M2, as the roadmap says |
| The standard is being revised to match WCAG 2.2 | The target already names the criteria that WCAG 2.2 adds. The plan of accessibility says what changes when the revision is in force |
| The Japanese and the Easy Japanese were written by the architect | Unit 02 is reviewed by readers of each, and unit 11 tries the words with the people they are for |

**Not tried by anybody:** Firefox and WebKit in the gate; forced colors in
any browser; a screen reader on any page of the site.

## 14. Acceptance criteria

M2 is accepted when the conditions of the roadmap are met:

1. the environments, the patterns, the words and the plan of accessibility
   are pages of the book, and the owner has approved the environments;
2. every pattern is a page that passes the audit, and the checks in every
   browser of the first level;
3. every environment of the second level has been checked by hand once, and
   the result is on record;
4. sessions with people have taken place for every group of people that
   unit 09 names, and every finding has an answer on record;
5. the pages of M1 follow the patterns;
6. the owner approves the release.

## 15. Implementation boundaries

- Units 01 to 04 are the architect's. Each is a page of the book, reviewed
  by the owner, and unit 02 by readers.
- Units 05 to 08 are built by the development team, each from its file in
  the handoff, which the architect writes when this RFC is accepted. Units
  05 and 06 need only unit 01. Unit 07 needs unit 03, and unit 08 needs
  units 02 to 04 and 07.
- Units 09 to 11 need the co-design group. The architect prepares them.
  Who is in a session, and what is written down, is agreed with the group.
- The team changes no message of the catalogs but as the glossary says, and
  no rule of the audit but by adding.
- `satorom serve` gains no address that reads what a visitor sends.

## 16. Release implications

M2 ends with a release. From it on, a release is preceded by the checks by
hand, and the site's page on accessibility is brought up to date for it.

The order of M2 and M3 is open: M3 needs nobody from outside and may end
first. RFC 003 asks the owner how releases are numbered then.
