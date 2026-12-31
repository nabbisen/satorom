# Running satorom

The program serves a demonstration, checks whether it can read a dataset,
stores datasets in a database, and serves what is stored. Release 0.1.0 is
the source alone, for trying: the program is built from it, as below. What
an operator of a public site needs besides, from backups to limits of the
rate of requests, is designed and not built: see
[Operations](operations.md).

## Build

You need the Rust toolchain; `rustup` installs the release that the
repository names.

```sh
git clone https://github.com/nabbisen/satorom
cd satorom
cargo build --release -p satorom
```

This builds the trunk as it is today, which calls itself by the next
version with `-dev`. To build a release, check out its tag before you
build: `git checkout 0.1.0`.

The program is `target/release/satorom`. It is one file. The demonstration
and the check of a dataset need nothing else; the other commands need a
database.

## The demonstration

```sh
satorom demo
```

Open <http://127.0.0.1:8080/>. The demonstration shows two invented
municipalities with 29 invented public toilets: 見本市, whose data is
current, and 架空町, whose data is old enough to be marked as possibly out of
date. Every page says that the data is invented, and asks search engines not
to index it.

| Setting | Meaning | Default |
|---|---|---|
| `--listen ADDRESS` or `SATOROM_LISTEN` | The IP address and port to listen on. A name such as `localhost` is not taken | `127.0.0.1:8080` |
| `--reachable-from-other-machines` or `SATOROM_REACHABLE_FROM_OTHER_MACHINES=yes` | That other machines may reach the program. The variable takes `yes` or `no` | they may not |
| `--log LEVEL` or `SATOROM_LOG` | How much is logged, on every command: `error`, `warn`, `info` or `debug` | `info` |

The page [Settings](../reference/settings.md) lists every setting, what it
takes, and what the program says where it does not start.

