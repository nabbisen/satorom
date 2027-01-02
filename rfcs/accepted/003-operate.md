# RFC 003 — Operate

**Status.** Accepted (2026-12-31)
**Tracks.** Milestone M3 of the roadmap: requirements FR-501, FR-701 to FR-709, QR-R3 to QR-R5 and QR-S7 ([Requirements](../../docs/src/project/requirements.md)).
**Touches.** The program and the store; a new gate; the build server, which gains a workflow that builds a release; the guides of the book; two decision records.

**Accepted** by the owner on 2026-12-31, as proposed, with the five points
of section 13. The owner asked that each point be held against what the
project wants of a design before anything is built. Nine points did not
hold, and are corrected in this text: section 13 lists them.

## 1. Problem and motivation

M1 ends with a program that its authors can run. An operator has to build
it from source, create three database roles with three passwords, write a
proxy configuration alone, and has no way to find out what is wrong when
the site does not answer. Nothing says how to back a site up, how to bring
it to the next release, or how to take wrong information off its pages.

The platform is for a community group with one person who looks after a
server beside other work. If only its authors can run a site, there will be
no sites. And a site that was set up by guessing is a site that nobody has
tested: the faults of M1 that mattered most were found by using the program
as its guide says, and then wrongly.

Two things that M1 left open become urgent with the first release. A site
has data that outlives the program that read it, and M1 has no way to bring
a correction of how files are read to that data. And an operator who finds wrong
information on a site can only make the whole database again.

## 2. Goals

1. One person installs a site from the guide, on an empty machine, without
   reading the source, and it shows a municipality's data over HTTPS.
2. A site of the supported way needs no setting and holds no secret.
3. The program says what is wrong with an installation, in plain words, and
   what to do.
4. A release can be verified by somebody who did not make it.
5. A site of every released version is brought to the newest with its data,
   and a backup is restored: both are tried in the gates, not hoped for.
6. An operator takes a source off the public pages with one command, and a
   correction of how files are read reaches a site.
7. What the guide says is what the gates run.

## 3. Non-goals

- Running many sites as a service, or a site on more than one machine.
- Containers as the supported way, and orchestration of them.
- A package of the system, and an installer.
- An upgrade without stopping the site.
- Anything that concerns personal data in operation: encryption of backups,
  deletion from them, the procedure for a leak. A site of M3 holds open
  data only. That is M7.
- Deleting a source from the record. M3 takes it off the public pages.
- Accounts for operators, and a page for administration.
- The program built for Windows or macOS as a way to run a site.

## 4. Scope

Nine units. Seven are built by the development team and two are the
architect's.

| Unit | Delivers | Requirements |
|---|---|---|
| 01 | Nothing to set: the database found at the local socket, the role taken from the command, plain words when the wrong user runs a command; a wrong setting named as it was given; no listening where other machines reach the program unless it is told so, and none as `root`; the bound of connections fitted to the files it may open; the reference of settings | FR-704, QR-S7 |
| 02 | Reading again, and sources: the rules by which a layout is read get a number, the first change of the tables after a release, what is published names the release that made it; `satorom source list`, `withdraw` and `republish` | FR-708, FR-709 |
| 03 | Knowing the state: `satorom check`, `satorom publication status`, and `db status` that says what a waiting change does | FR-703 |
| 04 | Two releases of PostgreSQL in the gate `db`; the upgrade from every released version as a part of that gate | FR-705 |
| 05 | The service and the proxy: the unit, the configuration of the proxy and of the log, the pages that the proxy answers with; a gate `install` that follows the guide on the supported system, through to a restored backup | FR-701, FR-706, QR-R5 |
| 06 | Releases that can be trusted: the build server builds the archives for both kinds of machine, with checksums, a list of contents and a signed statement of where they were built; the procedure, rehearsed | FR-702 |
| 07 | Capacity: the size of a page as a test; the times of answering, measured with 100,000 places on the reference machine | QR-R3, QR-R4 |
| 08 | The operator's guide, in English and in Japanese; the threat model of the deployment; the pages on privacy, networking and operations (architect) | FR-501, FR-707 |
| 09 | The trial: somebody who did not write the guide installs a site from it. Then the release (architect, with a person whom the owner finds) | — |

Units 02 and 04 need release 0.1.0 to exist: the first change of the tables
after a release, and the upgrade from one, cannot be built before there is
one. Units 03 and 05 need unit 02. Units 01 and 06 need nothing, and unit
07 measures the program as unit 06 builds it.

## 5. Behavior that people see

### An installation

