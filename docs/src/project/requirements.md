# Requirements

What the platform has to do and how well, and where each requirement comes
from. The [charter](charter.md) gives the goals (G), the non-goals (NG) and
the principles (P); this page turns them into requirements that can be
checked.

## How to read this page

Every requirement has an identifier that does not change. An identifier is
never reused: a requirement that is dropped keeps its line and says so.

| Prefix | Kind |
|---|---|
| `BR` | Business requirement: what the mission needs, whoever builds it |
| `FR` | Functional requirement: what the program and the project do. The first digit names the group in which the requirement was written, and never changes. The milestone is the heading under which it stands |
| `QR` | Quality requirement: how well, measured or reviewed |
| `C` | Constraint: given from outside, not ours to change |

Each requirement has one of four states, and this book uses these words in
this sense everywhere:

| State | Means |
|---|---|
| **Built** | In the repository, and verified by the tests or checks that are named |
| **Designed** | Decided and written down, in an RFC or a decision record. Not built |
| **Proposed** | The architect's proposal. It waits for the RFC of its milestone, or for a decision of the owner |
| **Open** | Nobody has decided. See [Open questions and decisions](open-questions.md) |

The milestones M1 to M7 are those of the roadmap and of the
[implementation plan](implementation-plan.md), which the owner approved on
2026-12-28: M1 to M3 as planned work, M4 to M7 as the direction. A
requirement after M1 stays *Proposed* until the RFC of its milestone
settles it. Those of M2 and M3 are *Designed* since the owner accepted RFC
002 and RFC 003 on 2026-12-31; three of M2 are not, because they need the
people concerned (FR-602, FR-606 and QR-A6). Those of M4 to M7 may change
when these milestones are defined again. The groups FR-6xx and FR-7xx are
younger than FR-2xx to FR-5xx and stand before them, because their
milestones come first.

## Business requirements

| | Requirement | For | Why |
|---|---|---|---|
| BR-01 | Every published statement about a place shows its date, its method and its source. What is not known is shown as not known. There is no score | G-1, G-6 | A person decides whether to go out on it, and has to be able to judge it (P2) |
| BR-02 | The platform is useful before anybody has contributed: it starts from data that public bodies publish | G-1, G-5 | An empty platform gets no contributors, and public data deserves to reach people |
| BR-03 | Anybody can take part without revealing a disability, including people who do not use the web, through a helper or on paper | G-2, G-3 | Otherwise the people concerned are the ones left out (P4, P7) |
| BR-04 | Conflicting statements stay on record and are shown as a dispute. Nothing that a person stated is overwritten by another person's statement | G-1, G-6 | Overwriting destroys the evidence that something is in doubt (P3) |
| BR-05 | An issue has a visible course from receipt to follow-up, with the body that can act on it and its answer. What the platform cannot do is said, with the place to turn to | G-2 | Reports that lead nowhere end participation (P6) |
| BR-06 | People with disabilities take part in deciding the vocabulary, the wording, the interface and the governance | G-3 | Nothing about us without us (P1) |
| BR-07 | Municipalities, councils and residents can obtain evidence for plans, budgets and proposals: counts and lists by area and time, without data about persons | G-4 | The Barrier-Free Act gives processes that need evidence, and few use them |
| BR-08 | The platform itself is accessible: the Japanese standard at level AA as the base, Easy Japanese as a language of the site, and no function that needs a map, a mouse or a script | G-1, G-3 | A platform about accessibility that shuts people out is worse than none (P5, P7) |
| BR-09 | The platform complies with Japanese law on personal information, on discrimination and reasonable accommodation, and with the terms of every dataset it uses | G-6 | It handles data near to disability, and it is run by small bodies that cannot afford a failure |
| BR-10 | The code, the vocabulary and the published data are open, with the origin and the license of every record | G-5 | Openness is what lets the commons outlive its makers (P8) |
| BR-11 | A small organization can run a site at low cost, on its own machine, without the founders and without a contract with a vendor | G-5 | Services that end take the knowledge with them (P9) |
| BR-12 | People are protected from harm through the platform: false or abusive statements, exposure of a person, and content that sends somebody into danger | G-6 | A public record about places and businesses can be misused |
| BR-13 | Residents, organizations, owners of places and municipalities each have a part, with powers that fit it, and across the boundaries of municipalities | G-2, G-4 | A journey crosses towns, and the body that can act is often not the municipality |
| BR-14 | The effect of the platform can be measured without profiling anybody | G-1 to G-6 | The goals are checked by their measures, and privacy is one of the goals |

