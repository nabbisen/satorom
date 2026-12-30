# Data model

Which things the platform keeps, how they relate, and how they are
identified. The rules that give the data its meaning are on the page
[Domain model](domain-model.md); what happens to data over time is on the
page [Data lifecycle and correlation](data-lifecycle.md).

The states *Built*, *Designed* and *Proposed* are used as the page
[Requirements](../project/requirements.md) defines them.

## Overview

```text
                        ┌────────────┐
                        │ Vocabulary │  kinds of place, attributes
                        └─────┬──────┘
                 kind         │        attribute
            ┌─────────────────┴──────────────────┐
            ▼                                    ▼
 ┌──────┐ lies in ┌────────┐  is about  ┌─────────────┐ states ┌───────┐
 │ Area │◀────────│ Place  │◀───────────│ Observation │───────▶│ Value │
 └──────┘  0..1   └───┬────┘    many    └──────┬──────┘  1..n  └───────┘
                      │ described by           │ comes from
                      ▼                        ▼
                 ┌────────┐   has many    ┌─────────┐
                 │ Source │──────────────▶│  Batch  │
                 └────────┘               └─────────┘

   Place + Attribute ──▶ Condition     derived from the observations, not stored as a fact
   Place + Conditions ──▶ Published place     what the public reads
```

## What exists today (Built)

| Thing | Identified by | Holds | Can it change? |
|---|---|---|---|
| **Vocabulary** | its version | The kinds of place; the attributes with their type, their kinds and their volatility | By a reviewed change of the data file, with a new version |
| **Source** | An identifier derived from its key (`slug`) | Kind of source, title, publisher, license, credit line, web address | The key never. The rest is what the manifest of the newest file of the source states |
| **Batch** | An identifier derived from the key of the source, the fingerprint of the file and the fingerprint of what its manifest states ([ADR 0013](../adr/0013-a-batch-is-a-file-with-its-manifest.md)) | The source as the manifest describes it, the two fingerprints, the date as of which the source spoke, when it was recorded | Never |
| **Reading** | Its place in the order of readings | The batch that was read in | Never. A batch that is read in again is a new reading |
| **Area** | The national code of a local government, five digits | Its name | The name is the one that the newest file gives which names the area, among the newest files of the sources: by the date, and between files of one date by the key of the source, the first in order |
| **Place** | An identifier derived from the key of the source and the identifier of the record | Kind; name in Japanese with reading and English form; area; address; where at the address; position; the source of this description | The description is the one that the newest file of its source gives. A place that this file does not name is withdrawn from what is published. A place is not deleted |
| **Observation** | An identifier derived from its batch and the identifier of the record: the same file under the same manifest gives the same observations, and a changed file or another manifest gives new ones | The place; the date and whether it is the date of observing or of publishing; the method; the origin; when it was recorded; one value for each attribute it speaks of | **Never** |
| **Record set aside** | The batch and the number of the record | Why it could not be read | Never |
| **Condition** | Place and attribute | Leading value; agreed or disputed; date of last confirmation; fresh until; number of independent sources; methods; differing statements | Derived again whenever an observation is added |
| **Published place** | The identifier of the place | The description, the conditions, the sources. No origin of an observation | Replaced by each publication |

Relations:

- A source has many batches. A batch belongs to one source.
- A place is described by one source and lies in at most one area. Two
  sources that describe the same thing give two places today.
- An observation is about one place and has one origin. Today the origin is
  always a dataset: a source, through a batch.
- A condition belongs to one place and one attribute, and is derived from
  all observations of that pair.
- An attribute applies to one or more kinds of place. A place has one kind.

## Values

| Type | A value is | Two values agree when |
|---|---|---|
| `boolean` | yes or no | they are equal |
| `count` | a whole number, zero or more | they are equal |
| `quantity` | a whole number in a unit: millimeters, or parts per thousand for a slope | they differ by no more than the tolerance of the attribute |
| `choice` | one key from the list of the attribute | they are equal |
| `choices` | a set of keys from the list | the sets are equal |

