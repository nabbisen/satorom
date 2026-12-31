# Accessibility

A platform about accessibility that people cannot use would be worse than
none. This page says what the site aims at, how it is built to get there,
what has been checked, and what has not.

## Target

- **JIS X 8341-3:2016, level AA**, for every public page. It is the standard
  in force in Japan, and it is identical to WCAG 2.0.
- **The success criteria that WCAG 2.2 adds at levels A and AA**, as further
  goals, following the advice of the Web Accessibility Infrastructure
  Committee (WAIC) for the time until the standard is revised.
- **Beyond the criteria**: Easy Japanese as a language of the site, text
  that does not depend on a map, and pages that work on old and small
  devices.

**No conformance is claimed.** The Japanese terms 準拠, 一部準拠 and 配慮
have defined meanings that need a test of a defined set of pages. That test
has not been done, and the site says so on its own accessibility page.

## How the site is built

| Decision | Because |
|---|---|
| Plain HTML from the server, no script | Works with any browser and any assistive technology, on slow connections and old devices |
| A list first, a map never required | A map cannot be read by a screen reader; a position is given as text and as a link to GSI Maps |
| One `h1`, headings in order, landmarks with names, a skip link | People who navigate by structure find their way |
| Names and values as description lists | "Wheelchair toilet: yes" is read as a pair |
| State in words, not in color | "May be out of date" and "Reports differ" are text; the border style differs as well |
| A focus ring of two colors; the links of the navigation, the buttons, the fields of the filter and the links between the pages of the list are at least 44 pixels high at the default text size | Visible on any background; usable with limited dexterity. A link inside a sentence has the height of its line. The size of every target is measured in a browser by the gate `e2e` |
| Light and dark colors from tested tokens | Contrast is checked in the gates for both |
| No animation, no time limit, nothing that moves | Nothing to stop or to wait for |
| Sizes in `rem`, one column on narrow screens | So that text can be enlarged and the page reflows on a narrow screen |
| Every part in another language is marked | A screen reader switches voice; Japanese names on English pages carry `lang="ja"` |

## Easy Japanese

Easy Japanese (やさしい日本語) is for people who read Japanese with
difficulty: people who learned it as a further language, people with
intellectual or developmental disabilities, and others. It is a language of
the site with its own address (`/ja-simple/`), and every message exists in
it. The rules, which tests enforce where they can:

- Short sentences, common words, one statement per sentence.
- Words are separated by spaces (分かち書き).
- Every kanji has its reading above it (furigana), written in the catalog as
  `場所《ばしょ》` and rendered as `<ruby>`.
- Where a reading cannot be shown above the text, as in the title of a page
  or in an option of a list, the reading replaces the kanji.
- Names of places get their reading from the dataset, when it gives one.

## Evidence

The project distinguishes three levels of test, and says for each claim
which level supports it.

**Level 1: logic.** Unit tests of the rules: which condition leads, when it
is stale, which language is chosen, how a reading is rendered.

**Level 2: pages without a browser.** Every page of the demonstration, in
every language, is rendered in the tests and read by an audit of 22
checks: the twenty of the table below, and two of other rules of the
site, that a page loads nothing from another host and that it links to
the sources. Each check has a test that proves that it finds a broken
page.

