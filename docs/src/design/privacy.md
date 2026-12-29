# Privacy

Information about accessibility is close to information about disability. A
person who reports that a ramp is too steep may be telling the world that
they use a wheelchair, where they live and when they go out. The platform is
designed so that taking part does not cost a person their privacy.

This page states the design. Nothing on it is legal advice, and the points
that need a lawyer are listed on
[Law and standards](../reference/law-and-standards.md).

## What the program processes today

No personal data. In this milestone the program has

- no account, no form that asks for anything about a person, and no cookie;
- no script, so nothing runs in the browser that could collect anything;
- no request to a third party: no fonts, map tiles, analytics or embedded
  media. A link to GSI Maps is a link, followed only when the visitor
  chooses, and the browser is told not to send the referring address;
- a log with one line per request that holds the method, the route as a
  pattern (`/{locale}/places/{id}`, not the address asked for), the status
  and the duration. It holds no address of a client, no query and no
  browser name;
- a database, when an operator imports a dataset, with the records of that
  dataset and what is published from them. Nothing in it is about a
  visitor, and a request of a visitor writes nothing to it. An import is
  recorded with its source, the fingerprints of its file and manifest, and
  the time: not with who ran it.

The datasets that it reads describe public facilities and hold no personal
data. An adapter refuses a file that lacks the columns by which its layout
is known, for the list of public toilets an identifier and a name. Every
other column is optional, so a table of another kind that has these two
would be read: the operator states the layout in the manifest and reads
the report of `import check` before anything is taken in.

**What an operator must look after.** A web server or a proxy in front of
the program keeps its own log, usually with client addresses. That log is
personal data under Japanese law when it can be linked to a person, and its
retention is the operator's decision. The program cannot see or limit it.

## Commitments for what comes next

These bind the design of contributions. Each has a decision record.

**1. No profile of disability.**
The platform does not ask what disability a person has, does not infer it,
and has no field in which it could be kept. A contributor may say under
which circumstances an observation was made ("with a manual wheelchair",
"with a white cane"). That context belongs to the observation, not to the
person, and it is not shown in a way that links observations of one person.
See [ADR 0006](../adr/0006-context-not-profile.md).

**2. The public sees a projection.**
What the platform keeps and what it publishes are two things. The public
side reads a projection that holds no identity, no free text that has not
been reviewed, and no exact time of an observation. Publication is a step
with rules that can be read and tested. See
[ADR 0004](../adr/0004-publication-projection.md).

**3. Positions are generalized in a stable way.**
An observation is attached to a public place, or to a cell of the national
grid (JIS X 0410). The position of the device is not published, and routes
of movement are not collected by default. A random offset is never used: it
can be averaged away, and it puts points where nothing is. See
[ADR 0005](../adr/0005-location-privacy.md).

**4. Identifiers reveal nothing.**
Identifiers carry no timestamp and no counter. A public address of a
contribution does not tell when it was made or how many came before.

**5. Little is collected, and for a stated purpose.**
An account needs a way to sign in and nothing more. Reading never needs an
account. Each further item of data needs a purpose that is written down
before it is collected.

**6. Deletion reaches everything.**
When a person asks for deletion, the request reaches the records, the
projection, the exports that the platform still controls, and backups
within a stated time. What has been published as open data and copied by
others cannot be recalled, and the platform says so before anybody
contributes.

**7. Honest words.**
The platform says "privacy-masked", not "anonymous". Data from which names
have been removed can still be personal data, and statistics about few
people can still point to one of them. Counts below a threshold are not
published.

**8. Helpers are part of the design.**
When somebody enters an observation for another person, the platform records
that it was entered by a helper, and asks for no more about the other person
than about any contributor.

## Under Japanese law

Read on 2026-12-27; to be confirmed by a lawyer before any personal data is
collected.

- Whoever operates a site that handles personal data is a business operator
  under the Act on the Protection of Personal Information, whether a
  company, a non-profit or an association without legal personality.
- Information that a person has a disability is special care-required
  personal information (要配慮個人情報). It may be acquired only with consent,
  and a leak of it must be reported whatever the number of people. This is
  why commitment 1 is the first.
- A person can ask for disclosure, correction and, under conditions, for
  the end of use. The law gives no unconditional right to deletion;
  commitment 6 goes further than the law on purpose.
- Where data is stored abroad or handled by a provider abroad, the person
  must be told about the country. A site is hosted in Japan unless the owner
  decides otherwise.
- A photograph in which a person can be recognized is personal data.
  Photographs are not accepted until the platform can review them.

## Before the platform collects personal data

The following are conditions, not intentions. They are part of the roadmap
and need the owner's decisions:

1. An operator is named who is responsible for the data.
2. A privacy impact assessment is written and reviewed.
3. A lawyer has answered the open questions.
4. A privacy notice exists in Japanese, Easy Japanese and English.
5. People with disabilities have reviewed the design of contributions.