There is no free text among the values, and no value "unknown": when nothing
is known, there is no observation.

## Text

Names, addresses and descriptions come from outside. Before the platform
keeps such text it removes control characters, characters that reorder text
on the screen, and stray spaces, and it refuses text that is empty or too
long. A line also needs at least one letter or digit, of any script:
characters that nobody can see, or signs alone, say nothing. It does not
translate, transliterate or correct. Escaping for HTML is done by the pages,
each time the text is shown.

## Identifiers

| Identifier | Form | Why |
|---|---|---|
| Place, observation, batch, source | A UUID **derived** from public names: the key of the source, the identifier of the record, the fingerprints of the file and of its manifest | The same file under the same manifest always gives the same identifiers, on every site |
| Anything that a person creates (later) | A **random** UUID | It reveals nothing |
| Area | The national code, five digits | It is the public name of the thing |
| Kind, attribute, choice | A key in lower-case letters | It is read by people in files and in addresses |
| A file | The SHA-256 of its bytes | It is the same wherever the file is |

No identifier carries a time or a counter. Identifiers appear in public
addresses, and a time of creation is one more detail by which a contribution
could be traced to a person.

The identifier that the publisher gave a record is kept with the place, so
that a publisher can be told exactly which record is meant.
*Built with the store (unit 07).*

## What the model does not have, on purpose

| Not there | Because |
|---|---|
| A field for a person's disability | [ADR 0006](../adr/0006-context-not-profile.md). The platform cannot leak what it does not have |
| A score, a rating, a rank | A number cannot say for whom ([ADR 0003](../adr/0003-place-observation-condition.md)) |
| A "current value" stored on a place | It would be a second truth beside the observations. A condition is derived |
| A way to change or delete an observation | An observation is an event. A correction is a new observation; a withdrawal is a fact of its own |
| A tenant | An area is where a place lies ([ADR 0007](../adr/0007-jurisdiction-is-not-tenancy.md)) |
| Free text as a value | It cannot be compared or translated, and it can hold personal data |
| The exact time of an observation in anything public | A date is enough to judge the information, and a time helps to find the person |

## The store (Built: RFC 001, unit 07)

The store is PostgreSQL with PostGIS, with three schemas. Two of them are
the [publication projection](../adr/0004-publication-projection.md): what is
kept (`core`), and what the public may read (`pub`). The third, `meta`,
holds one table, the record of applied migrations, which every role may
read.

**Schema `core`: the records**

| Table | One row is | Key | Notes |
|---|---|---|---|
| `source` | A source | `id`; `slug` is unique | The key and the kind of source. How a source is described is what a manifest states, and stands with the batch |
| `batch` | A data file as one manifest describes it | `id`; (`source_id`, fingerprint of the file, fingerprint of the manifest) is unique | What the manifest states: the description of the source, and the date as of which the source spoke. Stored when it is read in for the first time |
| `reading` | One time that a batch was read in | A number that the store counts up | The order of readings is this number, and no clock decides it. A batch that is read in again gets a new row here and nothing else |
| `batch_area` | The name that a batch gives to an area | (`batch_id`, `code`) | An area has no record of its own: areas are shared by sources, so its public name is worked out from these rows |
| `place` | A place | `id`; (`source_id`, `external_id`) is unique | That the place exists, and nothing that can change. A place is not deleted |
| `batch_place` | How a batch describes a place that it lists | (`batch_id`, `place_id`) | Kind, names, address, position as a geography point. (The batch, the area of the place) is a row of `batch_area` |
| `observation` | An observation | `id` | Rows are inserted and never updated or deleted. The role that writes has no right to do so |
| `observation_value` | One value of an observation | (`observation_id`, `attribute`) | The value as JSON with its type: `{"boolean": true}`, `{"count": 2}` |
| `rejection` | A record set aside | (`batch_id`, `record`) | |
| `writing` | Nothing: the table has no rows | | Its lock is the lock of the writers. The role that writes may lock it, and the role of the website has no right on it |