| Checked | Criterion |
|---|---|
| The parser had nothing to repair; no identifier is given twice | 4.1.1 (WCAG 2.0) |
| The page says in which language it is written; text in another language is marked | 3.1.1, 3.1.2 |
| The page has one title that says something | 2.4.2 |
| The page tells the browser to use the width of the screen and does not stop a visitor from enlarging it. Whether it then fits a narrow screen is seen in a browser, by the gate `e2e` | a precondition of 1.4.4 and 1.4.10 |
| One first-level heading, at the start; no level is skipped | 1.3.1, 2.4.6 |
| One header, one main content, one footer; every navigation has a name of its own | 1.3.1, 2.4.1 |
| The first link leads past the header to the main content | 2.4.1 |
| Whatever refers to an identifier finds it | 1.3.1 |
| Every control has a visible label tied to it, every group a legend, every button a name | 1.3.1, 3.3.2, 4.1.2 |
| Every link leads somewhere and says where | 2.4.4, 4.1.2 |
| Every image says in words what it shows | 1.1.1 |
| Items lie in lists, and names and values in pairs | 1.3.1 |
| Only the ARIA that the project has thought about, on elements that may carry it | 4.1.2 |
| A date is written for machines as well as for people | 1.3.1 |
| The page does not move the focus, start anything or reload | 2.2.1, 3.2.1, 3.2.5 |
| No script and no style inside the page; nothing that should speak is empty; no message is missing; a reading has one base, one reading and brackets for browsers without `ruby` | project rules |

The stylesheet has its own tests: 18 pairs of colors meet their contrast
ratios in the light and the dark theme, the focus ring has at least 3:1
against each of the three backgrounds, colors appear only as tokens, and
there is no animation, no `outline: none` and no size in pixels outside
borders.

Further tests read the catalogs of messages: all three languages have the
same messages with the same variables, every kanji of the Easy Japanese
messages has a reading, and English text contains no Japanese script. Text
from a dataset, such as a name or an address, has no reading: it is shown
as its source wrote it.

**Level 3: rendered pages and people.** The rendered pages are tested; no
person is part of it yet.

The gate `e2e` shows every kind of page of the demonstration, in every
language, in the light and the dark theme, to one browser, Chromium. It
checks:

- that a window 320 pixels wide does not scroll sideways (1.4.10);
- that the skip link comes first and leads past the header, and that the
  Tab key then reaches every link and control once, in the order of the
  document (2.1.1, 2.4.1, 2.4.3), and that the last of them does not keep
  the focus (2.1.2);
- that each of them shows an outline at least 2 pixels wide, with a
  contrast of 3 to 1 against its background, and lies inside the window
  (2.4.7, 1.4.11);
- that targets are at least 24 by 24 pixels, but for links in running
  text (2.5.8). This is stricter than the criterion on purpose: a small
  target is not excused for the space around it;
- and it asks axe-core, an independent set of rules, limited to its rules
  for WCAG 2.0, 2.1 and 2.2 at levels A and AA.

Every check has a page that is broken in one way and that it has to
report. As of 2026-12-29 no check finds anything on any page, and axe-core
leaves nothing undecided. The checks come out the same on a developer's
machine (Chromium 159, Latin text in Noto Sans) and on the build server
(Chromium 158, Latin text in DejaVu Sans); Japanese text is drawn with
Noto Sans CJK JP on both.

What this is not: a test with a screen reader, or by a person. A page can
pass every one of these checks and still be hard to use.

## Not checked

- Any screen reader, any voice control, any switch device.
- Using a control with the keyboard beyond the skip link, and whether
  something covers the element that has the focus.
- Any browser but Chromium, and any telephone.
- Forced colors (the high-contrast mode of Windows), text enlarged to
  200 %, and wider spacing of text (1.4.12), in a real browser.
- Whether Easy Japanese is easy for the people it is for.
- How screen readers read furigana.

Which devices,
browsers and assistive technologies the platform supports is proposed on
the page [Environments of use](environments.md). That list, how the
interface is built from patterns, and how accessibility is tested and by
whom, is the work of milestone M2 *Experience*, which also brings users of
assistive technology and readers of Easy Japanese to the pages. That needs
partners: it is a
[decision waiting for the owner](../project/open-questions.md). A test by
the method of the standard follows before a public pilot, in M7.

## Rules for contributors

- A page that fails the audit does not reach `main`. Do not weaken a check to
  let a page pass: change the page, or ask.
- A new message is written in all three languages in the same change.
- A new component comes with its states in words and with a test that a page
  using it passes the audit.
- Anything that needs a script must work without it first.