## Functional requirements

### M1 Foundation: read

| | Requirement | From | State | Verified by |
|---|---|---|---|---|
| FR-101 | An operator states the source, license, credit and date of a data file in a manifest. A file without a valid manifest, or under a license that the platform does not know, is not read | BR-09, BR-10 | Built | `satorom-import`: `manifest/tests.rs`; `satorom-domain`: `provenance/tests.rs` |
| FR-102 | The standard list of public toilets is read strictly, in UTF-8 or Shift_JIS. A record that cannot be read is set aside with its reason, and an empty cell is never read as "no". A record lies on one line and has as many cells as the header row, and the name of an area is taken only from where its code is: no line of a file goes unreported, and no answer is read from another column | BR-01, BR-02 | Built | `satorom-import`: `decode/tests.rs`, `public_toilets/tests.rs` |
| FR-103 | An import can be tried without storing anything, and reports what it would bring in | BR-11 | Built | `satorom`: `check/tests.rs`, and `tests/process.rs`, which runs the command |
| FR-104 | The same file under the same manifest always gives the same places, observations and identifiers | BR-10 | Built | `satorom-domain`: `ingest/tests.rs`, `id/tests.rs` |
| FR-105 | What is known about an attribute of a place is derived from its observations by the published rules: one voice per source, sightings lead, differences are current or earlier, disputed or agreed, current or stale | BR-01, BR-04 | Built | `satorom-domain`: `condition/tests.rs` |
| FR-106 | The public reads only what the publication step returns | BR-09, BR-12 | Built | `satorom-domain`: `publication/tests.rs`, `catalog/tests.rs`; gate `db`: `satorom-store`: `catalog/tests.rs` |
| FR-107 | Places are listed by area, can be narrowed to those that are reported to have chosen facilities, and are shown twenty at a time | BR-01 | Built | `satorom-web`: `app/tests.rs`, `query/tests.rs`, `route/tests.rs` |
| FR-108 | The page of a place shows each known attribute with value, state, date, method and number of sources; the attributes that are not known; the position as text with a link to a map; and the sources, each with its credit and its license | BR-01, BR-10 | Built | `satorom-web`: `app/tests.rs`, which asserts each of these parts on the page of a place |
| FR-109 | Every source is listed with its license and its credit, on a page to which every page links | BR-10 | Built | `satorom-web`: `app/tests.rs` |
| FR-110 | Every page exists in Japanese, Easy Japanese and English, at an address of its own, and `/` chooses by what the browser asks for | BR-08 | Built | `satorom-web`: `locale/tests.rs`, `messages/tests.rs`, `app/tests.rs` |
| FR-111 | A demonstration with invented data runs from the program alone and says on every page, in every language, that it is one | BR-11 | Built | `satorom-import`: `demo/tests.rs`; `satorom-web`: `app/tests.rs` |
| FR-112 | The program says whether it runs and whether it can serve | BR-11 | Built | `satorom-web`: `app/tests.rs`; `satorom`: `tests/process.rs` |
| FR-113 | Records and the published projection are stored in a database, and the web server can read the projection only | BR-09, BR-11 | Built | Gate `db`: `satorom-store`: `keeper/tests.rs`, `owner/tests.rs`, `catalog/tests.rs`; `satorom`: `tests/db.rs` |
| FR-114 | A later edition of a dataset is imported as a new batch, and the source speaks through its newest edition alone. A place that it no longer lists, and a statement that it no longer makes, leave the public pages and stay on record. An import that would take either away is refused until the operator allows it | BR-01, BR-04 | Built | `satorom-domain`: `catalog/tests.rs`; gate `db`: `satorom-store`: `keeper/tests.rs`, `catalog/tests.rs`; `satorom`: `tests/db.rs` |

### M2 Experience

