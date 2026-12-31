# Networking

Which machines and programs talk to which, over what, and what is refused.
The design is for one machine, because that is what a small operator can
look after. The states *Built*, *Designed* and *Proposed* are used as the
page [Requirements](../project/requirements.md) defines them.

## The picture

```text
                        the internet
                             │  HTTPS, port 443   (port 80 only redirects)
                 ┌───────────▼────────────┐
                 │         proxy          │  TLS, HSTS, limits of rate and size,
                 │   (the operator's)     │  its own log
                 └───────────┬────────────┘
                             │  HTTP/1.1, 127.0.0.1:8080
                 ┌───────────▼────────────┐
                 │     satorom serve      │  no TLS, no client address used,
                 │   role: satorom_web    │  security headers, 15 s limit
                 └───────────┬────────────┘
                             │  PostgreSQL protocol, local socket or 127.0.0.1:5432
                 ┌───────────▼────────────┐
                 │       PostgreSQL       │  listens on the machine itself only
                 └───────────▲────────────┘
                             │  same, role: satorom_keeper or satorom_owner
                 ┌───────────┴────────────┐
                 │  satorom import apply  │  run by the operator, at the machine
                 │  satorom db migrate    │
                 └────────────────────────┘

        the operator ──▶ SSH with keys ──▶ the machine
```

Of what is inside the frame of the machine, the program and its database
are *Built*; the proxy, the
service and the firewall are *Designed*, and an operator sets them up by
hand today. The lines between the boxes are
the boundaries of trust of the [threat model](security.md).

## What listens

| Program | Address | From where | State |
|---|---|---|---|
| The proxy | 443 and 80, on the public address | Anywhere | The operator's. Not part of the project |
| The website (`satorom serve`, today `satorom demo`) | `127.0.0.1:8080` by default | The machine itself | Built. The default is not reachable from outside |
| PostgreSQL | A local socket, or `127.0.0.1:5432` | The machine itself | Built: the program refuses an address of another host |
| SSH | 22, or as the operator chooses | The operator. Keys only, no passwords | The operator's |

Nothing else listens. The program has no port for administration, no port
for metrics and no interface for debugging.

## What the program connects to

| Program | Connects to | State |
|---|---|---|
| The website | The database. **Nothing else, and nothing outside the machine** | Built: the demonstration makes no connection at all, and `serve` connects to the database on the machine only |
| The commands of the operator | The database | Built |
| Sending mail for signing in | The operator's mail service, with TLS | Proposed (M4). The first and only connection to the outside |

**The program never fetches an address that somebody gave it.** A dataset is
a file that the operator obtained; a manifest names a web address only to
show it as a link. There is therefore no way to make the server request
something on an attacker's behalf.

A firewall on the machine can enforce this: allow 443 and 80 in, SSH in from
the operator, and nothing out except what the operating system needs for
its updates and, later, the mail service.

## What a page makes the browser connect to

Nothing but the site. A page loads its HTML and one stylesheet from the same
origin, and the content security policy forbids everything else: scripts,
frames, fonts, media, and connections to other origins. *Built, and tested.*

A page contains links to other sites: to GSI Maps for a position, to the
text of a license, to the page of a source, to the repository. They are
followed only when the visitor chooses, they are marked as leaving the site,
and the browser is told to send no referring address
([ADR 0012](../adr/0012-no-third-party-runtime-services.md)).

## Between the proxy and the program

| Topic | Rule | State |
|---|---|---|
| Protocol | HTTP/1.1, without TLS, on the machine itself. The proxy speaks HTTP/2 or HTTP/3 to browsers | Built |
| TLS | Ended at the proxy. TLS 1.2 or newer; certificates renewed automatically | The operator's |
| `Strict-Transport-Security` | Set by the proxy, which knows the name of the site. The program does not set it | By design |
| Other security headers | Set by the program on every response that the site makes, and they replace any that were there. The answers of the HTTP library to what is no request (400, 414, 431) have no body and do not carry them: a proxy that wants them on every answer adds them | Built |
| The client's address | The program does not read it, does not log it, and does not trust `Forwarded` or `X-Forwarded-For` | Built |
| The name of the host | The program builds no absolute address from the `Host` header. Its links are relative to the site | Built |
| Limits of time | In the program, for every wait on a connection: 15 seconds for the head of a request, 15 for the answer, 30 until the client has taken the answer; and 20 seconds for the program's own end, with 2 more for its log where that is not taken. At most 256 connections at a time, and fewer where the process may open fewer than 304 files. The proxy may be stricter | Built in the program |
| Limits of size | The program reads no body. The proxy should refuse large headers and bodies | The operator's |
| Limits of rate | At the proxy, by address | The operator's. The program has none |
| Methods | Reading only. Every other method is refused | Built |
| Caching | Pages: revalidated every time. The stylesheet: for a year, under an address that changes with its content | Built |
| Health | `/healthz`: the program runs. `/readyz`: it can read its data. The proxy need not publish them | Built |

When accounts exist, a limit of rate will need the client's address, and the
program will take it from the proxy, from the machine itself only.
*Proposed (M4).*

## Between the program and the database (Built: unit 07)

- The database listens on the machine itself. It is not reachable from the
  network.
- Unit 07 supports a database on the same machine only, and **refuses to
  connect to another host**. A database on another machine needs TLS between
  the two, and that is added before it is allowed, not after.
- Each program connects with the role of its task, see
  [Roles and permissions](roles-and-permissions.md).
- The website keeps a small pool of connections, and gives up on one that
  does not answer within 5 seconds. When the database is away, pages say
  that the site cannot answer, `/readyz` says not ready, and the program
  goes on and recovers by itself.

## Names and certificates

For the operator of a public site. *Proposed, for M3.*

- One name for the site, with records for IPv4 and IPv6.
- A record that names the one authority allowed to issue certificates for
  the name.
- Redirect port 80 to 443, and serve nothing else there.
- No other service on the same name. A separate name for anything that is
  not the site, so that it shares no cookies with it later.

## Not designed

- **More than one machine.** A second machine for the database, replicas, or
  a balancer of load. Nothing in the program prevents it, and nothing
  provides for it.
- **A network for delivering content.** A cache in front of the site would
  see every request of every visitor. It needs a decision record of its own.
- **Protection against a flood of requests** beyond the limits of a proxy.
