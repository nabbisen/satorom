# Open questions and decisions

This page keeps apart what was decided, what was assumed, and what is open.
It is as of 2027-01-01.

## Decided, and by whom

The architect decided the design of the foundation under the brief that
started the project. Each decision has a [record](../adr/README.md) that says
when it should be looked at again. The owner can reopen any of them.

On 2026-12-28 the owner read the work of the first round and accepted it,
except the roadmap: the owner asked for milestones that are defined in
more detail and without estimated dates, for a phase in which the devices
of users, the interface and accessibility are considered with care, and for
the work of deployment and easy installation. The second proposal of the
roadmap answered this.

### Decided by the owner on 2026-12-28

Each as the architect recommended. The numbers are those of the list
below, from which these have left.

| # | Decision |
|---|---|
| 1 | **The roadmap.** The second proposal is approved: M1 to M3 are planned work. M4 to M7 are the direction, and what they contain is defined again, by the owner and the architect together, when M2 has shown what people need |
| 2 | **The name and the tagline, in English.** "Accessibility information for our towns, made together, and made to lead somewhere. A participatory platform for accessibility and inclusive town co-creation in Japan." The project does not call itself a map, and it says "town", not "urban". The Japanese wording is still open, below |
| 3 | **The direction of the first pilot.** One district of a municipality that has, or is preparing, a basic concept or a master plan under the Barrier-Free Act: a station and the ways to the public facilities around it, with the office in charge and one or more organizations of people with disabilities. If no municipality has committed when M6 ends: a partner that is not a municipality. Kinds of place come in this order: public toilets; public facilities and stations; shops and restaurants whose owners take part; ways and sidewalks only as issues, never as a network for routes. The project does not choose which disabilities come first. It chooses which kinds of information come first, with the co-design group, and the pilot covers one or more needs beyond wheelchair access from its first day |
| 5 | **The license of what people observe.** CC0 1.0 for what a person states about a place on a site: the structured statements and their short notes. This is about data, not about the software: the software stays under Apache-2.0, and so does a change that somebody proposes to this repository ([Licenses](../reference/data-sources.md#licenses)). It is said in plain words where a person contributes, in Easy Japanese as well, together with what cannot be undone: what was published and copied by others cannot be recalled. No name of a contributor is published, because no credit is owed. Imported data keeps its own license, and open data that the platform offers names the license of each record. Whether the waiver works as intended in Japan, and how the terms must be shown, are questions for the legal review (7). Photographs are not covered (11) |
| | **Who builds.** The development team builds units 07 and 08 of RFC 001, on the trunk that the team shares. For the gates of the two units, two downloads are authorized, each pinned: a container image of PostgreSQL with PostGIS, and axe-core |

The municipality of the pilot is not decided: it is agreed with that
municipality, before M7 starts.

### Decided by the owner on 2026-12-31

Each as the architect recommended. The numbers are those of the list
below, from which these have left.

| # | Decision |
|---|---|
| 19 | **RFC 003 *Operate*, the design of M3, is accepted**, and with it: a site is supported on the stable release of Debian, on x86-64 and 64-bit ARM ([ADR 0014](../adr/0014-one-machine-and-no-password.md)); a release gets the next number when it is made, whichever milestone it closes; the build server may write the draft of a release and signs what it built, and a person publishes; the operator's guide is written in Japanese as well, and a native reader reads it before the release (this settles 12 for the guide, and for nothing else); a demonstration site is not needed for M3 (15 stays open for later) |
| 14, 18 | **Release 0.1.0 is approved, and was made on 2026-12-31**, with the [risks that are left](../design/security.md#risks-that-are-left) as the threat model lists them. On 2026-12-30 the owner had decided that they are reduced first, by one more unit: the second reading of the foundation (unit 09). The release is of the source, for trying, and is marked as not ready for production |
| 20 | **RFC 002 *Experience*, the design of M2, is accepted for its eight units of design and building**, and with it the [environments of use](../design/environments.md) and their three levels. Who checks by hand at every release, with which devices, and the contact for reporting a barrier (8) stay open, and are decided with the co-design group (6) |

After the acceptance, the owner asked that each point be held against what
the project wants of a design. Twelve points did not hold, and both RFCs
were corrected before anything was built; each lists its corrections in its
section 13.

### Decided by the owner on 2027-01-01

Each as the architect recommended.

| # | Decision |
|---|---|
| 21 | **The repository keeps the notice of musl**, a file that the project did not write, so that every archive of a release carries it. The program of a release holds musl, the C library that the Rust toolchain links in; its license asks that its notice go with every copy; and the toolchain brings no such notice. The file is kept in one folder that is for such notices and for nothing else, with a record of where it is from. No other file that is not the project's is allowed by this |
| | **The rehearsals of the workflow of a release that unit 06 of RFC 003 needs.** Each signs what it built, and the statement stays in a public log. The development team may run them until that unit is approved, and none before the architect has reviewed the workflow that signs. It is no word for a tag or a release |

## Assumed

These were taken as given to get started. If one is wrong, tell us: some of
the design rests on it.

1. **Japan first.** The first users are in Japan; the law, the standards, the
   datasets and the languages are chosen for that.
2. **Small operators.** A site is run by a community group, a non-profit or
   a town, with little money and no operations team.
3. **Open data is the way in.** A site starts with what municipalities
   already publish, so that it is useful before anyone has contributed.
4. **Toilets first.** The list of public toilets is the first dataset because
   it has a national standard layout, is published by many municipalities,
   and answers a question that decides whether a person can go out at all.
5. **A municipality is a partner, not a customer.** The platform does not
   depend on a contract with a town, and one site can cover several towns.

## Waiting for the owner

These are product, legal or governance decisions. The architect has written a
recommendation for each; none is settled.

| # | Decision | Needed before |
|---|---|---|
| 2 | The name and the tagline in Japanese: a working wording by the owner for the first conversations, which the co-design group (6) confirms or changes before anything public carries it | the first conversation with a partner |
| 4 | Who operates a public site and is responsible for personal data | any personal data is collected |
| 6 | A group of people with disabilities and of organizations who co-design, and how their work is paid | M2 can end: its sessions need the group |
| 7 | A legal review and a privacy impact assessment as a condition of going live | any personal data is collected |
| 8 | A way to reach the project that is not a code-hosting site: for feedback on accessibility and for people who do not use the web | a public site |
| 9 | Where a public site is hosted | the pilot |
| 10 | Whether people under 16 can have an account | the design of accounts |
| 11 | Whether photographs are accepted, and when | after contributions work without them |
| 12 | Documents in Japanese for partners, and for operators beyond the guide of M3, beside the English ones. The guide itself is decided (19) | the first document that a partner is given |
| 13 | A code of conduct, and how the project says that it is developed with the help of AI models | contributions from outside |
| 15 | Whether a read-only site with open data opens to the public after M2 and M3, who operates it, and whether the project runs a demonstration site | M3 ends |
| 16 | Whether the vocabulary (the keys and the names of kinds of place and of attributes) is offered under CC0 1.0 as well as under Apache-2.0, so that open data which uses its terms carries no condition of the software's license | downloads of open data are designed (M6) |
| 17 | Whether, how and in whose name the project tells a publisher about a fault that it finds in the publisher's file. The first import of a real list found one: [four readings of names](../reference/data-sources.md) | the first conversation with that publisher; no work waits for it |

## Open

Questions that nobody can answer by deciding. They need a test, an expert or
the people concerned.

**Accessibility**

- Does the site work with the screen readers that are used in Japan (PC-Talker,
  NVDA, VoiceOver, TalkBack)? Not tested.
- How do they read furigana? Some read the base and the reading one after the
  other. If that makes Easy Japanese pages hard to listen to, the pages need
  another form for listening.
- Is Easy Japanese as we write it easy? It follows the public guideline, and
  no reader whom it is for has reviewed it.
- Names of areas and addresses come from datasets without readings, so Easy
  Japanese pages show them in kanji without furigana.

**Law**

- Is a statement such as "I use a wheelchair", attached to an observation,
  special care-required personal information (要配慮個人情報)? The design
  avoids the question by not attaching it to a person; a lawyer should confirm
  that this holds.
- What do the 2026 amendments of the Act on the Protection of Personal
  Information require of a small operator, and from when?
- Which consent, notice and deletion duties apply when a helper enters an
  observation for somebody else?

**Data**

- When a later file of a source no longer lists a place: has the place
  closed, or did the publisher make a mistake? The store withdraws such a
  place from the public pages and keeps the record (see RFC 001).
- When a later file of a source leaves a cell empty that an earlier file
  filled: did the publisher take the statement back, or only leave it out?
  The program cannot tell, and shows the attribute as not known: a source
  speaks through its newest file. The earlier statement stays on record.
  Whether such history should be shown to readers is open.
- When two sources describe the same place, how are they recognized as one?
  Today each source has its own places.
- How long does a statement stay current? The numbers of days in the
  vocabulary are starting values that a pilot has to calibrate.

## Known limits of the program today

- One dataset layout is read, and from it not the opening hours.
- A dash, or another sign alone, in a column of answers, of numbers, of
  codes or of positions sets the record aside: it can mean "none" or "not
  known", and the program does not choose. In a text that may be left out
  it is read as an empty cell. Whether published lists write such cells
  is not known: the three that were tried hold none.
- A change of how a file is read does not reach a batch that is on
  record: the same file under the same manifest is not read in again.
  RFC 003 designs how a site reads its files again after such a change
  ([ADR 0015](../adr/0015-a-batch-names-the-rules-that-read-it.md)).
- There is no search by name. Japanese text needs folding of character
  forms before a search is dependable.
- The descriptions of sources are assumed to be in Japanese.
- A license that asks for sharing alike, such as the Open Database License,
  is refused, so OpenStreetMap data cannot be imported.
- The list of places has no credit line of its own. The credits are on the
  page of each place and on the page of sources.
- The checks of accessibility that run in the gates read the HTML and the
  stylesheet, and show every kind of page to one browser. They cannot
  replace a test with people.
- No gate tries the program behind a proxy. It was tried once by hand, on
  2026-12-31, for the design of M3
  ([ADR 0014](../adr/0014-one-machine-and-no-password.md)).
- An address of the database that names no user and no password, reached
  over the network of the machine, fails with the words "cannot connect to
  the database that SATOROM_DATABASE_URL names" and not with what to do.
- A request that finds no free connection to the database in time is
  told in the log that the program cannot connect, also where the
  database runs and is only asked more than it answers. The words are
  designed with the measuring of M3.
- Where the program cannot read how many files it may open, it holds 256
  connections and says so; the bound then does not protect it where fewer
  files are allowed.
- The program looks at the user that runs it, and refuses `root`. It does
  not look at rights that a process can be given otherwise.
