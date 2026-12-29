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

**The browser.** Chromium, headless, driven through `chromedriver`. The
test starts `chromedriver` on a free port as a child process and ends it
afterwards, also when the test fails. Where `chromedriver` or Chromium is
missing, the gate fails with a message that says what to install. It never
passes without running.

**The client.** The test crate speaks the WebDriver protocol itself, with a
small client of its own: the few calls that the checks need (a session and
its end, the size of the window, going to an address, running a script,
pressing a key) and no more. It talks to `chromedriver` on the machine
itself only. Build it on crates that the lock file holds already, an HTTP
client and JSON; name in your review request each crate that the test
crate depends on, and ask before one that is new to the lock file. A
ready-made client is not used: see the alternatives in the RFC. A call of
the driver that fails fails the test with what the driver answered.

Asked and allowed on 2026-12-28: `hyper` as the HTTP client, with the two
crates that its client brings into the lock file, `want` and `try-lock`.
An exchange of HTTP that we write ourselves would be one more thing that
can be wrong. The condition: they stay out of the program. Show in the
review request that `cargo tree -p satorom` names neither of them and not
the test crate.

Also allowed, for one purpose: the driver's own call for the browser's
debugging protocol (`goog/cdp/execute`), to ask which font drew a text, for
the report of the gate. Nothing else goes through that call, and no check
passes or fails by what it answers.

The browser is kept to the site: started so that it resolves no name but
the machine itself (the team's finding:
`--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1`).

**Fonts.** The site names no font of its own, so sizes follow the fonts of
the machine. The gate prints which font the browser used for Japanese and
for Latin text. On the build server the job installs one named package of
Japanese fonts from the server's own package archive, so that Japanese
pages are not measured in a font that lacks their characters.

**Pages.** Every kind of page of the site in every language: the start, the
list (plain, narrowed to an area, with a filter, on its second page), a
place of each demonstration dataset, the sources, about, accessibility, and
the page for an address that does not exist. The list of pages is the test
crate's own. So that it cannot fall behind the site, a test follows every
link of every page that is checked: a link that stays on the site and
leads to a kind of page that the list does not hold fails the test. The
kind of a page is its path with the language and an identifier taken out,
without its query.

**Themes and windows.** Everything runs in the light theme, and again in
the dark theme with the browser started with `--force-dark-mode`. Each
check runs in a window whose inner size is 320 by 800 pixels and in one of
1280 by 800, except check 2, which is about the narrow one. A check first
makes sure that the window has the size it believes: started with a size
of 320 on its command line, the headless browser gave the architect a
window 485 pixels wide. The development team reaches both inner sizes
exactly with the standard calls: set the window, measure, correct.

**Check 1: a second opinion.** Run axe-core on each page, limited to the
rule tags `wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa` and `wcag22aa`. A
violation fails the test and is printed with its rule, its element and the
page. Results that axe-core calls incomplete are printed and do not fail.

axe-core is not committed. The gate downloads one named version from the
public package registry, checks its SHA-256 against the value in the gate,
and keeps it under `target/`. A file with another checksum is refused.

**Check 2: reflow.** In the narrow window no page scrolls sideways: the
width of the document that can be scrolled (`scrollWidth`) is not larger
than the width that is visible (`clientWidth`). Where the browser draws a
scrollbar, the visible width is less than 320, and the check is then a
little stricter than the standard asks. That is intended.

**Check 3: keyboard.** On each page, pressing the tab key from the top:

- the first element that takes the focus is the skip link. After it is
  used, the next press of the tab key reaches the first link or control
  that lies in the main content or after it, and none before it;
- then every link and control takes the focus exactly once, in the order of
  the document;
- one press more, after the last of them, takes the focus away from it:
  then no element of the page has the focus, or the first link or control
  of the document has it. Both are right. Where the focus goes when it
  leaves the last element is the browser's business, and browsers differ:
  some keep it outside the page, some go round to the top (question 29).
  Reported are the two things that a page can do wrong here: the last
  element still has the focus, which is a trap, or an element has it that
  is neither none nor the first. On a page with one link or control only,
  going round cannot be told from a trap, and only leaving passes;
- each element that has the focus shows an outline at least 2 pixels wide,
  and lies inside the visible area. The color of the outline has a contrast
  of 3 to 1 or more against the background on which it is drawn: that of
  the nearest element around it that has a background.

**Check 4: targets.** Every link and control is at least 24 by 24 pixels,
except a link inside running text. A link is inside running text when the
block that holds it also holds text that belongs to no link and no control,
white space not counted. A link that stands alone in its block is a target
of its own and has to have the size. The exception that WCAG 2.2 makes for
a small target with space around it is left out on purpose: the check asks
more than the standard.

