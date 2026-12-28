# Running satorom

Today the program does two things: it serves a demonstration, and it checks
whether it can read a dataset. It cannot run a real site yet, because it does
not store anything. That comes with the store (RFC 001, unit 07).

## Build

You need the Rust toolchain; `rustup` installs the release that the
repository names.

```sh
git clone https://github.com/nabbisen/satorom
cd satorom
cargo build --release -p satorom
```

The program is `target/release/satorom`. It is one file and needs nothing
else to run.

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
| `--listen ADDRESS` or `SATOROM_LISTEN` | The address and port to listen on | `127.0.0.1:8080` |
| `SATOROM_LOG` | How much is logged: `error`, `warn`, `info`, `debug` | `info` |

The log goes to the standard error stream, one line per request, without
addresses of clients. The program stops on `Ctrl-C` or `SIGTERM` after it has
answered the requests that are under way.

The demonstration is not meant to be put on the internet. It has no limit of
the rate of requests and no TLS: both belong to a proxy in front of it.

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
  recognized: compare its header with
  [the layout](../reference/data-sources.md).
- **Set aside** lists the records that could not be read, with the number of
  the record and the reason. They are not repaired. Tell the publisher, or
  correct the file and say so in the credit line as the license requires.
- The program ends with success when the dataset as a whole can be read,
  even if records were set aside. It fails when the manifest is wrong or the
  file cannot be read at all.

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
- `as_of` is the date as of which the publisher stated what the file says:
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