**Nothing in `core` is ever changed or deleted.** Every table of it is a
record of what was read in, and the role that writes has the right to
insert and to read, and no other. Which batch speaks for a source, whether
a place is listed, what a source or an area is called: none of this is
stored in `core`. It is worked out from the record by the three rules of
[publication](domain-model.md#publication), and can be worked out again at
any time.

**Schema `meta`**

| Table | One row is | Key | Notes |
|---|---|---|---|
| `migration` | An applied change of the schema | `version` | With a checksum, so that a changed migration is found |

**Schema `pub`: the projection**

| Table | One row is | Key | Notes |
|---|---|---|---|
| `place` | A published place | `id` | Description, area, position as two numbers, and a key for sorting by name |
| `condition` | A condition | (`place_id`, `attribute`) | Value, agreement, dates, number of sources, methods, differences |
| `place_source` | A source of a published place | (`place_id`, `source_slug`) | |
| `source` | A source as the public sees it | `slug` | With the date of its newest data and the number of its places |
| `area` | An area with published places | `code` | With the number of its places |

Rules that the unit must keep:

1. `pub` is written only by the publication step, with what the function
   `publish` of the domain returns. No rule of publication is written in SQL.
2. `pub` can always be rebuilt from `core`. Nothing exists only in `pub`.
3. The web server's role can read `pub` and nothing else. See
   [Roles and permissions](roles-and-permissions.md).
4. Whether a condition is stale is not stored. It is worked out from its
   fresh date on the day it is read, so the projection does not age.
5. Lists are sorted as the catalog in memory sorts them: by the key of the
   name, compared byte by byte, then by identifier.
6. **The catalog in memory is the reference.** For every history of
   imports, the catalog over the store answers what the catalog in memory
   answers for the same readings in the same order: the
   [rules of publication](domain-model.md#publication) are written once,
   in the domain, and the two catalogs are tested against each other.

## What comes later (Proposed)

The names and shapes below are a sketch. The RFC of contributions and the RFC
(issues) will fix them, and until then nothing here is a commitment. They are
listed so that the foundation is not built in their way.

| Thing | For | Relates to | Milestone |
|---|---|---|---|
| **Account** | Signing in. A way to sign in and nothing else | Has capabilities; has contributions through a key that the public never sees | M4 |
| **Contribution** | What a person submitted, with its state of review | Becomes one observation when accepted; belongs to an account | M4 |
| **Context** | Under which circumstances an observation was made, from a reviewed list | A property of the observation, not of the account | M4 |
| **Review decision** | Accepted, refused or redacted, by whom and why | About a contribution; by a steward | M4 |
| **Helper entry** | That an observation was entered for somebody else | Marks a contribution; names the organization, not the other person | M4 |
| **Withdrawal** | That a contributor took a contribution back | Removes it from the projection; the event stays | M4 |
| **Report of a problem** | That somebody found content wrong or harmful | About a place or a published statement | M4 |
| **Capability grant** | That an account may do something, in a scope, from when to when, granted by whom | Account; an area, an organization or a place | M4 |
| **Audit entry** | That somebody used a capability on something | Account; the thing. Appended, never changed | M4 |
| **Organization** | A body that answers: a department, an operator, a business, a group | Has representatives; is responsible for places and issues | M5 |
| **Issue** | A barrier that should change, with its course | Gathers observations; is referred to an organization; has events | M5 |
| **Issue event** | Received, checked, referred, answered, followed up, closed | Belongs to an issue. Appended, never changed | M5 |
| **Place link** | That two places of different sources are the same thing | Two places; made by review, not by a program alone | M5 |
| **Request about personal data** | A request for disclosure, correction or deletion, and what was done | An account | M7 |
