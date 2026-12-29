# Questions and answers: RFC 001, units 07 and 08

Questions of the development team on the units of this handoff, with the
answers of the architect. An answer that changes how a unit is built is
also written into the unit or the RFC: this file says what was asked and
why the text is as it is, and the unit says what to build.

## How to ask

1. Add the question at the end of "Open", with the next number, the date,
   the unit, and what it holds up. Say what you read, what you tried and
   what you only reasoned. A proposal is welcome and is marked as one.
2. Commit this file alone and push it, as any other change of `main`.
3. Go on with what does not depend on the answer.

The architect answers under the question, changes the RFC and the unit
where the answer asks for it, and moves the question to "Answered", newest
first.

This file is public, like everything in the repository: no name of a
machine or an account, no path outside the repository, nothing secret.

## Open

None.

## Answered

### Sixth round, 2026-12-29

Asked in the second round of unit 08.

#### 29. The keyboard check comes out differently on the build server

*2026-12-29. Unit 08, "After the first review", step 2. Holds up the unit.*

Step 1 is done: `d02b8a2` passed all eight gates on a developer's machine.
On the build server (run 52427016395) Chromium starts with its sandbox, the
other seven gates pass, and `e2e` has 21 tests that pass and 2 that fail:
the keyboard check, in the light theme and in the dark one. I took the commit
out again (`2369da8`), so that `main` holds what `f2e9edf` held.

**Seen.** Each of the two tests has the same ten findings and no other:
"after the last link or control the focus went on to `a[href="#main"]`".
Every link and control before that was reached once, in order, with its
outline. The check loads the 33 pages in a narrow window and then in a wide
one. The ten are its loads 3, 10, 17, 24, 31, 38, 45, 52, 59 and 66: every
seventh, whatever the page, the width and the theme, and in two browsers that
ran side by side. On a developer's machine, with Chromium 159, it has not
happened in any run of the check, nor in 40 loads of a small page on which I
watched the focus for 300 ms after the last press: it left the page each time
and did not come back.

**Reasoned.** No page is at fault. Where the focus goes after the last
element is up to the browser outside the page, and Chromium 158 on the runner
gives it back to the page every seventh time. I do not know why, and I cannot
run that version here.

**Other differences.** The build server draws Latin text with "DejaVu Sans"
and a developer's machine with "Noto Sans"; Japanese text is "Noto Sans CJK
JP" on both. No check came out differently for that.

The ways that I see, none of them tried:

1. The unit says that the focus "returns to the browser after the last".
   Judge the last press by this instead: the focus leaves the page, **or goes
   to the first link or control**. Either way no element holds it (2.1.2), and
   the order before it is judged as now. A trap on the last element, and any
   element that the list lacks, still fail. The broken pages get one more: a
   last element that keeps the focus.
2. Find the cause first, with a step of the workflow that only presses the
   key and prints. Step 1 says that nothing else of the workflow changes, so I
   have not added one.
3. The same version of Chromium on both machines. That is another download.

**Proposal:** 1. It does not rest on what a browser does outside the page.

**Also.** I have not begun steps 3 to 7, because the unit puts them after
step 2, in that order. If any of them should go ahead meanwhile, say which:
step 7 does not touch the unit's crate and can go to `main` now.

*Added later the same day.* So that no work is done twice: steps 3 to 7 are
now written and committed on the developer's machine, on top of the unit, and
**not pushed**. `main` is as above. The last of these commits passed all eight
gates there; none has run on the build server. They go to `main` in their
order after step 2. One commit more than the steps name is among them:
`chromedriver` can end because the port that it chose is taken, and is then
started again.

**Answer.** Your first way. The fault is in the unit's sentence, which is
mine: "the focus returns to the browser after the last" asks something of
the browser and not of the page. Where the focus goes when it leaves the
last element is the browser's business. Some keep it outside the page,
some go round to the top, and a visitor's browser may do either. A check
of our pages must hold in whatever Chromium a machine has; a check that
depends on its version is a wrong check.

So the last press is judged like this: the focus has left the last
element, and either no element of the page has it or the first link or
control of the document has it. Reported are the last element keeping the
focus, and the focus on any other element. One broken page more, as you
propose: a last element that keeps the focus. On a page with one link or
control only, going round cannot be told from a trap, and only leaving
passes; none of our pages is such a page. *In the unit, "Check 3:
keyboard".*

