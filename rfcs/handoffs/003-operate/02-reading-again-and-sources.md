# Unit 003/02 — Reading again, and sources

**RFC.** RFC 003 (`rfcs/accepted/003-operate.md`), sections 5 ("Sources"), 6, 7, 8 and 9; ADR 0015; ADR 0013
**Requirements.** FR-708, FR-709
**Depends on.** Release 0.1.0, which exists. It starts when the owner says so.

## Purpose

When the unit is done, two things that a site of release 0.1.0 cannot do
are possible.

A correction of how files are read reaches a site. The rules by which the
program reads a layout have a number, every batch records by which rules it
was read, and a file that is on record is read in again when the program
has newer rules. The program names every source that waits for that.

And an operator who finds wrong information on a site takes its source off
the public pages with one command, and puts it back with another. The
record keeps everything, and the reason.

With both comes the first change of the tables after a release, and the
publication says which release made it.

## Words

Three words are easy to take for one another. This file, the code and
every message keep them apart.

| Word | What it is |
|---|---|
| **A reading** | One time that a batch was read in: a row of `core.reading`. Its number is its place in the order of readings. This is as release 0.1.0 has it, and nothing of it changes |
| **The rules of reading** of a layout, short **the rules** | How the program reads a file of that layout. They have a number for each layout, 1 at release 0.1.0. ADR 0015 |
| **An edition** | A file of a source with the date of its manifest. A source speaks through its newest edition, as today |

"Withdrawn" stays one word for three things, as the RFC decided: an
edition withdraws a place, an operator withdraws a source, and each time
it means off the public pages and kept on record.

## Background

Read in the code, as it stands today:

- `crates/satorom-import/src/lib.rs`, `import`: the one layout,
  `public-toilets`, is read by `public_toilets::read`, and the batch is
  put together by `Batch::assemble` of the domain.
- `crates/satorom-domain/src/ingest.rs`: `BatchId::for_import` derives
  the identifier of a batch from the key of the source, the fingerprint of
  the file and that of the manifest. `BatchHeader` names neither a layout
  nor rules.
- `crates/satorom-store/migrations/0001_schema.sql`: the tables of
  release 0.1.0. `core.batch` holds one batch for each (source, file,
  manifest). `core.reading` is the order of readings.
- `crates/satorom-store/src/speaking.rs`: the one place that says which
  batch speaks for a source.
- `crates/satorom-store/src/keeper.rs`: `apply` and `rebuild`, each in one
  transaction under the lock of the writers.
- `crates/satorom/src/database.rs`: what the commands print.

**Nothing that is read has changed since release 0.1.0.** Between the tag
`0.1.0` and `53c8ea6`, `crates/satorom-import` has no change, and
`crates/satorom-domain` has one, which made a function public. So the
number of the rules of `public-toilets` is 1 when this unit is done, and
what the program reads today is what release 0.1.0 reads.

**Tried by hand on 2027-01-02,** in a container of the image that the gate
`db` uses (PostgreSQL 18 with PostGIS 3.7), thrown away afterwards: the
first migration as release 0.1.0 has it, applied as the owner; two sources,
five batches and seven readings in the shape of that release, inserted as
the keeper; then the statements of part 3 as the owner, in one transaction.

- Every batch had the layout `public-toilets` and the rules 1.
- What is published of each source named the file through which the
  source speaks: for one the file of the newest date; for the other, where
  what was read in last about a file dates that file earlier, the other
  file.
- As the keeper: a row of `core.source_publication` could be inserted, and
  neither changed nor deleted. The same file under the same manifest was
  stored a second time with the rules 2, and refused a third time with the
  rules 2. A batch without a layout was refused.
- As the website: `pub.made_by` and the three new facts could be read;
  nothing of `core` could; `pub.made_by` could not be changed.

Not tried: PostgreSQL 17, and a database that the program of release 0.1.0
filled. Both are unit 04's.

## What changes

### 1. The rules of a layout have a number

