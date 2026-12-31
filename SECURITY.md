# Security

## Reporting a vulnerability

**Please do not open a public issue for a vulnerability.**

Report it in private through the repository on GitHub: open the *Security*
tab and choose *Report a vulnerability*. If that button is not offered to
you, open an issue that says only that you have a security report and asks
for a private way to send it. Do not put any detail into that issue.

Tell us, as far as you can:

- what you found, and where;
- how to reproduce it;
- what somebody could do with it.

You will get an answer. The project is small, so it may take a few days.
We will confirm the report, fix it, release the fix, and then say publicly
what it was, with credit to you if you want it.

## What is in scope

- The code in this repository.
- The way the documentation tells an operator to run a site.

A site that somebody runs with this software is the responsibility of its
operator. If you find a problem on such a site, tell its operator; if the
cause is in this code, tell us as well.

## Supported versions

The newest release gets security fixes. That is 0.1.0, a release of the
source for trying: it is not ready to run a public site.

## What the project does for security

The [threat model](./docs/src/design/security.md) lists the threats that
were considered, the controls, and the risks that are left. It says plainly
what has not been done: there has been no review by anybody outside the
project yet.
