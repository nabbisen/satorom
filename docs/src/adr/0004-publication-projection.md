# ADR 0004: Publication projection

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** The step exists; the database roles do not yet

## Context

The platform will keep things that the public must not see: who contributed, exact times, text that has not been reviewed, positions before they are generalized. If the public pages read the same tables through a filter, one forgotten condition in one query is a leak. The proposals suggested protecting rows by a setting of the database session; a setting that the application gives itself does not protect against a mistake in the application.

## Decision

What is kept and what is published are **two stores with one explicit step between them**.

- The public side reads only a projection. In code it reads through the `Catalog` port, which has no way to ask for anything else.
- `publish` in the domain crate is the one place that decides what is in the projection. Every rule about what is withheld, generalized or reworded lives there and is tested there.
- In the database the projection is a schema of its own. The web server connects with a role that can read that schema and nothing else. A second role writes the records and the projection; a third owns the schemas and runs migrations.
- The web server checks at start that its role cannot use the schema of the records, and refuses to start if it can.

## Consequences

- A mistake in a query of the public side cannot show a record, because the role cannot read it.
- What the public sees can be reviewed by reading one function.
- The projection has to be refreshed when records change. In this milestone that happens in the transaction of the import.
- Two representations of the same facts must be kept in step. The projection can always be rebuilt from the records.

## Look again when

Never for the separation. The way of refreshing is looked at again when contributions arrive continuously.
