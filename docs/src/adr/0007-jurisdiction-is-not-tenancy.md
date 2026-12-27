# ADR 0007: Jurisdiction is not tenancy

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** Yes: an area is a property of a place

## Context

Software for municipalities is often built with one tenant per customer: separate data, separate users, separate settings. Accessibility does not stop at a boundary. A journey crosses towns, a station belongs to a railway, a road to a prefecture, a river bank to the state. And the platform is not sold to towns: it is run for the people who live in them.

## Decision

- An **area** is where a place lies: a local government, by its national code. It is a property of a place and a way to narrow a list.
- An area is **not a tenant**. Nothing in the model belongs to a municipality as a customer, one site covers as many areas as its operator chooses, and a person contributes anywhere.
- Who may act on what, later, is a matter of **capabilities**: a person may review for an area, or answer for an organisation, or speak for a place. A person can hold several, and a single role per user is not enough.
- Responsibility for a place or an issue is recorded for the place or the issue: the body that can act on it, which is often not the municipality in which it lies.

## Consequences

- Data of neighbouring towns is one dataset. A list or an export across a boundary needs no special case.
- A town that wants "its own" site can run one that covers only its area, with the same program.
- The platform cannot rely on a tenant boundary for security. Access is decided for each capability, which is more to design and to test.
- Finding out who is responsible for a place needs data that no dataset has complete. The platform starts by asking and recording.

## Look again when

An operator must keep the data of two bodies strictly apart for a legal reason. Then separate sites are the answer before a tenant model is.
