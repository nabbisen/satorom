# Threat model

What could go wrong, on purpose or by mistake, and what answers it. This
page is reviewed at every release and whenever a boundary of trust changes.
To report a vulnerability, see `SECURITY.md` in the repository.

## Scope and method

**Scope.** Three parts, each marked: the program as it is today (*Built*);
the database of unit 07 (*Built*); contributions by people (*Proposed*),
listed so that their design answers them before it is accepted.

**Method.**

1. Draw how data flows, and where it crosses from one level of trust to
   another.
2. For each crossing, ask the six questions of STRIDE: can somebody
   **s**poof an identity, **t**amper with data, **r**epudiate an act, cause
   **i**nformation to be disclosed, **d**eny service, or **e**levate their
   rights?
3. Ask the questions of privacy as well: can data be **linked**, a person be
   **identified**, something be **disclosed** that was not meant to be?
   The page [Data lifecycle and correlation](data-lifecycle.md) holds that
   analysis; this page lists its threats.
4. Ask how a person with honest access could **misuse** the platform.
5. Rate each threat, name its controls and their state, and say what is left.

**Rating.** *Impact*: **high** means harm to a person, or a loss of trust
that is hard to repair, such as a leak of personal data or wrong information
shown as current; **medium** means a site that cannot serve, or wrong
information that is marked as such; **low** means a nuisance. *Likelihood*
is high, medium or low by judgment. The risk that is left after the
controls is given in the last column.

## What is to be protected

| Asset | Why it matters |
|---|---|
| The correctness of what is published | People decide whether to go out on it |
| The origin of every statement | Trust rests on knowing who said what and when |
| The availability of the site | It is used at the moment of need |
| Personal data | None is held today. With contributions it becomes the most sensitive asset |
| The source code, the build and the releases | Operators run what the project publishes |

## Who might do harm

| Actor | Wants or does |
|---|---|
| An anonymous sender of requests | Curiosity, automated scanning, defacement, taking a site down |
| A publisher of data, by mistake | A file that is malformed, huge, or wrong |
| An operator, by mistake | A wrong manifest, a wrong date, a wrong setting |
| A compromised dependency or build tool | Running code in the build or in the program |
| *Later:* a dishonest contributor | False statements, for a cause, for a business, or for fun |
| *Later:* somebody who looks for a person | Who contributed, where they were, what disability they have |
| *Later:* a person with authority on a site | Looking at or changing what they should not |

## Flows and boundaries

```text
            B1                  B2                   B3
 browser ───────▶ proxy ───────────▶ website ───────────▶ database
                                                              ▲
            B6                  B4                            │ B3
 publisher ─────▶ file ───────▶ operator's commands ──────────┘
                                 (adapter)

            B5
 developer ─────▶ repository ──▶ build server ──▶ program, documentation site
```

| | Boundary | What crosses it |
|---|---|---|
| B1 | The internet to the site | Requests: an address, a query, headers |
| B2 | The proxy to the program | The same, on the machine |
| B3 | A program to the database | Queries and their results |
| B4 | The operator to the program | Commands, manifests, settings, passwords |
| B5 | A developer to what operators run | Source code, dependencies, the build |
| B6 | A publisher to the operator | A data file |

Whatever arrives across a boundary is not trusted.

## Threats to the program of today (Built)

