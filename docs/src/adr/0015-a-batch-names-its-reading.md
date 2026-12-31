# ADR 0015: A batch names the reading that read it

**Status.** Proposed on 2026-12-31 by the architect, with RFC 003 (*Operate*). It is accepted when the owner accepts that RFC. It adds to [ADR 0013](0013-a-batch-is-a-file-with-its-manifest.md) and takes nothing of it back.
**Built.** No

## Context

[ADR 0013](0013-a-batch-is-a-file-with-its-manifest.md) made a batch one
data file as one manifest describes it. Reading the same file under the same
manifest again finds the batch on record, adds a line to the record of
readings, and changes nothing.

That is right while the program reads a file the same way every time. It is
wrong after a release that reads differently. The second reading of M1 (RFC
001, unit 09) changed how a list is read in more than ten ways: which column
names an area, what an empty sign in a cell means, when a record is set
aside. Some of these corrected a site that would have stated what its
publisher had not. A site that was filled before such a correction goes on
showing what the older program read, and no command changes that, because
the file and the manifest are the same.

Until the first release this harmed nobody. From the first release on, a
site has data that outlives the program that read it.

## Decision

- **The way a layout is read has a number.** It starts at 1 with release
  0.1.0, and it rises by one in every release that reads a file of that
  layout differently: another value, another place, another record set
  aside, another reason. The change log says so, and says what changed.
- **A batch records the number that read it.** A batch is one data file, as
  one manifest describes it, as one reading read it. Its identifier is
  derived from all three. With the number 1 it is derived as before, so no
  batch on record changes its identifier.
- **The same file under the same manifest is read in again when the batch
  on record was read by an older number.** It becomes a new batch. The rules
  of ADR 0013 then hold as they are: what was read in last about a file
  holds for that file, so the new batch speaks and the older reading is
  history.
- **Nothing is read again by itself.** The program stores what a file says
  and not the file. After an upgrade, the operator imports the files again,
  and the program says which: the check of an installation and `satorom
  source list` name every source that speaks through a batch of an older
  reading, with the fingerprint of its file.
- **What an edition may take away, a reading may take away**, and the same
  safeguard holds: the command stores nothing and says what would go, unless
  the operator allows it.

## Consequences

- A correction of how files are read reaches a running site, by one command
  for each source.
- An operator keeps each data file with its manifest. The guide says where.
  A file that was lost is fetched again from its publisher; if the publisher
  has changed it since, it is a new edition and is imported as one.
- Until the operator has imported again, the site shows the older reading.
  The check says so each time it runs. It is not hidden and not forced: a
  reading can take places off the public pages, and that needs a person.
- The record shows by which reading every statement came to be.
- A developer who changes an adapter has to ask whether the reading
  changed. A test holds the files of the examples against the number: when
  what is read from them changes and the number does not, the test fails.

## Alternatives that were set aside

| | Why not |
|---|---|
| Keep the bytes of every file in the database, and read again by the program itself after an upgrade | The database would hold everything, and nobody could forget a file. It also makes a backup many times larger, and a reading that takes places away still needs a person to allow it. It can be added later without changing this decision |
| Let the operator change something in the manifest to force a new batch | It records a description that the operator does not mean |
| Make the publication again from the records by the new rules | The records hold what was read, not the file: what an older reading misread is not there to be read again |

## Look again when

- An operator has lost a file that had to be read again.
- A second layout exists, and the numbers of two layouts move apart.
- Contributions by people exist (M4): what a person observed is never read
  again, and the two kinds of record must not be confused.
