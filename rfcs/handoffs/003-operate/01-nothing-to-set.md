# Unit 003/01 — Nothing to set

**RFC.** RFC 003 (`rfcs/accepted/003-operate.md`), sections 5 ("Nothing to set"), 6 ("Settings"), 8 and 9; ADR 0014
**Requirements.** FR-704, QR-S7
**Depends on.** Nothing. It starts when the owner says so.

## Purpose

When the unit is done, a site that is installed by the guide sets nothing:
the program finds the database at the local socket of the system and
connects as the role of the command that was run. Whoever runs a command as
the wrong user is told which user, with the line to type. A wrong setting
is named as it was given. The program no longer listens where other
machines reach it unless it is told that they may, and it never listens as
`root`. It holds no more connections than it may open files for. One page
of the book lists every setting.

It matters because every setting that an operator has to get right is a
place where a site is set up by guessing, and because three of the known
limits of release 0.1.0 are faults that an operator meets on the first day.

## Background

Read in the code, as it stands today:

- `crates/satorom/src/main.rs`: the arguments, with `env = "SATOROM_LOG"`
  and `env = "SATOROM_LISTEN"` given to the argument parser. A wrong value
  from the environment is therefore refused with the name of the argument.
- `crates/satorom/src/database.rs`, `address()`: the program ends when
  `SATOROM_DATABASE_URL` is not set.
- `crates/satorom-store/src/address.rs` and `connect.rs`: the address, the
  rule that it names this machine, and the check that the connection is as
  the role that the command needs.
- `crates/satorom/src/serving.rs`: `LIMITS.connections` is 256, whatever
  the process may open; `at_start` warns at an address that is no loopback
  address, and serves there.

Tried by hand on 2026-12-31 (ADR 0014, "What was tried"): on Debian 13 with
its PostgreSQL 17 as it is packaged, a system user named like a role is let
in over the local socket as that role, without a password, and another user
is refused.

## What changes

### 1. Settings are read in one place

A new module `crates/satorom/src/settings.rs` turns the arguments and the
environment into the settings of the program, and keeps for each where it
came from. The argument parser no longer reads the environment.

| Setting | Argument | Variable | Takes | Without it |
|---|---|---|---|---|
| Where to listen | `--listen ADDRESS` | `SATOROM_LISTEN` | An IP address and a port | `127.0.0.1:8080` |
| That other machines may reach the program | `--reachable-from-other-machines` | `SATOROM_REACHABLE_FROM_OTHER_MACHINES` | The argument takes no value. The variable takes `yes` or `no` | They may not |
| How much is logged | `--log LEVEL` | `SATOROM_LOG` | `error`, `warn`, `info`, `debug` | `info` |
| The database | none, as today | `SATOROM_DATABASE_URL` | An address of a database on this machine | The local socket (part 5) |

- **An argument goes before its variable.** The variable is read only when
  the argument is not given, as today.
- **A wrong value of an argument** is refused by the argument parser, in
  its own words, as today.
