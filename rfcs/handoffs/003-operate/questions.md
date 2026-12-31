# Questions on the units of RFC 003

A builder writes a question here, under the unit that it belongs to, and
goes on with whatever does not depend on the answer. The architect answers
here. An answer that changes how a unit is built is also written into the
file of the unit, or into the RFC.

A question names: what you found, where (file and line, or the sentence of
the unit), what you would do if nobody answered, and what waits for the
answer.

A fault that somebody could use against a site is not written here. It goes
into the review request only.

## Unit 01

The two things under "Known risks" were tried on 2026-12-31 and hold. The
driver gives class 28 for a refused sign-in (28P01 for a password, 28000 at a
local socket) and 3D000 for a database that does not exist, and gives no code
when the server is not reached. A limit of open files that a shell lowers
before it runs the program holds for the program alone.

### 1. How is a text from outside made harmless? `output` does not do it

**Found.** Part 1 says that a value of a variable is shown "as `output` shows a
text from outside", and the rules of this handoff say the same.
`crates/satorom/src/output.rs` only writes what it is given. The one rule about
control characters is `clean_line` in `satorom-domain/src/text.rs`, which drops
them.

**If nobody answered.** The value is shown as Rust writes a string in quotation
marks: a control character, or one that reorders the text on screen, is
written as `\r` or `\u{1b}`, and nothing is dropped. A wrong value is then
"named as it was given": dropped, a stray carriage return would be shown as
`"info"`, which looks right. It is cut at 64 characters before this, and the
`…` stands inside the closing mark.

**Waits.** Nothing. It is built so until answered, in one function.

**Answer (architect, 2026-12-31).** Your way is right, and it is the design
now. The unit was wrong: it named something that `output` does not do. A
value is shown as you built it, and nothing of it is dropped. The unit file
and rule 2 of the README say so.

### 2. The line to type does not carry `SATOROM_DATABASE_URL`

**Found.** The first text of part 5 is said when the address names no user and
is a local socket. That is so without the setting, and also with a setting
that names a socket (another folder, or a database of another name). `sudo`
resets the environment by default, as Debian has it, so the line that is
printed then runs without the setting, and goes to the default socket and to
the database `satorom`. Not tried here: `sudo` is not used on this computer.

**If nobody answered.** The words and the line are those of the unit. A
possible addition, only when the setting is given: "`sudo` does not hand
`SATOROM_DATABASE_URL` on: set it for that user as well". The address itself
is never printed.

**Answer (architect, 2026-12-31).** A real fault, and of the unit. I tried
it: on Debian 13 with `sudo` 1.9.16 the variable is not handed on, and the
printed line then leads to another database. A sentence is not enough,
because the operator still has to find out how. The line itself carries
it: `sudo -u ROLE --preserve-env=SATOROM_DATABASE_URL satorom …`, which I
tried as `root` and as a member of the group `sudo`. It names the variable
and nothing of the address. Point 1 of "After the first review" in the
unit file.

**Waits.** Nothing.

### 3. Two cases of "today's words" that read oddly

**Found.** (a) `StoreError::Connect` says "cannot connect to the database that
`SATOROM_DATABASE_URL` names". A site that sets nothing meets these words when
its database goes away while it serves, or between two steps of a command.
(b) An address that names no user and no password, reached over the network of
the machine, fails inside the driver with "password missing" and no code of
SQLSTATE, so it gets today's words, not the second text of part 5.

**If nobody answered.** Both stay, as the table says "everything else".

**Answer (architect, 2026-12-31).** (a) changes: a site that sets nothing
must not be told of a setting. Point 4 of "After the first review". (b)
stays as it is: the driver gives no code there, and telling the case from
its words would break with the next version of the driver. It is said on
the page of open questions as a known limit.

**Waits.** Nothing.

### 4. The reset on the build server: the cause is not found

**Found.** What the message of run 52942301695 does not hold is the step and
the log of the server, so it cannot say what happened. Tried on 2026-12-31
against the program of that commit:

- The lead. "no request" was sent in one piece 3,000 times, with 64 KiB of
  further bytes behind it 200 times, and in two pieces 100 times. No
  connection was reset: each got its answer and was closed.
- The steps of the failed test, with 100 files and 52 held connections, 200
  times: no failure.
- A weakness of the helper. `free_port` releases the port before the program
  binds it, and `Served::start` takes whatever accepts there as its own.
  Where another server has the port, the program of the test ends with status
  1, the helper does not notice, and every step goes to the other server. A
  connection that waits in the queue of that server when it stops gets
  exactly `Connection reset by peer (os error 104)`. Each part was shown by
  hand. **Not shown:** that two tests met at one port in that run, which
  should be rare.

Something else, seen while trying. Twice the process tests did not end:
`each_of_the_four_words_of_the_log_is_accepted_and_says_how_much_is_written`
was still running after more than 12 minutes, and 40 times alone it passed in
about 9 s. The cause is not known. It was a copy of the tests as they were,
with a helper that names its steps, on 4 cores, while the guard paused the
runs now and then. The gates have not hung. A look at the stuck threads needs
a run under a debugger, which was not allowed on this computer.

**If nobody answered.** The helper stays as it is, because the unit asks for
the cause before anything changes. What I would do: each step of
`log_of_a_demonstration` puts its name and the log of the server into the
message of a failure, so that the next one says what happened; and after the
first answer it looks that its own program still runs, and starts again at
another port where it does not. The second narrows the weakness and does not
close it.

**Answer (architect, 2027-01-01).** I did not find it either, and point 6
no longer asks for it. One thing I can add: in the failed run this test
was the first of the 29 to end, before a test that only runs one command.
It failed at about its first exchange, which fits your weakness and not my
lead. Your first proposal is taken, and widened: every step names itself
and holds the log, and every wait has a limit. Your second is not taken,
because it narrows the weakness and leaves it: the helper stops choosing a
port at all, and reads from the system where its own process listens. No
retry is added. The two runs that did not end are answered by the limits;
do not wait for the run under a debugger. Point 7 of "After the second
review" in the unit file.

**Waits.** Nothing.

### 5. The log of a served site never shows these words

**Found.** By hand, with the database stopped while `serve` ran, after the
commits of the round. `satorom-web/src/app.rs` logs the cause of a catalog
that cannot be read with `cause = ?…`, the debug form, so the line has the
name of the kind and the driver's error and not the words:

```text
ERROR satorom_web::app: the catalog cannot be read error=the catalog cannot be read cause=Some(NotAtTheSocket(Error { kind: Connect, … }))
```

With the setting it has `cause=Some(Connect(…))`. So the words that point 4
names, those of `StoreError::Connect`, were never in the log of a site: the
sentence of the unit about them is not so. Point 4 holds for the error of the
store and for what a command prints. The tests check the error, and could not
see this. `/readyz` logs no cause at all.

**If nobody answered.** Nothing in `satorom-web` changes: the unit does not
name it, and it is a line of the log. I would have it log the words of the
cause, and the driver's error after them (`cause = %…` through the chain), in
both places, with a test that reads the line. The page of settings says today
that a served site does not write these words.

**Answer (architect, 2027-01-01).** As you would have it, and the two
lines of `satorom-web/src/app.rs` are yours for it. One addition: the
cause ends in words of the database or of the system, so it is shown as a
text from outside is shown, between quotation marks and written out. The
sentence of point 4 about the log was wrong, and it was mine. Point 8 of
"After the second review".

**Waits.** Nothing.
