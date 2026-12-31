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

**Waits.** Nothing.

### 3. Two cases of "today's words" that read oddly

**Found.** (a) `StoreError::Connect` says "cannot connect to the database that
`SATOROM_DATABASE_URL` names". A site that sets nothing meets these words when
its database goes away while it serves, or between two steps of a command.
(b) An address that names no user and no password, reached over the network of
the machine, fails inside the driver with "password missing" and no code of
SQLSTATE, so it gets today's words, not the second text of part 5.

**If nobody answered.** Both stay, as the table says "everything else".

**Waits.** Nothing.