| | Requirement | From | State |
|---|---|---|---|
| FR-601 | The environments of use are defined: the devices, operating systems, browsers, assistive technologies and conditions that the platform supports, each at one of three levels: checked in the gates, checked by hand at every release, expected to work | BR-08 | Designed (RFC 002) |
| FR-602 | The people whom the platform is for, and the tasks that each has to be able to finish, are described with the people concerned, and the tasks are used as acceptance tests | BR-06, BR-08 | Proposed |
| FR-603 | The interface is built from patterns that are defined once: list, detail, form, error, confirmation, a state that changes, signing in. Each pattern is a page of the program that the audit and the browser check | BR-08 | Designed (RFC 002) |
| FR-604 | One thing has one term in each of the three languages, in a glossary that readers of Japanese and of Easy Japanese have reviewed | BR-06, BR-08 | Designed (RFC 002) |
| FR-605 | A plan of accessibility names the target, the method of testing, the pages, who tests and what is published. The site has a statement of accessibility and a way to report a barrier of the site itself | BR-08 | Designed (RFC 002) |
| FR-606 | Users of assistive technology and readers of Easy Japanese have used the pages, and every finding is fixed or decided on record | BR-06, BR-08 | Proposed |

### M3 Operate

| | Requirement | From | State |
|---|---|---|---|
| FR-501 | An operator can install, back up, restore, upgrade and watch a site by following the documentation | BR-11 | Designed (RFC 003) |
| FR-701 | One way of running a site is supported and documented as a decision: one machine, the program as a service, the database beside it, a proxy with TLS in front | BR-11 | Designed (RFC 003) |
| FR-702 | A release is built by the build server for the supported machines, with checksums, a signature and a list of what it contains, and can be verified by somebody who did not make it | BR-10, BR-11 | Designed (RFC 003) |
| FR-703 | A command checks an installation and says in plain words what is wrong and what to do | BR-11 | Designed (RFC 003) |
| FR-704 | Every setting is documented in one place, and a wrong setting is refused at start with its name and the reason | BR-11 | Built | `satorom`: `settings/tests.rs`, which holds the page of settings to what the program says, and `tests/process.rs`, which starts the program with each wrong setting |
| FR-705 | A site of every released version can be upgraded with its data | BR-11 | Designed (RFC 003) |
| FR-706 | A reference configuration of the proxy gives TLS, limits on requests and the headers, and is started in a test | BR-11, BR-12 | Designed (RFC 003) |
| FR-707 | The operator's guide exists in English and in Japanese | BR-11 | Designed (RFC 003) |
| FR-708 | An operator takes a source off the public pages with one command, and puts it back with another. The record keeps everything, and the reason | BR-11, BR-12 | Designed (RFC 003) |
| FR-709 | A release that reads a file differently can read a file that is on record again, and the program names every source that waits for it | BR-11, BR-12 | Designed (RFC 003) |

### M4 Contribute

| | Requirement | From | State |
|---|---|---|---|
| FR-201 | A person can open an account with a way to sign in that needs no password to remember and no puzzle to solve, and that asks for nothing else | BR-03, BR-09 | Proposed |
| FR-202 | A contributor can state values of attributes of a place, from the vocabulary, with the date and the method, and may add under which circumstances the observation was made | BR-03, BR-04 | Proposed |
| FR-203 | A contributor can report a barrier that belongs to no known place. It is attached to a public place or to a cell of the national grid | BR-03, BR-09 | Proposed |
| FR-204 | Contributions are reviewed before they are public where the rules of review say so. A reviewer can accept, refuse or redact, each with a reason on record | BR-12 | Proposed |
| FR-205 | A helper can enter an observation for another person, and an organization can enter observations that arrived on paper. The record says that it was entered by a helper | BR-03 | Proposed |
| FR-206 | A contributor can see, withdraw and delete what they gave, and delete the account. Deletion reaches the projection, exports under the platform's control and, within a stated time, backups | BR-09 | Proposed |
| FR-207 | Anybody can report content as wrong or harmful, without an account | BR-12 | Proposed |
| FR-208 | Places that need confirmation, because reports differ or the information is stale, are offered to contributors as tasks | BR-01, BR-04 | Proposed |

### M5 Respond

| | Requirement | From | State |
|---|---|---|---|
| FR-301 | Observations of a barrier are gathered into an issue with a course: received, checked, referred, answered, followed up, closed | BR-05 | Proposed |
| FR-302 | An issue is referred to the body that can act on it, and the referral and the answer are on record and public | BR-05, BR-13 | Proposed |
| FR-303 | An organization has representatives who answer for it. The owner of a place can state what the place offers, shown as a statement of the owner | BR-13 | Proposed |
| FR-304 | After an answer that announces an improvement, the platform asks for a new observation, and shows whether the improvement was confirmed | BR-05, BR-01 | Proposed |
| FR-305 | Where a matter is an emergency or belongs to an official procedure, the platform says so before the person has written anything, and names the place to turn to | BR-05, NG-1, NG-2 | Proposed |

