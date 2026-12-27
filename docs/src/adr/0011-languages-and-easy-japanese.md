# ADR 0011: Languages and Easy Japanese

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** Yes

## Context

The site is for Japan, so Japanese comes first. Many of the people it is for read standard Japanese with difficulty: people who learned it as a further language, and people with intellectual or developmental disabilities. A simplified page that is added later is always behind and always incomplete. Visitors and reviewers from abroad need English.

## Decision

- The interface has **three languages of equal standing**: Japanese (`ja`), Easy Japanese (`ja-simple`) and English (`en`). Each has its own addresses, `/ja/…`, `/ja-simple/…`, `/en/…`, and `/` chooses by what the browser asks for.
- Messages are **Fluent** files, one per language. A test fails unless all three have the same messages with the same variables.
- **Easy Japanese** follows the public guideline: short sentences, common words, spaces between words, and a reading on every kanji. Readings are written in the catalog as `漢字《かんじ》` and rendered as `<ruby>`; where markup is impossible, the reading replaces the kanji. A test fails on a kanji without a reading.
- **Data is not translated.** A name from a dataset is shown as the source wrote it, marked as Japanese on an English page, with its reading on an Easy Japanese page when the source gives one.
- Only numbers are filled into messages. Text from data never passes through a message.
- An Easy Japanese page declares its language as `ja`, since assistive technology does not know the variant, and carries a class for its wider line spacing.

## Consequences

- Easy Japanese cannot fall behind: a message without it fails the build.
- Every message is written three times, and the Easy Japanese one takes the most care. That cost is intended.
- Addresses and names of areas have no readings in the data, so Easy Japanese pages show some kanji without furigana.
- How screen readers read furigana is not known to us. If they read both the base and the reading, Easy Japanese pages need a different form for listening.
- Further languages are a new file each. Which ones is a decision for a pilot area.

## Look again when

People for whom Easy Japanese is written have reviewed it, or a test with screen readers shows that furigana get in the way.
