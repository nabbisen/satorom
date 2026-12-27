# Handoff of RFC 001 — Foundation

The companion of [RFC 001](../../accepted/001-foundation.md): how its design
is built and verified, unit by unit. The RFC decides; this handoff carries
out. Where the two disagree, the RFC is right and this handoff has a defect.

## The units

| Unit | Title | Built by | State | Review |
|---|---|---|---|---|
| 01 | Workspace, lints, gates, build server | Architect | On `main` | Not reviewed by a second person. The build server had not run when this was written |
| 02 | `satorom-domain` | Architect | On `main` | Not reviewed by a second person |
| 03 | `satorom-import` | Architect | On `main` | Not reviewed by a second person. Tried with three real files |
| 04 | `satorom-web` | Architect | On `main` | Not reviewed by a second person. Looked at once in a browser |
| 05 | `satorom` (the program) | Architect | On `main` | Not reviewed by a second person |
| 06 | The book, the RFC process, the decision records | Architect | On `main` | Not reviewed by a second person |
| [07](./07-store.md) | `satorom-store`: PostgreSQL, the projection, database roles | Development team | Handed over | |
| [08](./08-rendered-pages.md) | Checks of rendered pages in a browser | Development team | Handed over | |

Units 01 to 06 have no file of their own: they were built together as the
foundation, and the book, the change log and the code describe them. The
honest state of their review is in the table: **the architect built them and
nobody else has reviewed them.** A reader who finds a defect in them finds
it for the first time, and a question about them is welcome.

Order: 07, then 08. Unit 08 does not depend on 07.

## What holds for every unit

1. **Read first**: RFC 001; the file of your unit; the page
   [Development](../../../docs/src/guide/development.md); the pages of the
   book that your unit names.
2. **Build what the unit names, and nothing else.** A unit lists what
   changes and what does not. An improvement outside the unit is a note in
   your review request, not a change.
3. **The design is not yours to change.** You do not change, by yourself:
   the pages under `docs/src/design/`, `docs/src/project/` and
   `docs/src/adr/`; anything under `rfcs/`; `ROADMAP.md`; the gates and
   workflows under `tools/` and `.github/`; the lints of the workspace,
   `clippy.toml` and `deny.toml`. A unit says where one of these is yours.
   The documentation that a unit asks of you is yours to write.
4. **No lint is switched off.** No `#[allow]`. An `#[expect]` with its reason
   only where a unit names the place. Where a lint or a check stands in your
   way, that is a question.
5. **Tests state the design.** Each required test is a sentence of the RFC or
   of the unit. Do not weaken a test, a check of the audit or a gate to make
   work pass.
6. **Documentation in the same unit.** Correct every page that your unit
   makes untrue, and say in the change log what the unit brought.
7. **Evidence.** Hand in a review request in the form of
   [the template](../../templates/review-request.md). Report exactly what you
   ran, on which commit, and what you did not run. Nothing is reported as
   passed that was not executed.
8. **The repository is public.** No real dataset, no data about a person, no
   secret, no name of a machine, no path of a home directory.
9. **Heavy runs** go through the guard, one at a time. See the page for
   contributors.

## When to stop and ask

Stop that part of the work, write the question to the architect, and go on
with what does not depend on the answer, when:

- the RFC and the unit disagree, or either disagrees with the code on `main`;
- something that the unit marks as *not tried* does not work as written;
- you would have to change something that rule 3 above protects;
- a required test cannot be written as stated;
- you need a dependency that the unit does not name;
- a choice would change what a visitor or an operator sees, and the RFC does
  not make it;
- you find a defect in units 01 to 06 that your unit would have to work
  around.

Do not answer such a question by deciding. Where the design cannot be built
as written, the design changes first, and the architect changes it.

## Reviews

A review ends with one of six outcomes: approved; conditionally approved;
corrections required; design revision required; requirements clarification
required; decision of the owner required. The outcome of each round is
written into the table above by the architect, with the date and the commit.
