# Open questions and decisions

This page keeps apart what was decided, what was assumed, and what is open.
It is as of 2026-12-28.

## Decided, and by whom

The architect decided the design of the foundation under the brief that
started the project. Each decision has a [record](../adr/README.md) that says
when it should be looked at again. The owner can reopen any of them.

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
| 1 | The roadmap: five milestones, as proposed in `ROADMAP.md` | further milestones are planned |
| 2 | The name and the tagline of the project, in English and Japanese | the first public announcement |
| 3 | The first pilot: which area, which kinds of place, which disabilities are covered first | the design of contributions |
| 4 | Who operates a public site and is responsible for personal data | any personal data is collected |
| 5 | The licence under which people contribute observations | the first contribution |
| 6 | A group of people with disabilities and of organisations who co-design, and how their work is paid | the interface for contributions is designed |
| 7 | A legal review and a privacy impact assessment as a condition of going live | any personal data is collected |
| 8 | A way to reach the project that is not a code-hosting site: for feedback on accessibility and for people who do not use the web | a public site |
| 9 | Where a public site is hosted | the pilot |
| 10 | Whether people under 16 can have an account | the design of accounts |
| 11 | Whether photographs are accepted, and when | after contributions work without them |
| 12 | Documents in Japanese for operators and partners, beside the English ones | the pilot |
| 13 | A code of conduct, and how the project says that it is developed with the help of AI models | contributions from outside |
| 14 | The [risks that are left](../design/security.md#risks-that-are-left) when M1 is released: accepted, or reduced first | release 0.1.0 |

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
  The program reads an empty cell as saying nothing, so the earlier
  statement stands with its date until it is stale. A pilot has to show
  what publishers mean, and taking a statement back needs a way of its own.
- When two sources describe the same place, how are they recognised as one?
  Today each source has its own places.
- How long does a statement stay current? The numbers of days in the
  vocabulary are starting values that a pilot has to calibrate.

## Known limits of the program today

- Nothing is stored: the demonstration keeps its data in memory.
- One dataset layout is read, and from it not the opening hours.
- There is no search by name. Japanese text needs folding of character
  forms before a search is dependable.
- The descriptions of sources are assumed to be in Japanese.
- A licence that asks for sharing alike, such as the Open Database License,
  is refused, so OpenStreetMap data cannot be imported.
- The list of places has no credit line of its own. The credits are on the
  page of each place and on the page of sources.
- The checks of accessibility that run in the gates read the HTML and the
  stylesheet. They do not see a rendered page and cannot replace a test with
  people.
