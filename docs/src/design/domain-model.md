# Domain model

The model has three ideas, and the trust that people can place in the
platform depends on keeping them apart.

| | Is | Changes |
|---|---|---|
| **Place** | A thing in the town: a toilet, later an entrance, an elevator, a crossing | Rarely. Its description comes from a source. |
| **Observation** | The event of somebody stating something about a place, as of a date and by a method | Never. A later observation is a new event. |
| **Condition** | What the observations of one attribute of one place say when they are read together | Whenever an observation is added. It is derived, not stored as a fact. |

A place page shows conditions. It never shows a single merged "truth", and it
never shows a score.

## Places

A place has an identifier, a kind from the [vocabulary](../reference/vocabulary.md),
a name (in Japanese, with its reading and an English form where the source
gives them), and where the source gives them an area, an address, a
description of where to find it, and a position.

An identifier is a UUID without a timestamp. For a place from a dataset it is
derived from the key of the source and the identifier of the record in it, so
importing the same file twice gives the same places.

Today every place belongs to one source. Recognizing that two sources
describe the same place is not built, and it will be a reviewed step, not an
automatic merge.

## Observations

An observation holds: the place; the values it states, by attribute; the date
it speaks of and whether that is the date of observing or of publishing; the
method; and where it comes from.

| Method | Meaning | Counts as |
|---|---|---|
| `official_dataset` | A public body published it | a declaration |
| `owner_statement` | The owner or operator of the place stated it | a declaration |
| `on_site` | Somebody was there and saw it | a sighting |
| `steward_check` | A steward of the platform checked it on site | a sighting |

Only the first is in use: the other three arrive with contributions. The
difference between a *declaration* and a *sighting* matters to the rules
below: what somebody saw leads over what somebody declared.

Each attribute has a type: yes or no, a count, a quantity with a unit, one
choice or several choices from a list. An attribute never has a free-text
value, because free text cannot be compared, translated or kept free of
personal data.

## Conditions

A condition names one leading value and says what stands against it. The
rules, in the order in which they apply:

1. **One voice per source.** Of all that one independent source has said,
   only the latest counts. A source that repeats itself does not confirm
   itself.
2. **What is live.** The newest statement sets a reference date. A statement
   is *live* while it is no older than that date minus the number of fresh
   days of the attribute. Older statements are history.
3. **Seeing leads.** The leading statement is the latest live sighting. Only
   when no sighting is live does the latest live declaration lead.
4. **Differences are current or earlier.** A differing live statement is
   *current* in two cases. It is of the same kind as the leading one, both
   sightings or both declarations, and not older than the leading one by
   more than the dispute window: then the two cannot be explained by a
   change of the place. Or it is a declaration made after the leading
   sighting, which may announce a change that nobody has confirmed yet.
   Every other differing statement is *earlier*: the place may have changed
   in between, or somebody has looked since. A declaration made on or before
   the day of the leading sighting is therefore always earlier, however
   close. Of the earlier statements, the most recent one is kept.
5. **Disputed means that a current difference exists.** Nothing else does.

A condition therefore has: the leading value; whether it is **agreed** or
**disputed**; the date of its last confirmation; the date until which it
counts as fresh; the number of independent sources that say the same; the
methods; and the differing statements with their standing.

Whether a condition is **current** or **stale** depends on the day on which
it is read: it is stale after its fresh date. A stale condition is still
shown, with a mark and the advice to check before going.

How long a statement stays fresh, and how close in time two differing
statements of the same kind must be to count as a dispute, depends on how
fast the thing changes:

| Volatility | Examples | Fresh for | Dispute window |
|---|---|---|---|
| structural | equipment, doors, steps | 365 days | 60 days |
| operational | an elevator in service, opening hours | 90 days | 7 days |
| temporary | construction, a closure | 30 days | 3 days |

These numbers are starting values in the vocabulary file. A pilot has to
calibrate them.

With the data of today, a dispute cannot occur: each place has one source,
and one source has one voice. The rules and the pages for disputes are built
and tested with constructed data, so that the first contribution finds them
ready.