The supported way is [ADR 0014](../../docs/src/adr/0014-one-machine-and-no-password.md):
Debian's stable release, its PostgreSQL and its nginx, three system users
named like the three database roles, and no password. The guide leads from
an empty machine to a site in these steps, each a few commands:

1. install the packages of the system;
2. fetch the archive of the release, verify it, and copy its files to their
   places;
3. create the three users, the three roles and the database;
4. create the tables;
5. import a dataset;
6. start the service;
7. put the proxy in front, with a certificate;
8. run the check;
9. set up the daily backup.

Every command of the guide is run by the gate `install`, taken from the
text of the guide itself. A step that the gate cannot run, such as getting
a certificate for a real name, is marked as such in the guide.

### Nothing to set

| Setting | Given as | Without it |
|---|---|---|
| Where to listen | `--listen`, `SATOROM_LISTEN` | `127.0.0.1:8080` |
| That other machines may reach the program | `--reachable-from-other-machines`, `SATOROM_REACHABLE_FROM_OTHER_MACHINES` with `yes` or `no` | They may not |
| How much is logged | `--log`, `SATOROM_LOG` | `info` |
| The database | `SATOROM_DATABASE_URL` | The local socket in `/var/run/postgresql`, the database `satorom` |

- **The role is taken from the command.** `serve` connects as
  `satorom_web`; `import apply`, `publication rebuild` and the commands of
  `source` as `satorom_keeper`; `db` as `satorom_owner`. An address that
  names a user is taken as it is, as today, and a command still refuses a
  role that is not its own.
- **A command that the database refuses for the user who ran it** says
  which user to run it as, with the whole line to type. It does not show
  the database's own words alone.
- **A wrong setting is named as it was given**: `SATOROM_LOG` when it came
  from the environment, `--log` when it was an argument.
- **Where other machines can reach the address, the program does not
  start**, unless it is told that they may. The message says why, and names
  the setting. With the setting it starts with the warning of today. This
  holds for `serve` and for `demo`. The variable takes `yes` or `no` and
  nothing else: another value is refused, and is not read as either.
- **The program does not listen as `root`.** `serve` and `demo` do not
  start as that user, and say which user to run them as. There is no
  setting that allows it.
- **The program holds as many connections as it may open files for**, 256
  at most. When the limit of the system leaves room for fewer, it says so
  at start, with the number. When it leaves room for fewer than 16, the
  program does not start, and says how the limit is raised.
- One page of the book lists every setting, its forms, its default, and
  each message that refuses it.

### Knowing the state

`satorom check` looks at an installation and prints one line for each
thing, with one of three words: `ok`; `WRONG`, with what to do in plain
words and the line to type where there is one; or `not checked`, with the
reason. It is run as the user of the website.

```text
Program
  ok           satorom 0.2.0, run as the user satorom_web
Settings, as this command finds them
  ok           listens at 127.0.0.1:8080, which only this machine reaches
  ok           the database is the local socket in /var/run/postgresql
Database
  ok           reached, as the role satorom_web
  ok           PostgreSQL 17.12 with PostGIS 3.5.2
  ok           the database is encoded in UTF-8
  ok           the three roles are there, and none is an administrator of
               the server
  ok           the website's role can read what is published, and nothing
               else
  ok           the tables are those of this program: 2 migrations applied,
               none waits
What is published
  ok           2 sources, 226 places
  ok           made by satorom 0.2.0, which is this program
  WRONG        1 source was read by older rules than this program has:
                 koto-city-public-toilets (file 9a0b17…)
               Import its file again, with its manifest:
                 sudo -u satorom_keeper satorom import apply MANIFEST DATA
The website
  ok           answers at http://127.0.0.1:8080/, and can read its data
  ok           the service that is connected to this database is
               satorom 0.2.0, which is this program
The backup
  not checked  there is no folder /var/backups/satorom. A backup that is
               made another way is not looked at.
  not checked  there is no backup to look at

1 thing is wrong. 2 things were not checked.

This command does not look at the proxy, at the certificate, at whether a
backup can be restored, or at whether a copy of it is kept in a second
place. The guide says how.
```

- It ends with 0 only when every line says `ok`.
- **What it could not look at is `not checked`, and never `ok`.** It is not
  `WRONG` either: the platform does not show "not known" as "no" on its
  pages, and its own check does not send an operator after a fault that
  nobody saw. When the database is not reached, that one line is `WRONG`,
  and every line that needed the database is `not checked` and says so.
- A server of PostgreSQL that is newer than those the release was tried
  with is `not checked`, with the releases that were tried.
- It says each time what it never looks at, so that "nothing is wrong" is
  not read as "the public reaches the site".
