# Unit 003/03 — Knowing the state

**RFC.** RFC 003 (`rfcs/accepted/003-operate.md`), sections 5 ("Knowing the state", "An upgrade", "A backup"), 6, 7 and 9; ADR 0014; ADR 0015
**Requirements.** FR-703
**Depends on.** Unit 01, which is complete, and unit 02: what is published names the release that made it and the rules that read each source. It starts when the owner says so.

**This file was written before unit 02 was built.** It uses words and
functions of that unit as its file gives them. Before the unit is given
out, the architect reads this file again against unit 02 as it was built.

## Purpose

When the unit is done, an operator asks the program what the state of an
installation is, and gets an answer that cannot be taken for more than it
is.

- `satorom check` looks at an installation and says of each thing `ok`,
  `WRONG` with what to do, or `not checked` with the reason.
- `satorom publication status` says what is published, with one
  fingerprint of all of it. It is how a restored backup is compared with
  the site.
- `satorom db status` says of each migration what it does.
- Every connection to the database says which program holds it.

## Background

Read in the code, as it stands today:

- `crates/satorom/src/settings.rs` and `serving.rs`: the settings of unit
  01, and what `serve` looks at before it listens (`Start::check`).
- `crates/satorom-store/src/website.rs`, `pool`: what the website looks at
  in the database before it serves. Each check fails with words for an
  operator, some with the statements that mend it.
- `crates/satorom-store/src/connect.rs`: the first connection, and the
  words for each way in which it is refused. Every session is named
  `satorom` today.
- `crates/satorom-store/src/schema.rs`: how the migrations of a database
  stand against those of the program (`Difference`).
- `crates/satorom/src/database.rs`: what `db status` prints, and how a
  command prints the line that runs it as another user (`line_to_type`).
- `crates/satorom-web/src/app.rs`: `/healthz` answers `ok` whenever the
  program runs, and `/readyz` answers `ready` with the status 200 when the
  site can read its data, and `not ready` with 503 when it cannot.

**Three words, and no fourth.** A site that shows "not known" as "no"
misleads the person who reads it, and the platform does not do that on its
pages. Its own check does not either: what it could not look at is `not
checked`, never `ok` and never `WRONG`.

**Tried by hand on 2027-01-02,** in a container of the image that the gate
`db` uses (PostgreSQL 18.7 with PostGIS 3.7.0), thrown away afterwards,
with the three roles and both migrations. As the role of the website:

- `current_setting('server_version_num')` gave `180007`, and the table of
  extensions gave the version of PostGIS.
- The table of roles named the three roles, with whether each may sign in
  and whether it is an administrator.
- **The list of sessions showed the name of every other session of the
  database**, of the website's role and of the keeper's, each with its
  role. A session that was named `satorom 0.2.0 serve` was read so.
- A question about the rights of another role on a table of the records
  was refused, because the website's role may not use their schema. The
  check asks no such question.
- A date, a number with a fraction, a JSON value and a list of texts were
  written as text in the forms that part 5 relies on.

Not tried: PostgreSQL 17; the HTTP request of part 2; anything about the
backup.

## What changes

### 1. A session says which program holds it

Every connection that the program opens to the database is named
`satorom VERSION COMMAND`: the version of the program as `--version`
prints it, and the command as its help writes it, without arguments.

```text
satorom 0.2.0 serve
satorom 0.2.0 import apply
satorom 0.2.0 check
```

- The name is given where the pool is made, and the store gives it to the
  database as the name of the application. The store does not know the
  commands: it takes the words.
- The name is ASCII and at most 63 bytes, which is what the database
  keeps. A test holds that for every command.
- Every role of the database can read these names. They hold the version
  and the command, and nothing else: no argument, no path, no address.

### 2. `satorom check`

```sh
satorom check [--listen ADDRESS] [--reachable-from-other-machines]
```

It is run as the user of the website, connects as `satorom_web`, changes
nothing, and prints to the standard output. Its help says:

```text
Look at an installation and say what is wrong (role satorom_web).

Run it as the user of the website: it sees what the website sees.
  sudo -u satorom_web satorom check
It reads its settings as `serve` would. Where the service is given a
setting in its unit, give this command the same.
```

