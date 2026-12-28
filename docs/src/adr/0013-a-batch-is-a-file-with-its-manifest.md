# ADR 0013: A batch is a file with its manifest

**Status.** Accepted on 2026-12-28 by the architect, after questions of the development team on unit 07 of RFC 001, and completed on the same day after their second round. The owner can reopen it.
**Built.** In the domain and the import. The store is designed (RFC 001, unit 07)

## Context

[ADR 0009](0009-provenance-and-licenses.md) named a batch by the fingerprint of the bytes of its data file, and the design of the store followed: the same file is imported once. Reading the design as the one who has to build it, the development team found two cases in which the same file has to speak again:

- A publisher takes a wrong edition back by putting the earlier file up again, or closes a place and opens it again. The file is one that the site has seen.
- An operator corrects a manifest: the credit line, the license, the date, the area. The data file is the same.

In both cases an import would have answered "imported before" and changed nothing. The site would have gone on showing what the source no longer says, or a credit that is wrong, and the operator would have had no way out. The catalog in memory, which is the reference, had no such rule: the two would have disagreed.

A first form of this record let the later date decide between two batches of one file. The team then asked what happens when an operator corrects a date to an **earlier** one: the wrong batch, with the later date, would have gone on speaking, and the site would have shown data as fresher than it is until the publisher's next edition, which can be a year away. A record in which a mistake cannot be corrected is not one to build on.

## Decision

- **A batch is one data file as one manifest describes it.** Its identifier is derived from the key of the source, the fingerprint of the file, and the fingerprint of what the manifest states. The same file under the same manifest is the same batch, with the same observations, however often it is read in.
- **The fingerprint of a manifest is made from what it states**: the description of the source, the layout, the date, the area for the whole file. It is not made from the bytes of the manifest, so that spacing and comments do not count.
- **Every reading is recorded.** Each time that a batch is read in, the store records it, in an order that the store counts itself and reads from no clock.
- **Three rules decide what is published**, and they are written once, in the domain:
  1. What was read in last about a file holds for that file. The earlier descriptions of the file were taken back.
  2. A source speaks through its newest file: the one whose description has the latest date, and among files of one date the one that was read in last.
  3. Everything else is history: kept, and not published.
- **The record is never changed.** Batches, readings, the places and areas as each batch describes them, observations: all are inserted and none is updated or deleted. What is published is worked out from the record and can be worked out again.

## Consequences

- An operator corrects a manifest by reading the file in again under the right one. This holds for every kind of correction, a date moved back included.
- A return of the publisher to an earlier file is published by reading that file in with the date of its return.
- Among files of one date, what the operator read in last speaks. Reading a batch in again is therefore not always without effect, and the command says each time what speaks for the source afterwards.
- A correction can make another file the newest one: an edition whose date lies between the wrong date and the right one. The store can publish it without having the file at hand, because it keeps how each batch describes its places.
- The role that writes needs no right to update anything in the record.
- The record grows by one batch for each correction of a manifest, and by one description of each place for each batch. The lists are small.
- Identifiers of batches and observations differ from those that the program made before this record. Nothing had been stored anywhere.

## Look again when

The record of one source grows so large that old descriptions have to be put aside; or operators ask for a way to take a batch back without reading anything in.
