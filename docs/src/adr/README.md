# Decision records

A decision record says what was decided about the design, in which situation,
with which consequences, and when to look again. It is short, and it is not
changed after it is accepted, except to correct an error or to say that a
later record replaces it. A new decision is a new record.

The records 0001 to 0012 were accepted by the architect on 2026-12-27,
under the brief that started the project; a later record says when it was
accepted. The owner can reopen any of them. Product,
legal and governance decisions are not here: they wait for the owner and are
listed under [Open questions and decisions](../project/open-questions.md).

| | Decision | Built |
|---|---|---|
| [0001](0001-modular-monolith.md) | Modular monolith | Yes, without the database |
| [0002](0002-html-first-interface.md) | HTML-first interface | Yes |
| [0003](0003-place-observation-condition.md) | Place, observation, condition | Yes |
| [0004](0004-publication-projection.md) | Publication projection | The step exists; the database roles do not yet |
| [0005](0005-location-privacy.md) | Location privacy | Not yet: nothing with a position is collected from people |
| [0006](0006-context-not-profile.md) | Context, not profile | Not yet: there are no contributors |
| [0007](0007-jurisdiction-is-not-tenancy.md) | Jurisdiction is not tenancy | Yes: an area is a property of a place |
| [0008](0008-vocabulary-as-data.md) | Vocabulary as data | Yes |
| [0009](0009-provenance-and-licenses.md) | Provenance and licenses | Yes |
| [0010](0010-accessibility-target.md) | Accessibility target and evidence | Yes, at the first two levels of evidence |
| [0011](0011-languages-and-easy-japanese.md) | Languages and Easy Japanese | Yes |
| [0012](0012-no-third-party-runtime-services.md) | No third-party runtime services | Yes |
| [0013](0013-a-batch-is-a-file-with-its-manifest.md) | A batch is a file with its manifest | In the domain and the import; the store is designed |
| [0014](0014-one-machine-and-no-password.md) | One machine, system users for the roles, and no password | No. **Proposed** with RFC 003, not accepted yet |
| [0015](0015-a-batch-names-its-reading.md) | A batch names the reading that read it | No. **Proposed** with RFC 003, not accepted yet |

## Writing one

Copy the form of an existing record: Status, Context, Decision, Consequences,
Look again when. Number it with the next free number, name the file
`NNNN-short-title.md`, and add it to this table and to `SUMMARY.md`. A record
that replaces another says so, and the older one gets a line that points to
it.
