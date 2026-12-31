# Data lifecycle and correlation

What data the platform has, how sensitive it is, what can be linked with
what, and what happens to each kind from the moment it arrives until it is
gone.

Much of this page is about data that the platform does not hold yet. Each
part says whether it is *Built*, *Designed* or *Proposed*, in the sense of
the page [Requirements](../project/requirements.md). Periods of retention
are proposals: they need the owner's decision and a lawyer's review before a
site collects personal data.

## Classes of data

| Class | What | Examples | Held today |
|---|---|---|---|
| **A. Public reference** | Made to be public | The vocabulary, the names of licenses, the messages of the interface | Yes |
| **B. Public source data** | Published by somebody else, under terms | Datasets of municipalities; manifests | Yes: in the store, for what an operator imports; in memory, for the demonstration |
| **C. Published projection** | Derived from B and, later, from D, by the publication step | Published places, conditions, counts | Yes: in the store, and in memory for the demonstration |
| **D. Contributions** | What people state about places | An observation from a visit; its context; a report of a barrier | No (M4) |
| **E. Personal data** | About a person who can be identified | A way to sign in; which contributions are whose; what a helper entered for whom; text under review | No (M4) |
| **F. Special care-required** | Information that a person has a disability, and the like | | **Never as a profile.** See below |
| **G. Operational** | Produced by running a site | Logs, metrics, records set aside, the audit trail | A log without personal data |
| **H. Secrets** | Whoever has them can act as the system | The password of a database role; later, the credentials for sending mail | The program keeps none. A site that is installed by the guide has no secret at all: each role is used by the system user of its name, without a password. Where an operator gives an address of the database with a password, it is the operator's to keep, and reaches the program through the environment |

**About class F.** The platform does not collect information about a
person's disability and has no field for it
([ADR 0006](../adr/0006-context-not-profile.md)). Two things come close and
are handled as if they were class F:

- a *context* of an observation, such as "with a manual wheelchair", while it
  can be linked to an account;
- free text that a person writes, until a reviewer has read it.

## Correlation: what can be linked with what

A leak of privacy is rarely one field. It is two harmless sets of data that
can be joined. This section lists the keys by which data can be joined, and
which joins the design prevents.

### Keys that are public, on purpose

| Key | Links | Why this is wanted |
|---|---|---|
| Identifier of a place | A place across pages, sites, downloads and time | A place has to be citable, and the same file must give the same place everywhere |
| Key of a source, fingerprint of a file | A statement to the exact file it came from | This is provenance |
| Code of an area | Places to a local government, and to any public statistics about it | It is the public name of the area |
| Key of an attribute | The same question across places and sites | This is what makes data comparable |

These link *things*, never people. Nothing in classes A to C is about a
person.

### Keys that are never public (Designed for M4)

| Key | Links | Kept from the public by |
|---|---|---|
| Identifier of an account | Everything a person did | It exists only in the records; the projection has no column for it |
| The key that tells independent contributors apart | Observations of the same person, so that one voice counts once | Used in deriving a condition, then dropped: `publish` does not return it. *Built* |
| Identifier of a contribution | A published observation to its submission | The projection shows conditions and counts, not single contributions |
| Address of a client, in the log of a proxy | A request to a household or a device | Not in the log of the program (*Built*); the proxy's retention is the operator's duty |

### Joins that the design prevents

| Somebody could try to | Prevented by |
|---|---|
| List everything one contributor observed | The projection holds no key of a contributor. There is nothing to group by |
| Learn where a contributor was, and when | Published positions are those of places or of grid cells; published times are dates ([ADR 0005](../adr/0005-location-privacy.md)) |
| Learn the order or the time of contributions from identifiers | Identifiers are random or derived from public names, without time or counter |
| Infer a person's disability from the contexts of their observations | A context is shown with the observation, never as a list by person; where few people contribute, a context is published only when enough observations share it (*Proposed*) |
| Match a published observation with a post on a social network | The platform cannot prevent it. It publishes a date and not a time, and tells contributors before they submit |
| Match the log of the program with contributions | The log holds no address and no path. The join would need the log of the proxy |
| Find a person in statistics about few people | Counts below a threshold are not published (*Proposed*, M6) |
| Join what a helper entered with the person helped | Only the fact that a helper entered it is recorded. The other person is not named |

