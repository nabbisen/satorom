# ADR 0003: Place, observation, condition

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** Yes

## Context

A single mark, "accessible", is the usual way to describe a place, and it is what fails people: it does not say for whom, who said so, or when. When two reports differ, the usual answer is to let the later one overwrite the earlier, which destroys the evidence that something is in doubt. A score hides the same problems behind a number.

## Decision

The model keeps three things apart.

- A **place** is an entity.
- An **observation** is an event: somebody stated values of attributes of a place, as of a date, by a method. It is never changed, replaced or deleted by a later one.
- A **condition** is an interpretation: what the observations of one attribute say together. It is derived by rules that are written down and tested, names one leading value, and says what stands against it.

There is **no accessibility score**, for a place or for anything else. A page shows each attribute with its value, its date, its method and the number of independent sources, and shows what is not known as not known.

Conflicting observations are shown as a dispute. What somebody saw on site leads over what somebody declared.

## Consequences

- A reader can judge the information: how old it is, how it was obtained, whether anyone disagrees.
- The rules can be discussed and changed without touching the records, because the records are the observations.
- Pages are longer than a single mark. The list of places shows a few attributes and one mark for the state of the information; the page of a place shows everything.
- The rules must stay simple enough to explain on the site itself. A rule that cannot be explained in Easy Japanese is too clever.

## Look again when

A pilot shows that people misread the pages, or that the rules give a leading value that people on site find wrong.