### M6 Understand

| | Requirement | From | State |
|---|---|---|---|
| FR-401 | For an area, the platform shows how much is known, how current it is, and the course of issues, as counts that cannot point to a person | BR-07, BR-14 | Proposed |
| FR-402 | The published data can be downloaded, with the origin and the license of every record, and with sources under different terms kept apart | BR-10 | Proposed |
| FR-403 | Lists, forms for town walks and summaries can be printed | BR-03, BR-07 | Proposed |
| FR-404 | A summary of evidence can be produced for a council, a plan or a proposal by residents | BR-07 | Proposed |

### M7 Pilot readiness

FR-501 stands under M3 Operate.

| | Requirement | From | State |
|---|---|---|---|
| FR-502 | The site has a privacy notice, terms of use and a statement of accessibility in its three languages, and a contact that does not need the web | BR-08, BR-09 | Proposed |
| FR-503 | People with authority on a site can grant and withdraw powers, handle requests about personal data, and see a record of every such act | BR-09, BR-13 | Proposed |

## Quality requirements

A target that has not been measured says so. "Reviewed" means a review by a
person with the stated role; "gate" means a check that every change passes.

### Accessibility

| | Requirement | State | Verified by |
|---|---|---|---|
| QR-A1 | Every public page is designed for JIS X 8341-3:2016 level AA and for the criteria that WCAG 2.2 adds at A and AA | Built for the pages of M1, at evidence levels 1 and 2, and at level 3 for what one browser can show | Gates: the audit over every page in every language; `e2e`, the rendered pages in Chromium with axe-core |
| QR-A2 | No conformance is claimed before a test by the method that the claim needs | Built: the site says so | Review at each release |
| QR-A3 | Every function works without a script, a mouse, a map or color vision | Built for M1 | Gates: the content security policy and the audit; `e2e`, in which the keyboard alone reaches every link and control |
| QR-A4 | Every message exists in all three languages, and in Easy Japanese every kanji has a reading | Built | Gate: tests of the catalogs |
| QR-A5 | Text and controls meet the contrast ratios in the light and the dark theme, and the focus is visible | Built | Gates: tests of the stylesheet; `e2e`, which measures the outline of the focus on the rendered page in both themes |
| QR-A6 | The pages are used by people who use assistive technology in M2, are tested by the method of the standard before a public pilot, and are looked at again after every large change of the interface | Proposed (M2, M7) | Record of the sessions; report of the test |

### Privacy

| | Requirement | State | Verified by |
|---|---|---|---|
| QR-P1 | The platform holds no profile of disability, and has no field for one | Built: no account exists. Designed for M4 ([ADR 0006](../adr/0006-context-not-profile.md)) | Review of every schema change |
| QR-P2 | Reading needs no account, no cookie and no script, and causes no request to a third party | Built | Gate: tests of the headers and of the audit |
| QR-P3 | The log of the program holds no address of a client, no path, no query and no browser name. A line has a bounded length: a method is named as HTTP names it, or as `other` | Built | Gate: `guard/tests.rs`; `satorom`: `tests/process.rs`, which reads the log of a served request |
| QR-P4 | Published positions are those of public places or of grid cells; no random offset is used | Designed ([ADR 0005](../adr/0005-location-privacy.md)) | |
| QR-P5 | Published identifiers and dates do not reveal when a person acted or how much | Built for identifiers; Designed for contributions | `id/tests.rs` |
| QR-P6 | Counts that could point to a person are not published | Proposed (M6) | |
| QR-P7 | A privacy impact assessment is reviewed before personal data is collected | Proposed (before M4 goes live) | The assessment |

### Security

