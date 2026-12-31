# Environments of use

With which devices, browsers and assistive technologies people use a site,
and what the project does to know that it works for each.

**State: Approved by the owner on 2026-12-31**, with RFC 002, the design
of milestone M2 *Experience*: the list and its three levels. Most of it is
not built yet, and each row says its state. What is checked today is on the
page [Accessibility](accessibility.md), under "Evidence" and "Not checked".

## Three levels

Every environment has one of three levels. The level says what the project
does, not how much the people matter.

| Level | Means | A fault found there |
|---|---|---|
| **1. Checked in the gates** | A machine checks every kind of page there, on every change | Cannot reach `main` |
| **2. Checked by hand at every release** | A person goes through a written list of steps there before each release, and the result is on record | Is fixed before the release, or the release says that it is there |
| **3. Expected to work** | The site is built to the standards that the environment follows. Nobody checks it regularly | Is a fault of the site, and is fixed when it is reported |

Nothing is "not supported". A site about access does not tell a person that
their device is the wrong one. What the project cannot check, it says.

## Why the site works in more places than are checked

A page is HTML from the server and one stylesheet. It needs no script, no
cookie, no font of its own, no image to be understood, and no map. So:

- a browser that knows no CSS shows all of the content and every function;
- a page is one response of less than 100 kB plus the stylesheet;
- text can be enlarged, recolored and respaced by the visitor;
- every page can be printed.

Level 1 checks that these stay true.

## Level 1: checked in the gates

| Environment | What is checked | State |
|---|---|---|
| Chromium, the engine of Chrome and Edge | Every kind of page, in the three languages, light and dark: no sideways scrolling at 320 pixels; the keyboard reaches everything in order; the focus is visible; targets are large enough; an independent set of rules (axe-core) | Built (M1) |
| Firefox | The same | Proposed |
| WebKit, the engine of Safari, as it is built for Linux | The same. It is not Safari: see level 2 | Proposed. Whether it can be driven on the build server is not tried |
| Forced colors, as the contrast themes of Windows set them | Nothing that carries meaning disappears: borders, the focus, the marks of a state | Proposed |
| Text at 200 % | Nothing is cut off or covered, and nothing scrolls sideways | Proposed |
| Wider spacing of text, set by the visitor | Nothing is cut off or covered (WCAG 1.4.12) | Proposed |
| No stylesheet at all | The order of the page makes sense, and every function is there | Proposed |
| Paper | A page of a place and a list print with their content, their source and their date, without the navigation | Proposed |
| A slow or metered connection | The size of a page and the number of requests stay within their bounds | Proposed (the bound is QR-R3) |

The gate records which version of each browser it used.

## Level 2: checked by hand at every release

Chosen by what people in Japan use, as far as that is known (the next
section).

| Environment | Why |
|---|---|
| Windows 11, NVDA, Chrome | NVDA is used by 58 % of the screen-reader users who answered the survey below, and is the main one of 25 %. It is free, so anybody can repeat the check |
| Windows 11, PC-Talker, NetReader Neo | PC-Talker is the main screen reader of 60 %, and its own browser is used by half |
| iPhone, VoiceOver, Safari | The main screen reader on a telephone of 82 %. Also the only check in Safari itself |
| Android, TalkBack, Chrome | The other telephone |
| Windows 11, a contrast theme, the magnifier, Edge | Low vision. The gates only imitate forced colors |
| An iPhone and an Android telephone with the largest text of the system | Enlarged text on a small screen |
| Easy Japanese, read by its readers | Whether it is easy is not something a machine can say |

For each there is a list of steps that follow the tasks of the site: find a
place, read what is known about it and how current that is, change the
language, find the source. The person writes down what happened at each
step. The lists are part of M2.

**Who checks is open.** These checks need a person at a device, with a
screen reader that the person knows well, and two of the environments need
a device or a license. Nobody does them today, so this level is a plan and
no check has been made. Who does them, and how that work is paid, is a
decision of the owner, with the co-design group.

## Level 3: expected to work

- Other browsers that are kept up to date: Samsung Internet, Safari on a
  Mac, and browsers built on the three engines.
- Other screen readers: JAWS, Narrator, VoiceOver on a Mac, ChromeVox.
- Voice control: Voice Access of Windows and of Android, Voice Control of
  iOS. Each takes Japanese since 2025 or earlier.
- Switch control, and a keyboard alone on any system.
- The reading mode of a browser, and reading aloud by the browser or the
  system.
- Telephones made for older people, such as らくらくスマートフォン.
- Older systems and browsers. The site uses no feature that it needs: an
  old browser shows the content and every function, perhaps plainly.
- Translation by a machine, of the Japanese pages. The pages of Easy
  Japanese carry readings above the kanji, which such a translation reads
  badly.

An environment moves up a level when people who use it take part, or when a
fault shows that expecting was not enough.

## What is known about use in Japan

Found by research on 2026-12-31. The numbers of the survey were read from
its page by two readers independently; the others were read once. All are
to confirm before they are relied on.

**Screen readers.** The fourth survey of the Japan Blind ICT Network
(JBICT), answers from June and July 2024, published 2025-03-09, 219 valid
answers. The survey says of itself that nobody was sampled: people answered
over the internet who had heard of it.
<https://jbict.net/survey/at-survey-04>

| On a computer (209 people) | Use | Mainly |
|---|---|---|
| PC-Talker | 74.64 % | 60.29 % |
| NVDA | 57.89 % | 25.36 % |
| Narrator | 49.76 % | 0.48 % |
| JAWS | 11.48 % | 6.22 % |
| VoiceOver on a Mac | 9.09 % | 1.91 % |

Browsers on a computer, more than one answer: Chrome 68.42 %, Edge
53.59 %, NetReader 49.28 %, Firefox 16.27 %, Safari on a Mac 9.09 %.

On a telephone (210 people): 94.76 % use iOS and 23.33 % Android. The main
screen reader is VoiceOver for 82.38 % and TalkBack for 4.29 %.

**Everybody.** StatCounter for Japan, November 2026: on telephones iOS
60 % and Android 40 %, Chrome 55 % and Safari 41 %; on computers Chrome
56 %, Edge 26 %, Safari 6 %, Firefox 5 %. <https://gs.statcounter.com/>

**What the public guidance names.** The guidebook of the Digital Agency
(edition of 2025-10-16) names PC-Talker and NVDA as the screen readers that
most people use, and VoiceOver and TalkBack on telephones. The Agency's own
test of its site used Windows 11 with Chrome and NVDA, and iOS with Safari
and VoiceOver.
<https://www.digital.go.jp/resources/introduction-to-web-accessibility-guidebook>

## What is not known

- **How each screen reader reads a reading above a kanji.** Older reports
  say that most read the word twice, once as kanji and once as its reading;
  one report says that VoiceOver with Chrome reads the kanji only. No dated
  test of today's versions was found. The site's Easy Japanese has a
  reading on every kanji, so this decides whether those pages can be
  listened to. It is the first thing that the checks of level 2 record.
- Which browsers people use with a screen reader on a telephone.
- How many people use a magnifier, forced colors, voice control or a
  switch.
- Whether readings help or disturb. A guideline for information for people
  with intellectual disabilities says that readings get in the way of some
  readers. The sessions with readers decide.
- Anything about people who do not answer surveys on the internet.