- It looks at the folder of the backups and says of when the newest is. A
  newest backup that is older than two days is `WRONG`.
- A backup that the user of the website can read is `WRONG`: it holds the
  records, which the website may not read.
- It says which release made what is published. When that is not the
  program that checks, an upgrade has left out a step, and the line is
  `WRONG` with the command that makes the publication again.
- **It says whether the service that runs is the program that checks.** A
  service that was not started again after the program was replaced goes
  on being the older program, and every other line would say `ok`.
- **Its settings are its own.** It reads its arguments and its environment
  as `serve` would, and the service has its settings from its unit. The
  heading says so, and where nothing answers the line says to give the
  check what the service is given. An installation by the guide sets
  nothing, and then both are the same.
- It changes nothing, and it prints no secret.

`satorom publication status` says what is published: the sources, the
number of places and areas, the date of the newest edition, and one
fingerprint of all of it. It is run as the user of the website, like the
check: it reads what the website reads. Two databases that publish the same have the same
fingerprint. It is how a restored backup is compared with the site.

`satorom db status` says of each change that waits what it does, in a
sentence that the change itself carries.

### Sources

```sh
satorom source list
satorom source withdraw SLUG --reason TEXT
satorom source republish SLUG --reason TEXT
```

- `list` names every source: through which edition it speaks, by which
  rules that edition was read, and whether it is withdrawn, since when and
  for which reason. A source whose file was read by older rules than the
  program has is marked, with the fingerprint of the file.
- `withdraw` takes everything of a source off the public pages at once. Its
  places answer like places that do not exist. The record keeps all of it,
  and the reason. While a source is withdrawn, importing an edition of it
  stores the edition and publishes nothing, and the command says so.
- `republish` ends the withdrawal: the source is published again, as its
  newest edition describes it. The word is not "restore", which in the
  guide means bringing a backup back.
- Both need a reason, and the record keeps it for good. It is not shown on
  the public pages. The help of the commands says not to name a person in
  it.
- A source that is withdrawn already, or published already, is left as it
  is: the command says so, records nothing, and ends with success.
- **A program does not import into a database that a newer program has
  filled**: where a batch on record was read by newer rules of a layout
  than the program has, it stores no file of that layout and says why.
  Otherwise an older program would take a correction back without a word.
- `import apply` reads a file in again, as a new batch, when the batch on
  record was read by older rules
  ([ADR 0015](../../docs/src/adr/0015-a-batch-names-the-rules-that-read-it.md)).

### A release

A release has, for each kind of machine, one archive:

```text
satorom-0.2.0-linux-x86_64.tar.gz
satorom-0.2.0-linux-aarch64.tar.gz
SHA256SUMS
satorom-0.2.0-linux-x86_64.spdx.json
satorom-0.2.0-linux-aarch64.spdx.json
```

The number in these names is an example: a release gets the next number
when it is made (section 13).

An archive holds the program, the license and the notice of the project,
the licenses of everything that the program is built from, the unit of the
service, the
configuration of the proxy and of the log, the pages of the proxy, and a
short text that names the guide. The program is one file that needs no
library of the system.

Whoever downloads an archive verifies it with two commands, which the guide
gives: the checksum, and the statement, signed by the build server and kept
in a public log, that this file was built by the workflow of this
repository from the commit of the tag. The second command names the
repository, the workflow of releases and the tag: a statement of another
workflow of the repository, or for a branch, does not pass.

### An upgrade

Stop the service; make a backup; put the new program in place; `db
migrate`; `publication rebuild`; start the service; `check`. The check
names every file that has to be imported again, and it says so when the
publication was not made again. A change of the tables only goes forward:
going back is restoring the backup.

### A backup

The system's own tools make it: `pg_dump` of the one database, once a day,
by a timer of the system, into the folder `/var/backups/satorom`, as
files that only the user who makes them can read, kept for 35 days, and
copied to a second place by the operator's means. The user of the website
may list the folder, so that the check can say of when the newest is, and
nobody else may. The check says of when the newest backup is. Nothing
tells an operator that a backup failed unless somebody runs the check: the
guide says to run it every week, and a site of M3 has no other alarm.
Restoring is the steps of an installation with
`pg_restore` in the place of creating the tables and importing.
`publication status` shows the same fingerprint on both.

### In front

The reference configuration of nginx is what ADR 0014 says: TLS, the header
for strict transport, limits of rate, size and time, no log of requests,
only the name of the site, the two addresses of health not published, and
pages in the language of the address for when the program is down (502,
503, 504) and for when a limit is reached (429). Those pages say what
happened and what to do, in the three languages, and pass the audit.

## 6. Architecture and design

