# Handoff of RFC 002 — Experience

The companion of [RFC 002](../../accepted/002-experience.md): how its design
is built and verified, unit by unit. The RFC decides; this handoff carries
out. Where the two disagree, the RFC is right and this handoff has a defect.

RFC 002 is accepted for its eight units of design and building. Its three
units with people wait for the co-design group, which the owner forms.

## The units

| Unit | Title | By | Needs | State |
|---|---|---|---|---|
| 01 | The environments of use | Architect; the owner approves | — | **Approved** on 2026-12-31: the page [Environments of use](../../../docs/src/design/environments.md). Most of what it lists is not built |
| 02 | The words: the glossary and the rules of writing | Architect; a reader of each language reviews | — | Not begun |
| 03 | The interface: layout, navigation and the patterns | Architect | Unit 02, for the words | Not begun |
| 04 | The plan of accessibility, and the text of the site's statement | Architect | A contact that can be named, to be finished | Not begun |
| 05 | The checks of level 1: Firefox and WebKit, forced colors, text at 200 %, wider spacing, no stylesheet, paper | Development team | Unit 01 | File not written yet |
| 06 | A screen reader on the build server: a trial | Development team | Unit 01 | File not written yet |
| 07 | The patterns as pages of the demonstration | Development team | Unit 03 | Waits for unit 03 |
| 08 | The pages of M1 brought to the patterns and the words | Development team | Units 02 to 04, and 07 | Waits |
| 09 | People and tasks | Architect, with the group | The co-design group | Waits for the group |
| 10 | The checks by hand of level 2, done once | People | The group, devices, a license | Waits for the group |
| 11 | Sessions on the pages and on the patterns | Architect prepares; people take part; the team fixes | The group | Waits for the group |

**Order.** The development team builds one unit at a time, of this RFC or of
RFC 003, as the owner schedules it. Of this RFC, unit 05 is the first, then
06. The file of a unit is written by the architect before the unit is given
out.

## What holds for every unit

The rules of the [handoff of RFC 001](../001-foundation/README.md) hold here
as they stand there, under "What holds for every unit" and "How the work
reaches `main`". Added for this RFC:

1. **`satorom serve` gains no address that reads what a visitor sends.**
   The forms of the patterns exist in `satorom demo` only.
2. **What a person types never travels in an address**, and is never
   written to the log.
3. **No pattern needs a script**, and this RFC adds none.
4. **A message of the catalogs changes only as the glossary says**, and a
   rule of the audit changes only by adding.
5. **A program from elsewhere that a check needs**, such as a browser or a
   screen reader, is fetched from its makers, pinned by its checksum, and
   named to the owner before it is fetched for the first time.
6. **Nothing about a person who takes part** is committed: no name, no
   note of a session, nothing that points to somebody.