### Joins that the platform makes, by review

- **Two sources, one place.** Recognizing that two sources describe the same
  place links their statements. It is done by a reviewer, as a link that
  keeps both places, and can be undone. *Proposed (M5).*
- **Observations into an issue.** A reviewer gathers observations about one
  barrier. The issue names the place, never the contributors. *Proposed (M5).*

## Lifecycles

### A dataset and its batches (Built, in memory and in the store)

```text
 obtained ──▶ checked ──▶ imported ──▶ superseded by a newer edition
 by the       (dry run,    (a batch)        │
 operator     nothing                       ▼
              stored)                  kept as history
                                            │
                    source withdrawn ◀──────┘  (the publisher asks, or the terms change)
```

| Step | What happens |
|---|---|
| Obtained | The operator downloads a file and writes a manifest. The program fetches nothing by itself |
| Checked | `satorom import check` reads it and reports. Nothing is stored |
| Imported | A batch is recorded with the fingerprints of the file and of what its manifest states, and every reading of it is recorded in its order. What was read in last about a file holds for it: a manifest is corrected by reading the file in again under the right one ([ADR 0013](../adr/0013-a-batch-is-a-file-with-its-manifest.md)) |
| Superseded | A newer edition is a new batch with new observations. From then on the source speaks through it alone: it describes the source and its places, lists them, and makes the statements. The older batch and its observations stay on record as history, and nothing of them is published. A statement that the newer edition no longer makes is therefore no longer published, and the attribute is shown as not known. An older edition that is imported later changes nothing that is published |
| Corrected | A file that was read in with a wrong manifest is read in again with the right one. The wrong description is taken back and stays on record. If the right date is earlier than that of another edition, that edition speaks for the source again |
| Source withdrawn | Everything of the source leaves the projection at once. Whether its records are kept or deleted follows the reason, and is decided by the operator and recorded. *Proposed, for operations (M3).* M1 has no command for it: an operator who has to take a source down makes the database again from the files that stay |

### A place

```text
 listed ──▶ described again by a newer edition ──▶ … 
   │                                                
   └──▶ no longer listed ──▶ withdrawn from the public pages ──▶ listed again ──▶ published again
```

A place is never deleted because a file no longer lists it: the file may be
wrong. It is withdrawn from the public pages, since nobody should be sent to
a toilet that the town no longer lists, and the record is kept. Because a
file that was cut off would withdraw places just as a true one does, and a
file that lost a column would take statements away just as a true one does,
an import that would take either away is refused until the operator has
seen how many and allows it. *Built: what is published, in memory and in the store, where the two
catalogs are tested against each other; the record that is kept; and the
refusal (unit 07).* When people have contributed observations of a place, withdrawal
will show the reason instead of hiding the place. *Proposed (M4).*

### An observation

Today (*Built*): recorded, and from then on unchanged. It is *live* while it
is recent enough for its kind of attribute, and *past* afterwards; this is
not a state that is stored, but a result of the rules on the day of reading.

With contributions (*Proposed, M4*):

```text
 submitted ──▶ under review ──▶ accepted ──▶ published ──▶ (live ─▶ past)
                    │                            │
                    ├──▶ refused (with reason)   ├──▶ withdrawn by the contributor
                    └──▶ redacted, then accepted └──▶ removed after a report
```

- An accepted observation is never edited. A contributor who was wrong
  submits a new one or withdraws the old.
- A withdrawal takes the observation out of the projection and out of the
  derivation. The fact that something was withdrawn stays, without its
  content, so that counts can be explained.
