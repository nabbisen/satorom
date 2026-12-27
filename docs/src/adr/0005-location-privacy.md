# ADR 0005: Location privacy

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** Not yet: nothing with a position is collected from people

## Context

An observation with the exact position and time of a person's device says where that person was. A series of them says where the person lives and which way they go. For a person with a disability that is information about the disability as well. The proposals suggested moving each point by a random offset; many observations by one person at one spot then average back to the spot, and single points land where there is nothing.

## Decision

- An observation is attached to a **public place** whenever it is about one: the entrance, the toilet, the crossing. The position published is that of the place.
- An observation that is about no known place is attached to a **cell of the national grid** (JIS X 0410). The size of the cell is chosen so that it holds enough of the town not to point to a house. The same position always gives the same cell.
- The position of the device is used to suggest a place or a cell and is not kept longer than the review of the observation needs.
- **No random offsets**, ever.
- Routes of movement are not collected. If a later function needs them, it needs consent for that purpose, a decision record and a review of privacy of its own.
- The time of an observation is published as a date.

## Consequences

- A published position never says where a person stood, only which place or which part of the town an observation is about.
- Observations about barriers between places, such as a stretch of pavement, need places for such things, or stay as coarse as a cell until they have one.
- The size of the cell is a parameter that a pilot has to set, with the people concerned, for dense and for sparse areas.

## Look again when

A pilot shows that cells are too coarse to act on, or too fine to protect people in sparse areas.