- `crates/satorom-import`: each layout has one constant, the number of its
  rules. For `public-toilets` it is 1. `Layout` gives it.
- **The number rises by one in a release that reads a file of the layout
  differently:** another value, another place, another record set aside,
  another reason for setting one aside, or a file refused that was read
  before. It never falls.
- **What the program reads is kept as text,** so that a change of it is
  seen. A folder `crates/satorom-import/rules/public-toilets/` holds a set
  of files that is written for this and for nothing else: for each, the
  data file, its manifest, and the record of what the program reads from
  it (`NAME.csv`, `NAME.toml`, `NAME.read.txt`). Two at least: one in the
  layout of the standard open dataset, one in that of the recommended
  dataset.
- **The set covers the rules.** The comment at the head of
  `public_toilets.rs` lists what is read strictly, and the tests of the
  adapter name the rest: where the name of an area is taken from, the
  area of the manifest, the signs that stand for an empty cell, the
  address put together from its parts, the rows that are passed over, the
  identifier that is used twice. For each of these the set has a row, and
  the review request shows it: the rule, the rows, and that breaking the
  rule changes what is read from them.
- **The record** of a file begins with four lines and an empty one:

```text
layout public-toilets
rules 1, first in release 0.1.0
file SHA-256
manifest FINGERPRINT

```

  Then what was read, in a form that one function fixes: every place in
  the order of the file, with each fact that the store records of it and
  each statement in the order of the keys; then every record that was set
  aside, with its number and the reason in the words that are stored. A
  file that is refused as a whole has the words of the refusal in the
  place of all that. The form holds nothing that the time of an import or
  the number of the rules decides: no identifier of a batch or of an
  observation, and no time.
- **One test holds the set,** and says in each case what to do. What it
  says is decided by one function, from the record, the two files, the
  number of the program and the version of the workspace, so that each of
  its answers has a test of its own:

| What the test finds | What it says |
|---|---|
| The data file or the manifest is not the one that the record names | The files of the set were changed. Write the record again. The number stays, unless what is read from the other files changed too |
| The record names another layout or another number than the program has | The number was changed and the record was not written again |
| What is read differs from the record, and the record says "first in release" of an **earlier** version than the one that the workspace is working toward | **The rules have changed, and the number has not.** A site that imported such a file goes on showing what the older rules read, and nothing tells its operator. Raise the number by one, say in the change log what is read differently, and write the record again with the version of the workspace, without `-dev`, as its release |
| What is read differs, and the record names the version that the workspace is working toward | The number was raised for this release already. Write the record again |

  The version of the workspace decides between the last two, so nobody has
  to keep in mind at which release a number was raised, and no step of a
  release has to record it.
- The test writes nothing into the repository. Where it fails for what is
  read, it writes what is read now to a file outside the tracked files and
  names it.
- A second test holds the form: a few lines of input and the text that
  they give, written out in the test.

### 2. A batch names its layout and its rules

- `BatchHeader` of the domain gains the layout, as the manifest names it,
  and the number of the rules. The import gives both. The domain goes on
  knowing no layout: it takes a key and a number, and checks their form. A
  key of a layout is lower-case ASCII letters, digits and hyphens, 40
  characters at most. A number of rules is 1 or more.
- **The identifier of a batch is derived from the rules as well.** With
  the number 1 it is derived exactly as release 0.1.0 derives it, from the
  same four parts. With a higher number two parts are added: the word
  `rules` and the number in decimal digits. The layout is no part: the
  fingerprint of the manifest covers it already.
- The identifier of an observation is derived from that of its batch, as
  today, so a file that other rules read gives new observations. The
  identifier of a place is derived from the source and the record, as
  today, and does not change: a place stays the same place.

### 3. The second change of the tables

`crates/satorom-store/migrations/0002_rules_and_sources.sql`, and its entry
in `MIGRATIONS`. The first migration is not touched, and the test of today
holds that.

These are the statements that were tried. Write the file with them, and
with comments in the manner of the first migration.

