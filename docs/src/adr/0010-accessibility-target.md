# ADR 0010: Accessibility target and evidence

**Status.** Accepted on 2026-12-27 by the architect, under the brief that started the project. The owner can reopen it.
**Built.** Yes, at the first two levels of evidence

## Context

The standard in force in Japan is JIS X 8341-3:2016, which is WCAG 2.0. WCAG 2.2 exists, and a revised JIS that follows it is expected but not published. Claims of conformance have defined words in Japan and need a defined test. Automatic tools find only a part of the problems; a claim that rests on them alone would be false.

## Decision

- The target is **JIS X 8341-3:2016 level AA** for every public page, and **the criteria that WCAG 2.2 adds at A and AA as further goals**, as the Web Accessibility Infrastructure Committee advises for this period.
- The project makes **no claim of conformance** until the pages have been tested by the method that the claim needs. The site's own accessibility page says what was tested and what was not.
- Evidence has **three levels**: rules in unit tests; pages without a browser, through an audit that runs in the gates over every page in every language; rendered pages and people. Every claim names its level.
- Each check of the audit has a test that proves that it finds a broken page.
- A page that fails the audit does not reach `main`. A check is not weakened to let a page pass.
- Review by people who use assistive technology is a condition of a public pilot.

## Consequences

- The gates catch regressions of structure, language, labels and contrast before review.
- The statement on the site stays modest for a long time. That is the honest position.
- The audit is code of our own to maintain. It is small because the pages are plain.
- When the JIS is revised, the further goals become the base, and criterion 4.1.1, which WCAG 2.2 dropped, stays as a rule of the project because clean HTML is what the audit relies on.

## Look again when

The revised JIS X 8341-3 is published, or an expert review finds a class of problem that neither level catches.