**Settings (unit 01).** One place in the program turns the environment and
the arguments into settings, and keeps for each where it came from. The
default of the database is an address like any other. The limit of open
files is read from what the system says about the process; where the system
does not say, the program holds 256 connections and says that it could not
look.

**The rules of reading, and their number (unit 02).** The rules by which
the program reads a layout have a number, which is 1 at release 0.1.0. What
the program reads from a set of files is kept in the repository as text,
beside the number. A test reads the files and holds the result against that
text: when what is read changes and the number does not, the test fails and
says to raise it. The word is "rules" and not "reading": a reading is one
time that a batch was read in, and has a number of its own.

**The state of an installation (unit 03).** The checks are a list in the
program, each with a name, what it looks at, and the words for its result.
`check` runs them in order and never stops at the first that fails; a
check that needs what an earlier one did not find is `not checked`. The
fingerprint of the publication is a SHA-256 over every published row, in an
order and a form that are fixed in one place and tested. Which release
made the publication is not a part of it.

**Every connection to the database says which program holds it**: the
name of the session is `satorom`, the version and the command, as in
`satorom 0.2.0 serve`. The check reads the names of the sessions of the
website's role, and so learns which program the service is without the
website telling anybody its version. Whoever looks after the database
sees by the same names which command holds a lock.

**Two releases of PostgreSQL (unit 04).** The gate `db` runs once against
PostgreSQL 17 with PostGIS 3.5, which the supported system ships, and once
against the newest that the project has tried, today PostgreSQL 18 with
PostGIS 3.7. The program refuses a server older than 17.

**The upgrade (unit 04).** At each release, a database that the released
program filled from the example files is kept in the repository as a dump.
The gate restores each of them into an empty database, applies the changes
of today's program, makes the publication again, and compares what is
published with what today's program publishes from the same files. A
difference is either a fault or a change of the rules of reading, and then
their number has risen.

**Which release made the publication (units 02 and 03).** Whatever makes
the publication as a whole writes the version of the program beside it. The
website's role can read that, and nothing but the check uses it.

**The reference files (unit 05).** They live in the repository, under one
folder, and the archive takes them from there. The service is
`satorom.service`; the backup is `satorom-backup.service`, started by
`satorom-backup.timer`. The unit of the service runs
the program as `satorom_web`, restarts it when it fails, gives it 30
seconds to end, lets it reach the network of the machine itself only, and
takes from it every right of the system that it does not need. Its log goes
to a journal of its own, which is kept for 30 days. The pages of the proxy
are made by the program, from its own catalogs of messages, with `satorom
proxy-pages DIRECTORY`, so that they are in step with the site.

**The gate `install` (unit 05).** It starts a container of the supported
system with systemd as its first process, and runs the commands of the
guide in it, in order, with a certificate made for the test. Then it asks
the site through the proxy for what the reference configuration promises,
takes a backup, restores it into an empty database, compares the
fingerprints, and upgrades from the newest released archive. The container
may make namespaces of its own, because the protections of the service are
made of them.

**Release builds (unit 06).** A workflow starts when a tag of a version is
pushed. It refuses to build unless the tag is on `main`, names the version
of the workspace, carries a signature that GitHub has verified, and the
gates have passed for its commit. It has two parts that are kept apart. The
part that builds runs the build tool, and with it code of everything that
the program is built from: it may read the repository and nothing else. The
part that signs and writes the draft runs no code of the build, and takes
only the finished files from it. In that part, signing and writing the
draft are two jobs: the one that signs cannot write to the repository, and
the one that writes the draft runs for a tag only. The build is on a machine
of each kind,
with the paths of the build machine taken out of the program. It makes the
archives so that the same input gives the same bytes: names in order, one
time for every file, no owner. It writes the checksums and the lists of
contents, has the build server sign one statement of where the archives and
their lists were built, and puts everything into a **draft** of the release.
A person looks and publishes.
Once published, GitHub lets nobody change the release, the workflow
included.

The workflow can also be started by hand, as a rehearsal. A rehearsal does
everything but the draft, needs no tag, and holds no right to write to the
repository. It runs on `main` only, and only while the version of the
workspace ends in `-dev`, so that no file of a rehearsal carries the name
of a release. It signs: its statement stays
in the public log, and says only what is true and public already, that this
workflow built a file with that checksum from that commit. So the first
real release is not the first time that the signing runs.