```sql
ALTER TABLE core.batch
    ADD COLUMN layout text NOT NULL DEFAULT 'public-toilets',
    ADD COLUMN reading_rules integer NOT NULL DEFAULT 1 CHECK (reading_rules >= 1);
ALTER TABLE core.batch
    ALTER COLUMN layout DROP DEFAULT,
    ALTER COLUMN reading_rules DROP DEFAULT;

ALTER TABLE core.batch
    DROP CONSTRAINT batch_source_id_file_fingerprint_manifest_fingerprint_key;
ALTER TABLE core.batch
    ADD CONSTRAINT batch_of_a_file_a_manifest_and_rules
    UNIQUE (source_id, file_fingerprint, manifest_fingerprint, reading_rules);

CREATE TABLE core.source_publication (
    number bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    source_id uuid NOT NULL REFERENCES core.source,
    published boolean NOT NULL,
    reason text NOT NULL,
    recorded_at timestamptz NOT NULL
);
CREATE INDEX source_publication_of_source ON core.source_publication (source_id, number);

ALTER TABLE pub.source
    ADD COLUMN layout text,
    ADD COLUMN reading_rules integer,
    ADD COLUMN file_fingerprint text;

UPDATE pub.source AS published
SET layout = speaking.layout,
    reading_rules = speaking.reading_rules,
    file_fingerprint = speaking.file_fingerprint
FROM (
    SELECT DISTINCT ON (source_id) source_id, layout, reading_rules, file_fingerprint
    FROM (
        SELECT DISTINCT ON (b.source_id, b.file_fingerprint)
               b.source_id, b.layout, b.reading_rules, b.file_fingerprint, b.as_of, r.number
        FROM core.reading r JOIN core.batch b ON b.id = r.batch_id
        ORDER BY b.source_id, b.file_fingerprint, r.number DESC
    ) AS last_reading_of_each_file
    ORDER BY source_id, as_of DESC, number DESC
) AS speaking
JOIN core.source s ON s.id = speaking.source_id
WHERE s.slug = published.slug;

ALTER TABLE pub.source
    ALTER COLUMN layout SET NOT NULL,
    ALTER COLUMN reading_rules SET NOT NULL,
    ALTER COLUMN file_fingerprint SET NOT NULL;

CREATE TABLE pub.made_by (
    one boolean PRIMARY KEY DEFAULT true CHECK (one),
    version text NOT NULL
);

GRANT SELECT, INSERT ON core.source_publication TO satorom_keeper;
GRANT SELECT, INSERT, UPDATE, DELETE ON pub.made_by TO satorom_keeper;
GRANT SELECT ON pub.made_by TO satorom_web;
```

What each part is for:

- **`core.batch`.** Release 0.1.0 has one layout and reads it by the rules
  1, so that is what every batch on record was read by. The default says
  it for them and is then taken away: from now on whoever stores a batch
  has to say both. The rule of one batch for each file and manifest becomes
  one for each file, manifest and number.
- **`core.source_publication`.** Whether a source is published, as an
  operator said it: one row each time that a source was withdrawn
  (`published` is false) or published again (true), with the reason. The
  number is the order in which it was said, and no clock decides it. What
  was said last about a source holds. A source about which nothing was
  said is published. The keeper may insert and read, like every table of
  the records; nobody changes or deletes a row.
- **`pub.source`.** What is published of a source names the layout, the
  rules and the file of the batch through which the source speaks. The
  migration fills them in for what a site of release 0.1.0 publishes, so
  the three are never empty and nothing that reads them has to know a time
  when they were. For the file it needs the rule of which batch speaks.
  That rule is written once in the program, in `speaking.rs`; the
  migration holds a copy **as the rule stood at release 0.1.0**, which is
  the release whose databases it changes. A migration that was released
  is never edited, so the copy cannot drift. A test holds the copy against
  the program (test 3). From now on the step that publishes a source
  writes the three with the rest of its row.
