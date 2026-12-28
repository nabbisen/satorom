# Roles and permissions

Who may do what: people who use a site, the programs that make up a site,
and the people who make the project. The states *Built*, *Designed* and
*Proposed* are used as the page
[Requirements](../project/requirements.md) defines them.

## Principles

1. **The least that is needed.** A person or a program can do what its task
   needs and nothing more. Reading needs nothing at all.
2. **Capabilities with a scope, not one role per person.** What somebody may
   do depends on where and for whom: review *in this area*, answer *for this
   organization*. A person can hold several
   ([ADR 0007](../adr/0007-jurisdiction-is-not-tenancy.md)).
3. **Nobody can change an observation.** Not a contributor, not a reviewer,
   not an administrator, not the program that writes the records.
4. **Authority leaves a trace.** Every act that changes something for others
   or shows personal data is recorded, and the record cannot be changed by
   those it is about.
5. **A municipality has no special power over data.** Its staff act for an
   organization, like the staff of any other body that answers.

## Today (Built)

| Who | Can |
|---|---|
| A visitor | Read every public page, in three languages. There is nothing else |
| An operator, at the command line of the machine | Run the demonstration; check a dataset |

The website has no accounts and accepts no request that changes anything:
every method other than reading is refused, and a test says so.

## Programs and the database (Built: RFC 001, unit 07)

**The operating system.** The program runs as a user of its own without
administrative rights, cannot write to its own binary, and listens on an
address of the machine itself. See [Networking](networking.md).

**The database.** Three roles, none of them an administrator of the
database server. An administrator, here, is a role with one or more of
these attributes: superuser, creating roles, creating databases,
replication, bypassing row security.

| Role | Used by | Schema `core` (records) | Schema `pub` (projection) |
|---|---|---|---|
| `satorom_owner` | `satorom db migrate`, by the operator | Owns it | Owns it |
| `satorom_keeper` | `satorom import apply`; later the tools of review | Read and insert, and no more: **nothing in the records is ever updated or deleted**. One exception in form only: the right that PostgreSQL asks of whoever locks the table of the writers, which has no rows | Read, insert, update, delete |
| `satorom_web` | `satorom serve`, the website | **Nothing** | Read |

All three can read the schema `meta`, the record of applied migrations, so
that each program can check that the database is the one it expects. Only
`satorom_owner` writes it.

Each command accepts only the role that the table names for it. Given
another, it refuses before it reads or writes anything, and names the role
that it needs. Roles belong to a database server and not to one database,
so each site gets a database server of its own.

- The website connects as `satorom_web`. A mistake in one of its queries
  cannot show a record, because the role has no right to read one.
- At start, the website asks the database whether its role may use `core`
  or anything in it, may change anything in `pub` or `meta` or create a
  schema, owns the database or anything in the three schemas, is an
  administrator of the server, or is a member of another role, and refuses
  to start if one answer is yes. A right that everybody has counts as a
  right of the role. Where something can be put right by a statement, the
  refusal gives the statement.
- Writers take a lock that the role of the website cannot take, so that a
  website whose role has fallen into the wrong hands cannot hold up an
  import.
- The password of each role is given to the program through its
  environment, never on the command line, and never appears in a log.
- The operator sets the database up once: a database encoded in UTF-8,
  the three roles, the PostGIS extension, and for `satorom_owner` the right
  to create schemas in that database. The program does not need the rights
  to do any of this, and says which statement is missing.

## People on a site (Proposed: M4 to M7)

Nothing in this section is built or accepted. The RFC of contributions will fix the model of
accounts and capabilities; this is the proposal that it starts from.

### Capabilities

A **grant** says: this account may do this, in this scope, from this day
until that day, granted by that account. The system checks grants. Names
such as "steward" are words for people; the system does not know them.