The list of contents is an SPDX document: every package that is linked
into the program, with its version, its checksum and its license. It is
written by a script of the repository from what the build tool itself
reports, and so are the license texts. The toolchain links two more things
into the program that the build tool does not report, the standard library
of Rust and the C library of the target. Both are in the list. The archive
carries what the toolchain brings about the licenses of the first. The
toolchain brings no notice of the second, so the repository keeps that
notice, in one folder that is for such notices alone, and the archive
carries it from there (decided by the owner on 2027-01-01). The script
refuses to build where the C library of the toolchain is another release
than the one that the kept notice is of.

**Capacity (unit 07).** A script makes a dataset of 100,000 places that is
the same each time. The program and the database run together within two
cores and 2 GB. Measured are: the first page of the list, a page deep in
it, the list with a filter, a page of a place, the list of areas; each as
the time within which 95 of 100 requests are answered, with ten at a time,
for a minute after a warm-up. Also: how long importing the dataset takes
and how much memory it needs. The numbers go on record with the machine
they were measured on. They are no gate: a time measured on a shared build
server proves nothing. That the HTML of a list page stays below 100 kB is a
test.

## 7. Data, state and lifecycle

- **A batch names the layout of its file and the number of the rules that
  read it**
  ([ADR 0015](../../docs/src/adr/0015-a-batch-names-the-rules-that-read-it.md)). The
  change of the tables gives every batch on record the one layout that
  release 0.1.0 reads, and the number 1.
- **Withdrawing is recorded, and never changes a record.** A new table of
  the records holds each withdrawal of a source and each time that it was
  published again, with its reason and its time, in an order that the store counts. What was
  recorded last holds. The publication leaves out a source that is
  withdrawn.
- **What is published of a source gains three facts**: the layout, the
  number of the rules that read the file, and the fingerprint of the file.
  None is a secret: an import prints the fingerprint, and the change log
  names the layout and the number. The check reads as the website, and has
  to name them. The change of the tables fills them in for what a site
  publishes already.
- **A session of the database is named after the program that holds it**:
  its version and its command. Every role of the database can read the
  names of the sessions. They hold nothing else.
- **The publication names the release that made it**, in a place that the
  website's role can read. It names one only while everything that is
  published was made by that release. Where a program of another version
  has written part of it, it names none, and the check says to make the
  publication again.
- This is the first change of the tables after a release. It is a second
  migration; the first stays as it was released, and the gate holds that.
- A backup holds the database, and the database holds everything of a site.
  The data files and their manifests are kept by the operator, in a folder
  that the guide names: they are needed when the rules of reading change.

## 8. Compatibility and migration

- A site of release 0.1.0 is brought to this release by the steps of an
  upgrade, and the gate tries it.
- **For whoever runs a site of 0.1.0 with passwords:** it goes on working.
  An address that names a user and a password is taken as before.
- **The program no longer starts at an address that other machines reach**
  without the new setting. The change log says so first.
- A release that reads files differently says so in the change log, with
  the layout and the new number of its rules.
- The promise of a release stays what the quality plan says: a database can
  be brought to every later version. Commands, settings and messages may
  still change before 1.0.0, and the change log names each change.

## 9. Security considerations

- **T-09, reaching the program around the proxy.** The program refuses to
  listen where others reach it. The proxy and the program are on one
  machine, and the service may reach that machine only.
- **T-38, a backup is taken.** A backup of M3 holds open data and no
  secret. Its integrity matters more than its secrecy: a restored site is
  compared by its fingerprint. Encryption belongs to the first personal
  data (M7).
- **T-03, somebody learns which places a visitor looked at.** The reference
  proxy keeps no log of requests. Its log of errors names an address and a
  page for a failure and for a refused request, for 14 days.
- **New: a release is not what the repository holds.** Somebody changes an
  archive after it was built, or builds one elsewhere and calls it a
  release. The signed statement ties each archive to the workflow and the
  commit, the release cannot be changed once it is published, and the
  guide's command of verification names the repository, the workflow and
  the tag.
- **New: the workflow that builds a release is changed.** It can write a
  draft of a release, which no other workflow can. It uses no secret. The
  part of it that may write runs no code of the build, so a package that
  the program is built from cannot write a release. A change to it is reviewed like a change to the gates, and the signed
  statement names the file and the commit of the workflow that built. Its
  first job, which refuses a tag that is not on `main`, not signed or not
  of the version, guards against a mistake and not against somebody who
  may write to the repository: a tag runs the workflow as the commit of the
  tag has it. Against that stand who may write to the repository, the
  person who looks at the draft before publishing, and that a published
  release cannot be changed.
- **New: a system user is used for another's work.** The three users have
  no password and no shell. Who may use `sudo` on the machine may do
  everything; the guide says that this is the person to protect.