- **`pub.made_by`.** Which release of the program made what is published,
  as a whole: one row at most, which the check on the primary key holds.
  Part 7.

The migration empties nothing and publishes nothing: a site shows after it
what it showed before.

### 4. Reading again

`import apply MANIFEST DATA` does what it does today. Three things are
new.

**The same file under the same manifest, read by newer rules, is a new
batch.** This follows from part 2: its identifier is another, so it is
not on record, it is stored, and a reading is added. What was read in last
about a file holds for that file, so it speaks where the older batch
spoke. The rule of which batch speaks does not look at the number of the
rules, and is not changed.

**The safeguard is the one of an edition.** What the new batch would take
off the public pages is compared as today, and without
`--allow-withdrawals` nothing is stored and the command says what would
go.

**The command says that the file was read again by other rules.** In the
place of the first sentence of today:

```text
Stored as batch BATCH. This file was imported before with this manifest, and
rules 1 of the layout public-toilets read it then. Rules 2 read it now.
```

"Rules 1" is the highest number below that of the new batch by which a
batch of the same source, file and manifest is on record. The sentences
about what speaks follow as today.

The sentence of today for a batch that is on record, "Read in again as
batch BATCH: this file was imported before with this manifest.", stays for
its case: the same file, the same manifest, the same rules.

**A program does not import into a database that a newer program has
filled.** Where a batch on record was read by a higher number of the rules
of a layout than the program has for that layout, `import apply` of a file
of that layout stores nothing, whatever the file and its source:

```text
satorom: nothing was stored. A batch on record was read by rules 3 of the layout
public-toilets, and this program has rules 2 of that layout: it is older than the
program that filled this database. Import with that program, or with a newer one.
```

Without this, an older program would read a file in by its older rules,
that batch would speak, and a correction would be taken back without a
word. The tables are the same for both programs, so nothing else stops it.
The rule is one question to the records, asked under the lock of the
writers: the highest number on record for the layout of the batch.

### 5. Whether a source is published

The store gains two writers and one reader, each in one transaction. The
writers take the lock of the writers first and check the tables under it,
like `apply`.

**Withdrawing a source** records one row and takes everything of the
source off `pub`: its places with their conditions and their credits, its
row of `pub.source`, and then the areas are made again, from the batches
of the sources that are still published. A source that is withdrawn
already is left as it is: nothing is recorded.

**Publishing a source again** records one row and publishes the source as
the batch that speaks for it describes it, in the way in which an import
publishes. A source that is published is left as it is: nothing is
recorded.

**While a source is withdrawn:**

- `apply` stores the batch and adds the reading, as always, and publishes
  nothing of it. It compares nothing and refuses nothing: nothing of the
  source is on the public pages, so nothing can be taken off them.
- `rebuild` leaves the source out.
- The names of areas are decided by the batches of published sources
  alone. An area that only a withdrawn source names is not on the public
  pages.

**After every step, what is published is what `rebuild` would make.** This
holds today for imports, and a test holds it. It now holds for every order
of imports, withdrawals and publishing again (test 9).

The reader gives, for every source on record: its key; the title, the date,
the layout, the rules and the fingerprint of the file of the batch that
speaks for it; how many of its places are published; and, where it is
withdrawn, since when and for which reason. What a number of rules means
against the number that the program has is said by the command, with what
the import says of each layout: the store gives the facts.

### 6. The commands

```sh
satorom source list
satorom source withdraw SLUG --reason TEXT
satorom source republish SLUG --reason TEXT
```

All three connect as `satorom_keeper`, find the database as every command
does since unit 01, and refuse the two other roles as `import apply` does.
Their help names the role and the database like the help of `import
apply`.

**`SLUG`** is the key of a source, as a manifest writes it. A key that
does not have the form of one is refused in the words of today. A key
that no source on record has:

```text
satorom: no source on record has the key SLUG. `satorom source list` names every source.
```

