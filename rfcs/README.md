# RFCs

An RFC is the design of a piece of work, written and accepted **before** the
work is built. This project is design-first: a milestone has an RFC, and no
unit of work exists without one.

The rules for where an RFC lives and how it changes state are
[RFC 000](./done/000-rfc-lifecycle-policy.md). In short:

| Folder | State | Meaning |
|---|---|---|
| `draft/` | Draft | Being written. Not used until several people write at once |
| `proposed/` | Proposed | Open for review. Nobody builds it yet |
| `accepted/` | Accepted | The design is settled. It may be built |
| `done/` | Implemented | Built and released. Kept as the record |
| `archive/` | Withdrawn or Superseded | Not pursued, or replaced. Kept as the record |

The folder is the state. The line `**Status.**` at the top of an RFC says
the same, and a gate checks that the two agree. An RFC is never deleted and
never renumbered.

## Accepted

| | RFC | Milestone | Handoff |
|---|---|---|---|
| 002 | [Experience](./accepted/002-experience.md) | M2 | [handoffs/002-experience](./handoffs/002-experience/README.md) |
| 003 | [Operate](./accepted/003-operate.md) | M3 | [handoffs/003-operate](./handoffs/003-operate/README.md) |

RFC 002 and RFC 003 were accepted by the owner on 2026-12-31. RFC 002 is
accepted for its eight units of design and building; its three units with
people wait for the co-design group.

## Implemented

| | RFC | Since |
|---|---|---|
| 000 | [RFC lifecycle policy](./done/000-rfc-lifecycle-policy.md) | 2026-12-28, with the foundation |
| 001 | [Foundation](./done/001-foundation.md), milestone M1. Its [handoff](./handoffs/001-foundation/README.md) is kept as the record of how it was built | Release 0.1.0, 2026-12-31 |

## Proposed

None.

## Archive

None.

## Planned

Not written yet. They follow the roadmap, which the owner approved on
2026-12-28: M4 to M7 are the direction, so these rows may change.

| RFC | Milestone |
|---|---|
| Contributions: accounts, observations by people, review, withdrawal | M4 |
| Issues: referral, answers, organizations | M5 |
| Evidence: overviews, downloads of open data, material on paper | M6 |
| Readiness for a public site | M7 |

An RFC gets its number when it is written, the next that is free.

## How this project uses RFCs

- **What an RFC contains.** The form is [templates/rfc.md](./templates/rfc.md):
  problem, goals, non-goals, scope, behavior, design, data and lifecycle,
  compatibility, security, operations, testing, alternatives, risks,
  acceptance criteria, boundaries, release.
- **Who accepts.** The architect writes an RFC and the owner accepts it, by
  approving the roadmap item that it serves or the RFC itself. RFC 001 was
  accepted by the architect under the brief that started the project, and
  the owner approved its milestone afterwards.
- **Handoffs.** An accepted RFC is cut into units in
  `handoffs/NNN-slug/`: a `README.md` that holds for every unit, and one
  file for each unit in the form of [templates/unit.md](./templates/unit.md).
  A handoff has no state of its own: it follows its RFC.
- **Reviews.** A unit is handed in with a review request
  ([templates/review-request.md](./templates/review-request.md)) and answered
  with a review ([templates/review.md](./templates/review.md)). What lasts
  of a review is written into the `README.md` of the handoff.
- **When the design is wrong.** The RFC is changed first, by the architect,
  in a commit that says why. Then the handoff, then the code. A handoff
  never overrides its RFC.
- **Decision records** in the book hold single decisions of design. An RFC
  names the records that it relies on.
