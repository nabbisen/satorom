# Operations

How a site is run over the years: by whom, with which duties, and what is
done when something goes wrong.

**State: Proposed.** The program stores datasets in a database and serves
them, but it has nothing yet for backing up, watching or running a site over
time, and nothing on this page is built except where it says so. The page is
the plan from which two
milestones are built: M3 *Operate*, for installing, updating, backing up
and watching a site that shows open data, and M7 *Pilot readiness*, for
what a site owes people once it holds their contributions. It is written
now for two reasons:
a design that cannot be operated by a small group is the wrong design, and
an operator has duties under the law that shape what the program must offer.
The page [Running satorom](running.md) says what can be done today.

## Who runs a site

An **operator** is a body that takes responsibility for a site: for its
availability, for the personal data on it, and for answering the people who
use it. It can be a non-profit, a community group or a town. Who operates
the first site is a decision of the owner that is still open.

The plan assumes an operator with one or two people who look after the site
beside other work, and nobody on call.

## One machine

```text
 one machine in Japan
 ├── a proxy               TLS, limits, its log
 ├── satorom serve         as a user without rights, restarted if it stops
 ├── PostgreSQL            reachable from this machine only
 └── backups               encrypted, copied to a second place
```

See [Networking](../design/networking.md) for what listens where, and
[Roles and permissions](../design/roles-and-permissions.md) for the three
roles of the database. A machine with two cores and 2 GB of memory is the
target; it has not been measured.

## Settings and secrets

- The program takes its settings from the environment: where to listen, how
  much to log, how to reach the database.
- The file that holds them can be read by the operator and by the user of
  the program, and by nobody else. It is never committed anywhere.
- A password is changed when a person who knew it leaves, and after any
  suspicion.

## Routine

| How often | What |
|---|---|
| Daily, by itself | A backup of the database; its copy to a second place; a check that the site answers |
| Weekly | A look at whether the site answered, and at the space left on the disk |
| Monthly | Updates of the operating system; a new release of the program if there is one; new editions of the datasets; a look at how much of the information is current, by area |
| Quarterly | Who has which rights, on the site and on the machine; the grants that an administrator made |
| Twice a year | Restore a backup on another machine and open the site there |
| Yearly | The privacy notice against what is really kept; the privacy impact assessment; the review of accessibility; the threat model with the operator's own setting; a drill of the procedure for a leak |

## Backups

- The database is everything. The program and its settings can be made
  again; the records cannot.
- A backup is encrypted before it leaves the machine, and the key is kept
  apart from the backups.
- Backups are kept for 35 days. A deletion of personal data has reached
  every backup after that time, and the privacy notice says so.
- **A backup that has not been restored is a hope.** The restore is done
  twice a year, on another machine, by the written steps.

## Upgrades

1. Read the change log of the release. It says what changes for an operator
   and whether the database changes.
2. Try the upgrade on a copy of the data.
3. Make a backup. Stop the website. Run `satorom db migrate`. Start the new
   program.
4. Look at `/readyz`, at the first page and at one place.

A migration only goes forward. Going back is restoring the backup.

## Watching

- `/healthz` says that the program runs; `/readyz` says that it can read its
  data. Something outside the machine asks both, and tells the operator when
  the answer stops.
- The log of the program has one line for each request: method, route as a
  pattern, status, duration. It is enough to see errors and slowness, and it
  holds nothing about visitors.
- The program does not count visitors. What the measures of the charter
  need is counted from the data: how much is current, how many issues were
  answered.

## Logs and how long they are kept

| Log | Holds | Kept |
|---|---|---|
| Of the program | No personal data | 30 days |
| Of the proxy | Addresses of clients | 14 days, unless an incident is being looked into |
| Of the operating system: who signed in | Names of the operator's people | As the operator's rules say |

These periods are proposals. They are decided with the privacy notice.

## When something goes wrong

| Event | First | Then |
|---|---|---|
| The site does not answer | Look at the program, the database, the disk. Restart what stopped | Find the cause from the log; write down what happened |
| Wrong information is published | Withdraw the source, which takes it off the public pages at once | Tell the publisher; import a corrected edition; say on the site what was wrong, if people may have relied on it |
| Personal data may have leaked | Stop the leak: take the site offline if that is what it takes. Keep the evidence | Follow the procedure for a leak, below |
| A vulnerability is reported | Confirm it, in private | Fix, release, upgrade; then say publicly what it was |
| A person asks about their data | Confirm who asks | Answer within the time that the law gives; record the request and what was done |

**A leak of personal data.** Under the Act on the Protection of Personal
Information, a leak of special care-required information is reported to the
Personal Information Protection Commission and to the persons concerned,
whatever the number of people: a first report within days, and a full
report within 30 days, or 60 when the cause was an attack. (*As our research
found on 2026-12-27; the periods are to be confirmed by a lawyer.*) The
operator therefore needs, before the site holds personal data: a written
procedure, the name of the person who decides, and one drill.

## When a site ends

Services end. The [charter](../project/charter.md) names this as one of the
three failures that the platform exists to avoid, so the end is planned:

1. Say on the site, early, that it will end and when.
2. Publish the open data a last time, complete, with its sources and
   licenses, at a place that will outlast the site.
3. Offer the records to a successor operator, if one exists and the people
   who contributed have been told and can object.
4. Delete the personal data, including the backups, and say that it was done.
5. Keep the name of the site answering for a year, with a page that says
   where the data went.

## What the program must offer for this (requirements of M3 and M7)

Listed here so that they are not forgotten. FR-501 and FR-701 to FR-709
are the requirements of M3. RFC 003, which the owner accepted on
2026-12-31, designs them, and nothing of it is built yet; the RFC of M7
settles the rest.

- Withdrawing a whole source from publication, with one command, and
  publishing it again with another.
- Rebuilding the projection from the records. *Built:
  `satorom publication rebuild`.*
- A command that says what a migration will do before it does it.
- Exporting everything that concerns one account, and deleting it.
- A full export of the published data with sources and licenses.
