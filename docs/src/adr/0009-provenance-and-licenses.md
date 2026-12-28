# ADR 0009: Provenance and licenses

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** Yes

## Context

Open data comes with terms: credit the publisher, say what was changed, share alike. A platform that mixes sources into one table loses track of which record came under which terms, and then can neither credit correctly nor publish its own data. A platform that repairs faulty records silently puts words into a publisher's mouth.

## Decision

- Every place and every observation carries its **source**: publisher, license, credit line, and the date as of which the source spoke.
- An operator states this in a **manifest** before a file is read. A file without a manifest is not read, and a license that the platform does not know is refused.
- **Licenses are never merged.** A record keeps the license it came with. The credit is shown on the page of every place that uses the source and on the page of all sources, to which every page links.
- An **adapter** is a function from the bytes of a file to a batch. It reads strictly. A record that it cannot read as the layout defines it is **set aside with its reason**; nothing is repaired by guessing, and an empty cell is never read as "no".
- A batch is named by the **fingerprint** of the bytes, and identifiers are derived from public names, so that the same file always gives the same result. *[ADR 0013](0013-a-batch-is-a-file-with-its-manifest.md) refines this: a batch is a file with its manifest.*
- Data under a license that requires sharing alike is not imported until exports exist that keep it apart: such a license is not among those that the program accepts, so a manifest that names one is refused.

## Consequences

- The page of sources and the credit on each place follow from the data and cannot be forgotten.
- An import can be repeated and checked: `satorom import check` shows what a file would bring in.
- Strict reading loses records that a human could have understood. The report lists them, and the answer is to tell the publisher.
- OpenStreetMap, the largest source of accessibility data, stays out for now.

## Look again when

Exports are built: then decide how sources under different terms are published side by side.