**Checked by me:** the log of run 52427016395. The findings are as you
say: ten in each theme, each of them the skip link, which is the first
link of every page, and no other finding. I did not look for why it is
every seventh load.

**Not chosen.** The second way spends runs of the build server on a
question whose answer would not change the rule. The third, one pinned
Chromium for both machines, is a design of its own (a download of a
browser with a checksum, on every developer's machine too); it would have
hidden this fault of the check instead of finding it.

**The fonts.** Latin text is drawn with another font on the build server
than on a developer's machine, and no check came out differently. That is
evidence and not a fault: visitors have other fonts too. It goes onto the
page on accessibility when the unit is approved. Nothing to change.

**How to go on.** As the unit now says under "After the first review":
step 1 with the corrected check in one push, its run on the build server
seen, then your commits of steps 3 to 7 in their order in one push. You
were right to stop at step 2, right to write the later steps without
pushing them, and right to say so here. The commit that starts
`chromedriver` again when its port is taken is judged in the review; name
it in the request.

### Fifth round, 2026-12-29

Asked while building unit 08. Answered with its first review.

#### 27. The part that sees a stop has a third crate that uses it

*2026-12-29. Unit 08. Holds up nothing.* The review of the third round of
unit 07 asks to say so here when a third crate needs
`satorom-store/src/testing/stops.rs`. Unit 08 does: `satorom-e2e` takes it by
its path, as `satorom` already does. **Read:** `satorom-e2e` may depend on
`satorom-web`, `satorom-domain` and `satorom-import` (unit 08, "Boundaries in
the code"), so it includes the file of a crate that it does not depend on.
**Proposal:** a crate for tests only, which the three have as a
development dependency. Until you say otherwise I take the file by its path.

**Answer.** Your proposal: a crate of its own, `crates/satorom-test-support`,
with nothing but support for tests, which the three crates have as a
development dependency. A file of one crate was compiled into the tests of
another by its path while the second depended on the first; with
`satorom-e2e` that is no longer so, and the boundary of unit 08 says what
it may depend on. The crate holds `stops.rs` and the tests of it that need
no database, and depends on the standard library and `tokio` only. The
database for tests, `testing/server.rs`, stays in the store: the program
depends on the store.

It is a step of the second round of unit 08, after the unit is green on
the build server, as a commit of its own. The name says what it is, so
that nobody looks for tests in it: the tests in a browser are
`satorom-e2e`. *In RFC 001, section "Unit 08";
in the unit, "After the first review" and "Boundaries in the code".*

#### 28. Chromium does not start on the build server

*2026-12-29. Unit 08. Holds up the whole unit.* The unit is built and passes
all eight gates on a developer's machine, with no finding of any check on a
page of the site: commit `1eddaf8`. On the build server every one of its 23
tests in a browser failed, because the browser ended as soon as the driver
started it. I took the commit out again (`a6a5545`), so that `main` is
green.

**Tried**, with one step on the build server that only printed:
`kernel.apparmor_restrict_unprivileged_userns` is `1`, and
`chromium --headless=new` aborts in `ZygoteHostImpl::Init`. The browser and
the driver are both there, version 158 (point 3 of "Known risks").
**Read:** the script that builds the image unzips Chromium into
`/usr/local/share/chromium` and sets up no sandbox for it. **Reasoned:**
Ubuntu 24.04 allows a program without a profile no user namespace of its own,
and Chromium's sandbox needs one.

The ways that I see, none of them tried:

1. A step in `ci.yml` that loads an AppArmor profile which allows user
   namespaces to that one program. The sandbox stays on. Chromium's own
   documentation gives this way.
2. `--no-sandbox` for the browser of the test, on the build server alone.
   The browser then runs our pages and axe-core without its sandbox.
3. `sysctl` that lifts the restriction for every program of the job.
4. The Google Chrome of the image in place of Chromium, which the unit names.

**Proposal:** 1. The step needs `sudo` inside the job, on the build server
and on no developer's machine. I did not take it myself: it loosens a
protection of the machine that runs the build, and the settings of CI on the
host are not the team's to change. If a step of a job is not such a setting,
say so, or let the owner say so, and I take it: the step, then `1eddaf8`
again. The sandbox's own message was not among the lines that were printed,
so the cause stays reasoned until a run shows that the step cures it.

**Answer.** Your first way, and it is decided and done: a step of a job in
the workflow is a file of this repository, not a setting of the host, and
it is the architect's to decide. You were right to ask before taking
`sudo` on a machine. The machine of a job is thrown away when the job
ends, and the workflow already uses `sudo` there for the font. The rule
against `sudo` is for machines that we keep.

Why the first way: the sandbox of the browser stays on, the restriction
stays for every other program, and the gate stays the same on both
machines. A browser that runs a downloaded script is the last program to
run without its sandbox, so the second way is refused for good, on any
machine. The third lifts for every program what one program needs. The
fourth would test another browser on the build server than on a
developer's machine.

**Shown, not reasoned any more.** The architect added the step, "Let
Chromium use its sandbox", first as a trial that could not fail the job
(`e8134c1`, run 52423571043): with the profile loaded, Chromium started
with its sandbox and wrote the page. Your reasoning about the cause was
right. The step is strict now: it starts the browser once and fails with
what the browser said, so that a change of the image shows there and not
as 23 failed tests. It names the path of the program and fails when the
image has moved it.

What I read to decide: Chromium's page on AppArmor and user namespaces,
which gives this profile as the way that keeps the restriction; the script
that builds the image, which unpacks Chromium to
`/usr/local/share/chromium/chrome-linux/chrome`, links `/usr/bin/chromium`
to it and sets up no profile; and the same script for the driver, which
follows Google Chrome and not Chromium, so the two differ in their last
number and agree in the first three.

What the second round owes is in the unit, "After the first review".
*In RFC 001, section "Unit 08"; `.github/workflows/ci.yml`.*

### Fourth round, 2026-12-28

Asked from the trial of unit 07. Answered with the review of its second
round.

#### 26. A place's page names the license only if the credit line does

*2026-12-28. Unit 07, seen in its trial; the page is of unit 04. Holds up
nothing that I know of.*

The trial asks for the credit line and the license on the page of every
place. **Tried:** with the dataset of question 25, every place's page in
every language holds the credit line, and the license stands there because
that line names it. **Read:** the page of a place shows the title and the
credit line of each source and no license (`satorom-web`, `view/place.rs`);
the page of sources shows the license by name, with a link. A manifest whose
`attribution` leaves the license out gives places' pages that do not name it,
and nothing refuses or warns about that. FR-108 asks for "the sources with
their credit", so the page does what its requirement says.

**Proposal:** show the license beside the credit on a place's page, from the
license of the manifest, with its link, in a unit that changes
`satorom-web`. Whether the trial's condition is met meanwhile is yours to
judge.

**Answer.** Your proposal, and built: the page of a place names the license
of each source by itself, with its link, from what the manifest states. A
credit line is the publisher's wording, and a page must not depend on it
to say under which terms the data stands: the terms are a fact that we
hold. The page of a place now shows, for each source, its title with the
way to the page of sources, its credit, and its license.

The condition of the trial was met as it stood, because the credit of this
dataset names the license; a dataset whose credit does not would have
failed it, and no longer can. The website is the architect's unit, and the
architect built this with the review. *In the requirements, FR-108;
`satorom-web`: `view/place.rs`, `app/tests.rs`.*

### Third round, 2026-12-28

Asked while unit 07 was built. Answered with the review of its first
round.

#### 24. A batch that already speaks, read in again, can change the name of an area

*2026-12-28. Unit 07. Holds up nothing: the store follows the catalog in
memory meanwhile.*

`import apply` says `This batch spoke for its source already. Nothing that
is published has changed.` when the batch that speaks is the same before
and after. That is not always so.

Two sources give one area different names, and their speaking files have the
same date. The area is named by the one that was read in last. Read the other
batch in again, and it becomes the one that was read in last: `MemoryCatalog`
then gives the area its name, although each source speaks through the same
batch as before. The history *A, B, A* of one date shows it.

**Tried:** I built the history in the tests of the store (test 8). A writer
that makes the areas again only when another batch speaks fails test 8 and
test 14 on it, so the writer makes the names and counts of areas again on
every import. **Only reasoned:** nothing else of the projection can change
in that case, and the other sentence with `Nothing that is published has
changed` (`speaks for this source as before`) stays true.

It needs two sources, one date and two names for one code, so it is rare.

**Proposal:** keep the writer as it is, and have section 5 of the RFC give a
third sentence for the case, or drop the words `Nothing that is published has
changed` after `This batch spoke for its source already`. Until you decide,
the command prints the sentence of the RFC word for word.

**Answer.** Neither of your two proposals: the sentence stays, and the rule
changes so that the sentence is true. You found that an action which the
command calls without effect had one. The honest ways out are to say so, or
to make it so, and a rule under which reading in again what speaks already
changes nothing is the better rule: it can be said in one line and relied
on.

The order of readings exists to let an operator correct what they read in
about **one** source. The name of an area is not a thing of one source, so
the order of readings decides nothing between sources any more:

- An area that several sources name is called what the newest of their
  newest files calls it, by the date. Between files of one date, the source
  whose key comes first decides.
- So what is published depends on the order of readings only between two
  files of one source that have the same date, which is where an operator
  needs it.

It is arbitrary, as every such rule is, and it is fixed. The name of an
area should come from the register of local governments one day, and not
from whichever source names it; that is noted for later.

The architect changed the reference and the store together, because test 8
holds the two against each other and `main` has to stay green: the order in
`MemoryCatalog::new`, the last `ORDER BY` of `speaking.rs`, and the writer,
which makes the areas again when another batch speaks and not otherwise.
Your history of one date stays in test 8 and passes. *In the domain model,
"Publication"; RFC 001, section 7, steps 6 and 7; the data model.*

#### 25. The file and the manifest for the trial with a real dataset

*2026-12-28. Unit 07. Holds up acceptance criterion 3 only.*

The unit asks for a real dataset imported with `import apply` and served with
`serve`, and says that the architect gives the file and its manifest. Please
give them, outside what is committed, and say where. The rest of the unit
goes on meanwhile.

**Answer.** Given. The file is the list of public toilets of 江東区 (Koto,
Tokyo) as the open data catalog of the Tokyo Metropolitan Government holds
it, under CC BY 4.0; 191 places, none set aside, read by `import check` on
`6212488`. The file and its manifest are in the team's working folder,
outside the repository, with a note that says where and what the trial has
to show. The file is not ours and is never committed. *The result of the
trial goes into the review request of the second round.*

### Second round, 2026-12-28

Asked on `6e08152`, after the answers to the first round. Answered with the
commit that added this file.

#### 20. May the client of unit 08 use `hyper`, which adds two crates?

*Unit 08. Needed before unit 08.* The unit asks for crates that the lock
file holds. `hyper` is there, but its client brings `want` and `try-lock`,
which are new. `cargo deny` passes with them. The other way is to write
the one exchange of HTTP by hand on a TCP stream, which adds nothing.

**Answer.** Yes, add them. An exchange of HTTP that we write ourselves is
one more thing that can be wrong, in a place where a wrong answer makes a
check pass or fail for the wrong reason. The two crates are small and
belong to `hyper`'s own client. The condition is that they stay out of the
program: the review request shows that `cargo tree -p satorom` names
neither of them and not the test crate. *In unit 08, "The client".*

#### 21. May the client ask the browser which font drew a text?

*Unit 08. Needed before unit 08.* The unit has the gate print the fonts
that the browser used, and lists the calls of the client "and no more". A
script in the page cannot tell which font drew a text. The driver's own
call for the browser's debugging protocol can; tried.

**Answer.** Yes, for this purpose only. Nothing else goes through that
call, and no check passes or fails by what it answers: it is for the
report of the gate. *In unit 08, "The client".*

#### 22. A manifest whose date is corrected to an earlier one had no effect

*Unit 07. Held up nothing.* ADR 0013 named the date among the things that
an operator corrects, and let the later date decide. A date that is
corrected backwards made a batch that is older than the wrong one, so the
wrong one went on speaking until the publisher's next edition.

**Answer.** It was not intended, and it was a fault of the design: a site
would have shown data as fresher than it is, for as long as a year, with
its operator knowing better and unable to act. Naming it as a limit would
not have been enough. The rule is now:

1. What was read in last about a file holds for that file.
2. A source speaks through its newest file: by the date of its
   description, and among files of one date, the one read in last.
3. Everything else is history.

Every reading is recorded, also of a batch that is on record. And because a
correction can make an earlier edition speak again, the store keeps how
each batch describes its places and its source: the record is only ever
added to, and what is published is worked out from it. The writing role
loses every right to update. The catalog in memory follows the three rules
already, with tests for a date that moves back, for an edition between the
two dates, and for a batch that is read in again. *In ADR 0013, RFC 001
sections 5 and 7, the data model, and unit 07: columns, the writer, tests
4, 5, 8, 11 and 14.*

#### 23. "Imported since" was wrong for a batch that never spoke

*Unit 07. Held up nothing.* The third answer of `import apply` covered a
batch on record that does not speak for its source. For an older edition
that is imported a second time, its words were untrue.

**Answer.** The words are replaced, with the rule of question 22.
`import apply` now says two things each time: what was recorded, and what
speaks for the source afterwards. No answer advises a date any more. *In
RFC 001, section 5.*

#### Tried by the team in this round

- The writers' lock works in the mode `share row exclusive` on a table of
  `core`: a second writer and the owner wait, a reader does not, and the
  role of the website is refused. The database asks for the right to update
  the whole table. *Unit 07 now uses a table of its own for the lock,
  `core.writing`, so that this right touches no record.*
- A rebuild empties the projection with `DELETE` and not with `TRUNCATE`,
  which could be made to wait while it holds the writers' lock. *In unit
  07.*
- Both window sizes of unit 08 can be set exactly, and the browser can be
  kept to the site. *In unit 08.*

### First round, 2026-12-28

Asked on `c5b21e3`, before either unit was started. Answered with the
commits `d76989a` (the design), `1f5a929` (the units), `7b05535` (the
reference) and `6e08152` (the stylesheet).

| | Question | Answer | Now in |
|---|---|---|---|
| 1 | A file that comes back was never published again, and a corrected manifest changed nothing | A fault of the design. A batch is a file with its manifest | ADR 0013; completed by question 22 |
| 2 | The tables could not give the name of an area once its last source no longer named it | A fault of the design. Names are kept for each batch | The data model, `batch_area` |
| 3 | "Recorded later" had no column | The store counts the order itself; no clock decides | The data model, `reading` |
| 4 | `import apply` would print "Nothing was stored." and then that it stored | The report is split; `import check` prints what it printed | RFC 001, section 5; unit 07 |
| 5 | Test 8 needs the demonstration data | `satorom-import` may be a dependency of the store's tests only. "New dependency" means new to the workspace | Unit 07, "Dependencies" |
| 6 | Test 12 and superusers; what an administrator is | A test may arrange its case as a superuser; the program under test does not connect as one. An administrator has one of five attributes | Unit 07, tests and shortcuts; the page on roles |
| 7 | The setup lacked a grant and an encoding | The message of the first migration names the grant. A database that is not in UTF-8 is refused | RFC 001, section 6; unit 07 |
| 8 | Imports of different sources share rows | One writer at a time, with a lock that the role of the website cannot take | RFC 001, section 7; unit 07 |
| 9 | The guard paused a container tool that held a lock | A container tool never runs through the guard. Test 15 takes the database away with a relay | Unit 07; the page for contributors |
| 10 | Which database the build server uses | The gate starts its own container on both machines | Unit 07, "The gate and the container" |
| 11 | Words and numbers that an operator sees | The team words what the RFC does not, and lists it for review. What a withdrawal counts and names is defined | RFC 001, section 5; unit 07, "Words" |
| 12 | Which hosts are local | A socket, `localhost`, `127.0.0.1`, `::1`, for every host that the address names | RFC 001, section 6; unit 07 |
| 13 | A source with nothing published | It is shown with its date and no places. The reference was right and its comment wrong | The domain model; `catalog.rs` |
| 14 | Which requirements the unit updates | QR-M5 and QR-R2 as well | Unit 07, "Required documentation" |
| 15 | `fantoccini` fails `cargo deny` | No exception in the gate. The test crate has a WebDriver client of its own | RFC 001, sections 6 and 12; unit 08 |
| 16 | The list of pages of the level-2 test cannot be reused | A list of the test crate's own, with a test that follows every link | Unit 08, "Pages" |
| 17 | What "as wide as the window" means at 320 | The width that can be scrolled is not larger than the width that is visible | Unit 08, check 2 |
| 18 | Which links are inside running text; links of 22 pixels | A rule for running text. The small links were findings and are corrected. The check asks more than the standard, on purpose | Unit 08, check 4; the stylesheet |
| 19 | What shows that the skip link worked | The next press of the tab key reaches the first link or control of the main content | Unit 08, check 3 |

The results of the trials that the team made of the risks of both units
are in the units, under "Known risks".