**The checks are a list in one place.** Each has a name, the group that
it is printed under, the checks that it needs, and the words of each of
its results. `check` runs every one in the order of the list and never
stops at one that fails. A check that needs one which did not end with
`ok` is `not checked`, with the reason of the check that it needs. Where
it needs several that did not end so, the reason is that of the first in
the order of the list. The names are for the code and the tests; they are
not printed.

| The check that is needed | The reason |
|---|---|
| `program`, as the user `root` | `the check was run as the user root` |
| `listens` | `where the service listens is not known` |
| `database address` | `the address of the database is not understood` |
| `reached` | `the database was not reached` |
| `tables` | `the tables are not those of this program` |
| `answers` | `no site answered` |

**The form.** A group is one line without indent. A result is the word at
two spaces of indent, then the words at column 16; every further line of
a result begins at column 16, and a name in a list or a line to type is
indented by two more. After the last group come an empty line, the line
of the count, an empty line, and the closing words. No line is broken by
the program: the breaks are part of the words, as they stand below.

**In the tables below,** a ` / ` between two pieces of words is where a
new line begins, and a value such as a version, a number, a name or a
time stands for whatever is found. The example of the RFC, in "Knowing
the state", shows a whole report.

**The count:**

| | |
|---|---|
| Everything is `ok` | `Nothing is wrong, and everything was looked at.` |
| Otherwise | `N things are wrong.` and `M things were not checked.`, each only where its number is not 0; `1 thing is wrong.`, `1 thing was not checked.` |

**The closing words,** always:

```text
This command does not look at the proxy, at the certificate, at whether a
backup can be restored, or at whether a copy of it is kept in a second
place. The guide says how.
```

**How it ends:** with success only when every line says `ok`. Otherwise
with the failure of every other command, and nothing on the standard
error stream but the log: what is wrong is in the report.

**A line that names a command of another role** is written by one
function. Where no setting names the database, it is `sudo -u ROLE
satorom …`. Where `SATOROM_DATABASE_URL` names it, the line is `satorom
…` and the sentence before it ends with `, as the role ROLE:`. The
address of the setting is never printed, and no line carries it.

#### Program

| Name | Result | Words |
|---|---|---|
| `program` | `ok` | `satorom 0.2.0, run as the user satorom_web` |
| | `WRONG`, as the user `root` | `satorom 0.2.0, run as the user root. The check sees what the website's` / `user sees, and root sees more. Run it as that user:` / `  sudo -u satorom_web satorom check` |
| | `not checked` | `satorom 0.2.0. Which user runs it could not be read: /proc/self/status` / `cannot be read` |

- The user is the effective user of the process, read as unit 01 reads
  it. Its name is the first entry with that number in `/etc/passwd`;
  where there is none, the words say `the user number N`.
- **As `root`, every other check is `not checked`.** Otherwise it would
  say of a backup that the website's user can read it, and of the
  database what only `root` gets.

#### Settings, as this command finds them

| Name | Result | Words |
|---|---|---|
| `listens` | `ok` | `listens at 127.0.0.1:8080, which only this machine reaches` |
| | `ok`, where other machines reach the address and the setting allows it | `listens at 0.0.0.0:8080, which other machines reach, as the setting` / `allows. The program speaks plain HTTP: what reaches it from outside` / `belongs behind a proxy with TLS` |
| | `WRONG`, where they reach it and no setting allows it | `would listen at 0.0.0.0:8080, and the service does not start so:` then the words of unit 01 for that refusal |
| | `WRONG`, a setting that is not understood | The words of unit 01 for that setting, as they are |
| `database address` | `ok` | `the database is the local socket in /var/run/postgresql` or `the database is the one that SATOROM_DATABASE_URL names` |
| | `WRONG` | The words of today for an address that is not understood. They do not show it |

The two checks use the functions of unit 01 and judge nothing by a rule
of their own.

#### Database