- **A wrong value of a variable** is refused with the name of the variable.
  The program ends with a failure before it does anything else. The words:

  ```text
  satorom: SATOROM_LOG is set to "verbose", which is not understood: it takes error, warn, info or debug
  satorom: SATOROM_LISTEN is set to "localhost:8080", which is not understood: an IP address and a port are needed, as in 127.0.0.1:8080; a name such as localhost is not taken
  satorom: SATOROM_REACHABLE_FROM_OTHER_MACHINES is set to "true", which is not understood: it takes yes or no
  satorom: SATOROM_LOG is set and empty: give it a value, or unset it
  satorom: SATOROM_LOG is not text
  ```

  The last two hold for each of the three variables, with its name. The
  value is shown between quotation marks, with every character that could
  move or hide text on a screen written out, as in `\r` or `\u{1b}`, and at
  most its first 64 characters, followed by `…` when it is longer. Nothing
  of it is dropped: a value is named as it was given. (This sentence said
  "as `output` shows a text from outside" until the first review. `output`
  does no such thing; the unit was wrong, and the builder's way is right.) `yes` and `no`
  are taken in small letters only.
- **`--help` names each variable** in the help of its argument, as words of
  the help: "Also taken from SATOROM_LISTEN."

### 2. No listening where other machines reach the program

`serve` and `demo`. The address is judged as `at_start` judges it today: it
can be reached from other machines unless it is a loopback address, and an
IPv4 address that is written inside IPv6 is judged as that address.

- Without the setting, at such an address, the program does not start:

  ```text
  satorom: 0.0.0.0:8080 can be reached from other machines, and the program does not listen there unless it is told that they may. It speaks plain HTTP and does not limit requests: a site that others use needs a proxy with TLS in front of it on the same machine, and then the program listens at 127.0.0.1. If other machines are meant to reach the program itself, say so with --reachable-from-other-machines or with SATOROM_REACHABLE_FROM_OTHER_MACHINES=yes
  ```

- With the setting, at such an address, it starts and writes the warning of
  today, unchanged.
- At a loopback address the setting changes nothing, and nothing is said
  about it.

### 3. No listening as `root`

`serve` and `demo` do not start when the effective user of the process is
`root`. There is no setting that allows it.

```text
satorom: the program does not listen as the user root: a fault in a website would then have every right of the machine. Run it as a user that has no rights of its own. An installation by the guide runs it as satorom_web
```

The effective user is read from `/proc/self/status`: the second number of
the line `Uid:`. Where that cannot be read, the program starts and writes
one warning:

```text
could not look whether the program runs as the user root: /proc/self/status cannot be read
```

### 4. The bound of connections fits the files that the process may open

`serve` and `demo`. The soft limit is read from `/proc/self/limits`, line
`Max open files`. 48 files are kept for everything that is not a
connection of a visitor: the eight connections to the database, the
listener, the three standard streams, what the runtime needs, and a margin.

| The process may open | The program |
|---|---|
| 304 files or more, or `unlimited` | holds 256 connections, and says nothing |
| 64 to 303 | holds that number less 48, and writes the warning below |
| fewer than 64 | does not start |
| cannot be read | holds 256, and writes the second warning below |

```text
this process may open 100 files at a time, so the program holds 52 connections at a time and not 256. To hold 256 it has to be allowed 304 files or more: ulimit -n in a shell, LimitNOFILE= in a unit of systemd
could not read how many files this process may open, so the program holds 256 connections at a time. Where the process may open fewer than 304 files, connections that say nothing can use them up
```

```text
satorom: this process may open only 60 files at a time, and the program needs 64 to hold the fewest connections that it starts with, which is 16. Raise the limit: ulimit -n 1024 in a shell, LimitNOFILE=1024 in a unit of systemd
```

### 5. The database is found without a setting

- **Without `SATOROM_DATABASE_URL`** the address is: the local socket in
  the folder `/var/run/postgresql`, the database `satorom`, and as user the
  role of the command. The folder and the name of the database are
  constants of `satorom-store`, each named in one place.
- **With `SATOROM_DATABASE_URL` and no user in it**, the user is the role
  of the command.
- **With a user in it**, the address is taken as it is, as today, and a
  command still refuses a role that is not its own, in today's words.

The role of a command: `serve` is `satorom_web`; `import apply` and
`publication rebuild` are `satorom_keeper`; `db status` and `db migrate`
are `satorom_owner`.

What is said when the connection fails. "The role came from the command"
means: the address named no user.

| When | Words |
|---|---|
| The role came from the command, the address is a local socket, and the database refuses the sign-in (an error of the class 28 of SQLSTATE) | The first text below |
| The role came from the command, the address is not a socket, and the database refuses the sign-in | The second |
| The address is the one without a setting, and the server says that there is no such database (3D000) | The third |
| The address is the one without a setting, and no connection can be had for another reason | The fourth |
| Everything else | Today's words, unchanged |

Over a local socket the database lets a system user in by its name, so the
cure is another user. Over the network of the machine it asks for a
password, so the cure is in the setting. The two must not be mixed up: an
operator who is told to change the user when the password is wrong finds
nothing.

```text
satorom: the database did not let this command in as the role satorom_keeper. Run the command as the system user of that name:
  sudo -u satorom_keeper satorom import apply manifest.toml toilets.csv
If the database refuses that user as well, the role or the user is not there yet: an installation by the guide creates both
```

```text
satorom: the database did not let this command in as the role satorom_keeper. SATOROM_DATABASE_URL names no role, so the command took its own, and the password in it is not that role's. Give the password of satorom_keeper, or name the role that the password belongs to
```

```text
satorom: the database server has no database named satorom. An installation by the guide creates it. Where the database of the site has another name, SATOROM_DATABASE_URL names it
```

```text
satorom: cannot connect to the database at the local socket in /var/run/postgresql. Is PostgreSQL installed, and does it run? Where the database of the site is somewhere else, SATOROM_DATABASE_URL names it
```

**The line to type** in the first text is `sudo -u`, the role, `satorom`,
and the arguments of the program as they were given, in their order:

- an argument that holds only letters and digits of ASCII and the signs
  `_ @ % + = : , . / -` is written as it is;
- any other argument is written between single quotes, and a single quote
  inside it as `'\''`;
- when an argument holds a control character or is not text, the line is
  not made from the arguments. It is then the form of the command with the
  words of its help: `sudo -u satorom_keeper satorom import apply MANIFEST DATA`.

One sentence of today's messages becomes untrue and is changed. `NotReady`
ends today with ", and then give a password to each role that they create".
It becomes, after the statements, on a line of its own:

```text
A role needs a password only where SATOROM_DATABASE_URL gives one: by the guide, each role is used by the system user of its name and has none
```

### 6. The page of settings

A new page of the book, `docs/src/reference/settings.md`, entered in
`docs/src/SUMMARY.md` under the reference: every setting with its argument,
its variable, what it takes and what holds without it; the role of each
command; and every message of this unit that refuses a setting, word for
word. A test holds the page against the program: each message of parts 1 to
4 that the page quotes is one that the program can say. How the test finds
the texts on the page is yours to decide; it must fail when a message
changes in the program and not on the page.

## What does not change

- The words of the argument parser for a wrong argument.
- The warning at an address that other machines reach.
- The rule that the database is on this machine, and its messages.
- The check of the role after a connection, and its message.
- That the address of the database has no argument: a command line can be
  seen by other users of the machine.
- `satorom-web`, `satorom-domain`, `satorom-import`.
- The first migration.

## Required tests

Each is a sentence of this file. Tests of the program as a process go where
those of today are; the others beside their module.

**Settings**

1. For each of the three variables: a value that is not understood ends the
   program with a failure and the words of part 1, and nothing is served.
2. A variable that is set and empty, and one that is not text, likewise.
3. A wrong value of an argument is refused with the name of the argument.
4. With the argument given, a wrong value of its variable is not read: the
   program starts.
5. `--help` names each of the three variables, and `SATOROM_DATABASE_URL`
   where a command needs the database.
6. A value of a variable that holds a control character is shown harmless,
   and one of 200 characters is cut.

**Reachable**

7. `demo` and `serve` at `0.0.0.0` and at `[::]`, without the setting: the
   words of part 2, a failure, and nothing listens at the port.
8. With the argument: it starts, and the warning of today is written.
9. With the variable `yes`: it starts. With `no`: it refuses.
10. At `[::ffff:127.0.0.1]`: it starts without the setting, and without a
    warning.

**`root`, and the files**

11. From the text of a `status` file: the user 0 is refused; another user
    is not; a text without the line, and no file, give the warning.
12. From the text of a `limits` file, for 1024, 304, 303, 64, 63,
    `unlimited`, and a text without the line: the bound, the warning or the
    refusal of part 4.
13. As a process whose limit was lowered to 100 before it started: the
    warning with 100 and 52. Lowered to 60: the refusal.
14. The bound that was found is the bound that holds: the tests of today's
    bound pass with a bound of 52.

**The database**

15. Without the variable, for each command: the address is the socket in
    `/var/run/postgresql`, the database `satorom`, the user the role of the
    command.
16. In the gate `db`: an address without a user connects as the role of the
    command, and the command does its work.
17. In the gate `db`, where the database is reached over the network of
    the machine: an address without a user, with the password of another
    role, gives the second text of part 5. The first text, with the line to
    type, is tested from the kind of failure and the kind of address, since
    no gate has a database that lets a system user in before unit 05.
18. The line to type, from arguments: plain ones as they are; one with a
    space; one with a single quote; one with a control character gives the
    form of the command.
19. The third and the fourth text of part 5, each from the failure that
    brings it about. A failure of another kind gives today's words.
20. No message of this unit holds the address of the database or a part of
    it, but the name of the folder of the socket, which is a constant.

**Not tested in this unit, and said in the review request:** a system user
that the database lets in without a password, the wrong system user, and
the program started as `root`. They need the three users, and are tests of
the gate `install` (unit 05).

## Required documentation

- `docs/src/reference/settings.md`, as part 6 says.
- `docs/src/guide/running.md`: the table of settings; that a command finds
  the database without a setting, and where; the new refusals. Every
  sentence there that this unit makes untrue.
- `README.md`, where it shows a command that would now be refused.
- `CHANGELOG.md`, under "Unreleased", **first** what can stop a site that
  ran before: the program no longer listens where other machines reach it
  without the setting, and no longer as `root`. Then the rest.
- The help of each command.

The pages under `docs/src/project/` and `docs/src/design/` are the
architect's. Name in your review request each sentence there that the unit
made untrue: the known limits on the page of open questions, the states of
QR-S7 and FR-704 on the page of requirements, and what else you find.

## Acceptance criteria

1. Every required test exists, passes, and fails when its rule is broken.
2. Every gate passes on the commit that is handed in, on the developer's
   machine and on the build server.
3. Every message of this file can be brought about by hand, with the
   command that the review request gives for it.
4. The page of settings lists every setting and every refusal, and the test
   holds it.
5. With `SATOROM_DATABASE_URL` set as before this unit, every command does
   what it did.

## Prohibited shortcuts

- Reading the environment anywhere but in the module of the settings.
- Judging "reachable" by anything but the rule of today.
- A setting, an argument or a variable that allows listening as `root`, or
  that switches a refusal of this unit off.
- A new dependency, or code that is not safe Rust, to learn the user or the
  limit. Where `/proc` does not say it, the program says that it could not
  look.
- Showing the database's own words to the operator in the place of the
  words of part 5. They belong in the log, at the level `debug`, without
  the address.
- Running `sudo`, or anything else, from the program. The program prints
  the line; the operator types it.
- Changing a test of today so that it passes, but for the tests that state
  the behavior which this unit changes on purpose: name each of those in
  the review request.

## Boundaries in the code

- `crates/satorom/src/settings.rs` and `settings/tests.rs`: new.
- `crates/satorom/src/main.rs`, `database.rs`, `serving.rs`, `demo.rs`:
  what the parts above need.
- `crates/satorom-store/src/address.rs`, `connect.rs`, `error.rs`, and
  `owner.rs` for the one sentence: the address without a setting, the user
  from the role, the kinds of failure. The store goes on knowing nothing of
  arguments: the line to type is made by the program.
- `crates/satorom/tests/`: the tests of the program as a process.
- The pages that "Required documentation" names.

## Compatibility

- Whoever ran `serve` or `demo` at an address that other machines reach
  has to add the setting. The change log says so first.
- Whoever ran the program as `root` has to run it as another user.
- Whoever set `SATOROM_DATABASE_URL` changes nothing.
- A command without `SATOROM_DATABASE_URL` no longer ends with "is not
  set". It tries the local socket.
- The words of a wrong value from the environment change.

## Security

- The line to type is made from what the operator typed. It is printed to
  that operator, and it must be safe to paste: this is why an argument with
  a control character is not repeated, and why the quoting is tested.
- A value of a variable that is shown is cut and made harmless.
- The address of the database is never shown, as today.
- The refusal at a reachable address is decided before anything listens.
  A test holds that nothing listens at the port.
- The check for `root` and the reading of the limit trust `/proc`. Where it
  cannot be read, the program says so and goes on; it does not guess.

## Known risks, and what was not tried

- Whether the driver of the database gives the class of the failure for a
  refused sign-in, and for a database that does not exist, in a form that
  the store can tell apart, was not tried. Try it first.
- Whether a process test can lower the limit of open files for the program
  alone, on the build server as on a developer's machine, was not tried.
- The local socket is where Debian puts it. On another system it is
  elsewhere, and the setting names it. That is as ADR 0014 decides.
- A reserve of 48 files is a judgment, not a measurement. Say in the review
  request how many files the program really holds open when it serves
  without visitors, as `/proc` shows it.

## Evidence that the review request owes

- The commit, and for each gate what was run and how it ended.
- For each required test: its name, and how its rule was broken to see it
  fail.
- For each message of this file: the command that brings it about, and the
  output as it was printed.
- The tests of today that were changed, each with the reason.
- The number of files that the program holds open, as the last risk asks.
- What was not run.

## When to stop and ask

- The driver does not let the store tell the failures of part 5 apart.
- The argument parser cannot do what part 1 needs without a second parser.
- A message of this file reads wrongly when you see it in a terminal.
- A rule of this file cannot hold together with a test of today that the
  unit is not meant to change.
- You find that something outside this unit has to change.

## After the first review (2026-12-31)

Round 1, on `8f5020b`: **conditionally approved.** Everything that the unit
asked for is built, every gate passes, and every message was brought about
again by the reviewer. Five things change, and a sixth came up when this
review was pushed (point 6). Two of them are faults of this
file, found by the builder's own questions and by reading each printed line
back through two shells. Where this section and the text above differ, this
section holds.

### 1. The line to type, when the setting is given

`sudo` hands no variable on. Tried on 2026-12-31 on Debian 13, `sudo`
1.9.16: without more, the command that the line runs does not see
`SATOROM_DATABASE_URL`, and goes to the socket of the system and the
database `satorom`, which is another database or none. With
`--preserve-env=SATOROM_DATABASE_URL` it sees it, also for an operator who
is a member of the group `sudo`.

- Where `SATOROM_DATABASE_URL` is set, the line is
  `sudo -u ROLE --preserve-env=SATOROM_DATABASE_URL satorom …`.
- Where it is not set, the line is as before.
- The address itself is never printed, as before.

The store says whether the address came from the setting; the program
makes the line.

### 2. The first text also where the address names the role of the command

At a local socket the database goes by the name of the system user,
whoever chose the role. Today an address that names the role of the
command, refused at a socket, shows the database's own words. It gets the
first text of part 5, with the line of point 1. An address that names
another role than the command's keeps today's words: the cure there is the
setting.

### 3. What may be repeated in the line

Two faults of the rule in part 5:

- **An argument that begins with `=`** was written as it is, and `zsh`
  replaces such a word by the path of a command: `=ls` became
  `/usr/bin/ls`. An argument that begins with `=` is written between single
  quotes. `=` inside an argument stays plain.
- **A character that reorders or hides text**, such as U+202E, was repeated
  between quotes. It can run nothing, and the line on the screen can still
  read as another line than it is. The line is made from the arguments only
  when none of them holds a control character or a character of
  bidirectional formatting. The rule for the second is the one of
  `clean_line` in `satorom-domain`: make that one function public there,
  and change nothing else in that crate. There is one rule, in one place.

### 4. A connection that is lost, on a site that sets nothing

`StoreError::Connect` says "cannot connect to the database that
SATOROM_DATABASE_URL names". A site that sets nothing reads these words in
its log when the database goes away, and looks for a setting that it never
made. Where the address is the one without a setting, every failure to
connect, the first and each later one, has the fourth text of part 5.

### 5. No test listens where other machines can reach

The handoff of RFC 001 (unit 09) forbids such a test, and tests 8 and 9 of
this file asked for one. The fault is this file's. The rule stands, for
every unit, and is now in the README of this handoff. The two tests
(`with_the_argument_…`, `the_variable_yes_…`) are replaced:

- That the setting is heard by the program as a process is shown without
  listening. The checks of a start run in a fixed order: reachable, `root`,
  files. So a process that may open 60 files, at `0.0.0.0` with the
  argument, is refused **for the files** and not for the address; the same
  with the variable `yes`; and with `no` it is refused for the address.
- That the warning of a reachable address is written when the program may
  listen there is shown from `Start` and `at_start`, without a listener.

### 6. A test of the unit failed once on the build server

`a_process_that_may_open_100_files_holds_52_connections_and_no_more`
failed in run 52942301695, on the commit that recorded this review, which
changed no line of the program or of its tests. It had passed on `8f5020b`.
What it said: `a log: "a connection failed: Connection reset by peer (os
error 104)"`, from `log_of_a_demonstration`.

Not brought about again by the reviewer: 25 runs of the test alone on one
core passed.

Find the cause before anything is changed. Running the test again when it
fails is no cure, and the gates do that only for a test whose process the
guard had stopped, which was not so here. One lead, not confirmed: the
helper sends "no request" to a second connection and then reads; a server
that closes a connection while bytes of the request are still unread
resets it, and a client that has not read the answer yet then gets the
reset and not the answer. If that is it, the helper has had it since M1,
and the new test only meets it more often. Say in the review request what
the cause was and how you know.

### Also

- `Cargo.toml`: take the feature `env` from `clap`. It is yours for this
  one line. A parser that reads the environment then no longer builds.
- The page of settings gains a section with the four texts of part 5 and
  when each is said, and the test of the page holds them too.

### Required tests of this round

21. An argument that begins with `=` is between single quotes.
22. Every line of test 18, and of 21, is read back by `sh`: what the shell
    hands on is what was given, argument for argument.
23. An argument with a character of bidirectional formatting gives the
    form of the command.
24. With the setting, the line has `--preserve-env=SATOROM_DATABASE_URL`;
    without it, it has not. In neither is a part of the address.
25. In the kinds of failure: a socket, the role of the command named by the
    address, a refused sign-in: the first text. Another role named: today's
    words.
26. Without a setting, a connection that cannot be had after the first has
    the fourth text; with a setting, today's words.
27. The three refusals of point 5, as processes; and no test of the
    workspace starts the program at an address that is no loopback address
    without a limit of files that refuses it.
28. The page of settings quotes the four texts of part 5 as the program
    says them.

Each is broken on purpose once, as before.

### Answers to the questions

They are in `questions.md`: 1, your way is right; 2, point 1 above; 3 (a),
point 4 above; 3 (b) stays as it is.

## After the second review (2027-01-01)

Round 2, on `db1ddcb`: **conditionally approved.** Points 1 to 5 and
"Also" are built as asked, and are closed: every gate passes on the
reviewer's computer, and the new lines were read back through `bash` and
`zsh` again, with and without the setting. Two things remain. Both are the
answers to questions 4 and 5, and neither is in what the program does for
an operator at a terminal. Where this section and those above differ, this
section holds.

### 7. Point 6 is replaced: no test chooses a port, and a failure says where

The cause of the reset is proven by nobody, not by the builder and not by
the reviewer. Point 6 asked for the cause before anything changes. It no
longer does.

What the reviewer adds to the builder's evidence. In run 52942301695 the
test that failed was the **first of the 29 to end**, before a test that
only runs one command to its end. So it failed at about its first
exchange, within about one start of the program, and not while it held 52
connections. That fits the weakness that the builder found: a listener
that is already there answers before the test's own program is up. It
does not fit the reviewer's lead, which the builder tried 3,000 times.
How often two tests can meet is an estimate of the reviewer and no
measurement: the system gives such a port at random out of some
thousands, so it is seldom, perhaps some runs in a thousand. Once in the
dozens of runs so far is then not strange, and is no proof either.

So the weakness is taken away where it begins, and the next failure of
these tests has to say what happened:

- **No test chooses a port.** `free_port` goes. The helper itself tells
  the program `--listen 127.0.0.1:0`, and reads from the system where its
  own process listens: the sockets of the process, each a link
  `socket:[N]` in `/proc/PID/fd`, and the row of `/proc/net/tcp` that has
  this N as its inode and the state `0A`, which is listening. Tried by the
  reviewer on 2027-01-01 with the program at the level `error`, where it
  writes nothing. Until the row is there the helper waits, with a limit.
  Where the program ends first, the failure says how it ended and what it
  wrote.
- **Every failure of a helper names its step**, and holds what the program
  has written so far and whether it still runs, or how it ended.
- **Every wait of a helper has a limit:** connecting, writing, and reading
  the log after the program was told to stop. A test that cannot end
  becomes a test that fails and says where.
- **Nothing is run again** because of any of this. A test is run again
  only where the guard had stopped its process, as today.

The helper then reads `/proc`, and since this unit what the program says
at a start depends on `/proc` as well. The file says that its tests need a
Unix system: it says Linux now, and its `cfg` says the same for the whole
file.

**The two runs that did not end.** They were seen in a copy of the tests
with another helper, while the guard paused the runs. A test whose process
was stopped during a run is run again, up to 30 times, and this test takes
about 9 s a run without the pauses: 12 minutes can pass so, and nothing is
stuck. So it is not shown that a test of the repository can hang, and not
shown that it cannot. The limits above answer both: after them no wait of
a helper is without an end. The run under a debugger is not needed for
this unit. Do not wait for it.

### 8. The log of a served site says the cause in words

Question 5. The builder was right to stop at the border of the crate.
These two lines of `satorom-web/src/app.rs` belong to the unit now:
`unreadable` and `readyz`.

Both write the same line, made in one place: the message
`the catalog cannot be read`, and a field `cause` with the words of the
cause and of each cause under it, joined by `: `. The last parts are words
of the database or of the system, so the whole is shown as rule 2 of the
README shows a text from outside: between quotation marks, with every
character that could move or hide text written out. For a site that sets
nothing, whose database is stopped:

```text
ERROR satorom_web::app: the catalog cannot be read cause="cannot connect to the database at the local socket in /var/run/postgresql. Is PostgreSQL installed, and does it run? Where the database of the site is somewhere else, SATOROM_DATABASE_URL names it: error connecting to server: No such file or directory (os error 2)"
```

The field `error` of today goes: it repeated the message. The page of
settings says this line where it says today that a served site does not
write these words.

Point 4 said that a site read the words of `StoreError::Connect` in its
log. It never did: the fault is this file's, and the builder found it.

### Required tests of this round

29. `Served::start` of a program that does not start, because it may open
    60 files: the failure holds the program's own words and how it ended,
    and comes within the limit of a step.
30. A step that fails names itself and holds the log: shown with a program
    that is ended under the helper.
31. The line of point 8, read by a test in `satorom-web`: from a page and
    from `/readyz`, with a cause that has a cause under it, and with a
    control character in the lowest one, which is written out.
32. The page of settings holds the line as the program writes it.

Each is broken on purpose once. And say in the review request that a
search finds no place left where a test takes a port and lets go of it
before a program has it.

### Evidence that the review request owes for this round

The two sites of the builder's own evidence of round 2 again, with the
server stopped while they serve: the two lines of the log.

### Not for this unit

A request that waits longer for a free connection of the pool than the
pool waits is told today that the program "cannot connect", with or
without a setting, and the database runs. The words for it are designed
with unit 07, which measures the site under more requests than it
answers. It is on the page of open questions as a known limit.

### Answers to the questions

They are in `questions.md`: 4, point 7 above; 5, point 8 above.

## After the third review (2027-01-01)

Round 3, on `3e3bea1`: **approved. The unit is complete.**

Points 7 and 8 are built as asked. Every gate passes on the reviewer's
computer; the process tests ran 15 more times on two cores, through
pauses of the guard, and each ended and passed; the line of the log was
broken once by the reviewer and a test failed for it.

What stays open, and is said here so that nobody takes it for closed:

- **The cause of the failure in run 52942301695 is not proven.** The
  weakness that fits it is gone: no test chooses a port any more. Where
  one of these tests fails again, its failure names the step, says whether
  the program still ran, and holds what the program wrote. That failure is
  then read before anything is changed.
- In this round the builder met a reset again, and this time the failure
  said where: the guard had stopped the run for longer than the 15
  seconds after which the program closes a connection that says nothing.
  The test was run again, as it is meant to be after a stop. This is not
  the failure of the build server, where nothing stops a run.
- What is kept for units 05 and 07 is in the README of this handoff.
