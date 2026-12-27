# Unit 001/08 — Checks of rendered pages

**RFC.** [RFC 001](../../accepted/001-foundation.md), sections 6 and 11.
**Requirements.** QR-A3; adds evidence at level 3 for QR-A1 and QR-A5.
**Depends on.** Units 01 to 06. Not on unit 07.

## Purpose

When this unit is done, every change is checked in a real browser for what
the HTML alone cannot show: that a page reflows on a narrow screen, that the
keyboard reaches everything and the focus is visible, and that targets are
large enough. A second, independent set of rules looks at every page. The
project then has its first evidence at level 3, and says exactly how far it
goes.

It does not replace people. No check of this unit says that the site works
with a screen reader.

## Background

Read:

1. [Accessibility](../../../docs/src/design/accessibility.md), whole. Note
   the sections "Evidence" and "Not checked".
2. [Testing strategy](../../../docs/src/design/testing-strategy.md).
3. [ADR 0010](../../../docs/src/adr/0010-accessibility-target.md) and
   [ADR 0002](../../../docs/src/adr/0002-html-first-interface.md).
4. In the code: `satorom-web` `audit.rs` (the checks at level 2, which this
   unit complements and does not repeat), `app/tests.rs` (how a site of the
   demonstration is made in a test), `assets/site.css`.

## What changes

- A new crate `crates/satorom-e2e`, added to the workspace, with tests only.
- `tools/gate.py`: a gate `e2e`. `.github/workflows/ci.yml`: what that gate
  needs. These two files are yours **for this change only**.
- Documentation: see below.

## What does not change

- `satorom-web`, its pages and its stylesheet. **If a check of this unit
  fails on a page, that is a finding: report it to the architect. Do not
  change the page, and do not loosen the check.**
- The audit at level 2.
- The content security policy.

## Required implementation

**The site under test.** Each test starts the website of the demonstration
inside the test process, with a fixed date, on a free port of the machine
itself, and stops it at the end.

**The browser.** Chromium, headless, driven through `chromedriver` with the
crate `fantoccini`. The test starts `chromedriver` on a free port as a
child process and ends it afterwards, also when the test fails. Where
`chromedriver` or Chromium is missing, the gate fails with a message that
says what to install. It never passes without running.

**Pages.** Every route of the site in every language: the start, the list
(plain, narrowed to an area, with a filter, on its second page), a place of
each demonstration dataset, the sources, about, accessibility, and the page
for an address that does not exist. Reuse the list of the level-2 test where
you can, so that the two cannot drift apart.

**Themes.** Everything runs in the light theme, and again in the dark theme
with the browser started with `--force-dark-mode`.

**Check 1: a second opinion.** Run axe-core on each page, limited to the
rule tags `wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa` and `wcag22aa`. A
violation fails the test and is printed with its rule, its element and the
page. Results that axe-core calls incomplete are printed and do not fail.

axe-core is not committed. The gate downloads one named version from the
public package registry, checks its SHA-256 against the value in the gate,
and keeps it under `target/`. A file with another checksum is refused.

**Check 2: reflow.** At a window of 320 by 800 pixels, no page is wider than
the window: the width that can be scrolled equals the width of the window.

**Check 3: keyboard.** On each page, pressing the tab key from the top:

- the first element that takes the focus is the skip link, and using it
  brings the main content into view;
- then every link and control takes the focus exactly once, in the order of
  the document, and the focus returns to the browser after the last;
- each element that has the focus shows an outline at least 2 pixels wide
  in a colour other than its background, and lies inside the visible area.

**Check 4: targets.** Every link and control is at least 24 by 24 pixels,
except a link inside a sentence of running text.

## Required tests

Each check is a test for each theme, and its name is its sentence. Beside
them, **every check has a test that shows it failing**: a small page that
is broken in that one way, served from the test, on which the check must
report. A check that has never failed proves nothing.

The tests are marked `#[ignore = "needs a browser: run the gate e2e"]`, so
that the gate `test` reports them as ignored and never as passed.

## Required documentation

- [Development](../../../docs/src/guide/development.md): the gate `e2e` and
  what it needs on a machine.
- `CHANGELOG.md`.
- Tell the architect what the pages
  [Accessibility](../../../docs/src/design/accessibility.md) and
  [Testing strategy](../../../docs/src/design/testing-strategy.md) should
  now say under "Evidence" and "Not checked". You do not edit those pages.

## Acceptance criteria

1. The four checks run on every listed page, in both themes, in the gate
   `e2e`, on the developer's machine and on the build server.
2. Each check has its failing test.
3. The gates `fmt`, `clippy`, `test`, `deny`, `docs` and `rules` pass.
4. Every finding on a real page is listed in the review request, with the
   page, the element and the rule. A unit with findings can still be
   approved: the findings become work for the architect.

## Prohibited shortcuts

- Changing a page, the stylesheet or the policy to make a check pass.
- Excluding a page, an element or a rule of axe-core without the
  architect's written agreement, recorded beside the exclusion.
- Waiting with a fixed pause for a page to be ready. Wait for a condition.
- Running the same failing check again until it passes.
- Committing axe-core, or downloading it without checking the checksum.
- A gate that reports success when the browser was not there.

## Boundaries in the code

`satorom-e2e` depends on `satorom-web`, `satorom-domain` and
`satorom-import` as the level-2 tests do, and nothing depends on it. It is
not part of the program.

## Compatibility

None to keep.

## Security

The gate downloads a script and runs it in a browser that shows only pages
of the test. The checksum is the control: review it as you would a
dependency. The browser of the test has no access to anything but the site
under test; start it with a profile directory of its own under `target/`.

## Known risks, and what was not tried

The architect designed this unit without building it. **Try these first,
and report before you build on them:**

1. That a script injected through WebDriver runs on a page whose policy
   allows no script. It is expected to, because the driver does not load it
   as the page would. If it does not, stop and ask: the policy is not
   loosened for a test.
2. That `--force-dark-mode` makes the page use its dark theme in the
   headless browser. The architect saw it do so once, in a screenshot.
3. That Chromium and a matching `chromedriver` are present on the build
   server.
4. That the crate `fantoccini` and what it brings pass `cargo deny` with
   the list of licences as it stands.
5. That the outline of the focus can be read from the computed style as
   check 3 needs it.

## Evidence that the review request owes

- The last line of every gate, with the commit.
- The version and the checksum of axe-core; the versions of Chromium and
  `chromedriver` on both machines.
- The results of the five trials above.
- Every finding and every incomplete result.

## When to stop and ask

The cases of the handoff's README, and in particular: if a check cannot be
made dependable without a fixed pause; if axe-core reports a violation that
you believe to be wrong; if a page fails a check.
