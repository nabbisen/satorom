# Settings

Every setting of the program: its argument, its variable, what it takes, and
what holds without it. A site that is installed by the
[guide](../guide/running.md) sets nothing.

An argument goes before its variable: the variable is read only when the
argument is not given.

| Setting | Argument | Variable | Takes | Without it | Commands |
|---|---|---|---|---|---|
| Where to listen | `--listen ADDRESS` | `SATOROM_LISTEN` | An IP address and a port. A name such as `localhost` is not taken | `127.0.0.1:8080` | `serve`, `demo` |
| That other machines may reach the program | `--reachable-from-other-machines` | `SATOROM_REACHABLE_FROM_OTHER_MACHINES` | The argument takes no value. The variable takes `yes` or `no`, in small letters | They may not | `serve`, `demo` |
| How much is logged | `--log LEVEL` | `SATOROM_LOG` | `error`, `warn`, `info` or `debug` | `info` | All |
| The database | None: a list of processes shows the arguments of a command to everybody on the machine | `SATOROM_DATABASE_URL` | An address of a database on this machine | The local socket of the system, as [below](#the-database) | Those that need the database |
| A log without color codes | None | `NO_COLOR` | Any value that is not empty | The log has color codes where a terminal reads it | All |

## The database

Without `SATOROM_DATABASE_URL`, a command goes to the local socket in
`/var/run/postgresql`, to the database `satorom`, and signs in as its own
role. Over a local socket the database lets a system user in by its name, so
a command is run as the system user of its role, and there is no password.

With an address that names no user, the user is the role of the command. With
an address that names a user, the address is taken as it is, and a command
refuses a role that is not its own.

| Command | Role |
|---|---|
| `serve` | `satorom_web` |
| `import apply`, `publication rebuild` | `satorom_keeper` |
| `db status`, `db migrate` | `satorom_owner` |

`import check` and `demo` need no database.

The address has to name this machine: a local socket, `localhost`,
`127.0.0.1` or `::1`. It is never shown: not in a message and not in the log.

## A variable that is not understood

The program ends with a failure before it does anything else, and names the
variable. For example:

```text
satorom: SATOROM_LOG is set to "verbose", which is not understood: it takes error, warn, info or debug
satorom: SATOROM_LISTEN is set to "localhost:8080", which is not understood: an IP address and a port are needed, as in 127.0.0.1:8080; a name such as localhost is not taken
satorom: SATOROM_REACHABLE_FROM_OTHER_MACHINES is set to "true", which is not understood: it takes yes or no
```

A variable of these three that is set and empty, or that is not text, is
refused in the same way:

```text
satorom: SATOROM_LOG is set and empty: give it a value, or unset it
satorom: SATOROM_LOG is not text
```

A value is shown with a character that could move or hide the text of a
terminal written out, as in `\u{1b}`, and no more than its first 64
characters are shown, followed by `…`. A wrong value of an argument is
refused with the name of the argument.

## Where the program does not listen

These hold for `serve` and `demo`, and are decided before anything listens.

An address that other machines can reach is any that is not a loopback
address, `0.0.0.0` and `::` among them. The program listens there only when it
is told that other machines may reach it:

```text
satorom: 0.0.0.0:8080 can be reached from other machines, and the program does not listen there unless it is told that they may. It speaks plain HTTP and does not limit requests: a site that others use needs a proxy with TLS in front of it on the same machine, and then the program listens at 127.0.0.1. If other machines are meant to reach the program itself, say so with --reachable-from-other-machines or with SATOROM_REACHABLE_FROM_OTHER_MACHINES=yes
```

The program never listens as the user `root`, and no setting allows it:

```text
satorom: the program does not listen as the user root: a fault in a website would then have every right of the machine. Run it as a user that has no rights of its own. An installation by the guide runs it as satorom_web
```

Where the program cannot tell which user runs it, it starts and warns:

```text
could not look whether the program runs as the user root: /proc/self/status cannot be read
```

## How many connections are held

The program holds up to 256 connections of visitors at a time. It keeps 48
files for everything else, so to hold them all the process has to be allowed
304 files or more. Where it is allowed from 64 to 303, the program holds that
number less 48, and warns:

```text
this process may open 100 files at a time, so the program holds 52 connections at a time and not 256. To hold 256 it has to be allowed 304 files or more: ulimit -n in a shell, LimitNOFILE= in a unit of systemd
```

Where it cannot read how many it is allowed, it holds 256 and warns:

```text
could not read how many files this process may open, so the program holds 256 connections at a time. Where the process may open fewer than 304 files, connections that say nothing can use them up
```

Where it is allowed fewer than 64, it does not start:

```text
satorom: this process may open only 60 files at a time, and the program needs 64 to hold the fewest connections that it starts with, which is 16. Raise the limit: ulimit -n 1024 in a shell, LimitNOFILE=1024 in a unit of systemd
```

## A database that is not reached

A command that cannot open a way into the database says what to do. What the
database itself said, it writes to the log at the level `debug`.

Refused over a local socket, where the command signs in as its own role: run
it as the system user of that name, with the line that is printed. Where
`SATOROM_DATABASE_URL` is set, the line holds
`--preserve-env=SATOROM_DATABASE_URL`, because `sudo` hands no variable on.
It names the variable and nothing of the address.

```text
satorom: the database did not let this command in as the role satorom_keeper. Run the command as the system user of that name:
  sudo -u satorom_keeper satorom import apply manifest.toml toilets.csv
If the database refuses that user as well, the role or the user is not there yet: an installation by the guide creates both
```

The line repeats the arguments of the command. Where one of them holds a
control character or a character of bidirectional formatting, or is not text,
the line has the command in the words of its help instead.

Refused over the network of the machine, with an address that names no role:

```text
satorom: the database did not let this command in as the role satorom_keeper. SATOROM_DATABASE_URL names no role, so the command took its own, and the password in it is not that role's. Give the password of satorom_keeper, or name the role that the password belongs to
```

Without the setting, where the server has no database `satorom`:

```text
satorom: the database server has no database named satorom. An installation by the guide creates it. Where the database of the site has another name, SATOROM_DATABASE_URL names it
```

Without the setting, where no connection can be had for another reason, when
a command starts, or later in one that runs:

```text
satorom: cannot connect to the database at the local socket in /var/run/postgresql. Is PostgreSQL installed, and does it run? Where the database of the site is somewhere else, SATOROM_DATABASE_URL names it
```

A site that is being served goes on when it loses the database: a visitor is
told that the page cannot be shown now, and the log says why. Without the
setting, where the database is stopped, the line is this, after its time:

```text
ERROR satorom_web::app: the catalog cannot be read cause="cannot connect to the database at the local socket in /var/run/postgresql. Is PostgreSQL installed, and does it run? Where the database of the site is somewhere else, SATOROM_DATABASE_URL names it: error connecting to server: No such file or directory (os error 2)"
```

`cause` holds what went wrong and each cause under it, with `: ` between them.
Where the setting is given, it begins with `cannot connect to the database that
SATOROM_DATABASE_URL names`. It ends in words of the database or of the system,
so the whole stands between quotation marks, with every character that could
move or hide text on a screen written out. `/readyz` writes the same line.

Every other failure says what the database or the program says of it.