| | At | Kind | Threat | Controls | Left |
|---|---|---|---|---|---|
| T-01 | B1, B6 | Tampering | Markup or script inside a name or an address of a dataset is run in a visitor's browser | Every value is escaped by the templates; no value of data becomes markup; the policy of the pages allows no script and no inline style. A test sends hostile text through every page that shows text from data, in every language: as the name of an area, as the name, address and whereabouts of a place, and as the title, publisher and credit of a source | Low |
| T-02 | B1 | Spoofing | A hostile site shows a page of the platform inside a frame to trick a visitor | Framing is forbidden twice over, and the pages tell the browser to keep them apart from other origins | Low |
| T-03 | B1 | Disclosure | Somebody learns which places a visitor looked at | No request to a third party, and the audit of pages refuses what would make a browser connect to another host; no referring address; the log of the program holds no address, path or query. A test reads the log | Medium: the log of a proxy, and the network on the way, see addresses. TLS and retention are the operator's |
| T-04 | B1 | Denial | Requests that cost much, very many requests, or connections that are opened and then left | A limit of 15 seconds for an answer, and one for every other wait on a connection: 15 seconds for the head of a request, whether a part of it came or nothing, and 30 until the client has taken the answer. At most 256 connections at a time, and fewer where the process may open fewer than 304 files: the program fits the bound to that, and does not start with room for fewer than 16. The program ends within 22 seconds of being told to, whatever is open: 20 for its connections and 2 for its log. Lists in pages of twenty; no search in text; no body is read; values are parsed strictly | **Medium: the program has no limit of rate.** A proxy has to give it. Where the program cannot read how many files it may open, it holds 256 connections and says so, and the bound does not protect it there |
| T-05 | B1 | Tampering | A crafted query or address reaches code that trusts it | The query is parsed into typed values or refused; unknown filters are ignored; identifiers have one accepted form | Low |
| T-06 | B1 | Disclosure | An error page tells about the inside | Pages for errors say nothing of the cause; the cause goes to the log | Low |
| T-07 | B1 | Disclosure | Finding places that are not published | Identifiers are derived from public names and can be worked out by anybody. A place that is not published answers exactly like one that does not exist | Low |
| T-08 | B1 | Tampering | A value of a request ends up in a header of the response | The only headers that depend on a request are the two redirects, at `/` and at a language without its slash, and each names one of three fixed languages | Low |
| T-09 | B2 | Spoofing | Reaching the program around the proxy | It listens on the machine itself by default. At an address that other machines can reach it does not start, unless it is told that they may; then it warns in the log at start. It never listens as the user `root` | Low. An operator who gives the setting has opened the program on purpose, and the warning says what is missing then |
| T-10 | B6 | Denial, tampering | A file that is huge, malformed or in an unexpected encoding. A file whose form makes the site state what its publisher did not | 64 MiB at most for a data file and 1 MiB for a manifest: reading stops at the limit, whatever the file system says of the size; strict decoding; strict reading. A record lies on one line and has as many cells as the header row, so that a quotation mark that is not closed loses no row and a cell too many moves no answer; the name of an area is taken only from where its code is; a line of text holds a letter or digit. A record that cannot be read is set aside with its reason, a file that cannot be read is refused | Low. A file that is well formed and wrong is its publisher's statement, and is shown as such |
| T-11 | B6 | Spoofing | A file that is not what the publisher published | The fingerprint of the file is recorded and shown. Publishers do not sign their files, so the program cannot check the origin | **Medium.** The operator downloads from the publisher over HTTPS and looks at the report before importing |
| T-12 | B4 | Tampering | A manifest with a wrong license, credit or date | An unknown license and a date more than a day ahead are refused; the report shows what will be credited | **Medium: a date that is wrong but plausible makes old information look current.** The documentation defines the date; nothing can check it |
| T-13 | B4 | Tampering | A wrong clock on the server | "Today" is the date in Japan, from the clock of the machine | Low. Keeping the clock right is the operator's |
| T-14 | all | Elevation | A flaw of memory safety | `unsafe` is forbidden in the workspace | Low. Dependencies contain `unsafe`; they are widely used and watched for advisories |
| T-15 | B5 | Tampering | A dependency with a known vulnerability, or one that turns hostile | Only the public registry; the lock file is committed; advisories and licenses are a gate | **Medium.** A hostile release is found only after somebody reports it. Code of dependencies runs during the build |
| T-16 | B5 | Tampering | A build action is replaced under its tag | Actions are pinned to commits; the token of the gates can only read; the build holds no secret | Low |
| T-17 | B5 | Elevation | A pull request changes the gates or the workflow to let itself pass | A pull request from outside runs without secrets and with a token that can only read; the architect reviews changes of the gates | Low |
| T-18 | B5 | Disclosure | A private path, a name of a machine or a secret is committed to the public repository | A gate looks for private paths; no secret exists yet | Low |
| T-19 | B5 | Tampering | The script that the gate `e2e` downloads for its second opinion (axe-core) is replaced, and runs on a developer's machine or on the build server | The archive and the one file read from it are pinned by their SHA-256, and a change of the pin is reviewed like a dependency. The script runs only inside the browser of the tests, which keeps its sandbox (a test sees it, and a gate refuses a switch that weakens it), resolves no name and is shown only the site under test. It is never committed and is no part of the program | Low |
| T-20 | B5 | Tampering | A release is replaced after it was published, or the history of the trunk is rewritten, so that an operator gets other code than was reviewed | Commits are signed, and the tag of a release is signed. The repository refuses a forced push to the trunk and the deletion of the trunk, and the moving or deletion of any tag; nobody is exempt. It keeps the tag and the files of a published release as they were published | Low. Whoever administers the repository can take these settings away again. The text of a release can still be edited |
| T-21 | B4 | Repudiation | An operator mistypes the setting of the log, and failures are written nowhere | The setting is one of four words. Anything else is refused at start, with the four words | Low |
| T-22 | B4 | Denial | The log cannot be written, because a disk is full or what collects it has died, or it is no longer read; the site stops with it. Every request writes a line, so that without a limit of rate a client can fill a disk | The program does not wait for its log and does not fail with it: lines are handed to a writer of its own that holds 1024 at most; a line that is not taken is lost and counted, and the log says how many are missing. A line has a bounded length (QR-P3) | Low for the site. **The log itself can be made to lose lines**: what must not be lost is kept by the proxy and by whatever collects the log |