## What is not known

An attribute of the vocabulary that no observation of a place speaks of is
listed on the page of the place as "not known yet". An empty cell in a
dataset is read in the same way. The platform never fills a gap with "no".

## Sources and licenses

Every observation and every description of a place carries its source: who
published it, under which license, and the credit line that the license asks
for. Licenses are never merged, and a record keeps the license it came with.
The credit and the license are shown on the page of every place that uses
the source and on the page of all sources, to which every page links. The
license is named from what the manifest states, never left to the wording
of a credit line. See
[Data sources and licenses](../reference/data-sources.md).

## Areas

An area is a local government, identified by its national code
(全国地方公共団体コード). The code is kept as five digits; datasets that
write six, with the check digit, are read after the digit has been checked.

An area is where a place lies. It is not a tenant of the platform: one site
covers several areas, and nothing in the model belongs to a municipality as
a customer. See [ADR 0007](../adr/0007-jurisdiction-is-not-tenancy.md).

## Publication

`publish` is the one function that decides what the public may see of a
place. It returns the description of the place with its sources, and for each
attribute the condition. It does not return who observed, or the keys by
which independent sources are told apart: those will identify contributors
once people can contribute.

A source publishes its dataset again and again, and an operator reads each
file in with a manifest that describes it. Every such reading is kept on
record, in its order. What is published of that record follows three
rules, which the catalog in memory implements and a catalog over a store
has to follow
([ADR 0013](../adr/0013-a-batch-is-a-file-with-its-manifest.md)):

1. **What was read in last about a file holds for that file.** A data file
   can be read in under more than one manifest: with a corrected credit
   line, with another date. The manifest of its last reading describes it.
   The earlier descriptions were taken back.
2. **A source speaks through its newest file.** A file is newer than
   another when the date of its description is later, or when the dates are
   equal and it was read in later. The newest file of a source describes
   the source, lists its places and makes its statements.
3. **Everything else is history.** It is kept on record, and nothing of it
   is published.

What follows from the rules:

- **An operator's mistake can be corrected.** A file that was read in with
  a wrong manifest is read in again with the right one, and the right one
  holds, also when the right date is the earlier of the two. A site
  therefore never has to go on showing a date of which its operator knows
  that it is wrong.
- **A publisher's return to an earlier file can be shown.** The file is
  read in again under a manifest with the date of its return.

- **A place that the newest file does not name is withdrawn.** It is not
  published, whatever an older file says. When a later file names it again,
  it is published again.
- **A statement that the newest file does not make is no longer
  published.** Where a cell was filled and is now empty, the attribute is
  shown as not known. That is never read as "no": an empty cell says
  nothing, about today as about yesterday.
- **What is published does not depend on history.** Two sites that hold the
  same newest files under the same descriptions show the same, whatever
  else either holds and in whatever order it was read in, except between
  two files of one source that have the same date.
- **An area that several sources name** is called what the newest of their
  newest files calls it, by the date. Between files of one date, the source
  whose key comes first decides. The order of readings decides nothing
  between sources: it is there to let an operator correct what they read
  in about one source, and a name of an area is not a thing of one source.
- **Reading in again a batch that speaks already changes nothing that is
  published.** It follows from the rules, and the command can say so and
  be right.
- **A source whose newest file lists nothing** is still shown among the
  sources, with its date and no places, so that a reader sees that the list
  was read and is empty.

A reader of a page can therefore rely on one thing: what a source is shown
to say is what its file of the date shown says. Nothing is taken from the
public pages without the operator's leave: see the lifecycle of a dataset
on the page [Data lifecycle and correlation](data-lifecycle.md).

A batch is a data file as one manifest describes it. The same file under
the same manifest is the same batch, with the same identifiers, however
often it is read in.

The rule of one voice for each source, among the rules of conditions above,
is a different matter: it will count once people observe a place more than
once. A dataset has one voice because it has one newest file.

## Time

Dates are calendar dates in Japan. "Today" is the date in Japan Standard
Time, whatever the time zone of the server. It is taken from the clock of
the server, which has to be right.
