# ADR 0008: Vocabulary as data

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** Yes

## Context

What can be said about a place decides whom the platform serves. A list that somebody wrote into the code serves the people that the author thought of. Existing lists each have a bias: official datasets describe what administrations count, international schemas describe what wheelchair users of other countries asked for. And the people who should review the list do not read Rust.

## Decision

- The vocabulary is **one data file** that is built into the program: the kinds of place, the attributes of each kind, the type of each attribute, how fast the thing changes.
- It is a **seed**: it starts from what official open datasets in Japan already describe, so that the platform is useful from the first import, and it grows by review with the people whom the information is for.
- Every attribute has a **comparable type**: yes or no, a count, a quantity with a unit, a choice. No free text.
- A change is a **change of design**: it has a reason, names in three languages, a new version, and a review.
- Where a public schema fits, such as A11yJSON, the vocabulary follows its meaning, so that data can be exchanged. It does not adopt a schema whole.

## Consequences

- People who do not program can read the whole vocabulary on one page and take part in changing it.
- The program can check every observation and every dataset against it, and a test can prove that every entry has a name in every language.
- A site cannot add an attribute of its own without changing the program. That is intended for now: a shared vocabulary is what makes data comparable between towns.
- Free observations ("the door is heavy") have no place until an attribute exists. Comments are a separate function with review, not a field of the vocabulary.

## Look again when

Sites need local additions that the shared vocabulary should not carry, or the list grows beyond what one file can hold.