**`--reason TEXT`** is needed, on both commands. It is cleaned like every
line of text that the program stores: control characters and the
characters that only change the direction of writing are removed, every
run of white space becomes one space, and it is 500 characters at most.
What is then empty, or holds no letter and no digit, is refused, and so is
a longer text, each with the name of the argument before the words of
today: `--reason: the text is empty`. The help of both commands says:

```text
Why. It is kept on record for good, and is not shown on the public pages.
Do not name a person in it.
```

**`source list`** prints one block for each source, in the order of the
keys, with an empty line between two blocks and before the last line.

```text
koto-city-public-toilets
  Title        江東区 公衆トイレ一覧
  Published    226 places, as the edition of 2026-10-01 describes them
  File         9a0b17…
  Read by      rules 1 of the layout public-toilets

mihon-city-public-toilets
  Title        見本市 公衆トイレ一覧
  Withdrawn    since 2027-01-02 18:15 +09:00
               Reason: the publisher asked for it
               On record and not published: the edition of 2026-04-01
  File         4c21d0…
  Read by      rules 1 of the layout public-toilets. This program has rules 2
               of that layout. Import the file again, with its manifest:
                 satorom import apply MANIFEST DATA

2 sources. 1 is withdrawn. 1 waits to be imported again.
```

- The fingerprint is printed whole, 64 digits. It is shortened here.
- A time is that of Japan, to the minute, with its offset, in this form.
- The words after "Read by", by what the number of the batch is against
  the number that the program has for that layout:

| The batch | Words |
|---|---|
| The same number | `rules N of the layout LAYOUT` |
| A lower number | As above for the second source, with the two numbers |
| A higher number | `rules N of the layout LAYOUT. This program has rules M of that layout: it is older than the program that read the file.` |
| A layout that the program does not have | `rules N of the layout LAYOUT, which this program does not have: it is older than the program that read the file.` |

- The last line counts the sources, those that are withdrawn, and those
  whose batch has a lower number. Where a count is 0 its sentence is left
  out. "1 is", "2 are"; "1 waits", "2 wait".
- Without a source: `No source is on record.`
- It ends with success whatever it lists. It is a list; what is wrong
  with an installation is the check's to say (unit 03).

**`source withdraw`:**

```text
koto-city-public-toilets is withdrawn. 226 places are off the public pages.
The record keeps everything, and the reason. To publish the source again:
  satorom source republish koto-city-public-toilets --reason TEXT
```

and for a source that is withdrawn already, with success:

```text
koto-city-public-toilets is withdrawn already, since 2027-01-02 18:15 +09:00.
Nothing was recorded.
```

**`source republish`:**

```text
koto-city-public-toilets is published again: 226 places, as the edition of
2026-10-01 describes them.
```

and for a source that is published, with success:

```text
koto-city-public-toilets is published already. Nothing was recorded.
```

"1 place is", "2 places are". The two commands that change the database
print through `print_after_a_change`, like an import.

**`import apply` of a source that is withdrawn** prints, in the place of
the sentence about what speaks:

```text
The source koto-city-public-toilets is withdrawn, since 2027-01-02 18:15 +09:00:
nothing of it is published, and this import has changed nothing that is
published. To publish the source, as its newest edition describes it:
  satorom source republish koto-city-public-toilets --reason TEXT
```

**`publication rebuild`** says, after its sentence of today, where a
source is withdrawn: `Withdrawn sources, which are not published: 1.`

The words for a command that the database did not let in, with the line to
type, are those of unit 01. The line repeats the arguments as they were
given, the reason among them.

### 7. Which release made the publication

`pub.made_by` holds the version of the program that made everything that
is published. The check of unit 03 reads it as the website and holds it
against the program that runs. This unit writes it, and nothing reads it
yet.

The rule is one sentence: **the table names a version only while
everything in `pub` was made by the program of that version.** A table
without a row says that nobody can tell.

