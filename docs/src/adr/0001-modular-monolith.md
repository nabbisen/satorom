# ADR 0001: Modular monolith

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** Yes, without the database

## Context

The platform is to be run for many years by a community group, a non-profit or a town, with little money and nobody on call. The proposals that the project started from named several services, a separate application for the browser, a queue and a search engine. Each of them is a thing to deploy, to secure, to update and to pay for.

## Decision

satorom is **one program and one database**.

- The program is written in Rust and built as a single binary. Rust gives memory safety without a runtime to install, a small and fast binary for modest hardware, and a compiler that keeps a small team from a class of mistakes.
- It is divided into crates with one direction of dependency. `satorom-domain` holds the model and the rules and does no input or output. The other crates meet through ports that it defines.
- The database is PostgreSQL with PostGIS. It is the only stateful part.
- A part is split off into a service only when a measured need says so, and by a new decision record.

## Consequences

- An operator installs one file and one database. A demonstration needs the file alone.
- The boundaries between modules are kept by the compiler and by review, not by a network. A careless change can blur them; the direction of dependency is what a reviewer checks first.
- Everything scales together. For a platform of towns that is enough for a long time; a national service with heavy analysis would have to look again.
- Fewer people know Rust than some other languages. The code is kept plain for that reason: no clever types, and no macros beyond two small ones that stamp out the identifier types and the key types.

## Look again when

A part needs to be deployed or scaled apart from the rest, or the team that maintains the project cannot find contributors for the language.