- **New: the pages of the proxy.** They are files on the machine that the
  proxy sends as they are. They carry no script and no style, and the proxy
  sends them with a policy that allows nothing.
- **New: withdrawing.** Whoever may run a command as the keeper can take a
  source off the site. That is the right of the keeper already: an import
  can take places away too.
- **New: the program runs as `root`.** A fault in the website would then be
  a fault with every right of the machine. The program does not listen as
  that user, and the unit of the service names the user of the website.
- The licenses of everything in the program are in the archive, which a
  release of source did not need.

## 10. Operational considerations

This RFC is about them. In short: one way to install; no setting, no
secret; a check that says what is wrong; a backup by the system's tools and
a restore that is compared; an upgrade in seven steps; the log of the
program in a journal of its own for 30 days; nothing to watch but whether
the site answers, which something outside the machine asks of a page.

## 11. Testing and verification

| What | How |
|---|---|
| Settings, the refusals, the role by command | Tests of the program as a process, as in M1 |
| A wrong user, and `root` | The gate `install`, where the three users exist |
| Reading again | Tests of the store: a batch of older rules on record, the same file again, what speaks afterwards, what the safeguard refuses |
| Withdrawing | Tests of the store and of the pages: a withdrawn source is nowhere, its places answer like unknown ones, and it comes back |
| The check | Each check has an installation that is wrong in that one way, and the test reads the words |
| PostgreSQL 17 and 18 | The gate `db`, twice |
| The upgrade from every release | The gate `db`, from the kept dumps |
| The installation, the proxy, the backup and its restore | The gate `install` |
| The release | A rehearsal that builds everything and publishes nothing; the same archive from two builds; no path of the build machine in the program; then the first real one, verified by somebody who did not make it |
| Capacity | Measured and recorded at each release |
| The guide | Its commands are those that the gate runs. Then a person follows it (unit 09) |
| The guide in Japanese | The gate `docs` holds that its commands are those of the English guide, in the same order: a command is never translated |

Each rule is broken on purpose once, as in M1, and the test that holds it
is named in the request for review.

## 12. Alternatives considered

Those of the deployment are in ADR 0014, and those of reading again in ADR
0015. Besides:

| | Why not |
|---|---|
| A file of settings in a format of our own | A site of the supported way has nothing to set. Three settings do not need a format |
| The program makes and restores backups itself | The tools of the database are the ones that its makers test. The program adds what they lack: a way to compare |
| A signature made with a key of the project | A key that lives for years has to be kept, and whoever takes it signs anything. The build server signs with a key that lives for minutes, and the statement is in a public log |
| A list of contents made by a tool from elsewhere | One more program to install and to trust in the one workflow that may write a release, for a list that the build tool already reports |
| Times of answering as a gate | They would fail by the load of a shared machine, and people would learn to run the gate again |
| Deleting a source from the record | It needs a role that may delete records, which no role may today. Taking it off the pages answers the urgent case; the rest is making the database again from the files that stay, as before. M4 has to design deletion for what people give, and this is looked at again then |
| Keeping the three passwords | ADR 0014 |

## 13. Risks and unresolved questions

**Decided by the owner with this RFC, on 2026-12-31, each as proposed:**

| | Decided |
|---|---|
| The supported system | Debian's stable release, x86-64 and 64-bit ARM (ADR 0014) |
| How a release is numbered | A release gets the next number when it is made, whichever milestone it closes. The roadmap had named 0.2.0 for M2 and 0.3.0 for M3; M2 cannot end before people have taken part, so M3 may end first, and a version has to rise with time. The roadmap no longer gives a milestone a number |
| The build server may write a draft of a release, and signs what it built | Yes, for unit 06. A person publishes |
| The operator's guide in Japanese (D12) | Yes, for the guide and nothing else yet. The architect writes it, and a native reader reads it before the release |
| A demonstration site of the project (D15) | Not needed for M3. Decided when the trial of unit 09 has been done |

**Corrected on 2026-12-31, after the acceptance and before anything was
built.** The owner asked for each point to be held against what the
project wants of a design: clean, safe and secure, robust, and not to be
misunderstood. These did not hold:

| | What did not hold | Now |
|---|---|---|
| 1 | The check called what it could not look at `WRONG`. That shows "not known" as "no", which the platform never does, and it sends an operator after a fault that nobody saw | A third word, `not checked`. The check ends with 0 only when every line is `ok` |
| 2 | `source restore` used the word that the guide uses for bringing a backup back | `source republish` |
| 3 | Section 5 gave `restore` no reason, and section 7 recorded one | Both commands need a reason |
| 4 | A check that finds nothing wrong could be read as "the public reaches the site". It looks at neither the proxy nor the certificate | It says each time what it does not look at |
| 5 | A backup that has stopped being made was seen by nothing | The check says of when the newest backup is. That nothing else raises an alarm is said, and is a risk below |
| 6 | An upgrade that leaves out `publication rebuild` went on showing what the older release derived, and nothing said so | The publication names the release that made it, and the check compares |
| 7 | The workflow that may write a release also ran the code of every package that the program is built from | Two parts: the one that builds may only read; the one that writes runs no code of the build |
| 8 | "Running the program as `root`" was only called not supported | The program does not listen as `root` |
| 9 | The examples named the version 0.3.0, which takes for granted the order that point 2 of the decisions gives up; and the variable that lets other machines in said nothing about a value other than `yes` | The examples name the next number; the variable takes `yes` or `no` and refuses anything else |

Looked at, and kept as proposed: one word, "withdraw", for an edition that
takes places away, an operator who takes a source away and, later, a person
who takes back what they gave. It is one thing each time: off the public
pages, and kept on record. Also kept: `satorom check` beside `satorom
import check`. "Check" means the same in both: look, report, change
nothing.

**Corrected on 2027-01-01, while unit 06 was built** and before anything
was signed. The first was found by the development team, and the second was
its proposal:

| | What did not hold | Now |
|---|---|---|
| 1 | The command of verification named the repository alone. A statement of any workflow of the repository, for any branch, would have passed | It names the workflow of releases and the tag |
| 2 | One job signed and wrote the draft, so a rehearsal held the right to write to the repository, and one condition kept it from a draft | Two jobs. The one that signs cannot write, and the one that writes runs for a tag only |
| 3 | The signed statement named the archives. The lists of contents were held by checksums that nothing signed | One statement names the archives and the lists |
| 4 | "The licenses of everything that the program is built from" were those of the packages that the build tool reports. The standard library of Rust and the C library are in the program too | Both are in the list of contents. The archive carries what the toolchain brings for the first, and for the second the notice that the repository keeps |
| 5 | A rehearsal at the commit of a release would have built and signed files with the names of that release, from a branch | A rehearsal runs only while the version of the workspace ends in `-dev` |

**Corrected on 2027-01-02, when the file of unit 02 was written** and
before anything of it was built:

| | What did not hold | Now |
|---|---|---|
| 1 | "The reading" of a layout had a number, and a batch was to record "the number of its reading". The data model has a reading already: one time that a batch was read in, whose number is its place in the order of readings. One batch would have carried two numbers under one name, and `source list` would have said "reading 2" for either | The way in which a layout is read is its **rules of reading**. ADR 0015 is reworded, and its decision is as it was |
| 2 | A batch recorded the number and not the layout that the number counts for. With a second layout nobody could have said which number a batch on record is to be held against: the record keeps the fingerprint of a manifest and not the manifest | A batch records its layout. Today every batch on record has the one layout of release 0.1.0, so the change of the tables can say it with certainty; later it could not |
| 3 | What is published of a source gained the number and the fingerprint. The check reads as the website and has to hold the number against that of the layout | It gains the layout as well |
| 4 | Nothing kept an older program from importing into a database that a newer one had filled. The tables are the same for both, so the older rules would have read the file, that batch would have spoken, and a correction would have been taken back without a word | The program stores no file of a layout of which the record holds newer rules than it has, and says why |
| 5 | "The publication names the release that made it" did not say what it names after an import by another release, which makes part of it | It names a release only while everything published was made by it, and none otherwise |

**Corrected on 2027-01-02, when the file of unit 03 was written** and
before anything of it was built:

| | What did not hold | Now |
|---|---|---|
| 1 | **The check could say `ok` on every line while the older program served.** A service that is not started again after the program was replaced goes on running the older one. The check compared what is published with "the release that runs", and that was the program that checks | Every session of the database is named after the program that holds it, and the check says whether the service is the program that checks. The website tells nobody its version for this |
| 2 | The folder of the backups was one "that only the owner of the database can read", and the check, which runs as the user of the website, was to say of when the newest backup is. Both cannot hold | The files are closed to everybody but the user who makes them. The folder can be listed by the user of the website, and by nobody else |
| 3 | Nothing looked at whether the website's user can read a backup. A backup holds the records, and the check already looks at whether the website's role can read them in the database | The check says so, as `WRONG` |
| 4 | The heading "Settings" and the line "listens at" read as if the check saw the settings of the service. It sees its own | The heading says so, and so does the line where nothing answers |
| 5 | The example said "2 changes applied". The program says "migration" since release 0.1.0, and its command is `db migrate` | One word in what the program prints: migration. The prose of this document goes on saying "a change of the tables" |
| 6 | Which role `publication status` runs as was not said | That of the website |
| 7 | The names of the service and of the backup's units were not fixed, and the check prints lines that name them | Fixed, in section 6 |