| Who writes `pub` | The row afterwards |
|---|---|
| `rebuild` | Names the version of the program |
| Any other writer, where the row names the version of the program | As it was |
| `apply`, and publishing a source again, where the row names another version or there is none, and **no source was published before** | Names the version of the program: what it publishes is then everything |
| Any other writer, where the row names another version or there is none, and a source was published before | **There is none.** Part of `pub` is now made by this program and part by another, and the table says so by naming no version. The check then says to make the publication again |

"Any other writer" is `apply` where it publishes, withdrawing a source,
which makes the areas again, and publishing a source again. A writer that
changes nothing in `pub` leaves the row as it was: `apply` of a withdrawn
source, and the two commands where they record nothing.

Leaving a row of another version in its place would be wrong in one case
that an operator can reach: the program is stepped back, imports, and is
stepped forward again. The row would name the newer program, the check
would agree, and part of the publication would be the older program's.

The version is that of the workspace, as the program knows it of itself.
After the migration a site of release 0.1.0 has no row: what it publishes
was made by a program that did not say. `rebuild`, which the steps of an
upgrade have next, writes it.

### 8. The website

The pages do not change. A source that is withdrawn is in no table that
the website reads, so its places answer like places that do not exist, it
is in no list, and the page of sources does not name it.

The check at the start of `serve` that the website can read the
publication gains `pub.made_by`, and the statements that `serve` prints
for a right that is missing cover the table like the others.

## What does not change

- The first migration, and the rule of which batch speaks for a source.
- What `import check` prints, and what an import prints in the cases of
  today.
- The rights of the three roles on what exists. The website gains the
  right to read one table of `pub`; the keeper gains the right to insert
  into one table of the records and to write one table of `pub`.
- That nothing on record is changed or deleted.
- The pages, the vocabulary, and how a condition is derived.

## Required tests

Each rule is broken once, and the review request names the test that
fails.

**The import and the domain:**

1. The set of part 1: it is read and held against its records; each of the
   four answers of the deciding function; and the form, from a few lines
   of input and the text that they give.
2. The identifier of a batch with the rules 1 is the one that release
   0.1.0 derives: hold one that a test of that release states, or one
   that the program of the tag prints. With the rules 2 it is another, and
   the same each time.

**The store** (the gate `db`):

3. **The migration, and the copy of the rule in it:** a database with the
   first migration alone, filled by statements in the shape of release
   0.1.0, with at least the two cases of "Tried by hand"; then the second
   migration. Every batch has the layout and the rules 1. The three facts
   of every published source are what they are after a `rebuild` that
   follows. Every other row of `pub` is as before the migration.
4. After the migration: the same file under the same manifest is stored
   with the rules 2, and refused a second time with them; the rights of
   the keeper and of the website on the two new tables are those of part
   3, and no more.
5. **Reading again:** a batch of the rules 1 speaks; the same file under
   the same manifest with the rules 2 is stored as another batch, speaks,
   and the outcome names the rules 1. The older batch and its observations
   are on record as before. Where the new batch takes a place or a
   statement away, it is refused, nothing is stored, and it is stored
   when that is allowed.
6. **An older program:** with a batch of the rules 2 on record, a batch of
   the rules 1 of the same layout is refused in the words of part 4 and
   nothing is stored: the same file, another file of the same source, and
   a file of another source. A batch of another layout is stored.
7. An edition of a later date that the rules 1 read speaks over an
   earlier one that the rules 2 read, where the later one was read in
   before the program had the rules 2.
8. **Withdrawing:** everything of the source leaves `pub`, and nothing of
   another source changes. An area that only this source names is gone;
   one that another source names too keeps its name as that source gives
   it, with the number of its places. The website's way in finds none of
   the places. The record has one row more and is otherwise as it was.
   Withdrawing again records nothing. Publishing again brings back what
   was published; publishing what is published records nothing. Withdrawn,
   published and withdrawn: it is withdrawn, since the last time.
9. **What is published is what `rebuild` makes,** after each step of
   orders of imports, withdrawals and publishing again, among them: an
   import while withdrawn, which publishes nothing and is not refused
   whatever it would take away; publishing again after it, which publishes
   the newest edition.