The development team measured links of 22 pixels in height that stand alone
in a block on the English pages (2026-12-28). They were findings of this
check. The architect corrected the stylesheet on the same day, and measured
28 pixels or more on thirteen pages in both windows afterwards, by hand and
in one theme. The check is what proves it from now on: do not loosen it
for a finding.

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
- Tell the architect which checks came out differently on the two
  machines, with the fonts that each used.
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
- Running the same failing check again until it passes. One exception,
  which the gate counts and names: a test that failed while the guard had
  stopped the run starts again, through `again_if_stopped`.
- Committing axe-core, or downloading it without checking the checksum.
- An exception in `deny.toml`, for a client or for anything else.
- A gate that reports success when the browser was not there.

## Boundaries in the code

`satorom-e2e` depends on `satorom-web`, `satorom-domain` and
`satorom-import` as the level-2 tests do, and nothing depends on it. It is
not part of the program. It also depends on `satorom-test-support`, the crate
of what tests share (question 27; see "After the first review").

## Compatibility

None to keep.

## Security

The gate downloads a script and runs it in a browser that shows only pages
of the test. The checksum is the control: review it as you would a
dependency. The browser of the test has no access to anything but the site
under test; start it with a profile directory of its own under `target/`.

## After the third review (2026-12-29)

**The unit is complete.** The third round was approved on `8f2754f`:
nothing is asked. The sections below stay as the record of how it got
there.

Two limits are accepted and recorded here, so that whoever meets them
knows that they are known:

- A look at the processes is not one moment: it reads one after another.
  A process that the last look missed, and that writes after the folder
  was seen to be gone, would go unnoticed.
- When a browser cannot start and then cannot be ended either, the test
  shows the words of the end and not the error of the start. Running it
  again shows the first. If it is ever seen, the correction is to say the
  error of the start before the end is tried.

## After the second review (2026-12-29)

The second round was conditionally approved on `3bed063`. The unit is on
`main`, its gate passes on the build server, and the seven steps of the
section below are done; that section stays as the record. Nothing of the
checks is asked to change.

**One condition is left**, and it is the correction that the team itself
proposed. A third review request, round 3, owes:

1. **The end of a browser looks again until nothing is left.** Today the
   processes are read once and ended once. A process that the browser
   starts in between is on no list; it lives on for a moment outside the
   family and writes into the browser's folder after the folder was
   removed, so that a folder `target/tmp/browser-*` stays behind after a
   long stop. After the kill, read `/proc` again and end what the same
   rule chooses, and so on until a look finds nothing; only then remove
   the folder. The rule of what may be ended does not change.
   - The looking has a limit: of looks or of time, yours to choose and to
     state. A browser that cannot be ended within it is said so in the
     words of a failure, and fails its test when the test is not failing
     already, as a change of the server that cannot be taken back does.
   - The same holds for a folder that is still there at the end.
2. **A driver that is started again says so**, on the standard error
   stream, with the reason, as a test that is run again does. The commit
   that starts it again when its port was taken (`406c397`) is accepted:
   it is the start of a tool, not a check, it happens for those words
   only, and it has a limit.
3. **Evidence**: your reproduction of the left folders, three stops of 130
   seconds or more, on the new commit: no folder and no process is left.
   And the gates.

Not asked: the cache of the build server does not hold axe-core, so each
run there downloads it. It is checked by its checksum each time, and a run
already depends on other registries being there. It is recorded as a
limit.

## After the first review (2026-12-29)

The unit was built in `1eddaf8` and taken out again in `a6a5545`, because
Chromium did not start on the build server. The code was reviewed as it
is in `1eddaf8`: one small correction is asked, step 3. A second review
request, round 2, owes the following, in this order, each as a commit of
its own.

*This section was changed once, on 2026-12-29, after the architect checked
it again: the order (what makes a test safer comes before what makes the
code tidier), steps 4 and 5 (new), the wording of step 3, and the name of
the crate in step 6. If you began from the earlier text, read it again.*

1. **Bring the unit back.** The workflow now has a step, "Let Chromium use
   its sandbox", which the architect added and tried: with it Chromium
   starts on the build server. Bring `1eddaf8` back on top of it. In
   `.github/workflows/ci.yml` both steps stay, the font first, the sandbox
   second, the gates last. Nothing else of the workflow changes. The
   browser gets no switch that takes its sandbox away or weakens it, on
   any machine; the gate `rules` now refuses such a switch in code.
   *After question 29:* the keyboard check judges the last press as
   "Check 3" now says, and has one broken page more, a last element that
   keeps the focus. That change and the unit come to `main` in one push,
   so that no commit of `main` is one that the build server fails.
2. **See the gate `e2e` pass on the build server**, and report what
   acceptance criterion 1 and the evidence ask: the last line of every
   gate, and the fonts that the browser drew with there. If a check comes
   out differently on the two machines, stop and ask: do not change a page,
   the stylesheet or a check to make them agree.