| Name | Needs | Result | Words |
|---|---|---|---|
| `reached` | `database address` | `ok` | `reached, as the role satorom_web` |
| | | `WRONG` | `not reached:` and the words of unit 01 for that failure, with the line to type where unit 01 gives one |
| `server` | `reached` | `ok` | `PostgreSQL 18.7 with PostGIS 3.7.0` |
| | | `not checked` | `PostgreSQL 19.1 with PostGIS 3.8.0. This release was tried with` / `PostgreSQL 18, and not with this one` |
| | | `WRONG`, without PostGIS | `PostgreSQL 18.7 without PostGIS. The guide says how the extension is` / `created` |
| `encoding` | `reached` | `ok` | `the database is encoded in UTF-8` |
| | | `WRONG` | The words of today |
| `three roles` | `reached` | `ok` | `the three roles are there, and none is an administrator of the` / `server` |
| | | `WRONG` | `there is no role NAME`, or `the role NAME may not sign in`, or `the role NAME is an administrator of the server (WHAT). The website's` / `role, the keeper and the owner of the tables are none`, one for each that is so |
| `rights of the website` | `reached` | `ok` | `the website's role can read what is published, and nothing else` |
| | | `WRONG` | The words of each of the four checks of `serve` that fails, each with its statements |
| `tables` | `reached` | `ok` | `the tables are those of this program: 2 migrations applied, none` / `waits` |
| | | `WRONG`, no migration applied | `the tables are not created. As the owner of the tables:` and the line of `db migrate` |
| | | `WRONG`, migrations wait | `1 migration waits:` / `  0002_rules_and_sources` / `The steps of an upgrade apply it, after a backup. The guide says how.` |
| | | `WRONG`, the database is newer, or a migration was changed | The words of today |

- **`server`.** The releases that this release was tried with are one
  list in the program, of major releases. Today it holds 18, which is
  what the gate `db` runs against. Unit 04 adds 17, and the refusal of
  an older server. A major release that is not in the list is `not
  checked`, whether it is older or newer.
- **`three roles`.** "An administrator" is what `serve` looks for in the
  website's role today, with the same words for `WHAT`. The check looks
  at all three roles.
- **`rights of the website`.** The four checks of `serve`: member of no
  role; can change nothing; no right on the records; can read what is
  published. Each is run, also after one has failed. `serve` goes on
  using the same four, in its order, and stops at the first.

#### What is published

All three need `tables`.

| Name | Result | Words |
|---|---|---|
| `published` | `ok` | `2 sources, 226 places` |
| | `WRONG` | `nothing is published. Import a dataset:` and the line of `import apply MANIFEST DATA`; then `A source that was withdrawn is named by:` and the line of `source list` |
| `made by` | `ok` | `made by satorom 0.2.0, which is this program` |
| | `WRONG`, another version | `made by satorom 0.1.5, and this program is satorom 0.2.0. An upgrade` / `has left out a step. Make the publication again:` and the line of `publication rebuild` |
| | `WRONG`, none | `which release made it is not on record: a program of another version` / `has written part of it, or an upgrade has left out a step. Make the` / `publication again:` and the line |
| | `not checked` | `nothing is published` |
| `rules` | `ok` | `every source was read by the rules that this program has` |
| | `WRONG`, older rules | `1 source was read by older rules than this program has:` / `  koto-city-public-toilets (file 9a0b17…)` / `Import its file again, with its manifest:` and the line of `import apply MANIFEST DATA` |
| | `WRONG`, newer rules or a layout that the program does not have | `1 source was read by a newer program than this one:` / `  koto-city-public-toilets` / `This program is older than the one that filled the database. Put the` / `newer program in place` |
| | `not checked` | `nothing is published` |

- The fingerprint of a file is printed whole, 64 digits. It is shortened
  here. Sources are in the order of their keys, all of them.
- Where sources of both kinds are found, both blocks are printed under
  one `WRONG`.
- The numbers of the program's rules come from the import, as in `source
  list` of unit 02, and the comparison is the same function.

#### The website

| Name | Needs | Result | Words |
|---|---|---|---|
| `answers` | `listens` | `ok` | `answers at http://127.0.0.1:8080/, and can read its data` |
| | | `WRONG`, the status 503 with `not ready` | `answers at http://127.0.0.1:8080/, and says that it cannot read its` / `data. Its log says why:` / `  sudo journalctl -u satorom` |
| | | `WRONG`, no connection, or no answer in 5 seconds | `nothing answers at http://127.0.0.1:8080/. Is the service started?` / `  systemctl status satorom` / `Where the service is given another address in its unit, give this` / `command the same, with --listen` |
| | | `WRONG`, any other answer | `what answers at http://127.0.0.1:8080/ is not this program` |
| `service` | `answers`, `reached` | `ok` | `the service that is connected to this database is satorom 0.2.0,` / `which is this program` |
| | | `WRONG`, another program | `the service that is connected to this database is satorom 0.1.5, and` / `this program is satorom 0.2.0. The service was not started again` / `after the program was replaced:` / `  sudo systemctl restart satorom` |
| | | `WRONG`, none | `a site answers, and no service of satorom is connected to this` / `database. What answers reads another database, or this command was` / `given another than the service` |