The log goes to the standard error stream, one line per request, without
addresses of clients. A line names the method of a request as HTTP names it,
or as `other`. The log holds the color codes of a terminal only when it is
written to one, and none where `NO_COLOR` is set. `error` writes failures, `warn` warnings as well,
`info` also what is served and each request, and `debug` also what helps to
find a fault. Any other word, an empty value among them, is refused at start,
with the name of the argument or of the variable that holds it.
How long the program waits, and how it stops, is under
[Connections and stopping](#connections-and-stopping).

The program does not wait for its log. Where the standard error stream cannot
be written, or is not read, the program goes on: a request is answered, and
the program starts and stops, whether or not a line of the log could be
written. Up to 1024 lines wait to be written. Further ones are lost, and so
is a line that the stream does not take. The log says how many lines are
missing, at the place where they are missing, in a line such as
`satorom: 386 lines of the log are missing here`. Where the program ends
while such a notice is still to be written, the notice is part of what it
waits for; what the stream does not take by then is lost with the program.

What a command prints goes to the standard output stream. When it cannot be
written, because the reader of a pipe has gone or a disk is full, the
program says so with the reason and ends with code 1. A command that has
changed the database by then says first that it was changed, and repeats
what was made of it.

The demonstration is not meant to be put on the internet. It has no limit of
the rate of requests and no TLS: both belong to a proxy in front of it.

`satorom demo` and `satorom serve` do not listen at an address that other
machines can reach, `0.0.0.0` and `::` among them, unless they are told that
they may, with `--reachable-from-other-machines` or
`SATOROM_REACHABLE_FROM_OTHER_MACHINES=yes`. Only a loopback address, which
this machine alone reaches, needs neither. Told so, they warn when they
start, straight after the line that says what is served:

```text
this address can be reached from other machines. The program speaks plain HTTP and does not limit requests: a site that others use needs a proxy with TLS in front of it
```

The program then serves as it does at any other address. With
`SATOROM_LOG=error` the warning is not written.

Neither command listens as the user `root`: run them as a user that has no
rights of its own. No setting changes this.

## Checking a dataset

```sh
satorom import check MANIFEST DATA
```

reads a dataset as an import would, stores nothing, and prints what it found:

```text
Source        公衆トイレ一覧 (mihon-city-public-toilets)
Publisher     見本市
License       CC-BY-4.0
Credit        見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成
Data as of    2026-10-01
Encoding      UTF-8
Fingerprint   3f1c…

Places        3
  with a statement about accessibility     2
  without any (shown as "no information")  1
Statements
  toilet.wheelchair_accessible       yes 1, no 1, not stated 1
  toilet.ostomate_facility           stated 0, not stated 3
  …
Areas         1
  999997 見本市
Set aside     2
  record 4: the identifier `3` was already used by an earlier record
  record 5: the field `名称` is missing

Nothing was stored.
```

Read the report like this:

- **Statements** shows whether the columns were understood. A column that
  your file has and that appears as "not stated" for every place was not
  recognized, or was recognized and is empty in every row: compare its header
  with [the layout](../reference/data-sources.md), and look whether any row
  has a value in it.
- **Set aside** lists the records that could not be read, with the number of
  the record and the reason. They are not repaired. Tell the publisher, or
  correct the file and say so in the credit line as the license requires.
- A record is also set aside when it does not lie on one line of the file,
  or does not have as many cells as the header row. [How a file is
  read](../reference/data-sources.md#the-list-of-public-toilets) says what
  is asked of a record.
- The program ends with success when the dataset as a whole can be read,
  even if records were set aside. It fails when the manifest is wrong or the
  file cannot be read at all.
- A data file of more than 64 MiB and a manifest of more than 1 MiB are
  refused, by this command and by `import apply`, also when they come through
  a pipe.

## Setting up the database

satorom stores its data in PostgreSQL with the extension PostGIS, on the
same machine as the program. The tests run against PostgreSQL 18 with
PostGIS 3.7. No other release has been tried.

The program uses three roles of the database, so that the website cannot
read or change the records:

| Role | Used by | May |
|---|---|---|
| `satorom_owner` | `db status`, `db migrate` | create and change the tables |
| `satorom_keeper` | `import apply`, `publication rebuild` | add records, and make the public places from them |
| `satorom_web` | `serve` | read the public places |

An administrator of the database server creates the roles and the database
once, with `psql`. The three passwords are needed only where
`SATOROM_DATABASE_URL` gives one, as [below](#how-a-command-finds-the-database):

```sql
CREATE ROLE satorom_owner LOGIN;
CREATE ROLE satorom_keeper LOGIN;
CREATE ROLE satorom_web LOGIN;
CREATE DATABASE satorom ENCODING 'UTF8' TEMPLATE template0;
\connect satorom
CREATE EXTENSION postgis;
GRANT CREATE ON DATABASE satorom TO satorom_owner;
\password satorom_owner
\password satorom_keeper
\password satorom_web
```

The database has to be in UTF-8. Do not make any of the three roles a
superuser or a member of another role, and give them no rights by hand:
`serve` refuses to start when the website's role could do more than read
the public places. That is so when the role is an administrator of the
server or a member of another role, has any right on the records, may
write anything or create anything, or owns anything in satorom's tables. A
right that everybody has counts as a right of the role. The message says
what to take away.

### How a command finds the database

Every command that needs the database has a role, the one in the table above,
and signs in as it.

**Without a setting**, a command goes to the local socket in
`/var/run/postgresql` and to the database `satorom`. Over a local socket the
database lets a system user in by its name, as PostgreSQL does as Debian
packages it. Where the machine has a system user named like each role, run
each command as the user of its role; there is no password then, and nothing
to set:

```sh
sudo -u satorom_owner satorom db migrate
```

**With `SATOROM_DATABASE_URL`**, a command goes where the address says. Where
the address names no user, the command signs in as its own role. Where it
names one, the address is taken as it is, and a command refuses a role that
is not its own. There is no option for the address, because a list of
processes shows the arguments of a command to everybody on the machine.

```text
postgres://satorom_web:PASSWORD@localhost/satorom
postgres://:PASSWORD@localhost/satorom
postgres:///satorom?host=/var/run/postgresql&user=satorom_web
```

The address has to name this machine: a local socket, `localhost`,
`127.0.0.1` or `::1`. In a password, write a character that has a meaning
in an address, such as `@`, `:`, `/`, `?`, `#` or `%`, as `%` and its two
hexadecimal digits. The address holds a password: keep it in a file that
only the account of the program can read, and out of the history of a
shell.

A command that cannot sign in says what to do. Run as another user than its
role over the local socket, it gives the line to type, such as
`sudo -u satorom_keeper satorom import apply manifest.toml toilets.csv`.
`sudo` hands no variable on, so where the address is set the line holds
`--preserve-env=SATOROM_DATABASE_URL`, which keeps it.

## Creating and updating the tables

As `satorom_owner`:

```sh
satorom db status    # which changes of the tables are applied, and which wait
satorom db migrate   # applies those that wait
```

Run `db migrate` once after setting up the database, and again after each
new release of the program. After an upgrade, also run
`publication rebuild`, so that the public places are made by the rules of
the new release. The other commands do not start while a change of the
tables waits, or when the database is newer than the program.

## Importing a dataset

As `satorom_keeper`:

```sh
satorom import apply MANIFEST DATA
```

prints the same report as `import check`, stores the dataset, and says what
that did. From then on, the website shows it.

A source speaks through the newest edition of its dataset, by the date
`as_of` in the manifest. Importing an edition that is older than the one
that speaks adds to the record and changes nothing that the public sees.

Each import keeps what the file says, as its manifest describes it. To
correct a manifest that was wrong, the date included, correct it and import
the same file again: what was imported last about a file holds.

Importing again a file that speaks for its source already, with the same
manifest, adds a line to the record and changes nothing that the public
sees.

When an edition would take something away from the public pages, a place
that it no longer lists or a statement that it no longer makes, the command
stores nothing and says what would go. If that is what the publisher means,
run it again with `--allow-withdrawals`. What is taken away stays in the
record.

## Serving the site

As `satorom_web`:

```sh
satorom serve
```

It listens and logs like the demonstration, with the same settings
`--listen`, `--reachable-from-other-machines` and `--log`. When the database cannot be reached, the pages say
that the site cannot answer, `/readyz` says not ready, and the program
carries on: it serves again when the database is back. The log says the
cause, in the line that the
[page of settings](../reference/settings.md#a-database-that-is-not-reached)
shows.

## Connections and stopping

This holds for `satorom demo` and `satorom serve`. Every wait on a connection
has a limit. The limits are fixed: there is no setting for them.

| The program waits at most | for |
|---|---|
| 15 seconds | the whole head of a request, counted from the moment it begins to wait for one: when the connection is opened, and again after each answer. A connection on which none has arrived by then is closed |
| 15 seconds | its own answer, after which the visitor gets the page that says so |
| 30 seconds | the client to take the answer, counted from the beginning of the request, after which the connection is closed |
| 20 seconds | at the end, the requests that are under way |

The program holds up to 256 connections at a time, and fewer where the
process may open fewer than 304 files: it says so when it starts, and with
fewer than 64 it does not start. [Settings](../reference/settings.md#how-many-connections-are-held)
has the words. Further connections wait until one is closed, and the log says so with a warning, once each time it begins. A
request with a body gets its answer; the body is not read. These are the
program's own bounds: limiting the rate of requests stays the work of the
proxy in front of it.

On `Ctrl-C` or `SIGTERM` the program takes no new connection, answers the
requests that are under way, and ends after 20 seconds at the latest,
whatever is still open. It then says in the log, as a warning, how many
connections it closed unfinished, and ends with success. It then waits at
most 2 seconds for the lines of the log that are not yet written. Whatever
stops it, such as a service manager, has to give it those 22 seconds.

## Making the public places again

```sh
satorom publication rebuild
```

makes the public places from the records, as `satorom_keeper`. It changes no
record.

## Writing a manifest

A data file does not say who published it or under which terms. You state
that in a manifest, a small file that is kept beside the data:

```toml
format = 1

[source]
slug = "mihon-city-public-toilets"     # a key that you choose once and keep
title = "公衆トイレ一覧"
publisher = "見本市"
license = "CC-BY-4.0"
attribution = "見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成"
url = "https://example.org/opendata/public-toilets"   # optional

[dataset]
layout = "public-toilets"
as_of = "2026-10-01"
# area_code = "999997"   # only for a file that does not name its
# area_name = "見本市"    # municipality in each row
```

- `slug` identifies the source for good. The identifiers of its places are
  derived from it, so changing it later makes every place a new one.
- `license` is one of the codes that
  [the platform knows](../reference/data-sources.md#licenses). A license that
  it does not know is refused, and the message lists the codes that are
  accepted: read the terms first, then ask for the license to be added. A
  license that asks for sharing alike is refused with that reason.
- `attribution` is the credit line as the publisher's terms ask for it. It
  is shown on the page of every place of the source and on the page of all
  sources. You are responsible for its wording.
- `format` is the form of the manifest itself. A manifest of another format
  is refused for that.
- A line of text in a manifest, the credit among them, holds at least one
  letter or digit.
- `area_code` is the code of a municipality. A code of a whole prefecture is
  refused: leave the area out, and the rows say where each place lies.
- `as_of` is written in quotation marks. It is the date as of which the
  publisher stated what the file says:
  its date of publication or of last update. It is not the day on which you
  downloaded it. It decides when the information counts as out of date, and
  a date more than a day ahead is refused.

## In front of the program

When a site is run for the public, a proxy stands in front of the program.
It provides TLS and the `Strict-Transport-Security` header, limits the rate
of requests, and keeps its own log. That log usually holds addresses of
clients: decide how long it is kept, and say so in the privacy notice of the
site. `/healthz` answers whenever the program runs, and `/readyz` only when
it can read its data.
