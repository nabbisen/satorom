# Vocabulary

The vocabulary defines what can be said about a place: the kinds of place,
and for each kind the attributes that can be observed. It is one data file,
`crates/satorom-domain/vocabulary/satorom.toml`, built into the program.

It is a seed. It starts from what official open datasets already describe,
and it is meant to grow through review with the people whom the information
is for. A change of the vocabulary is a change of design
([ADR 0008](../adr/0008-vocabulary-as-data.md)).

## What it holds today

One kind of place, `toilet`, with five attributes:

| Key | Type | On the list of places | Can narrow the list |
|---|---|---|---|
| `toilet.wheelchair_accessible` | yes or no | yes | yes |
| `toilet.ostomate_facility` | yes or no | yes | yes |
| `toilet.baby_care_facility` | yes or no | yes | yes |
| `toilet.accessible_stall_count` | count | no | no |
| `toilet.all_gender_stall_count` | count | no | no |

All five are *structural*: a statement about them counts as current for 365
days.

## The format

```toml
format = 1
version = "0.1.0"

[recency.structural]
fresh_days = 365
dispute_window_days = 60
# [recency.operational] and [recency.temporary] likewise

[[place_kind]]
key = "toilet"

[[attribute]]
key = "toilet.wheelchair_accessible"
kinds = ["toilet"]
value = "boolean"
volatility = "structural"
headline = true
filter = true
```

| Field | Meaning |
|---|---|
| `format` | The format of the file. The program reads format 1 |
| `version` | The version of the vocabulary. It changes with every change of content |
| `recency.*.fresh_days` | For how many days a statement counts as current |
| `recency.*.dispute_window_days` | How close in time two differing statements of the same kind, two sightings or two declarations, must be to count as a dispute |
| `place_kind.key` | The key of a kind of place |
| `attribute.key` | The key of an attribute: two or more segments joined by dots, such as `toilet.wheelchair_accessible`. The first segment is the group under which it is shown |
| `attribute.kinds` | The kinds of place that the attribute applies to |
| `attribute.value` | `boolean`, `count`, `quantity`, `choice` or `choices` |
| `attribute.volatility` | `structural`, `operational` or `temporary`: how fast the thing changes |
| `attribute.headline` | Whether the attribute is shown on the list of places |
| `attribute.filter` | Whether the list can be narrowed by it. Only a `boolean` can |
| `attribute.unit` | For a `quantity`: `mm` or `permille` |
| `attribute.tolerance` | For a `quantity`: how far two measurements may differ and still agree |
| `attribute.choices` | For `choice` and `choices`: the keys to choose from |

An unknown field is an error, and so is an attribute for a kind that does not
exist. The file is read when the program starts, and a test reads it in every
build.

## Names

The file holds keys, not words. The name of each kind, attribute and choice
is a message in every language of the interface, and a test fails when one is
missing.

## Changing it

1. Say what a person can decide with the new information, and who asked
   for it.
2. Choose the type so that two observations can be compared. There is no
   free text.
3. Write the name in Japanese, Easy Japanese and English.
4. Change `version`.
5. Have it reviewed by people who would use the information. Until the
   project has a group for that, the owner decides.

A key is never reused for another meaning, and an attribute that has
observations is not removed: it is marked as retired, which the format will
have to learn when the first one is.