- **`answers`.** One request, `GET /readyz`, over plain HTTP to the
  address of `listens`, with a limit of 5 seconds for all of it and of
  1,024 bytes for what is read of the answer. Where the address is the
  one that stands for every address of the machine, the request goes to
  the machine itself, in the same family of addresses. It follows no
  redirect and sends nothing but the request. `ok` is the status 200
  with the body `ready` and a line feed, and nothing else is.
- It is made with the HTTP library that the program has already, with
  its part for a client turned on. No other crate is added.
- **`service`.** After `answers`, so that the service has used a
  connection: the names of the sessions of this database that the role
  `satorom_web` holds, but for the session of the check. Those that end
  in ` serve`, and those named `satorom` alone, which is how every
  program before this unit names its sessions, are the service's.

| What is found | Result |
|---|---|
| Every such session is named `satorom VERSION serve` with the version of this program | `ok` |
| One is named otherwise | `WRONG`, another program. A session named `satorom` alone is printed as `a satorom that does not say its version`. Where several versions are found, each is named |
| None | `WRONG`, none |

  What this shows is that a service of this program is connected to this
  database, and that a site answers at the address. It does not show that
  the two are one process, and the words do not say so.

#### The backup

The folder is `/var/backups/satorom`. A backup is a regular file in it
whose name begins with `satorom-` and ends with `.dump`. Nothing else in
the folder is counted, and a link is followed nowhere. Unit 05 makes the
timer that writes such files, under another name until each is whole.
There is no setting for the folder.

| Name | Result | Words |
|---|---|---|
| `newest backup` | `ok` | `the newest of 12 is of 2027-01-02 03:10 +09:00, 15 hours ago, in` / `/var/backups/satorom` |
| | `WRONG`, older than two days | `the newest of 12 is of 2026-12-29 03:10 +09:00, 4 days ago, in` / `/var/backups/satorom. One is made every day:` / `  systemctl status satorom-backup.timer satorom-backup.service` |
| | `WRONG`, empty | `the newest, of 2027-01-02 03:10 +09:00, is an empty file:` and the same line |
| | `WRONG`, none | `the folder /var/backups/satorom holds no backup:` and the same line |
| | `not checked`, no folder | `there is no folder /var/backups/satorom. A backup that is made another` / `way is not looked at` |
| | `not checked`, it cannot be listed | `this user may not list the folder /var/backups/satorom. The guide gives` / `the user of the website that right` |
| `backups are closed` | `ok` | `the website's user can read none of them` |
| | `WRONG` | `the website's user can read 3 of them. A backup holds the records,` / `which the website may not read. The guide says how the folder is set` / `up` |
| | `not checked` | `there is no backup to look at` |

- The time of a backup is when its file was last written. "Two days" is
  48 hours by the clock of the machine. A time is printed as in unit 02.
  The age is in whole hours below 48 hours and in whole days from there,
  rounded down: `less than an hour ago`, `1 hour ago`, `47 hours ago`, `2
  days ago`. A file of the future is `ok`, and in the place of its age
  the words say `which is in the future by the clock of this machine`.
- **The function that runs the list takes the folder and the time of
  now.** The program gives it the one folder and the clock of the
  machine, and nothing that an operator can set reaches either.
- **`backups are closed`** opens each backup for reading, reads nothing
  of it, and closes it. Where that succeeds, the user can read it.
- `backups are closed` needs a list with a backup in it, and nothing of
  `newest backup` beyond that: it is run when the newest is too old.

### 3. What `serve` shares with the check

The store gives each thing that the check looks at in the database as a
function of its own, which answers with a fact or with the failure that
`serve` would stop at. The way into the store that `serve` uses is made of
the same functions. No rule is written twice, and a test holds that the two
agree (test 9).

The check holds one connection, and uses it for every question.

### 4. `satorom publication status`

It connects as `satorom_web`, reads everything in one transaction that
sees one state of the database, and prints:

```text
2 sources, 226 places in 3 areas. The newest edition is of 2026-10-01.
Made by satorom 0.2.0.

koto-city-public-toilets     214 places, edition of 2026-10-01
mihon-city-public-toilets     12 places, edition of 2026-04-01

Fingerprint of everything that is published:
  FINGERPRINT
Two databases that publish the same have the same fingerprint. Which
release made the publication is no part of it.
```

- The sources are in the order of their keys, with the keys padded to the
  longest and the numbers to the longest.
- `1 source`, `1 place`, `1 area`.
- The second line is `Which release made it is not on record.` where the
  table names none.
- Without a source, the first two lines and the block of sources are one
  line, `Nothing is published.`, and the fingerprint follows: nothing
  has one too.
- It ends with success whenever it could read.

### 5. The fingerprint of the publication

A SHA-256, in 64 hexadecimal digits, over a sequence of fields. It is
made in the program, in one module that holds the whole form.

**A field** is one byte, then nothing more for a value that is absent
(the byte 0), or for a value that is there (the byte 1) the number of its
bytes as 8 bytes with the highest first, and then its bytes in UTF-8.

**The sequence:** the field `satorom publication 1`; then for each table
in the order below the field of its name, the field of the number of its
rows in decimal digits, and every row in the order given, each with its
columns in the order given.

| Table | Order | Columns |
|---|---|---|
| `pub.source` | `slug` | `slug`, `kind`, `title`, `publisher`, `license`, `attribution`, `url`, `as_of`, `places`, `layout`, `reading_rules`, `file_fingerprint` |
| `pub.area` | `code` | `code`, `name`, `places` |
| `pub.place` | `id` | `id`, `kind`, `name_ja`, `name_kana`, `name_en`, `area_code`, `address`, `whereabouts`, `lon`, `lat`, `sort_key` |
| `pub.condition` | `place_id`, `attribute` | `place_id`, `attribute`, `value`, `agreement`, `last_confirmed_on`, `fresh_until`, `supporting_sources`, `methods`, `differences` |
| `pub.place_source` | `place_id`, `source_slug` | `place_id`, `source_slug`, `position` |

**A value** is written so that no setting of a session changes it:

| Kind of column | Written as |
|---|---|
| Text, and the code of an area | As it is. A text is ordered by its bytes (`COLLATE "C"`) |
| An identifier | Its 36 characters, in lower case |
| A whole number | Decimal digits |
| A date | `YYYY-MM-DD`, asked for in that form |
| `lon`, `lat` | The 16 hexadecimal digits of the 64 bits of the number |
| A JSON value, and a list of texts | As the database writes it as text |

- `pub.made_by` is no part of it: two programs that publish the same
  have the same fingerprint.
- **A column that a later migration adds to `pub` is added to the form,**
  and the first field gets the next number. A test holds that every
  column of every table of `pub` but `pub.made_by` is in the form, so
  none can be left out unseen (test 13).
- The rows are read as a stream, and the program holds no table in its
  memory.

### 6. `satorom db status`

Every migration in the list of the program carries one sentence that says
what it does to a site, for an operator. A test holds that each has one,
that it ends with a full stop, and that it is at most 240 characters.

| Migration | Sentence |
|---|---|
| `0001_schema` | `Creates the tables: the records, what is published from them, and the rights of the three roles.` |
| `0002_rules_and_sources` | `Records for every batch the layout and the rules that read it, adds the record of whether a source is published, and lets the publication name the release that made it. What the site shows stays as it is.` |

`db status` prints the sentence under each migration that waits, at four
spaces of indent, and says before the command what the steps of an
upgrade say:

```text
0001_schema                    applied
0002_rules_and_sources         waits
    Records for every batch the layout and the rules that read it, adds the
    record of whether a source is published, and lets the publication name
    the release that made it. What the site shows stays as it is.

Migrations that wait: 1. Make a backup first. Then run `satorom db migrate`.
```

The sentence is broken at the last space before column 80. Where no
migration is applied yet, the last line is as today: there is nothing to
back up.

## What does not change

- What `serve` looks at before it starts, in which order, and what it
  says.
- `/healthz` and `/readyz`, and every page. The website tells nobody its
  version.
- The rights of the three roles.
- The settings, and their page, but for the two arguments that `check`
  takes.