3. **Narrow what the end of a browser may kill** (finding F1 of the first
   review). Today a process is killed when its command line names the
   folder of this browser, whatever program it is. A process that is not a
   descendant of the driver is to be killed only when it names that folder
   *and* runs a program file from the folder of the browser's own program.
   Note that folder while the browser runs, when the session has started:
   at the end the browser may be gone, and only what left its family is
   still there. A process that merely names the folder is left alone.
4. **The gate `e2e` says in plain words when the browser cannot start.**
   Before any test, on every machine, the gate starts the browser once
   without the driver (`--headless=new --dump-dom about:blank`, with a
   folder of its own under `target/` as its home and profile, a limit of
   60 seconds, not through the guard). When the browser does not start or
   writes no page, the gate fails, shows the last lines of what the
   browser said, and says what the usual cause is and where to read: the
   sandbox, and the page for contributors. That page gets a short section:
   on Ubuntu 23.10 and later a Chromium that does not come from a package
   needs an AppArmor profile, which is the one of the workflow; and a
   switch that takes the sandbox away is never the answer. Without this,
   the same cause shows as 23 failed tests that each say "session not
   created".
5. **One test more: the browser of the tests is sandboxed, seen and not
   believed.** While a session is open, every process of this browser of
   the type `renderer` (its command line says `--type=renderer`; find them
   among the descendants of the driver) runs under a filter of system
   calls, which `/proc/<id>/status` shows as `Seccomp:` with the value 2,
   and in a namespace of its own: its `/proc/<id>/ns/user` or its
   `/proc/<id>/ns/pid` is not that of the test process. At least one such
   process exists. The architect saw both on a developer's machine with
   Chromium 159, from outside the browser; whether the build server shows
   the same is for this step to find out. If it does not, stop and ask.
6. **Move the part that sees a stop into a crate of its own**
   (question 27): `crates/satorom-test-support`, with `publish` as the
   workspace has it and support for tests as its only purpose. It holds
   `stops.rs` and the tests of it that need no database. `satorom-store`,
   `satorom` and `satorom-e2e` have it as a development dependency and no
   longer take the file by its path. It depends on the standard library
   and `tokio` only. `cargo tree -p satorom --edges normal` does not name
   it. The database for tests, `testing/server.rs`, stays in the store:
   the program depends on the store, so nothing is crossed there.
7. **The recommendation of unit 07's third review** (finding F6): a change
   of the server that cannot be taken back fails the test that made it,
   when that test is not failing already. It is one condition in
   `Changed::drop`.

The two sentences in `README.md` and `CONTRIBUTING.md` were right to
change and come back with the unit.

Not part of the round, and the architect's: the pages on accessibility and
on the testing strategy, which the request drafted well, and the numbers.
They are changed when the unit passes on the build server.

*After question 29:* steps 3 to 7 are written already and wait. Push step
1 with the corrected check alone, and see its run on the build server.
When it is green, the commits of steps 3 to 7 follow in their order in one
push, and the request reports both runs. If the first run is not green,
stop and ask, as before.

## Known risks, and what was not tried

The architect designed this unit without building it. The development team
tried the five points on 2026-12-28, with Chromium 159 and its
`chromedriver`, speaking the protocol directly:

| Point | Result |
|---|---|
| 1. A script injected through WebDriver runs on a page whose policy allows no script | It runs, and axe-core with it, in both themes. The inline script of a page stays refused. The policy is not loosened for a test |
| 2. `--force-dark-mode` makes the page use its dark theme | It does |
| 3. Chromium and a matching `chromedriver` are present on the build server | Both are there, of one major version: Chromium 158.0.8127.0 and the ChromeDriver of Google Chrome 158.0.8127.88. Chromium did not start: it has no AppArmor profile on that image. With the profile that the workflow now loads, it starts (shown on 2026-12-29) |
| 4. A ready-made client passes `cargo deny` | `fantoccini` does not: it cannot be had without a dependency under a security advisory. Hence the client of the test crate's own |
| 5. The outline of the focus can be read from the computed style | It can |

axe-core for the gate: version 4.14.1, under MPL-2.0, taken from the public
package registry and never committed or passed on. The gate pins the
SHA-256 of the archive
(`e6b0ce02b84d892e2e33e403485e7f3d6c29e2be6df65daf44d89ba564139745`) and of
the script inside it
(`29348999450cdf2849a8e70b7912fc2da85a849da39c0d0d5394f51d4a9ed95c`), as the
development team found them. A change of the pin is a change for review.

## Evidence that the review request owes

- The last line of every gate, with the commit.
- The version and the checksum of axe-core; the versions of Chromium and
  `chromedriver` on both machines.
- What the first run on the build server showed for point 3.
- The crates that the test crate depends on.
- Every finding and every incomplete result.

## When to stop and ask

The cases of the handoff's README, and in particular: if a check cannot be
made dependable without a fixed pause; if axe-core reports a violation that
you believe to be wrong; if a page fails a check.