10. `pub.made_by`: each row of the table of part 7, and each writer that
    changes nothing, with a second version given to the store for the
    test. Among them the case that part 7 names: made by one version,
    written in part by another, and read again by the first.
11. A key that no source has: both writers fail in the words of part 6
    and record nothing.
12. A writer of part 5 waits while another writer works.
13. `serve` does not start where the website cannot read `pub.made_by`,
    and says the statement that grants it.

**The program:**

14. The words of `source list` for every case of part 6, from a function
    that takes what the store gives and the numbers of the program: no
    source; published; withdrawn; a lower number; a higher number; a
    layout that the program does not have; each form of the last line.
15. The three commands against a database: the words of each answer of
    part 6, what each ends with, and that a command which says "Nothing
    was recorded" recorded nothing. A batch of a higher number is put on
    record by a statement of the test, and `import apply` then prints the
    refusal of part 4.
16. The reason: each refusal with the name of the argument; a control
    character and a character of direction are not in what is stored;
    the help says not to name a person.
17. Each of the three commands refuses the role of the owner and that of
    the website.
18. **The pages:** a site with two sources is served. A place of the first
    answers; after `source withdraw` it answers like a place that does not
    exist, with the same status and the same page; the list, the list of
    areas and the page of sources do not name the source; the second
    source is as before. After `source republish` everything is back.
19. `import apply` of a withdrawn source prints the words of part 6.
20. A command of part 6 that changed the database and cannot write its
    report says that the database was changed.

## Required documentation

- `CHANGELOG.md`, under "Unreleased": the three commands; that a file is
  read in again when a release has newer rules, and that no release has
  them yet; the second change of the tables, first among what an upgrade
  has to know.
- `docs/src/guide/running.md`: the three commands beside those of today;
  what an import does while a source is withdrawn.
- `docs/src/guide/development.md`: the set of part 1, when the number of
  the rules rises, and how the record is written again.
- The help of each command.

The pages under `docs/src/design/`, `docs/src/project/` and
`docs/src/reference/` are the architect's, and the decision records. Name
in your review request each sentence there that the unit made untrue: the
data model, the life of the data, the roles and their rights, the
glossary, the states of FR-708 and FR-709, and what else you find.

## Acceptance criteria

1. Every required test exists, passes, and fails when its rule is broken.
2. Every gate passes on the commit that is handed in, on the developer's
   machine and on the build server.
3. Every message of this file can be brought about by hand, with the
   command that the review request gives for it.
4. A database that holds the first migration alone, with records and a
   publication, is brought to this program by `db migrate`, and shows
   after it what it showed before.
5. Nothing on record is changed or deleted by anything that this unit
   adds, and the keeper holds no right to do so.
6. The set of part 1 covers the rules, as the table of the review request
   shows.

## Prohibited shortcuts

- Changing the first migration, or a row that is on record.
- A right for the keeper to change or delete a record, or any right for
  the website on `core`.
- Writing the rule of which batch speaks a second time anywhere but in
  the migration.
- A setting, an argument or a variable that skips the safeguard for a
  reading by new rules other than `--allow-withdrawals`.
- Raising the number of the rules in this unit. Nothing that is read
  changes here.
- A test of the set that writes into the repository, or that passes when
  a variable is set.
- Changing a file of the set in the commit that changes how files are
  read. The test cannot tell such a change from a new file, so a commit
  changes one or the other.
- Emptying `pub` in the migration, to let `rebuild` fill it.
- Asking for a word of confirmation at a terminal. The commands are run by
  scripts and by the gate `install`.
- A new dependency.
- Changing a test of today so that it passes, but for the tests that state
  the behavior which this unit changes on purpose: name each of those in
  the review request.

## Boundaries in the code

- `crates/satorom-import`: the number, `Layout`, the folder `rules/`, the
  tests of the set.
