# ADR 0015: A batch names the rules that read it

**Status.** Accepted on 2026-12-31 by the owner, with RFC 003 (*Operate*). It adds to [ADR 0013](0013-a-batch-is-a-file-with-its-manifest.md) and takes nothing of it back.
**Built.** No

**Its words were changed on 2027-01-02,** before anything of it was built,
and the decision was not. It called the way in which a layout is read "the
reading", and gave that a number. The data model has a reading already: one
time that a batch was read in, with its place in the order of readings. Two
numbers with one name on one batch would have been taken for one another.
The way in which a layout is read is now called its **rules of reading**.
Two things are added: a batch records its layout, because the number of
the rules counts for each layout by itself; and a program that has older
rules than the record does not import.

## Context

[ADR 0013](0013-a-batch-is-a-file-with-its-manifest.md) made a batch one
data file as one manifest describes it. Reading the same file under the same
manifest again finds the batch on record, adds a line to the record of
readings, and changes nothing.

That is right while the program reads a file the same way every time. It is
wrong after a release that reads differently. The second look at how lists
are read in M1 (RFC 001, unit 09) changed it in more than ten ways: which
column names an area, what an empty sign in a cell means, when a record is
set aside. Some of these corrected a site that would have stated what its
publisher had not. A site that was filled before such a correction goes on
showing what the older program read, and no command changes that, because
the file and the manifest are the same.

Until the first release this harmed nobody. From the first release on, a
site has data that outlives the program that read it.

## Decision

- **The rules by which a layout is read have a number.** It starts at 1
  with release 0.1.0, for each layout by itself, and it rises by one in
  every release that reads a file of that layout differently: another
  value, another place, another record set aside, another reason. The
  change log says so, and says what changed.
- **A batch records its layout and the number of the rules that read it.**
  A batch is one data file, as one manifest describes it, as read by rules
  of one number. Its identifier is derived from all three. With the number
  1 it is derived as before, so no batch on record changes its identifier.
  Which layout a batch on record has can be said with certainty only while
  there is one layout, so it is recorded from now on.
- **The same file under the same manifest is read in again when the batch
  on record was read by rules of a lower number.** It becomes a new batch.
  The rules of ADR 0013 then hold as they are: what was read in last about
  a file holds for that file, so the new batch speaks and the older one is
  history.
- **Nothing is read again by itself.** The program stores what a file says
  and not the file. After an upgrade, the operator imports the files again,
  and the program says which: the check of an installation and `satorom
  source list` name every source that speaks through a batch of older
  rules, with the fingerprint of its file.
- **A program does not import where the record holds newer rules of the
  layout than it has.** It is older than the program that filled the
  database, and what it read in would speak in the place of a correction.
  It stores nothing and says so.
- **What an edition may take away, new rules may take away**, and the same
  safeguard holds: the command stores nothing and says what would go,
  unless the operator allows it.

## Consequences

- A correction of how files are read reaches a running site, by one command
  for each source.
- An operator keeps each data file with its manifest. The guide says where.
  A file that was lost is fetched again from its publisher; if the publisher
  has changed it since, it is a new edition and is imported as one.
- Until the operator has imported again, the site shows what the older
  rules read. The check says so each time it runs. It is not hidden and not
  forced: new rules can take places off the public pages, and that needs a
  person.
- The record shows by which rules every statement came to be.
- A developer who changes an adapter has to ask whether the rules changed.
  A test holds what is read from a set of files against a record of it that
  the repository keeps: when what is read changes and the number does not,
  the test fails.

## Alternatives that were set aside

| | Why not |
|---|---|
| Keep the bytes of every file in the database, and read again by the program itself after an upgrade | The database would hold everything, and nobody could forget a file. It also makes a backup many times larger, and rules that take places away still need a person to allow it. It can be added later without changing this decision |
| Let the operator change something in the manifest to force a new batch | It records a description that the operator does not mean |
| Make the publication again from the records by the new rules | The records hold what was read, not the file: what older rules misread is not there to be read again |
| One number for all layouts | A change of how one layout is read would mark the sources of every other layout as waiting, and the program would name files to import again that would be read as before |

## Look again when

- An operator has lost a file that had to be read again.
- A second layout exists: that the numbers of two layouts move apart is
  then tried for the first time.
- Contributions by people exist (M4): what a person observed is never read
  again, and the two kinds of record must not be confused.
