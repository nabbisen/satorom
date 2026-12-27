# ADR 0006: Context, not profile

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** Not yet: there are no contributors

## Context

Whether a ramp can be used depends on who uses it: a manual wheelchair, a power chair, a pram, a white cane. So the circumstances of an observation are useful. The obvious design, a profile in which a person states their disability, creates a register of people with disabilities: special care-required personal information under Japanese law, a target for attackers, and a reason for many people not to take part.

## Decision

- The platform has **no profile of disability**. It does not ask what disability a person has, does not infer it from what they do, and has no field in which it could be stored.
- A contributor may attach a **context to an observation**: under which circumstances it was made, chosen from a reviewed list. The context is a property of the observation.
- Published contexts are not linked to each other through the contributor, and the public projection does not allow asking for "all observations by the same person".
- Reading never needs an account, so no reader has to say why they read.
- Preferences of display, such as a language or larger text, are settings of the browser or of the address, not of a stored profile.

## Consequences

- The platform cannot leak what it does not have.
- It cannot offer "places that suit me" from a stored profile. A reader narrows a list by attributes instead, each time or by a bookmarked address.
- Whether a context alone is special care-required information when it is tied to an account is a question for a lawyer. The design keeps the tie as loose as moderation allows.
- Statistics about who takes part cannot come from profiles. They come from voluntary surveys that are separate from accounts.

## Look again when

A lawyer finds that contexts need consent of a kind that the design does not collect, or people with disabilities ask for a stored profile for themselves, on terms that they set.
