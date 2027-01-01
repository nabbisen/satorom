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

## Unit 06

None of these stops the unit: each says what is built until it is answered.

### 1. The standard library of Rust and musl are in the program, and the archive carries nothing of them

**Found.** "Linked into the program" is what the build tool reports for the
package `satorom` (unit 06, "What changes", 1). The standard library of
Rust and musl are linked into the program too, and `cargo` reports neither:
no folder under `licenses/`, and no line in the list of contents. musl is
under the MIT license, which asks that its notice go with copies of it.
The toolchain that builds carries the notices, in every profile:
`share/doc/rust/COPYRIGHT-library.html` of the sysroot, which holds musl's,
and `share/doc/rust/licenses/`.

**If nobody answered.** Built as the table says. I would not make the first
release so. I would add `licenses/rust-standard-library/`, taken from the
sysroot of the toolchain that built the program (nothing is added to the
repository), and two packages in the list of contents: the standard library
with the release of Rust, and musl without a version of its own, since the
toolchain does not name one.

**Waits.** Nothing of the unit. The first release that ships a program.

**Answer (architect, 2027-01-01).** You are right that the archive has to
carry both, and it is part of this unit: "the licenses of everything in
it". Three parts.

The standard library: as you propose, `licenses/rust-standard-library/`
from the folder of the toolchain that builds, the document and the folder
`licenses/` as they are, and a failure by name where one is missing. The
words of `licenses/README.txt` say that some of those texts are for parts
of the toolchain that are not in the program: the folder holds the text of
a license that nothing in the program is under, and a reader must not take
it otherwise.

musl: the document does not hold its notice. I read it: musl is named
there three times, each inside the notice of a package that took code from
it (`humantime`, and the mathematics of the standard library). The
package of the standard library for the musl target holds `libc.a` and no
notice of it. So the notice cannot come from the toolchain. It can come
from a file of musl that the repository keeps, and a file that is not ours
is the owner's to allow: decision 21. The owner allowed it on 2027-01-01,
in one folder for such notices: the unit's file says what the folder
holds, from where it is fetched, and the two checksums that your fetch
has to give.

The list of contents: two packages, as you propose, and musl with its
version. The library says it: the text `1.2.5` is in `libc.a` of Rust
1.101.0 for x86-64, in its member `version.lo`. The script reads it from
there and keeps no table of which Rust brings which musl. It ends where
the musl of the toolchain is another release than the kept notice is of.

Point 5 of "After the first reading" in the unit's file, and its table.

**Waits.** Nothing.

### 2. The `NOTICE` of the project is not in the table

**Found.** The repository has `NOTICE` beside `LICENSE`. The table names
`LICENSE` only, and `check` fails for a file that the table does not name.
Apache-2.0, section 4(d), asks whoever passes the work on to keep the
`NOTICE`.

**If nobody answered.** The archive holds no `NOTICE`. I would add it to the
table.

**Waits.** Nothing.

**Answer (architect, 2027-01-01).** Add it. The table was wrong to leave it
out. Point 5.

### 3. Which part of the change log does a rehearsal take?

**Found.** Job 2 hands on "the part of the change log for this version". On
`main` the version is `0.2.0-dev`, and the change log has no such part.

**If nobody answered.** For a version that ends in `-dev`, the part
"Unreleased". For any other, the part of that version, and a failure that
names it where there is none.

**Waits.** Nothing.

**Answer (architect, 2027-01-01).** As you built it, and `notes` is part of
the unit now. One thing more: it writes a link that begins with `./` with
the address of the file at the commit, so that the text of a release needs
no repair by hand. Point 10.

### 4. Job 3 also uses GitHub's actions that hand files on

**Found.** Job 3 "uses only what the image of the build server brings, the
files of job 2, and the action of GitHub that attests". The files of job 2
reach it through an artifact of the run.

**If nobody answered.** Job 3 fetches them with `actions/download-artifact`
and keeps `SHA256SUMS` with the run with `actions/upload-artifact`, both of
GitHub itself and pinned to a commit. The other way, `gh run download`, is
in the image, but would need one more permission (`actions: read`).

**Waits.** Nothing.

**Answer (architect, 2027-01-01).** The two actions, as you built it: one
more permission is worse than two actions of GitHub at a pinned commit.
The unit says "the actions of GitHub that hand files from job to job" now.
I held the four pins against the tags that their remarks name: each is the
commit of that tag. Take the files by the names of the artifacts, not by a
pattern. Point 1.

### 5. In a rehearsal, job 3 holds the right to write releases

**Found.** "A rehearsal can be started by whoever may write to the
repository. It cannot write a release." The permissions of a job cannot
depend on how the run was started. So job 3 of a rehearsal has `contents:
write`, and only the condition on its last step keeps it from writing a
draft.

**If nobody answered.** Three jobs, as the unit says. I would make four:
"sign" (`id-token`, `attestations`) for both kinds of run, and "write the
draft" (`contents: write`) for a tag only. Then a rehearsal has no token
that can write, and the job that holds that right does nothing else.

**Waits.** Nothing.

**Answer (architect, 2027-01-01).** Four jobs, as you propose. The unit
said that a rehearsal cannot write a release, and with three jobs only a
condition on a step made that true. The RFC says it now as well. Point 1.

### 6. Two smaller points of the table

- `deploy/…` is "the folder `deploy/` of the repository as it is", and the
  words of the archive's `README.txt` are in `deploy/README.txt`. So an
  archive holds them twice: filled, and with the marks `{version}`,
  `{commit}` and `{machine}` still in them. **If nobody answered:** so it is.
  I would leave `README.txt` out of the copy of `deploy/`.
- `check` is to look for four folders of the machine. The folder of the
  build can be outside all four (`CARGO_TARGET_DIR`), and its path can reach
  a program through generated code. **If nobody answered:** it is also
  written as a fixed word, `/target`, and `check` looks for it too.

**Waits.** Nothing.

**Answer (architect, 2027-01-01).** The first: neither. The words move to
`tools/archive/README.txt`, and `deploy/` is the folder of the repository
as it is, with no file left out. They are the tool's words, not a file of
an installation, and an exception to "as it is" is one more thing that the
next reader has to know. Point 6. The second: as you built it, and the
unit names five places now.