**Risks:**

| Risk or question | Handling |
|---|---|
| The gate `install` needs a container with systemd, which is heavier than anything the gates run today | Tried by hand on 2026-12-31, on a developer's machine. Not tried on the build server: the unit tries it first, and reports before it builds on it |
| The packages of the supported system change under the gate | The gate installs what an operator would get that day. When it fails for that reason, an operator's installation would have failed too: it is a finding |
| The program built without a library of the system answers more slowly | Not measured. Unit 07 measures it. If it misses the target, the build is decided again |
| The same archive from two builds may not be reachable | Tried in unit 06. If it is not, the unit says why, and the promise is not made |
| A 64-bit ARM machine has been used by nobody in the project | The build server builds and tests there. The trial of unit 09 is on whatever machine the person has |
| An operator loses a data file that new rules of reading need | ADR 0015. The check names the file by its fingerprint, and the publisher has it |
| Nobody outside the project has followed the guide | Unit 09, which the milestone cannot end without. The owner finds the person |
| The certificate, and its renewal, cannot be tried in a gate | The guide's step is tried by hand once for the release, with a real name, and the trial of unit 09 does it again |
| The Japanese of the guide and of the proxy's pages | Written by the architect, read by a native reader before the release |
| A site of 0.1.0 exists nowhere but in tests | The upgrade is tested from the dump that release 0.1.0 itself made |
| A backup stops being made, and nobody runs the check | Not solved in M3: a site has no way to send a message. The guide says to run the check every week. Looked at again when the program can send mail (M4) |
| A visitor who follows a link to a place of a withdrawn source is told that there is no such page, and not that the information was taken off | As for a place that an edition took away (M1). A site of M3 has no place to say more. Looked at again with the pages of M4 |

**Not tried by anybody, and said here:** everything that ADR 0014 lists as
not tried; the workflow of a release for a tag, and its signing. Tried since,
on 2027-01-01: the two builds of the workflow on both kinds of machine,
without signing; and the two lists of contents of that run, read by the
tools of the SPDX project for Python (0.8.5), which found nothing wrong.
**Not tried before the first release that the workflow makes:** the job
that writes the draft, which runs for a tag only and so in no rehearsal.
Nothing that cannot be taken back depends on it. Where it fails, also when
it is run again, the signed files, their checksums and the statement are
kept with the run for seven days, and a person writes the draft from them
by hand.

## 14. Acceptance criteria

M3 is accepted when the conditions of the roadmap are met:

1. a person who did not write the guide has installed a site from it, with
   real open data, and the trial is on record with the time it took and
   every point at which the person had to ask;
2. the upgrade from release 0.1.0 and the restore of a backup pass in the
   gates;
3. a release was made by the written procedure, and its files were verified
   by somebody who did not make them;
4. the threat model covers the deployment, and the owner has decided the
   risks that are left;
5. the capacity is measured, and the targets are met or changed by a
   decision;
6. every requirement that section 4 names is *Built*, with its evidence;
7. the owner approves the release.

## 15. Implementation boundaries

- Units 01 to 07 are built by the development team, one at a time, each
  from its file in the handoff, which the architect writes when this RFC is
  accepted. The order is that of their numbers, with one exception: units
  02 to 05 wait until release 0.1.0 exists, because the second change of
  the tables needs a first that is released, the check reads what that
  change adds, and the gate `install` runs the check. Units 06 and 07 need
  none of it and are built while the others wait.
- The architect writes the guide (unit 08) while unit 05 is built: the
  commands of the guide are the input of the gate, so the two are settled
  together, and the handoff of unit 05 carries the first form of them.
- A unit changes what its file names. The design pages, the decision
  records, the RFCs, the roadmap and the lints are the architect's.
- The workflows of the build server are changed by unit 06 only, and what
  that unit asks of the repository's settings goes to the owner first.
- No unit changes the first migration. Unit 02 adds the second.
- Nobody tags, and nobody publishes a release, without the owner's word for
  that release.

## 16. Release implications

M3 ends with a release, and it is the first that is made by the build
server. From it on, a release is an archive that an operator installs, not
a tag of the source alone. The procedure of the quality plan gains the
steps of the workflow: the tag starts the build, the draft is checked
against the checksums and the signed statements, and then published.

The release is for a site that shows open data. Whether the public is
invited to one is the owner's decision (D15); nothing in this RFC opens a
site.