## Threats to the store (Built: unit 07)

The controls of T-30 to T-37 and of T-39 exist and are tested: unit 07
was accepted on that. T-38 belongs to operations.

| | At | Kind | Threat | Controls | Left |
|---|---|---|---|---|---|
| T-30 | B3 | Tampering | A value of a request changes a query | Queries have parameters only; no statement is built from a value | Low |
| T-31 | B3 | Disclosure | The website reads a record | Its role has no right on the records; the program checks this at start and refuses to run otherwise | Low |
| T-32 | B4 | Disclosure | A password of the database is seen | Given through the environment, never on the command line, never logged | Low to medium, by how the operator keeps the file of settings |
| T-33 | B3 | Tampering | An observation, or anything else on record, is changed or deleted | The role that writes has no right to update or delete anything in the records | Low. The owner of the database could; that role is used for migrations only |
| T-34 | B3 | Tampering | A migration that was applied is changed afterwards | Checksums of applied migrations are compared at each run | Low |
| T-35 | B3 | Tampering | The projection differs from the records | It is written in the transaction of the import, only by the publication step; it can be rebuilt; the two catalogs are tested against each other; the role of the website can change nothing in it, and the program refuses to start otherwise | Low |
| T-36 | B3 | Repudiation | Nobody knows who imported what | Every batch records its source, the fingerprints of its file and of its manifest, and the time | Low |
| T-37 | B4 | Tampering | Somebody with the role that writes inserts false batches | The role is used at the machine only. A batch can be traced by its source, fingerprint and time. Taking a batch or a source down with one command is *Proposed, for operations* | Medium, by how the machine is protected |
| T-38 | — | Disclosure | A backup is taken | Backups are encrypted and kept apart. *Proposed, for operations* | Open until M3 |
| T-39 | B3 | Disclosure, tampering | What a program and the database say to each other is read or changed on a network | There is no network between them: the address must name this machine, by a local socket, `localhost`, `127.0.0.1` or `::1`, and any other host is refused before a connection is made. A test tries it | Low. A database on another machine needs TLS to it: *Proposed, for operations (M3)* |

## Threats when people contribute (Proposed)

The RFC of contributions has to answer each of these. None has a control that is built.

| | Kind | Threat | Direction of the answer |
|---|---|---|---|
| T-40 | Spoofing | An account is taken over | No passwords: a link by e-mail or a passkey; a passkey for accounts with authority; limits of rate |
| T-41 | Spoofing | A hostile site makes a signed-in browser submit something | A change is never made by a request that only reads; cookies are limited to the site; every form carries a token |
| T-42 | Misuse | False statements: vandalism, a business against a rival, an owner who embellishes | The method is always shown, so that a statement of an owner is never read as a sighting; differing reports are shown; review of new contributors; reports of problems |
| T-43 | Misuse | Many accounts of one person fake a confirmation | One voice for each independent source; what counts as independent is the hard question, and it needs a design |
| T-44 | Misuse | Insults, or personal data about others, in text | Values are never free text; any text is reviewed before it is public |
| T-45 | Linking | A contributor is recognized through places, dates and contexts | [Data lifecycle and correlation](data-lifecycle.md); [ADR 0005](../adr/0005-location-privacy.md); [ADR 0006](../adr/0006-context-not-profile.md) |
| T-46 | Elevation | A steward or an administrator misuses their rights | Capabilities with a scope and an end; nobody reviews their own; every act on record; see [Roles and permissions](roles-and-permissions.md) |
| T-47 | Disclosure | Data of accounts leaks | Hold as little as a way to sign in; a written procedure for a leak |
| T-48 | Disclosure | Signing in reveals whether an address has an account | The same answer whether or not it has |
| T-49 | Misuse | The sign-in mail is used to flood somebody's mailbox | Limits for each address and each sender |
| T-50 | Tampering | A downloaded table runs a formula when opened in a spreadsheet | Cells that begin like a formula are made harmless on export (M6) |
| T-51 | Tampering | A file that somebody uploads | Photographs are not accepted. If they are, they get a threat model of their own |
| T-52 | Safety | Somebody is sent into danger by wrong or old information | Marks for old and disputed information; the advice to check; the emergency numbers where they matter |

## What the model relies on

These are assumed, not enforced by the program. If one fails, the ratings
above are too low.

1. A proxy with TLS stands in front of a public site and limits the rate of
   requests.
2. The machine is kept up to date, and only the operator can sign in to it.
3. The operator is honest and careful with manifests.
4. Publishers' sites deliver the files that the publishers intend.

## Risks that are left