- What a reviewer redacted is deleted, not hidden.

### A condition and the projection (Built, in memory and in the store)

Today every condition is derived once, when the catalog in memory is made
from its batches; nothing is added while the program runs. In the store, an
import makes the projection of every place of its source again, and
`publication rebuild` makes all of it again from the records: the
projection holds nothing of its own. *Built (unit 07).* In both, whether
a condition is current or stale is worked out on the day it is read.

### An account (Proposed, M4)

```text
 created ──▶ active ──▶ deletion asked ──▶ deleted
                │
                └──▶ suspended (by an administrator, with a reason on record)
```

When an account is deleted, the way to sign in is deleted at once. Its
published observations are, by the contributor's choice at that moment,
either withdrawn, or kept without any link to a person. This choice, and
what open data that was already downloaded means for it, is explained before
the first contribution.

### An issue (Proposed, M5)

```text
 received ──▶ checked ──▶ referred ──▶ answered ──▶ followed up ──▶ closed
                 │                        │
                 └──▶ not an issue        └──▶ declined, with the reason shown
```

Every step is an event that is appended and public. An issue is not deleted
when it is closed: its course is the record of what the town did.

## Retention (Proposed)

| Data | Kept | Then |
|---|---|---|
| Source data, batches, observations from datasets | As long as the site runs | They are public history |
| The projection | Until the next publication | Replaced |
| Records set aside | With their batch | |
| The log of the program | 30 days | Deleted. It holds no personal data, and is kept short all the same |
| The log of a proxy, with addresses | 14 days, unless an incident is being looked into | Deleted. Stated in the privacy notice |
| Contributions under review | Until decided | Accepted, or deleted 30 days after refusal |
| An account | Until deletion is asked | Deleted at once |
| The audit trail of people with authority | 3 years | Deleted |
| Backups | 35 days | Destroyed. A deletion has reached every backup after this time |
| Requests about personal data, and what was done | 3 years | Deleted |

## Deletion reaches everything (Designed)

A deletion of personal data runs along this path, and is complete only when
the last step is:

1. the records (`core`);
2. the projection (`pub`), by publishing again;
3. the downloads that the platform still offers, by producing them again;
4. the caches, if any exist by then;
5. the backups, by their expiry, within the stated 35 days.

What was published as open data and copied by others cannot be recalled.
This is why the projection holds nothing about persons in the first place,
and why contributors are told before they contribute.

## Copies outside the database

| Copy | Holds | Protected by |
|---|---|---|
| Files of datasets, at the operator | Class B | Nothing needed. They are public |
| Backups | Everything | Encryption; kept apart from the site; the same rights as the database |
| Downloads of open data (M6) | Class C only | Nothing needed. They are made from the projection |
| Logs | Class G | Short retention; no personal data in the log of the program |
| The repository | Code, documentation, invented data | Public. No real dataset and no personal data is ever committed |

## Inventory today

For the release that is being built, this is all the data there is.

| Data | Class | Where | Personal |
|---|---|---|---|
| The vocabulary and the messages | A | In the program | No |
| The two invented datasets of the demonstration | B | In the program | No |
| A dataset that an operator checks | B | Read from the operator's file; not stored | No |
| The records of what an operator imports: sources, batches and their readings, places, observations | B | The database, schema `core`. Only ever added to | No. A batch records its source, the fingerprints of its file and of its manifest, and the time; not who ran the import |
| The projection of the demonstration | C | In memory | No |
| The projection of what is imported | C | The database, schema `pub`. Made again from the records by every import | No |
| The log | G | Standard error of the program | No |
| The record of the changes of the tables that were applied | G | The database, schema `meta` | No |
| The address of the database, with the password of a role, where an operator gives one | H | With the operator. Given to the program through the environment; the program neither stores nor shows it. A site that sets nothing has none | No |
