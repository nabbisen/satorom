# Architecture

satorom is one program and one database. This page says how the program is
divided, how data moves through it, and what is planned but not built.
The reasons are in the [decision records](../adr/README.md).

## Shape

```text
                      satorom            the program: wires the parts together
                 ┌───────┼────────┐
        satorom-import   │   satorom-web        satorom-store
        file ─▶ batch    │   HTTP ─▶ HTML       PostgreSQL with PostGIS
                 └───────┼────────┘                      │
                         ▼                               │
                  satorom-domain  ◀──────────────────────┘
          model, rules, vocabulary, ports; no input or output
```

| Crate | Does | Does not |
|---|---|---|
| `satorom-domain` | The model and its rules: places, observations, conditions, the vocabulary, provenance, publication. Defines the ports through which the other parts meet, and a catalog in memory. | Read a file, open a socket, read a clock. |
| `satorom-import` | Adapters that turn the bytes of a published file into a batch of places and observations. | Store anything. An adapter is a function of its input. |
| `satorom-web` | The public website: routes, pages, languages, the stylesheet, and the checks of accessibility that run in its tests. | Know where the data is kept. It reads through the `Catalog` port only. |
| `satorom` | The command-line program: the demonstration, the check of a dataset, and the commands that need the database. | Hold logic that a test would have to reach. |
| `satorom-store` | PostgreSQL: the records, which are only ever added to; the published projection; a `Catalog` over the projection; and one way in for each of three database roles. | Decide what is published. That is a rule of the domain: the store chooses the batch that speaks for a source, and holds no other rule. |

Two crates more hold no part of the program. `satorom-e2e` is the checks
of the rendered pages in a real browser, and `satorom-test-support` is
what the tests of several crates share. Nothing depends on the first, and
the others have the second for their tests only.

Dependencies point one way: every crate may use `satorom-domain`, and
`satorom-domain` uses none of the others. `satorom-web` and `satorom-import`
do not know each other outside tests. `satorom-web` does not know
`satorom-store` either: the program joins them through the `Catalog` port.

## How data moves

```text
 published file     adapter       batch          records           projection        pages
 + manifest    ──▶  (strict) ──▶  derived   ──▶  places,      ──▶  what the     ──▶  Catalog ──▶ HTML
 (source, license,                identifiers    observations      public may see
  credit, date)                                  never changed     publish()
```

1. **A manifest states the origin.** A data file does not say who published
   it or under which terms. The operator writes that into a manifest: source,
   license, credit line, and the date as of which the file speaks.
2. **An adapter reads strictly.** A record that cannot be read as the layout
   defines it is set aside with its reason. Nothing is repaired by guessing:
   an empty cell is "the publisher said nothing", never "no".
3. **A batch has derived identifiers.** The identifier of a place comes from
   the key of the source and the identifier of the record, so the same file
   always gives the same places. The fingerprints of the file and of what
   its manifest states name the batch
   ([ADR 0013](../adr/0013-a-batch-is-a-file-with-its-manifest.md)).
4. **Records are kept as events.** An observation is never changed or
   replaced. What the observations of a place say together is worked out
   when it is needed. See the [domain model](domain-model.md).
5. **Publication is an explicit step.** The public side reads only what
   `publish` returns: descriptions from public sources, and conditions with
   values, dates, methods and counts, never who observed. With the store
   this becomes a separate schema, read by a database role that cannot see
   the records. See [ADR 0004](../adr/0004-publication-projection.md).
6. **Pages are rendered on the server.** One request, one HTML page, one
   stylesheet. See [ADR 0002](../adr/0002-html-first-interface.md).

## The website

| Address | Shows |
|---|---|
| `/` | Redirects to the language that the browser asks for |
| `/{locale}` | Redirects to `/{locale}/` |
| `/{locale}/` | Start page: the areas, and how to read the information |
| `/{locale}/places` | The list of places, narrowed by `area`, `having` and `page` |
| `/{locale}/places/{id}` | One place: what is known, what is not, and the sources |
| `/{locale}/sources` | Every source with its license and credit |
| `/{locale}/about`, `/{locale}/accessibility` | What the site is, and what is known of its accessibility |
| `/assets/{file}` | The stylesheet, under a name that changes with its content |
| `/robots.txt` | What a search engine may read: nothing of a demonstration, everything of a real site |
| `/healthz`, `/readyz` | For the machine that runs the program |

`{locale}` is `ja`, `ja-simple` (Easy Japanese) or `en`. A wrong value of
`area` or `page` gives an error page in the language of the address, and an
unknown `having` is ignored. A place that is not published has no page.

Every response passes one guard that sets a time limit, the security
headers and one line of log: the method, the route as a pattern, the status
and the duration. The log does not hold an address of a client, a path, a
query or a browser name.

## Qualities and how they are kept

| Quality | Kept by |
|---|---|
| Accessibility | HTML-first pages, three languages, checks in the gates, a statement that claims only what was tested. [Accessibility](accessibility.md) |
| Privacy | No account, cookie or script in this milestone; a log without personal data; publication as a separate step. [Privacy](privacy.md) |
| Security | A small surface: one program, read-only pages, a strict content security policy, forbidden `unsafe`, checked dependencies. [Security](security.md) |
| Maintainability | Five small crates with one direction of dependency, and two more that hold tests only; rules as plain functions with tests beside them; lints as errors |
| Openness | Apache-2.0 code; the vocabulary as a reviewed data file; the origin and the license of every record shown |
| Sustainability | One binary and one database; no service of a third party at run time; modest hardware |

## Planned, not built

- **Contributions, moderation, referral, analysis**: later milestones. Their
  decisions that shape the foundation are recorded already:
  [location privacy](../adr/0005-location-privacy.md),
  [context, not profile](../adr/0006-context-not-profile.md),
  [jurisdiction is not tenancy](../adr/0007-jurisdiction-is-not-tenancy.md).

## What was changed from the materials the project started from

The project began from research and two rounds of proposals. Where they
disagreed or went further than a small operator can carry, this design chose:

- **One program, not services.** The proposals named several services and a
  separate front-end application. One binary with clear modules does the
  same work and can be run by a small group.
- **Capabilities, not a role column.** What a person may do will depend on
  the area and the organization they act for, so a single role per user is
  not enough. Accounts are not built yet; the decision is recorded for them.
- **Database roles, not session variables, as the boundary.** A setting that
  the application sets for itself protects nothing if the application is
  wrong. The public side gets its own role and its own schema.
- **Stable generalization of positions, not random offsets.** Random offsets
  can be averaged away. A position is snapped to a public place or to a cell
  of the national grid.
- **"Privacy-masked", not "anonymous".** Masked data can still be personal
  data under Japanese law, and the platform does not promise more than it
  can keep.
