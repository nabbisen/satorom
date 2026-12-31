# ADR 0014: One machine, system users for the roles, and no password

**Status.** Proposed on 2026-12-31 by the architect, with RFC 003 (*Operate*). It is accepted when the owner accepts that RFC.
**Built.** No. Tried by hand on 2026-12-31, as the last section says

## Context

The roadmap asks for one supported way to run a site, for an operator with
one or two people who look after a server beside other work. The page on
[networking](../design/networking.md) already draws it: one machine, a
proxy with TLS, the program behind it, PostgreSQL beside it. What was open:

- which system the one way is written for and tested on;
- which release of PostgreSQL a site runs, and where it comes from;
- which proxy stands in front;
- how the program is installed, and how its three database roles are kept
  apart on the machine;
- where the passwords of the three roles are kept.

Every one of these is a place where an operator can go wrong, and where a
guide that offers choices makes a site that nobody has tested.

## Decision

**One system.** The supported way is written for the stable release of
Debian, today Debian 13, on a machine with an x86-64 or a 64-bit ARM
processor. Everything that a site needs besides the program comes from the
packages of that system and gets its security updates from there:
PostgreSQL 17 with PostGIS 3.5, nginx, the tool that renews the
certificate, systemd.

- When Debian makes a new stable release, the next release of satorom is
  written for it, and the one before stays supported for a year.
- **May work, and is not tested:** another Linux with systemd and with
  PostgreSQL 17 or 18. The program is one file that needs no library of the
  system, so it starts on any of them.
- **Not supported:** a database on another machine; several sites on one
  database server; a system without systemd; running the program as `root`;
  a site without a proxy; containers as the way to run a public site.

**PostgreSQL 17 and 18.** The gates run against the release that the
supported system ships and against the newest. The program refuses an older
server. On a newer one it works, and the check of an installation says that
the release was not tried with it.

**nginx in front.** It gives TLS, the header for strict transport, limits
of rate, size and time, and the pages that a visitor sees when the program
does not answer. It is chosen because the supported system ships it with
security updates, and because it limits the rate of requests without
anything added. Its reference configuration:

- writes **no log of requests**. The program's log has a line for each
  request without an address, and that is enough to run a site. The log of
  errors stays: for a failure or a refused request it names the address of
  the client and the address asked for, and the system keeps it for 14
  days;
- answers only for the name of the site, and does not pass on what a client
  says about its own address;
- does not publish `/healthz` and `/readyz`;
- answers in the language of the address when the program is down or a
  limit is reached, with pages that come with the program.

**Three system users, named like the three roles.** The machine gets the
users `satorom_owner`, `satorom_keeper` and `satorom_web`, without a
password, a home or a shell. The database lets a user in over its local
socket when the user's name is the name of the role: that is how the
packaged PostgreSQL is set up, and nothing in its configuration is changed.

- The service runs as `satorom_web`.
- The operator runs a command as the user of its role:
  `sudo -u satorom_keeper satorom import apply …`.
- **No role has a password, and no file holds a secret.** A site of M3 has
  no secret at all.
- A command that is run as the wrong user is refused by the database, and
  the program says in plain words which user to run it as.

**No setting is needed.** The program finds the database at the local
socket of the system, connects as the role of its command, and listens on
the machine itself. An installation that follows the guide sets nothing.

**The program comes as an archive from the release**, built by the build
server: the program, the license texts, the unit of the service, the
configuration of the proxy and of the log. The guide copies each file to
its place. There is no installer, and no package of the system yet.

## Consequences

- An operator installs from the system's packages and learns nothing that
  is special to satorom about TLS, updates or the database.
- The rights of the three roles, which the database enforces, are enforced
  by the system as well: the account of the website cannot run an import.
- There is nothing to leak, to rotate, or to keep out of a backup.
- An operator needs `sudo` on the machine, and has to name the user for
  every command. The check of an installation and the messages carry the
  exact line.
- A site cannot be spread over machines. That is what the charter asks for
  first; a site that outgrows one machine is a decision of its own.
- The proxy's log of errors is the one place where an address of a client
  and an address of the site meet. The privacy page says so.
- The project follows the releases of Debian, and tests two releases of
  PostgreSQL in its gates.
- The gate that tests an installation needs a container that may make
  namespaces of its own, because the service's protections are made of
  them. Without root that is a right inside the container only.

## Alternatives that were set aside

| | Why not |
|---|---|
| Passwords for the roles, in a file that only the program's account reads | A secret that can leak and has to be rotated, for a connection that never leaves the machine. It stays possible for whoever runs the program another way |
| One system user for everything | The website's account could then run an import, and only the database would stand between a fault in the website and the records |
| Caddy as the proxy | TLS without any setup, which is its strength. The supported system ships an old release of it, and it cannot limit the rate of requests without a module that is built in by hand |
| A package of the system (`.deb`) | It would create the users and install the service by itself. It also runs scripts as `root` that the project would have to get right for every system. Looked at again when the guide has been followed by people |
| A container image as the supported way | An operator would need to look after a container runtime as well, and the image would carry a system that the project has to update. It can be offered later for trying |
| PostgreSQL 18 from the repository of the PostgreSQL project | One more source of packages for an operator to trust and to keep, for nothing that the program needs |

## Look again when

- Debian releases its next stable version.
- The trial of M3, in which somebody installs a site from the guide, shows
  where the way is hard.
- Accounts arrive (M4): the program then sends mail, and the first secret
  of a site exists.
- A site needs more than one machine.

## What was tried

On 2026-12-31, by hand, in a container of Debian 13.8 with systemd as its
first process: PostgreSQL 17.12 and PostGIS 3.5.2 from the system, the three
users, the three roles without a password, and the program of that day built
as one static file.

- The tables were created, two datasets imported and the site served, each
  as its own user, with no setting but the address of the socket.
- A command as the wrong user was refused by the database.
- Behind nginx 1.26.3 with a certificate made for the test: the redirect to
  HTTPS, the header for strict transport, the program's own headers
  unchanged, a limit of rate answered with status 429, `/healthz` and
  `/readyz` not published, another name of host refused, and a page in the
  language of the address when the program was stopped.
- As a service with every protection of its unit, in a journal of its own:
  started and served. Without the protections that are made of namespaces,
  in a first container that could not make any: stopped at once when idle,
  and after 14.5 seconds with a connection that had sent half a request;
  started again after it was killed; answered again when the database came
  back.
- A backup made with `pg_dump` and restored into an empty database held the
  same published places, and the rights of the roles.

Not tried: whether each protection of the service holds what it says, beyond
that the service starts and serves under all of them; a 64-bit ARM machine;
a real certificate and its renewal; the gates against PostgreSQL 17; a
machine that is no container.
