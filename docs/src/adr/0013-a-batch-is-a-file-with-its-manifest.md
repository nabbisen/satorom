# ADR 0013: A batch is a file with its manifest

**Status.** Accepted on 2026-12-28 by the architect, after a question of the development team on unit 07 of RFC 001. The owner can reopen it.
**Built.** In the domain and the import. The store is designed (RFC 001, unit 07)

## Context

[ADR 0009](0009-provenance-and-licenses.md) named a batch by the fingerprint of the bytes of its data file, and the design of the store followed: the same file is imported once. Reading the design as the one who has to build it, the development team found two cases in which the same file has to speak again:

- A publisher takes a wrong edition back by putting the earlier file up again, or closes a place and opens it again. The file is one that the site has seen.
- An operator corrects a manifest: the credit line, the license, the date, the area. The data file is the same.

In both cases an import would have answered "imported before" and changed nothing. The site would have gone on showing what the source no longer says, or a credit that is wrong, and the operator would have had no way out. The catalog in memory, which is the reference, had no such rule: the two would have disagreed.

## Decision

- **A batch is one data file as one manifest describes it.** Its identifier is derived from the key of the source, the fingerprint of the file, and the fingerprint of what the manifest states.
- **The fingerprint of a manifest is made from what it states**: the description of the source, the layout, the date, the area for the whole file. It is not made from the bytes of the manifest, so that spacing and comments do not count.
- **The same file under the same manifest is the same batch.** Reading it in again changes nothing, however often it happens and whatever was read in between. The catalog in memory follows the same rule.
- **The same file under another manifest is another batch**, with observations of its own, dated as that manifest says. Whether it speaks for its source is decided by the rule of publication, as for any other batch: the later date, and among batches of one date the one that was recorded later.
- **The identifier of an observation is derived from its batch** and the identifier of the record.
- **The order of recording is kept by the store itself**, as a number that it counts up. It is not read from a clock, which can go back.

## Consequences

- A return to an earlier file is published by importing that file with the date of its return in the manifest.
- A corrected manifest takes effect by importing again: it has the same date and is recorded later, so it speaks for the source.
- One case is left. A file under a manifest that the site has already recorded cannot be made the newest again when another file of the same date was recorded after it: the operator gives the returning file a later date. The command says so in that case and never fails silently.
- The record grows by one batch for each correction of a manifest. The lists are small.
- Identifiers of batches and observations differ from those that the program made before this record. Nothing had been stored anywhere.

## Look again when

Operators correct manifests so often that a command to describe a source again, without a new batch, is wanted.