| Capability | Scope | Lets a person |
|---|---|---|
| `observe` | The site | Submit observations and reports of barriers; see and withdraw their own. Every account has it |
| `help` | An organization | Enter observations for other people, marked as entered by a helper |
| `review` | An area | See submissions that wait; accept, refuse or redact them; handle reports of problems |
| `curate` | An area | Link two places that are the same thing; gather observations into an issue; refer an issue to an organization |
| `answer` | An organization | Answer issues that were referred to the organization, in its name |
| `state` | A place, or all places of an organization | State what the place offers, shown as a statement of the owner |
| `administer` | The site | Grant and withdraw capabilities; suspend an account |
| `handle-requests` | The site | Handle requests about personal data. The only capability that shows a way to sign in |
| `audit` | The site | Read the record of acts of authority |

### Who usually holds what

| A person who is | Holds |
|---|---|
| A visitor | Nothing. No account |
| A contributor | `observe` |
| A helper in an organization | `observe`, `help` for the organization |
| A steward | `review` and `curate` for one or more areas |
| A representative of an organization, including a department of a municipality | `answer` for the organization |
| The owner or operator of a place | `state` for the place |
| An administrator of the site | `administer`, `handle-requests` |
| An auditor | `audit` |

### What each may do

| Act | Visitor | Contributor | Helper | Steward | Representative | Administrator |
|---|---|---|---|---|---|---|
| Read public pages and downloads | yes | yes | yes | yes | yes | yes |
| Report content as wrong or harmful | yes | yes | yes | yes | yes | yes |
| Submit an observation | | yes | yes | yes | yes | yes |
| See, withdraw and delete their own contributions and account | | yes | yes | yes | yes | yes |
| Enter an observation for somebody else | | | their organization | | | |
| See submissions that wait for review | | | | their area | | |
| Accept, refuse or redact a submission | | | | their area, **never their own** | | |
| Link places; create and refer an issue | | | | their area | | |
| Answer an issue; state what a place offers | | | | | their organization or place | |
| See which account a contribution belongs to | | | | a name used inside review only | | with `handle-requests`, on record |
| See a way to sign in of another person | | | | | | with `handle-requests`, on record |
| Grant or withdraw a capability; suspend an account | | | | | | yes, **not for themselves** |
| Change or delete an accepted observation | no | no | no | no | no | **no** |

### Rules

1. **Nobody reviews their own contribution**, and nobody grants themselves a
   capability. Where a site has one administrator only, each of their grants
   is looked at by the auditor or the owner of the site every quarter.
2. **A reviewer sees the submission, not the person.** Review shows a name
   that is the same within review, so that a pattern of abuse can be seen,
   and that is not the way to sign in and not public.
3. **A grant ends.** A capability other than `observe` has an end date, a
   year at most, and is renewed on purpose.
4. **An answer speaks for the organization.** The public sees the name of
   the organization, not of the person.
5. **Redaction deletes.** What a reviewer removes from a submission is gone,
   not hidden.
6. **Every act of authority is recorded**: who, what, on what, when, and the
   reason where the rules ask for one. The role of the application can add
   to this record and cannot change it.
7. **Signing in** needs no password to remember: a link by e-mail or a
   passkey. An account with `administer` or `handle-requests` signs in with
   a passkey.
8. **Removing a person's rights is quick.** A withdrawal takes effect with
   the next request.

### Not decided

- Who the administrators of the first site are. This follows from who
  operates it.
- How stewards are chosen, trained and supported, and by which rules of
  conduct they work.
- Whether a representative has to be confirmed by the organization, and how.

These are with the owner: see
[Open questions and decisions](../project/open-questions.md).

## Roles in the project (Built, as practice)

| Role | Decides or does |
|---|---|
| The owner | Goals, scope, the roadmap, releases, risks. Administers the repository and its settings |
| The architect | Designs: RFCs, decision records, this book. Hands work over in units and reviews every unit |
| The development team | Builds the units of a handoff, with tests, evidence and a review request |
| A contributor from outside | Proposes a change as a pull request, under `CONTRIBUTING.md` |

| Program | May |
|---|---|
| The gates on the build server | Read the repository. Nothing else |
| The publication of this book | One job builds the book and can only read the repository. A second job publishes what the first one built: it may write the pages of the documentation site and ask for the identity token that this needs, and it checks out no code |

Nobody rewrites the history of `main`, and no release or tag is made without
the owner.