- `crates/satorom-domain/src/ingest.rs` and its tests: the header and the
  identifier of a batch.
- `crates/satorom-store`: the second migration, `schema.rs`, `record.rs`,
  `speaking.rs` for who is published, `keeper.rs`, `projection.rs`,
  `website.rs` for the one table, the helpers of the tests.
- `crates/satorom`: `main.rs`, `database.rs`, a module for the words of
  the commands of `source` if that reads better, and the tests.
- `crates/satorom-web`: nothing but a test, if test 18 is better placed
  there.
- The pages that "Required documentation" names.
- Not: the workflows, the gates, the lints, `tools/`.

## Compatibility

- A database of release 0.1.0 is brought to this program by `db migrate`.
  Unit 04 tries it from a database that release 0.1.0 itself filled, on
  both releases of PostgreSQL.
- The program of release 0.1.0 refuses a database that holds the second
  migration, in its words of today. Going back is restoring the backup.
- A batch that is on record keeps its identifier.
- What `import apply` prints changes only in the two new cases.

## Security

- **The reason is free text that is kept for good,** and M3 has no way to
  delete a record. That is why the help says not to name a person, and
  why the reason is on no public page and in no table that the website
  may read. It is printed to the operator who may read the records
  already.
- **What an operator typed is printed back to a terminal** by `source
  list`. It is cleaned before it is stored, so no stored reason holds a
  character that a terminal acts on (test 16).
- Every value reaches the database as a parameter of a statement.
- Whoever may run a command as the keeper can take a source off the site.
  That is the keeper's right already: an import can take places away too
  (RFC 003, section 9).
- The website learns one thing more about the site that serves it: which
  release made the publication. The three new facts of a source are public
  in what an import prints and in the change log.

## Known risks, and what was not tried

- **The name of the rule that the migration drops** is the one that
  PostgreSQL gave it on release 18. That release 17 gives the same name
  was not tried. Unit 04 runs the migration there; where the name is
  another, the migration finds the rule by what it is and not by its
  name, and the file of this unit is changed first.
- **A database that release 0.1.0 itself filled** was not tried: the
  fixture of test 3 is written by hand. Unit 04 keeps such a database and
  tries it.
- **Withdrawing a large source** deletes its places one source at a time
  in one transaction, as an import does. How long that takes for 100,000
  places was not measured. Say in the review request what you see for the
  largest set that the tests have.
- **A place that two sources describe** does not exist yet (M4). Then a
  withdrawn source may have to leave a place that stays. The foreign key
  of `pub.place_source` fails such a transaction today, which is loud and
  safe, and M4 decides it.
- **A second layout** does not exist. That two numbers move apart is
  tried in the tests of the store with a layout that the test names, and
  by no file.
- **The test of the set sees what its files exercise,** and no more. A
  rule that no row of the set meets can change without the test failing.
  That is why the set is held against the list of rules, in the review of
  this unit and in the review of every later change of an adapter.
- The words of part 6 were not seen in a terminal by anybody.

## Evidence that the review request owes

- The commit, and for each gate what was run and how it ended.
- For each required test: its name, and how its rule was broken to see it
  fail.
- For each message of this file: the command that brings it about, and the
  output as it was printed.
- The table of part 1: each rule of reading, the rows of the set, and the
  breakage that changed what is read.
- `git diff 0.1.0 -- crates/satorom-import crates/satorom-domain` as it
  stands when the records of the set are written, and for each change in
  it why nothing is read differently.
- The tests of today that were changed, each with the reason.
- What was not run.

## When to stop and ask

- Something that is read has changed since release 0.1.0 after all. Then
  the number is 2 already, and the unit is decided again.
- The migration cannot be written with the statements of part 3.
- The rule of one row in `pub.made_by`, or the table of part 7, cannot
  hold together with how `apply` works.
- A message of this file reads wrongly when you see it in a terminal.
- A test of today that the unit is not meant to change cannot hold
  together with a rule of this file.
- You find that something outside this unit has to change.