| | Requirement | State | Verified by |
|---|---|---|---|
| QR-S1 | No `unsafe` code in the workspace | Built | Gate: lint |
| QR-S2 | Text from outside is never interpreted as markup, script or address | Built | Gate: `app/tests.rs`, the audit |
| QR-S3 | Every response that the site makes carries the security headers, and the content security policy allows no script and no inline style. What is no request is answered by the HTTP library itself (400, 414, 431): without a body, and without these headers | Built | Gate: `guard/tests.rs` |
| QR-S4 | Dependencies have no known vulnerability, come from the public registry, and carry a listed license | Built | Gate: `deny` |
| QR-S5 | The web server cannot read the records, by the rights of its database role | Built | Gate `db`: `satorom-store`: `owner/tests.rs`; `satorom`: `tests/db.rs`, which gives the website rights that it must not have and asserts that `serve` does not start |
| QR-S6 | The threat model is reviewed at every release, and a review by somebody outside the project precedes a public pilot | Built for the review at a release: the first is recorded in the threat model, for 0.1.0. The review from outside is Proposed (M7) | [Threat model](../design/security.md), "Record of reviews" |
| QR-S7 | The program does not listen where other machines can reach it, unless it is told that they may | Built | `satorom`: `serving/tests.rs`, and `tests/process.rs`, which starts the program at such an address and listens at none |

### Reliability and performance

| | Requirement | State | Verified by |
|---|---|---|---|
| QR-R1 | No request runs longer than 15 seconds; a failure gives a page that says so, in the language of the address, without its cause. No connection is waited on without a limit: 15 seconds for the head of a request, 30 until the client has taken the answer, 256 connections at a time, and 20 seconds for the end of the program. The program does not wait for its log: a line that cannot be written is lost and counted, and the site goes on | Built | Gate: `guard/tests.rs`, `app/tests.rs`; `satorom`: `serving/tests.rs`, which holds each kind of connection against its limit; `log_writer/tests.rs` and `tests/process.rs`, which serve with a log that nobody reads |
| QR-R2 | A failure of the data does not stop the program: it reports not ready, and serves again as soon as the data answers again, without a restart | Built | Gate: `app/tests.rs`; gate `db`: `satorom`: `tests/db.rs`, which takes the database away from a running site and gives it back |
| QR-R3 | A page of M1 is sent in one response plus one stylesheet, and the HTML of a list page stays below 100 kB | Designed (RFC 003). Not measured | |
| QR-R4 | A site with 100,000 places answers a list request within half a second on a machine with two cores and 2 GB | Designed (RFC 003). Not measured | |
| QR-R5 | A site can be restored from its backup to another machine; this is tried in the gates, and on a running site at least twice a year | Designed (RFC 003) | |

### Maintainability and openness

| | Requirement | State | Verified by |
|---|---|---|---|
| QR-M1 | Every change passes the gates: format, lints as errors, tests, dependencies, documentation, rules | Built | [Quality plan](quality-plan.md) |
| QR-M2 | A design is accepted as an RFC before it is built, and a decision of design has a record | Built as a process | Gate `rules` for the form; review for the substance |
| QR-M3 | Every public item and every module is documented, and the book builds | Built | Gate: lint, `docs` |
| QR-M4 | The formats that others write, the manifest and the vocabulary, carry a version, and a file of an older version stays readable or is refused with a reason | Built for refusal | `manifest/tests.rs`, `vocabulary/tests.rs` |
| QR-M5 | The program is one binary for Linux that needs nothing but its database | Built | Gate: `satorom`: `tests/process.rs` starts the built program alone, in an empty directory with an empty environment; gate `db`: `tests/db.rs` does so with no setting but the address of the database |
| QR-M6 | Everything in the repository is in English; the interface is in Japanese, Easy Japanese and English | Built | Gate: tests of the catalogs |

## Constraints

| | Constraint |
|---|---|
| C-1 | The law of Japan: the Act on the Protection of Personal Information, the Act for Eliminating Discrimination against Persons with Disabilities, the Barrier-Free Act. See [Law and standards](../reference/law-and-standards.md) |
| C-2 | JIS X 8341-3:2016 is the standard in force, and a claim of conformance follows the method of the Web Accessibility Infrastructure Committee |
| C-3 | The terms of each dataset decide what may be done with it. Data under a license that requires sharing alike is not mixed with other data |
| C-4 | The license of the code is Apache-2.0 |
| C-5 | A site is run by a small operator: one machine, no team on call |
| C-6 | A site that serves people in Japan is hosted in Japan, unless the owner decides otherwise |

## Tracing

A requirement is traced in three places:

1. **To its origin**: the columns *For* and *From* above.
2. **To its design**: the RFC of the milestone names the requirements that
   each unit covers.
3. **To its evidence**: the column *Verified by* names the tests or the
   review. Names of tests are sentences that state the rule, so that a
   reader can find the test of a requirement by its words.

A requirement that is *Built* without an entry under *Verified by* is a
defect of this page.
