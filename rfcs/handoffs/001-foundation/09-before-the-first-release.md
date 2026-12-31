# Unit 001/09 — Before the first release

**RFC.** [RFC 001](../../accepted/001-foundation.md), section 6 "Unit 09",
and sections 8, 14 and 15.
**Requirements.** None new. Part 1 is the review that the
[quality plan](../../../docs/src/project/quality-plan.md) asks of every
unit, for the six that never had one. Part 3 prepares FR-705.
**Depends on.** Units 01 to 08, which are on `main`.

## After the seventh review (2026-12-31)

**The unit is complete.** The three steps of the seventh round are
approved, on `main` at `5238f48`. Nothing is left to do in this unit.

The architect ran the cases again against that program. With nobody
reading the log, 3000 of 3000 requests are answered; read on, the log
holds one notice, `satorom: 1384 lines of the log are missing here`,
after the 1616 lines that are older than the loss and before the lines
of the five requests that came later. Where no line follows, the notice
is the last line. A reading, an English name and an address that are
refused are reported under their own columns. The three published lists
are read as before.

**What the unit did**, in seven rounds from 2026-12-30 to 2026-12-31:

| | |
|---|---|
| Part 1, the second reading of units 01 to 06 | 92 rules broken on purpose, of which 10 failed no test; the guide followed, and used wrongly; every gate broken; the code read. 33 findings, F1 to F33: all accepted, all corrected, each with a test that fails without the correction |
| Brought to light by the corrections | The site stopped with its log (found by the team in round 5); the notice of missing lines stood in the wrong place (a fault of the architect's design of round 5, found in round 6); a reason named the wrong column (found by the team in round 6). All corrected |
| Part 2 | The program warns at start when other machines can reach its address |
| Part 3 | A migration that was released stays as it was released: the list is in place, and empty until the commit of the first release enters `0001` |
| Also | The program is built without what it does not use: three packages left the lock file |

**Limits that were accepted, and where they are recorded.** On the page
of open questions, under the known limits: a wrong setting is reported
by the name of its argument also when it came from the environment;
where the program may open fewer files than it holds connections, its
bound on connections does not protect it; a change of how a file is
read does not reach a batch that is on record; a dash where an answer,
a number, a code or a position is expected sets the record aside. In
the reviews: a part of a line that a failing stream took stays in the
log; lines that are missing at the very end of the program are lost
with it where the stream does not take their notice in time; a
quotation mark inside a quoted cell that is not doubled is read as the
library reads it.

**Not tried by anybody:** the program behind a proxy; a disk that is
really full; a screen reader; the Japanese of the messages read by a
native reader.

**What follows** is not work of this unit: the release 0.1.0 is the
owner's to approve, and the architect's to make (the quality plan, "How
a release is made").

## After the sixth review (2026-12-31)

**The three steps of the sixth round are approved**, on `main` at
`b4b3404`, and so is the correction of the test that failed on the
build server.

**What the fault of the fifth request was**, now that it is corrected:
the program wrote each line of its log inside the request, with a write
that waits. When the log could no longer be written, every request was
closed without an answer. When nobody read the log any more, the program
answered some hundred requests, then none, and could not be told to
stop. The architect ran both cases against the program of `b4b3404`: it
answers 3000 of 3000 requests with nobody reading its log, and ends with
success.

**The unit is not complete.** The review found one thing in the
architect's own design of the sixth round, and took one of yours. Both
are small, and they are the seventh round. The design changed first: RFC
001, section 6, "What the fifth round changed in the design" (the place
of the notice) and "What the sixth round changed in the design".

### The seventh round

**Step 1. The notice stands where the lines are missing**
(`satorom`, `log_writer.rs`). You built what the unit said, and said in
your request where the notice then stands. The unit was wrong. In the
architect's run the notice stood before 1023 lines that were older than
the loss: it marked a gap where there was none, and the gap itself was
not marked.

- Lines that the stream did not take: the notice stands before the next
  line that the stream takes. As now.
- Lines that found the writer full: the notice stands before the first
  line that was handed over after them. Where no line follows, it is
  written after the last line that the writer held, by itself.
- Where both kinds are missing at one place, one notice gives their sum.
- The end of the program waits for a notice that is still to be written,
  within its 2 seconds.
- The words: `satorom: 386 lines of the log are missing here`, and
  `satorom: 1 line of the log is missing here`.

Tests, each failing without the change. The stream of the tests lets one
line through at a time, so that nothing depends on time:

- the writer is full and lines are lost; the stream goes on; a line is
  handed over after the held ones are written: the stream holds the held
  lines, then the notice with the number lost, then the new line;
- the same, and the new line is handed over while held lines are still
  to be written: it is written after them, and the notice directly
  before it;
- the same, and no line follows: the notice is the last line, and the
  end has waited for it;
- your test of a stream that does not take a line stays, with the new
  words;
- `a_server_whose_log_nobody_reads_goes_on_and_ends_with_success`, or a
  test beside it: after the requests the log is read on, and five more
  requests are made. After the notice stand the lines of those five and
  no line of an earlier request. The lines of requests that were read
  and the number in the notice are together the number of requests.

**Step 2. A reason names the column that holds what it refuses**
(`satorom-import`). Your point 8, taken, and one more of the same kind
that the architect ran: an address of 400 letters with a building was
refused as `所在地_連結表記` with "404 characters", in a file that may
not have that column.

- A reading that is refused is reported under `名称_カナ`, an English
  name under `名称_英語`.
- An address that is refused is reported under the column of the file
  from which it was read; where it was put together, with a building or
  from its parts, under every column from which it was, joined by
  ` + `.
- Tests: one for each of the three, failing before the change.

**Step 3. The book and the change log.** `running.md`: where the notice
stands, and its words. `CHANGELOG.md`.

**Evidence that the seventh request owes:** `stalled.py` run again,
before and after, with the place of the notice counted; every gate; the
run of the build server.

**Answered, of what you asked in the sixth request:**

1. The message of a panic through the writer: right, and the RFC says
   so now.
2. The words of the notice: changed, above, since the notice now stands
   at the place. Without time and level, at every level: as you chose.
3. Where the notice stands: step 1.
4. A part of a line that a failing stream took stays, and a notice can
   follow on that line: accepted. Lines that are missing at the very
   end are told where the stream takes the notice within the 2 seconds,
   by step 1; otherwise they are lost with the program.
5. A thread that cannot be started ends the program: right. A program
   that cannot start a thread cannot start what serves either.
6. The 22 seconds: the architect's pages say so now.
7. A sign in a column of codes, of degrees or of answers sets the record
   aside: it stays so. A dash there can mean "none" or "not known", and
   the program does not choose. Recorded as a known limit.
8. Step 2.

## After the fifth review (2026-12-30)

**The seven steps of the fifth round are approved**, on `main` at
`fa33ccb`. The architect ran the cases of the fourth review again
against that program: each fault is gone. The three published lists are
read as before, 82, 35 and 191 places, none set aside.

**The unit is not complete.** Two things are left, and they are the
sixth round. The design changed first for both: RFC 001, section 6,
"What the fifth round changed in the design", and the paragraph on text
above it.

### The sixth round

**Step 1. The program does not wait for its log, and does not fail with
it** (`satorom`). This answers what stands at the top of your fifth
request. It stays named there and in the review only, until this step is
on `main` and approved: the commit says what the program does now, as
the RFC does, and not what it did.

- A writer of the program's own takes every line that goes to the
  standard error stream after the arguments are read: the lines of the
  log, and the last message of a failure in `main`. It holds at most
  1024 lines. A thread of its own writes them. A module of its own,
  with its tests beside it.
- Handing a line over never waits. A line that finds the writer full, or
  that the stream does not take, is lost and counted. Nothing panics and
  nothing fails for it.
- When the stream takes a line again, the writer first writes one line
  that says how many lines were lost. If that line is not taken either,
  the count stays.
- One line of the log is handed over whole, however the logging library
  writes it.
- At the end of the program, on every way out, the lines that are held
  are waited for, 2 seconds at the most. The code of the end is the one
  that the program would have ended with.
- `log_internal_errors(false)` on the builder, as you proposed.
- The writer is given what it writes to, so that a test gives it a
  stream that fails or that takes nothing. Standard library only: no
  package is added.

Tests, each failing without the change:

- of the writer: a line handed over is written; a stream that fails
  loses the line and panics nowhere, and when it works again the next
  line comes after one that gives the number lost; with a stream that
  takes nothing, more lines than the writer holds are handed over
  without waiting, the rest is counted, and the end returns within its
  limit;
- of the program (`tests/process.rs`): a server whose log's reader has
  gone answers a request, and ends with success when told to stop; a
  server whose log nobody reads answers 2,000 requests one after
  another, and ends with success within the limits when told to stop.
  The second case is the architect's, and is in the review.

**Step 2. Text in a cell that may be empty** (`satorom-domain`,
`satorom-import`). You were right to ask, and you had read the rule as
it was written: the rule was wrong there.

- A cell that may be empty and holds no letter and no digit is read as
  an empty cell: the reading, the English name, `設置位置`, the address
  and each of its parts, the name of an area in its pair.
- The name, and every text that is required, is as now: the record is
  set aside, the manifest refused, with the reason that the text holds
  no letter and no digit.
- A column of answers is as now: `－` where `有`, `無` or a number is
  expected sets the record aside.
- Tests: a record with `－` in each of the cells named above is read,
  and has no value there; your tests of the name and of the credit stay
  as they are.

**Step 3. The book and the change log.** The sentence of
`data-sources.md` on cells of signs alone; `running.md`, where it speaks
of the log: that the program goes on when its log cannot be written or
is not read, that lines are then lost, and that the log says how many
when it is written again; `CHANGELOG.md`.

**Evidence that the sixth request owes:** your two scripts of the top of
the fifth request and the architect's case, run again, before and after;
every gate.

**Answered, of what you asked in the fifth request:** the commit that
does not pass `clippy` by itself stays as it is, since history is not
rewritten; what you did beyond the letter of the unit is accepted, each;
`rules` names no line where it refuses a whole file, which is right; the
count of the checks of the audit is corrected by the architect.

## After the fourth review (2026-12-30)

**Step 1 is approved**, on `main` at `decf23c`: the program is built
without the client of HTTP and without the filter language of the log,
and three packages have left the lock file.

**Part 1 is done, and it did what it is for.** 92 breakages, the page on
running followed and used wrongly, every gate broken on purpose, and the
code read: 29 findings, F5 to F33, and three recommendations. The
architect ran F5, F6, F7, F9, F12 to F17, F32, F33 and the first two
recommendations against the program of `decf23c`, and read the code of
the others. **All 29 are accepted.** None changes anything before this
section: it is the answer that part 1 waited for.

The design changed first: RFC 001, section 6, "What the rest of the
second reading changed in the design". Read it before this list. Where
this section and the RFC differ, stop and ask.

### What the architect decided otherwise than you proposed

| | You proposed | Decided, and why |
|---|---|---|
| F5 | Check the quotation marks before reading, and refuse the file | **A record lies on one line.** A record with a line break inside a cell is set aside, with the lines that it covers; a header row with one refuses the file. One rule and one reader: a check of our own beside the library's would be a second reading of the same file that could differ from the first. It also covers what you named as not covered, two stray marks that close each other |
| F6 | Set aside a row with a cell that is not blank beyond the header; short rows stay | **As many cells as the header row, no more and no fewer.** A short row is the same fault: `1,駅前,999997,有,無` under your six headers gave the area "999997 有" and wheelchair "no" (ran). Blank cells at the end are no exception: `1,駅前,999997,架空町,,有,` has seven cells, the last one blank, and moves the answers all the same |
| F7 | The body's name only with the body's code | That, as a rule of **pairs** of a code and a name, in the RFC. It covers the mirror of your case too: the code of the body with the name of where the place lies gave "999997 見本市" (ran) |
| F9 | Narrow the requirement | Done, by the architect: QR-S3 and the networking page say it. You owe the test that these answers have no body |
| F12 | Say that the date is written in quotation marks | As you proposed. The other way, taking a date without them, can still be allowed later; the reverse could not |
| F14 | Require a character that shows | **At least one letter or digit**, in every line of text and not only in a name: a credit that nobody can see is no credit either (FR-101). The standard library knows letters and digits of every script; a list of characters that do not show would never be complete |
| F17 | The design decides | **Refused in a manifest**, with the reason. A setting that is not taken must not pass in silence |
| F24 | Yours | The words change, in the three languages: below |
| F33 | `writeln!` in `check.rs` | **Every command that prints**, the commands of the database among them (`database.rs`, unit 07): one way of writing for all. After `import apply` or `db migrate` has changed the database, a report that cannot be written must not read as a change that was not made |
| Recommendation 3 | The report names how many rows it read | Not taken. With the rules of F5 and F6 no line of a file can go unreported, and a number that the operator has nothing to compare with would not show a loss |

Recommendations 1 and 2 are taken: step 3 and step 4.

### The fifth round

In this order, one commit for each step or more where a step is large.
The code of units 01 to 06 is open to you **for these corrections and
for nothing else**. Every change comes with a test that fails without
it; show that it fails, as you did for the limits in the third round.

**Step 1. A list is read strictly** (`satorom-import`): F5, F6, F7, F32.

- A record with a line break inside a cell is set aside. The reason
  names the first and the last line of the file that the record covers.
- A header row with a line break inside a cell refuses the file.
- A record with more or fewer cells than the header row is set aside.
  The reason gives both numbers. A row of nothing but blank cells is
  passed over as before, whatever its length.
- The area by pairs, as the RFC says. Tests: your case of F7 is set
  aside; the mirror case gives the body's code with the body's name; a
  row whose two codes are equal and that names only one of them is read;
  the manifest's name is taken where its code is the same; the stripping
  of the prefecture's name from the body's name stays.
- A header row that is one cell with a tab or a semicolon in it refuses
  the file with the reason that the cells are not separated by commas.
- **The demonstration data must still be read whole.** If a rule sets
  aside a row of it, the row is wrong: correct the row, and say so in
  the request.
- Not decided, and not yours to change: a quotation mark inside a cell in
  quotation marks that is not doubled, as in `"新"公園`. The library
  reads it in its own way. No row is lost by it.

**Step 2. Text, the manifest and the vocabulary** (`satorom-domain`,
`satorom-import`): F14, F12, F13, F17, F31.

- `clean_line` refuses a line without a letter or digit
  (`char::is_alphanumeric`) with a reason of its own, which is not
  "empty": the cell is not missing. A record with such a name is set
  aside with that reason; a manifest with such a credit is refused.
- `as_of` without quotation marks: the refusal says that the date is
  written in quotation marks, with an example, and holds neither "map"
  nor another word of the library.
- `format` is read first and by itself, in the manifest and in the
  vocabulary. A file of format 2 with a field that format 1 does not
  know is refused for its format. Both tests of another format try `0`
  as well (F31).
- A manifest whose `area_code` names a whole prefecture is refused with
  a reason that says what to do: leave the area out, and the rows say
  where each place lies.

**Step 3. The site** (`satorom-web`): F15, F26, F27, F29, F30, and the
method in the log.

- `Q=` is read as `q=`. A language with the weight 0 is not chosen, also
  not through `*`. Where every language that the site has is refused,
  the site's first language is served: a page has to come.
- The audit requires on every page the link to the sources (F26), and
  refuses an element that makes a browser connect elsewhere (F27) as you
  proposed.
- The test of the headers names each header and its value itself (F29).
  One assertion holds the limit of a request at 15 seconds (F30).
- The log names the method of a request as one of `GET`, `HEAD`, `POST`,
  `PUT`, `DELETE`, `CONNECT`, `OPTIONS`, `TRACE`, `PATCH`, or as
  `other`. A test sends a method of some thousand letters and reads a
  line that does not hold it.

**Step 4. The program** (`satorom`): F33, F16, F25, F28, F9, and the
colors of the log.

- One function writes what a command prints, for every command. A
  failure of writing is returned as an error: the program says that it
  could not write its output, with the system's reason, and ends with
  code 1. After a command has changed the database, the message says
  first that the change was made. Tests: `import check` into a pipe
  whose reader has gone ends with code 1 and without the word "panicked"
  (`tests/process.rs`).
- `--listen`: the refusal names the form, an IP address and a port, with
  `127.0.0.1:8080` as its example, and says that a name is not taken.
- Two process tests of `import check` (F25): a dataset that can be read
  prints the report and ends with success; one that cannot ends with
  code 1 and says why.
- A process test (F28): after a request at `--log debug`, the log holds
  neither the port nor the address of the client.
- A test in `serving/tests.rs` (F9): what is no request is answered with
  400 and no body.
- The log is written with color codes only when the standard error
  stream is a terminal. A process test reads a log without the escape
  character.

**Step 5. The words** (`locales`): F19 to F24. The texts are below, and
are to be taken as they stand. They were written by the architect and
read by no native reader; that reading is owed before a public site, as
for every other message.

**Step 6. The tools** (`tools/`): F8, F10, F11, F18.

- `heavy.py` passes `SIGHUP` on as it passes on the other two.
- `gate.py` ends in order on `SIGTERM` and on `SIGHUP`, in every gate
  and not only in `db`: what a gate started is stopped and removed.
- `rules`: the four forms of F10 are refused, and every refusal names
  the line (F18).
- `docs`: the five forms of F11 are refused.
- Evidence: your scripts of 1c, run again, with every row "caught".

**Step 7. The book and the change log.** `data-sources.md` states the
three rules of reading and the rule of pairs, in the place where it
says how a file is read, and that a name without its code decides
nothing. `data-model.md`, "Text": a line needs a letter or digit.
`running.md`: what changed of what an operator sees. `CHANGELOG.md`.
The numbers of tests are the architect's.

**Evidence that the fifth request owes**, beside the tests: your probes
of the fourth round run again (`wrong.py`, `probe.py`, `guard_probe.py`,
the pipe, `rules.py`), with the output before and after; and the rows of
your table of 1a that said "none" (103c, 103d, 109c, 109d, P2c, P3c, the
six of S3, R1a, M4a, M4b), broken again, each now with the test that
fails.

**Not yours.** The three published lists that the adapter read on
2026-12-27 are tried again by the architect, in the review. The threat
model and the page of requirements are the architect's, and follow the
fifth round.

### The words of step 5

Japanese (`ja`):

```text
home-lead = 車椅子で使えるトイレなど、出かける前に知りたい情報を、いつの情報か、どのように得られた情報かとあわせて表示します。
home-what-dates = それぞれの情報の日付と、情報を得た方法。
home-trust-text = このサイトは、場所に点数をつけません。だれが、いつ、どのように得た情報なのかをそのまま表示します。
conditions-intro = それぞれの情報に、日付と、情報を得た方法を表示しています。
condition-methods-label = 情報を得た方法
status-stale-note = 「古い情報かもしれません」と表示している情報は、情報の日付から時間がたっています。出かける前に、施設にたしかめることをおすすめします。
about-reading-event = 場所の状態は変わります。このサイトは「だれが、いつ、どのように知ったか」とあわせて報告を記録し、それをまとめて表示します。公的機関が公表したデータの日付は、そのデータの日付です。その日にだれかが現地で確認したという意味ではありません。
```

English (`en`):

```text
home-lead = Find what you need to know before going out, such as toilets that wheelchair users can use, together with the date of each piece of information and how it is known.
home-what-dates = The date of each piece of information, and how it is known.
home-trust-text = This site does not give places a score. It shows who stated what, when, and how they knew it, as it is.
conditions-intro = Each piece of information is shown with its date and with how it is known.
condition-methods-label = How it is known
status-stale-note = Information marked “May be out of date” has a date that lies a long time back. We recommend checking with the facility before you go.
about-reading-event = The state of a place changes. This site records reports, each with who stated it, on which day, and how they knew it, and shows what they say together. The date of data that a public body published is the date of that data. It does not mean that somebody looked at the place on that day.
```

Easy Japanese (`ja-simple`). The first seven are F24, then F19, F20,
F21, F22 and F23:

```text
home-lead = 車《くるま》いすで 使《つか》える トイレなど、出《で》かける 前《まえ》に 知《し》りたい 情報《じょうほう》を 見《み》る ことが できます。いつの 情報《じょうほう》か、どうやって 知《し》った 情報《じょうほう》かも わかります。
home-what-dates = それぞれの 情報《じょうほう》の 日《ひ》にちと、情報《じょうほう》を 知《し》った 方法《ほうほう》。
home-trust-text = この サイトは、場所《ばしょ》に 点数《てんすう》を つけません。だれが、いつ、どうやって 知《し》った 情報《じょうほう》かを、そのまま 見《み》せます。
conditions-intro = それぞれの 情報《じょうほう》に、日《ひ》にちと、情報《じょうほう》を 知《し》った 方法《ほうほう》を 書《か》いて います。
condition-methods-label = 情報《じょうほう》を 知《し》った 方法《ほうほう》
status-stale-note = 「古《ふる》い 情報《じょうほう》かも しれません」と 書《か》いて ある 情報《じょうほう》は、情報《じょうほう》の 日《ひ》にちから、長《なが》い 時間《じかん》が たって います。出《で》かける 前《まえ》に、その 場所《ばしょ》に 聞《き》いて ください。
about-reading-event = 場所《ばしょ》の ようすは 変《か》わります。この サイトは「だれが、いつ、どうやって 知《し》ったか」と いっしょに 情報《じょうほう》を あつめて 見《み》せます。役所《やくしょ》が 出《だ》した データの 日《ひ》にちは、その データの 日《ひ》にちです。その 日《ひ》に だれかが その 場所《ばしょ》で 見《み》て たしかめた、と いう 意味《いみ》では ありません。
about-privacy-text = この サイトは、Cookie（クッキー）を 使《つか》いません。あなたを 追跡《ついせき》しません（あなたが 見《み》た ページを あつめて、あなたの ことを 調《しら》べる ことは しません）。いまは、名前《なまえ》を 登録《とうろく》する ことや、情報《じょうほう》を 送《おく》る ことは できません。
condition-sources-label = 同《おな》じ ことを 言《い》って いる 人《ひと》や ところの 数《かず》
accessibility-known-ruby = やさしい 日本語《にほんご》の ページの ふりがなは、読《よ》み上《あ》げの ソフトに よっては、2回《かい》 読《よ》まれる ことが あります。
source-credit-label = 出典《しゅってん》（この データを 使《つか》う ときに 書《か》く ことば）
about-stage-text = いまは 最初《さいしょ》の 段階《だんかい》です。役所《やくしょ》が 出《だ》した データを、出《だ》した ところと 日《ひ》にちと いっしょに 見《み》せて います。使《つか》う 人《ひと》が 情報《じょうほう》を 送《おく》る しくみと、よく する ための 意見《いけん》を とどける しくみは、これから、障害《しょうがい》の ある 人《ひと》など、まちで こまる ことが ある 人《ひと》たちと いっしょに つくります。
```

If a test of the messages refuses one of these texts, a reading that is
missing or a word that the gate of rules refuses, stop and ask: do not
reword it.

## After the third review (2026-12-30)

**The corrections of the third round are approved.** They are on `main`
at `39e098c`. The unit is not complete: part 1 goes on.

**What the four findings were**, now that they are corrected. All four
were in units that the architect built and nobody else had read:

| | Class | What was so | Corrected by |
|---|---|---|---|
| F1 | Fault | A connection that sent half a request, or nothing, was waited on without a limit. One such connection kept the program from ending when it was told to, and a few dozen silent ones could use up what the program may hold open | Every wait on a connection has a limit, and so has the end (`4395cc0`) |
| F2 | Fault | A setting of the log that was no level switched the log off, failures included, without a word | One of four words, or refused at start (`7fa1103`) |
| F3 | Fault | A data file or a manifest that is no ordinary file was read without a limit | Read up to its limit (`6d1f822`, `39e098c`) |
| F4 | Unclear | The page on running gave one of two reasons for a column that appears as "not stated" | Both reasons (`38455b2`) |

**Two limits are accepted and recorded**, on the page of open questions,
for the design of M3: a wrong setting is refused with a message that
names the argument also when the value came from the environment; and
where the program may open fewer files than it holds connections, its
bound on connections does not protect it.

**Next, in this order.**

1. **One commit: the program is built from nothing that it does not
   use.** Your two open points, both accepted:
   - The workspace names for `hyper` what every user of it needs. The
     client of HTTP is asked for by the crate that is a client,
     `satorom-e2e`, and no longer by the workspace.
   - The feature `env-filter` of `tracing-subscriber` goes: nothing uses
     it.

   `Cargo.toml`, the manifests of the crates that this touches and
   `Cargo.lock` are yours for this commit. Evidence: `cargo tree -p
   satorom --edges features,normal` before and after, for `hyper` and for
   `tracing-subscriber`; the packages that leave `Cargo.lock`, by name,
   or that none does; every gate.
2. **Part 1 goes on** where your table of the first request ends: 1a, the
   rest of 1b, 1c, the rest of 1d. The code that the third round wrote
   is part of what you read. Its findings come in a fourth request. The
   rule for a fault that could be used against a site holds as before.

## After the first review (2026-12-30)

Two requests came in: part 1, stopped at its first findings as the unit
asks, and parts 2 and 3.

**Parts 2 and 3 are approved.** They are on `main` at `4f7784f`, and
nothing is asked of them.

**Part 1 stays open, and stopping was right.** Four findings are
answered: all four are accepted. The architect's answers, with what each
finding is, are in the review, and stay there until the corrections are
on `main`. The design was changed first: RFC 001, section 6, "What the
second reading changed in the design".

**The third round owes the corrections, before part 1 goes on.** In this
order, each a commit of its own, each with tests that fail without it:

1. **Every wait on a connection has a limit** (finding F1). As the RFC
   says it, limit by limit. In `serving.rs`: the program accepts
   connections itself.
   - `hyper` and `hyper-util` become direct dependencies of the program,
     with the features that a server needs. **`Cargo.lock` gains no
     package.** If it would, stop and ask.
   - HTTP/1.1 only, as today.
   - The limits are one value that `serve` is given; `demo` and `serve`
     give the constants of the RFC.
   - Tests, with short limits, and none that waits for a constant of the
     RFC. Each of these is closed or ended within its limit: a connection
     that sends nothing; one that sends half a head; one that is kept
     open after an answer; one whose client does not take a large answer.
     A request with a body is answered and not waited for. With the most
     connections open, a further client is answered once one of them is
     closed, and the log has said so once. Told to stop with half a head
     on a connection, the program ends within the limit of its end, with
     success, and says how many connections it closed unfinished; with
     only silent connections it ends at once, as it does today.
   - A test that depends on time is run again when the process was
     stopped during it: `satorom-test-support` is there for that.
2. **The setting of the log is one of four words** (finding F2). `--log`
   or `SATOROM_LOG`, on every command, refused like a wrong argument.
   Tests with the built program: each of the four words is accepted and
   shows what it should; `warning`, `verbose`, an empty value and the
   name of a part of the program are each refused, and the message names
   the four words.
3. **A file is read up to its limit** (finding F3, which you saw and the
   architect ran: both files can be read without an end). In `check.rs`,
   for `import check` and `import apply` alike. Tests: a data file of one
   byte more than the limit and a manifest of one byte more than its
   limit are refused; so is each when it comes through a pipe, where the
   file system reports no size; a file of exactly the limit is read.
   The limit of the test is not 64 MiB of real data: the reading function
   is given its limit.
4. **The sentence of the page on running** about a column that appears as
   "not stated" for every place (finding F4): it says both reasons, not
   recognized, or recognized and empty in every row.
5. **Documentation:** the page on running says the limits of a
   connection, what happens at the end and after how long, and `--log`
   with its four words; the change log says each of the three for an
   operator.

**Evidence that the third request owes, besides the usual:** the probes
that showed finding F1, run again against the new program, with what they
show now; and the same for F2 and F3.

**Then part 1 goes on** where your table ends: 1a, the rest of 1b, 1c,
the rest of 1d. Its findings come in a fourth request. The rule for a
fault that could be used against a site holds as before.

**Not yours:** the requirement QR-R1 and the threats T-04, T-09 and T-10
of the threat model. They are the architect's and follow the third
round.

## Purpose

A tag cannot be taken back, and a release is never replaced. When this
unit is done, three things are so before the first one:

1. units 01 to 06 have been read by somebody who did not write them, and
   every finding has an answer;
2. the program says, at the moment when an operator does it, that other
   machines can reach it and what that means;
3. a change of the tables that was released cannot be edited later without
   a test failing.

Nothing of this changes what a visitor sees.

## Background

The architect built units 01 to 06 as the foundation. The handoff has said
since then that nobody else has reviewed them. Units 07 and 08 went
through three rounds each, and the one fault of the program that was found
in that time was in unit 05: it showed only when the tests of unit 07 ran
against it. That is why a second reader is asked for, and not as a
formality.

**The roles are turned round in part 1.** You find; the architect, who
wrote the code, answers. In parts 2 and 3 they are as always: you build,
the architect reviews.

Read:

1. RFC 001, whole. Sections 5 and 7 say what the program does; section 6,
   "Unit 09", is the design of this unit.
2. [Requirements](../../../docs/src/project/requirements.md): the tables of
   M1 and of the quality requirements, with their column "Verified by".
3. [Domain model](../../../docs/src/design/domain-model.md) and
   [Threat model](../../../docs/src/design/security.md), T-01 to T-14.
4. [Running](../../../docs/src/guide/running.md) and
   [Development](../../../docs/src/guide/development.md).
5. The quality plan, "After code: review": what a finding states.

## What changes

- **Part 2:** `crates/satorom/src/serving.rs` and its tests;
  `docs/src/guide/running.md`.
- **After the first review, besides:** `crates/satorom/src/main.rs` and
  `check.rs` with their tests, the tests of the built program, the two
  manifests `Cargo.toml` and `crates/satorom/Cargo.toml` for the direct
  dependencies that step 1 names, and `Cargo.lock` if it changes without
  gaining a package.
- **Part 3:** `crates/satorom-store/src/schema.rs` and its tests.
- `CHANGELOG.md`, for parts 2 and 3.
- **Part 1, in the first round: nothing.** It is a report. In the second
  round: what the architect's answers name, and nothing else.

## What does not change

- Units 07 and 08: `satorom-store` but for part 3, `database.rs` of the
  program, `satorom-e2e`, `satorom-test-support`, the gates `db` and
  `e2e`. They were reviewed. A fault that you meet there by the way is a
  note in your review request.
- The design. Part 1 holds what is built against what was designed. Where
  you think that the design itself is wrong, that is one line under
  "Recommendations", and no change.
- Any code of units 01 to 06, before the architect has answered the
  finding that the change corrects.

## Required implementation

### Part 1: a second reading of units 01 to 06

Four pieces of work. Each has a method, so that the result is more than an
opinion. Work in a copy of the repository that is never pushed, as in the
rounds before, and take every breakage out again.

**1a. Does each test state its rule?** For each of these requirements,
take the tests that the page of requirements names in "Verified by":
FR-101 to FR-112; QR-A1, QR-A4, QR-A5; QR-P2, QR-P3, QR-P5; QR-S2, QR-S3;
QR-R1, QR-R2; QR-M4.

- Read the requirement and the tests. Do the tests say what the
  requirement says, or less?
- Break the rule in the code, in the copy: the smallest change that makes
  the program do what the requirement forbids. Run the tests of that
  crate. **A test has to fail.** Record the change in one line, and which
  test failed, or that none did.
- A requirement whose rule can be broken without a test failing is a
  finding of the class *gap in tests*.

**1b. Is the page on running true?** Do what
[Running](../../../docs/src/guide/running.md) says for the demonstration
and for the check of a dataset, in order, from a fresh checkout, as
somebody who did not write it. Then do it wrong on purpose: a file that is
not there, a manifest with an unknown license, one with a date in the
future, a data file in another encoding, a data file that is no table, an
address that cannot be listened on, a setting of the log that means
nothing. For each: is the message true, does it say what to do, and could
an operator misunderstand it? The part of the page on the database was
tried in unit 07 and is not yours.

**1c. Does each gate fail when it should?** For `fmt`, `clippy`, `test`,
`docs` and for each rule of `rules` that the page on development lists:
one breakage in the copy, and the gate has to fail and to name the place.
`deny`, `db` and `e2e` are not yours.

**1d. Reading.** Read the code that is not a test of `satorom-domain`,
`satorom-import`, `satorom-web`, and of the program `main.rs`, `demo.rs`,
`check.rs` and `serving.rs`; and `tools/gate.py` and `tools/heavy.py`.
About 9,000 lines. Read with these questions, and no others:

1. Can anything from outside, a file, a manifest, a request, a setting, an
   argument, make the program fail in an uncontrolled way, wait for ever,
   or take memory without a limit?
2. Is a failure dropped, or reported as a success?
3. Does a value from outside reach a page, a header, the log or the name
   of a file without having been parsed into a type or escaped?
4. Does "not known" become "no" anywhere? Is anything given a score?
5. Does an item do what its name and its documentation say? Could its
   name be misunderstood?
6. Is a rule of the page on development broken?
7. Does a message of the site mean the same in Japanese, in Easy Japanese
   and in English? Say with each such finding that a model read it, not a
   native reader.

**What a finding is.** One of three classes:

| Class | Is |
|---|---|
| *Fault* | The program does something else than the RFC, a requirement or its own documentation says |
| *Gap in tests* | A rule can be broken without a test failing |
| *Unclear* | A name, a message or a sentence of a page that a reader can misunderstand, with the reading that you think is wrong |

What is not a finding: another way of writing the same thing; a pattern
that you like better; anything about units 07 and 08.

Each finding states: a number; the class; the file and line; what is so;
why it matters; **how you know it, ran or read**; and what you would
change. Findings go into the review request, under a heading of their own.

**A fault that somebody could use against a site** is written in the
review request only. It is named in no commit message, no committed file
and no question in the handoff before it is corrected.

**Then the architect answers each finding:** accepted, to be corrected by
you in the second round with a test that fails without the correction;
accepted, corrected by a change of the design first; or not accepted,
with the reason. The answers come in this file, under "After the first
review".

### Part 2: the program says when other machines can reach it

In `serving.rs`. When the address that the program listens on is not an
address of the machine itself, it writes one line more to the log, once,
straight after the line that says what is served, at the level of a
warning:

```text
this address can be reached from other machines. The program speaks plain HTTP and does not limit requests: a site that others use needs a proxy with TLS in front of it
```

- "An address of the machine itself" is a loopback address: `127.0.0.0/8`
  and `::1`, and the same written as IPv4 inside IPv6. Every other address
  gets the line, `0.0.0.0` and `::` among them.
- It is judged from the address that the listener really has, not from
  what was asked for.
- The program serves as before. Nothing is refused.
- For `demo` and for `serve` alike: both go through `serving::serve`.
- **What is said at start is the result of one function of the address**,
  and `serve` writes what that function returns and nothing of its own.
  So the function is tested, and no test has to listen on an open
  address.

### Part 3: a migration that was released stays as it was released

In `schema.rs` of the store.

- A list of the released migrations: for each, the release, the number,
  the name and the checksum, as `Migration::checksum` gives it. **In this
  unit the list is empty.** The commit of the first release, which is the
  architect's, enters `0001`. A comment at the list says exactly what such
  a commit adds.
- A function that holds the migrations of the program against such a list
  and returns, in words, what is wrong: a released migration that is
  missing, that has another name, or that has another checksum. Each
  sentence names the release and the migration.
- It is a function of two lists, so that it is tested with lists that the
  test makes up.

## Required tests

- **Part 2.** Loopback addresses of both families, and IPv4 loopback
  written inside IPv6, give the line that says what is served and no
  other. `0.0.0.0`, `::`, `192.0.2.1` and `2001:db8::1` give the warning
  as well, once, after it, with the words above.
- **Part 3.** With made-up lists: a migration that is as released gives
  nothing; one that is missing, one that is renamed and one whose text
  changed are each reported, naming the release and the migration. And
  one test over the real lists: no released migration has changed.
- **Part 1, second round.** Each correction has a test that fails without
  it. For a *gap in tests*, the test is the correction.

## Required documentation

- `docs/src/guide/running.md`: where it says that the demonstration is not
  meant for the internet, what the program now says by itself and when.
- `CHANGELOG.md`, under "Unreleased": parts 2 and 3, for an operator.
- Nothing else. The threat model and the requirements are the
  architect's, and follow the review.

## Acceptance criteria

1. The review request holds, for part 1: a table of 1a with one row for
   each requirement named there; what was done and found in 1b and 1c;
   the findings of 1a to 1d in the form above. "Nothing found" is a
   result, and is said for each piece of work by itself.
2. Parts 2 and 3 do what this file says, with the tests named.
3. Every gate passes on the build server on the commit that is named.
4. After the second round: every finding that the architect accepted is
   corrected, with its test.

## Prohibited shortcuts

- Changing code of units 01 to 06 in the first round, however small the
  correction looks.
- Reporting a breakage as tried that was not run. "Read, not run" is an
  honest entry in the table of 1a; say why it could not be run.
- Leaving a breakage in. Before the review request is written,
  `git status` of the pushed work shows nothing of part 1.
- Rewriting for taste, and reporting taste as a finding.
- A test that listens on an address which other machines can reach.
- Putting `0001` into the list of released migrations. Nothing has been
  released.

## Boundaries in the code

- Part 2 adds no dependency and changes no other file of the program.
- Part 3 stays inside `satorom-store`, and adds nothing to what the crate
  offers to others.

## Compatibility

Nothing changes for a visitor or for a database. An operator who listens
on another address than the machine itself sees one line more in the log.

## Security

- Part 2 answers T-09 of the threat model with something that the program
  does, where there were only words in other places.
- Part 3 keeps the promise that a release makes about its database.
- Part 1 may find a fault that matters for security. See above for where
  it is written, and where not.

## Known risks, and what was not tried

- Part 1 can find much. That is its purpose, and it is better known
  before a tag than after. It can also find little: then say what was
  done, so that "little" can be believed.
- A model reads the Japanese messages. It can miss what a native reader
  sees at once, and it can object to what is fine. People read them in
  milestone M2.
- Whether the program should refuse an open address without an explicit
  setting is not decided here. It belongs to the design of M3.

## Evidence that the review request owes

- The table of 1a: requirement, the change that broke the rule, the test
  that failed, or "none".
- For 1b and 1c: each thing tried, and what the program or the gate said.
- The findings.
- For parts 2 and 3: the gates on your machine and on the build server,
  as always. For part 3 besides: the real list with a made-up entry for
  `0001` and a wrong checksum makes the test fail; taken out again.

## When to stop and ask

- You find a fault that somebody could use against a site. Stop part 1,
  write it into the review request, and hand that in at once, with what
  you have.
- A breakage of 1a cannot be made without changing more than a few lines:
  the rule may not be where the page of requirements says. Say so in the
  table and go on.
- The words of part 2 do not fit what you find in the code.
- Part 1 grows beyond what you can report well in one round. Hand in what
  is done, piece by piece, and say what is left.