For the owner to accept or to have reduced, at the release of M1. On
2026-12-30 the owner had them reduced first, by a second reading of the
foundation (unit 09), and on 2026-12-31 approved release 0.1.0 with these
left:

| Risk | From | Could be reduced by |
|---|---|---|
| No limit of rate in the program | T-04 | A limit inside the program, when accounts arrive |
| The origin of a file cannot be checked | T-11 | Publishers who sign or publish checksums; nothing the project can do alone |
| A wrong date in a manifest | T-12 | A second person who checks an import. An edition that is dated older than the one in force changes nothing that is published, and `import apply` says which edition speaks for the source. A date that is wrong but newer cannot be seen by a program |
| Hostile code in a dependency | T-15 | Fewer dependencies; review of updates; builds that can be reproduced |
| No review by anybody outside the project | all | A review before the pilot (planned for M7) |

## Record of reviews

| Date | By | What |
|---|---|---|
| 2026-12-27 | The architect | First version, with the foundation. Tests added for T-01 (hostile text in data) and T-03 (the content of the log) |
| 2026-12-29 | The architect | For release 0.1.0, after units 07 and 08. Each control of T-01 to T-19 and T-30 to T-37 was looked up in the code, the workflows or the tests, and stands. Two threats were missing and are added, both with controls that were built already: T-19, the script that the gate `e2e` downloads, and T-39, the way between a program and its database. The risks that are left are unchanged. Not done: a review by anybody outside the project (M7) |
| 2026-12-30 | The architect | A second look at the same release, asked for by the owner, at what the release itself adds. One threat more was missing: a release or the trunk changed afterwards (T-20). Its protection was not complete: the repository did not refuse a forced push or the moving of a tag. One row of those risks was behind the program and is corrected: since unit 07 an import says which edition speaks for a source. 77 of the 78 commits carry a signature that could be checked; one early commit carries one that could not be checked at this review. The same day the owner allowed the settings that T-20 needed: a rule for the trunk, a rule for tags, and the keeping of published releases. They were read back from the repository: in force, and nobody may pass them. That a forced push is refused was not tried: a tag pushed to try it could never be removed again |
| 2026-12-30 | The development team, then the architect | The second reading of units 01 to 06 (RFC 001, unit 09) found, in its first hours, what the reviews above had not: a connection that sent half a request, or nothing, was waited on without a limit, and one such connection kept the program from ending when told to; a mistyped setting of the log switched the log off, failures included; and a data file or a manifest that is no ordinary file was read without a limit. **The review of 2026-12-29 had recorded that the controls of T-04 and T-10 stand. They did not, fully:** it had looked the limits up in the code and had not tried what happens outside them. All three are corrected, each with tests that fail without the correction, and the architect ran each case against the corrected program. T-04, T-09 and T-10 say what is built now; T-21 is new. Not tried: anything behind a proxy |
| 2026-12-30 | The development team, then the architect | The rest of the second reading: 92 rules broken on purpose, the guide followed and used wrongly, every gate broken, the code read. 29 further findings, all corrected. **The control "strict reading" of T-10 did not stand:** a quotation mark that was never closed lost the rows after it without a word; a cell too many or too few moved answers to other columns; a place could be listed under the name of another municipality. The reviews before had tried what the adapter refuses, and not what it accepts. Also: the page in Easy Japanese promised more than the others about what is recorded, and the interface said "confirmed" of dates on which nobody may have looked. The architect ran each case before and after, and the corrected program read the three published lists of 2026-12-27 as before: 82, 35 and 191 places, none set aside. QR-S3 was narrowed to what is so: the answers of the HTTP library to what is no request carry no security headers, and have no body |
| 2026-12-31 | The development team, then the architect | Found by the team while it corrected the findings above, and tried by the architect: **the site stopped with its log.** With a log that could not be written every request was closed without an answer; with a log that nobody read the program answered some hundred requests, then none, and could not be told to stop. It was the first fault of this reading again, a wait without a limit, by another door: no review had asked what the program waits for beside its connections. Corrected: T-22. The architect ran both cases against the corrected program: 3000 of 3000 requests answered with nobody reading the log, and an end with success. Not tried: a disk that is really full; anything behind a proxy |
| 2026-12-31 | The architect | For release 0.1.0, after unit 09 was complete. The threats T-04, T-09, T-10 and T-20 to T-22 were brought up to date as each round of that unit ended; T-03, T-05 to T-08, T-11, T-12, T-18 and T-19, which those rounds could have touched, were read again and stand, T-03 with one control more. With the program of the last round, the list of a real municipality was imported and served from a database set up by the guide: a page of a place carried the security headers, and `serve` refused to start as the role that may write. Not tried: anything behind a proxy; a disk that is really full. The reading by people that the accessibility page asks for is not part of this release |
