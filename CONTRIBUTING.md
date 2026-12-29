# Contributing

Thank you for wanting to help. satorom is public-interest software about
accessibility, and it is built **schedule first, design first, and by RFC**.
This page says what that means for a contribution.

## Before you start

- Read the [charter](./docs/src/project/charter.md). A change that
  contradicts it will not be accepted, however good its code.
- Look at the [roadmap](./ROADMAP.md) and at the
  [open questions](./docs/src/project/open-questions.md). Much is undecided,
  and some of it is for the owner of the project to decide.
- For anything larger than a correction, **open an issue first** and say
  what you want to change and why. A design is agreed before code is
  written.

Ways to help that need no code: tell us where the site fails you, review
the Easy Japanese, review the vocabulary, try the importer with the dataset
of your municipality and tell us what it set aside.

## How a change is made

| Size of the change | Path |
|---|---|
| A correction: a typo, a wrong sentence, a small defect | A pull request |
| A change of behavior, of a format, of the vocabulary, of the interface | An issue first; then a pull request that names it |
| A new function, or a change of design | An RFC under [`rfcs/`](./rfcs/README.md), accepted before it is built |

A decision of design is recorded in a
[decision record](./docs/src/adr/README.md). Records are not rewritten: a
new decision is a new record.

## What every change has to pass

```sh
python3 tools/gate.py
```

runs the gates: formatting, lints as errors, tests, also against a database
and in a browser, dependencies, documentation, and the rules of the
repository. The build server runs the
same script. [Development](./docs/src/guide/development.md) explains each
gate, the conventions of the code and how tests are written.

The short version:

- Rust 2024, no `unsafe`, no `unwrap` outside tests, no `#[allow]`.
- A module is `foo.rs`; its tests are in `foo/tests.rs`. A test that needs
  the built program is in the folder `tests` of its crate.
- A test states a rule of the design, and its name is a sentence.
- A defect gets a test first.
- **A message of the interface is written in Japanese, Easy Japanese and
  English in the same change.** In Easy Japanese every kanji has its
  reading.
- **A page that fails the audit of accessibility is not merged.** A check is
  never weakened to let a page pass.
- The documentation that your change makes untrue is corrected in the same
  change.
- Everything in the repository is in English, except the interface and the
  data.

## What must not be committed

The repository is public.

- No real dataset. Tests use invented data.
- No data about a person, in any form.
- No secret, no name of a machine, no path of a home directory.

## Reviews

Every change is reviewed against the design, not only against its tests.
Say in your pull request what you ran and what you did not run. Nothing
counts as passed that was not executed.

## License of your changes

The project is licensed under the [Apache License 2.0](./LICENSE). By
proposing a change to this repository you agree that your change is
licensed under the same terms, as section 5 of the license says.

This is about code and documentation. What people state about places on a
site is data and has terms of its own: see
[Licenses](./docs/src/reference/data-sources.md#licenses).

## Conduct

Be kind, be exact, and assume good faith. People with very different
experiences of disability, of technology and of administration work on this
together. A code of conduct for the project has not been adopted yet; it is
one of the open decisions.

## Security

Do not report a vulnerability in a public issue. See
[SECURITY.md](./SECURITY.md).