- That `db status` ends with a failure while a migration waits.

## Required tests

Each rule is broken once, and the review request names the test that
fails.

**Without a database:**

1. The form of the report: from a list of results that the test gives,
   the text, with every indent, the count in each of its forms, and the
   closing words.
2. **Needs:** for every check of the list, with each check that it needs
   ended as `WRONG` and as `not checked` in turn, it is `not checked`
   with its reason. As `root`, every check but `program`.
3. Every row of every table of part 2 whose result is decided by a
   function of facts: the words, from the facts that the test gives.
   Among them each row of `service`, `rules`, `made by`, `newest backup`
   with the ages at 47 hours, 48 hours and 49 hours, and the name of a
   user that `/etc/passwd` does not have.
4. The line that names a command of another role, with and without the
   setting; the address of the setting is in no output of the check, with
   a password in it.
5. The name of a session, for every command: its form, ASCII, 63 bytes
   at most.
6. The field and the sequence of part 5, for a publication that the test
   writes out: the bytes, and the fingerprint as 64 digits that stand in
   the test.
7. The sentence of every migration, and the text of `db status` with one
   that waits.

**With a database** (the gate `db`):

8. A session of each way into the store is named as part 1 says, as the
   list of sessions shows it to the website's role.
9. **The check and `serve` agree:** each fault that `serve` refuses at
   its start today is `WRONG` in the check, in the line of that fault and
   with the words of `serve`, and the checks that do not need that line
   are run. And `serve` starts against every database of these tests for
   which `encoding`, `three roles`, `rights of the website` and `tables`
   are `ok`.
10. `three roles`: a role that is missing, one that may not sign in, and
    a keeper that is an administrator.
11. `published`, `made by` and `rules` against a database, for each row
    of their table; with unit 02's ways of bringing each about.
12. `service`: with a session of the website's role named for this
    version, for another, as `satorom` alone, with two versions, and
    with none.
13. **The fingerprint:** every column of `pub` but those of `pub.made_by`
    is in the form. Two databases that were filled in another order have
    the same one. It changes with each single value of each column, and
    with `absent` against the empty text. It is the same under another
    `DateStyle` and another `extra_float_digits` of the session. `pub.made_by`
    does not change it.
14. `publication status`: the text in each case of part 4, and that a
    change of the publication while it reads is not seen in part.

**The program:**

15. `check` as the built program, against a site that is served: every
    line outside the group of the backup, and the count. Then one fault
    at a time, each with its line and the count: the website stopped; a
    listener that answers something else; one that answers nothing, which
    ends within the limit; `/readyz` with 503; the database stopped, with
    every line that needs it `not checked`. The test states nothing about
    the group of the backup, which is the machine's.
16. The function that runs the list, with a folder that the test makes
    and a time that the test gives: each row of the two tables of the
    backup. With everything `ok` it ends with success, and with one `not
    checked` it does not. That the built program ends with success is
    shown first by the gate `install` of unit 05: say so in the review
    request.
17. `check` changes nothing: the database, as the owner sees it, is the
    same before and after, and so is the folder.
18. The help of `check` and of `publication status`.

## Required documentation

- `CHANGELOG.md`, under "Unreleased": the two commands; that sessions of
  the database are named; the new words of `db status`.
- `docs/src/guide/running.md`: the two commands, what each line of the
  check means, what it never looks at; the sentence about the settings of
  the service and those of the check.
- `docs/src/reference/settings.md`: that `check` takes the two arguments
  and the variables of `serve`.
- The help of each command.

The pages under `docs/src/design/` and `docs/src/project/` are the
architect's. Name in your review request each sentence there that the
unit made untrue: the page of networking on the two addresses of health,
the roles and their rights, the state of FR-703, and what else you find.

## Acceptance criteria

1. Every required test exists, passes, and fails when its rule is broken.
2. Every gate passes on the commit that is handed in, on the developer's
   machine and on the build server.
3. Every line of part 2 can be brought about by hand, with the command
   that the review request gives for it.
4. No check says `ok` for what it did not look at, and the review request
   says for each `ok` what was looked at.
5. The check changes nothing and prints no secret.
6. The website answers no request differently than before this unit.

## Prohibited shortcuts

- A fourth word, or a line without one of the three.
- `ok` where something could not be read. `WRONG` where something could
  not be read.
- A rule of `serve` written a second time for the check.
- A setting, an argument or a variable for the folder of the backups, or
  one that leaves a check out.
- Telling the version over HTTP, in a header, a page or an address of
  health.
- Reading a backup, or the list of processes of the machine.
- Running `sudo`, `systemctl` or anything else from the program. The
  program prints the line; the operator types it.
- A new crate. A part of a crate that the program has is turned on where
  this file says so.
- The address of the database in any output.
- Changing a test of today so that it passes, but for the tests that state
  the behavior which this unit changes on purpose: name each of those in
  the review request.

## Boundaries in the code

- `crates/satorom`: a module for the check and its list, one for its
  words, `main.rs`, `database.rs` for the names of sessions, the two
  commands and `db status`; the tests.
- `crates/satorom-store`: `connect.rs` for the name of a session,
  `website.rs` for the functions that `serve` and the check share, a
  module for the fingerprint and what `publication status` reads,
  `schema.rs` for the sentences; the helpers of the tests.
- `crates/satorom/Cargo.toml`: the part for a client of the HTTP library.
- The pages that "Required documentation" names.
- Not: `crates/satorom-web`, `crates/satorom-import`,
  `crates/satorom-domain`, the migrations, the workflows, the gates,
  `tools/`.

## Compatibility

- A program before this unit names its sessions `satorom`. The check
  reads that as an older program, and says so.
- `db status` prints more than before. Its first two columns are as they
  were.
- Nothing that a visitor sees changes.

## Security

- **The check prints what an operator may know and nothing else.** It
  runs as the user of the website and reads what that user may read. It
  never prints the address of the database, which can hold a password.
- **The names of sessions** are readable by every role of the database:
  the three roles, and the administrators of the server. They tell the
  version to nobody who does not have a way into the database already.
- **The request of `answers`** goes to the address that the check was
  given, over plain HTTP. An operator who gives it an address of another
  machine makes the program send one request there. It sends no header
  of its own making and follows no redirect, and what comes back is
  compared and never printed.
- **The folder of the backups** can be listed by the user of the website.
  That shows the names and the times of the files, and nothing of what
  they hold. That the files themselves are closed is what `backups are
  closed` looks at.
- What a source is named, and the name of a user from `/etc/passwd`, are
  printed to a terminal. A character that a terminal acts on is written
  out, as unit 01 does for a value of a setting.

## Known risks, and what was not tried

- **Whether the service holds a connection when the check looks** was not
  tried. The pool keeps a connection after it was used, and `/readyz`
  uses one. Where the database has closed it since, `service` would say
  `none` for a service that is right. Try it first: a service that has
  answered `/readyz`, looked at one second and one minute later.
- **PostgreSQL 17** was not tried: that the list of sessions shows the
  names of the sessions of another role there too. Unit 04 runs the
  tests there.
- **The HTTP request** was not tried with the library. If its part for a
  client cannot do one request over a connection of the program's own
  making without another crate, stop and ask.
- **The fingerprint of 100,000 places** was not measured. Unit 07
  measures it. Say in the review request how long it takes for the
  largest set that the tests have.
- **The check and the service can have other settings.** The words say
  so in three places. Nothing can hold it.
- **The folder of the backups and its rights** are set up by unit 05.
  Until then the check is tried with folders that the tests make, and no
  test sees the built program end with success.
- **Where `/proc/self/status` cannot be read,** the check does not know
  whether it runs as `root`, and goes on. As `root` it would then say of
  the backups what is true of `root` only.
- The words of part 2 were not seen in a terminal by anybody.

## Evidence that the review request owes

- The commit, and for each gate what was run and how it ended.
- For each required test: its name, and how its rule was broken to see it
  fail.
- **For each row of each table of part 2:** the command that brings it
  about, and the report as it was printed.
- For each `ok` of part 2: what the program looked at to say it.
- What the first risk showed.
- The tests of today that were changed, each with the reason.
- What was not run.

## When to stop and ask

- A check cannot be `ok` without looking at less than its words say.
- The list of sessions does not show what part 2 needs, on a server that
  the gates run.
- A rule of `serve` cannot be shared with the check without changing
  what `serve` says or in which order.
- The HTTP request needs another crate.
- A line of this file reads wrongly when you see it in a terminal.
- You find that something outside this unit has to change.
