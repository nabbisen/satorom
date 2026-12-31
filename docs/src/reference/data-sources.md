# Data sources and licenses

satorom starts with what public bodies already publish. This page says which
data the program reads, how it reads it, and what the terms of the publishers
ask of an operator.

## The list of public toilets

The first layout that the program reads is the list of public toilets
(公衆トイレ一覧) of the standard open dataset for local governments
(自治体標準オープンデータセット), which the Digital Agency of Japan defines,
and the layout of its predecessor, the recommended dataset
(推奨データセット), which many municipalities still publish.

In a manifest it is `layout = "public-toilets"`.

**How a file is read**

- The encoding is UTF-8, with or without a byte order mark, or Shift_JIS
  (CP932). Anything else is refused.
- The cells are separated by commas. A header row that is one cell with a
  tab or a semicolon in it refuses the file.
- **A record lies on one line.** A record with a line break inside a cell is
  set aside, and the reason names the first and the last line of the file
  that it covers. A header row with a line break inside a cell refuses the
  file. A quotation mark that is never closed makes one cell of all that
  follows it: the reason then shows how far that reaches.
- **A record has as many cells as the header row**, no more and no fewer,
  also when the cells at its end are empty. Another one is set aside, and
  the reason gives both numbers. A row that holds nothing but empty cells is
  passed over, whatever its length.
- Columns are found by their Japanese headers. Their order does not matter,
  and columns that the platform does not use are passed over.
- `有` means yes and `無` means no. **An empty cell means that the publisher
  said nothing.** It is never read as "no".
- A count is a whole number in ASCII digits.
- A position needs both a latitude and a longitude, in degrees, in Japan.
- A line of text, such as a name, a reading or an address, holds at least one
  letter or digit. Where a cell may be empty, as the reading, the English
  name, the place at the address, the address and each of its parts, and the
  name of an area may, a cell of signs alone, such as `－` for "none", or of
  characters that nobody can see, is read as an empty cell. In a name, or in
  any other text that is required, it sets the record aside. So it does in a
  column of answers, of codes or of degrees: a sign is none of those.
- A record with a cell that cannot be read in this way is set aside whole,
  with its reason. So is a record without a name, and a record whose
  identifier an earlier record has used.

**Columns that are used**

| Header | Becomes |
|---|---|
| `ID`, or `NO` in the older layout | The identifier of the record, from which the identifier of the place is derived |
| `名称`, `名称_カナ`, `名称_英語` | The name, its reading, its English form |
| `所在地_全国地方公共団体コード` with `所在地_市区町村` | The area in which the place lies: a code and its name |
| `全国地方公共団体コード` with `地方公共団体名`; in the older layout `都道府県コード又は市区町村コード` with `市区町村名` | The area, where the row does not say where the place lies: the code and the name of the body that manages it |
| `所在地_連結表記` or `住所`; else `所在地_都道府県`, `所在地_市区町村`, `所在地_町字`, `所在地_番地以下` | The address |
| `建物名等(方書)` or `方書` | The building, which is added to the address |
| `設置位置` | Where at the address the toilet is |
| `緯度`, `経度` | The position |
| `車椅子使用者用トイレ有無` | `toilet.wheelchair_accessible` |
| `オストメイト設置トイレ有無` | `toilet.ostomate_facility` |
| `乳幼児用設備設置トイレ有無` | `toilet.baby_care_facility` |
| `バリアフリートイレ数` or `多機能トイレ数` | `toilet.accessible_stall_count` |
| `男女共用トイレ総数` | `toilet.all_gender_stall_count` |

**Which area a record gets.** The columns of an area come in the three pairs
of a code and a name that the two rows of the table above show. The first
pair whose code the row states gives the code; where a row states none, the
area of the manifest is taken. A code of a whole prefecture gives no area.
The name is, in this order: the name in the manifest, where the manifest
names the same code; the name of that pair; the name of another pair of the
row that states the same code. A record with a code and no name in one of
these ways is set aside. **A name whose pair states no code decides
nothing**: it may belong to another municipality.

Not read yet: opening hours, the numbers of other stalls, and the notes.
Opening hours are written in many ways, and a wrong reading would send
somebody to a closed door.

**Tried with real files.** On 2026-12-27 the adapter read the lists that
three municipalities of Tokyo publish, with `satorom import check`. The files
were not kept in the repository.

| Publisher | Encoding | Places | Set aside |
|---|---|---|---|
| 荒川区 | Shift_JIS | 82 | 0 |
| 調布市 | UTF-8 | 35 | 0 |
| 江東区 | UTF-8 | 191 | 0 |

On 2026-12-30, after the rules of reading had become stricter (a record on
one line, as many cells as the header row, a name only with its code), the
three lists were fetched again and read again: the same places, and none
set aside.

Three files are not the country. Files of other municipalities are known to
leave cells empty where they mean "no", to repeat identifiers and to lack
positions. The adapter sets such records aside or shows "no information";
it does not guess.

**Imported and served.** On 2026-12-28 the list of 江東区, as its file of
2026-10-30, was imported into a database set up by the
[running guide](../guide/running.md) and served: 191 places, each with its
credit and its license on every page, in the three languages. Importing the
same file again changed no page, and neither did making the publication
again from the records.

On 2026-12-31 the same was done again with the program as it is after its
second reading (RFC 001, unit 09), with the file as it was published that
day: 191 places, none set aside. Every one of the 646 addresses that the
pages lead to answered, 191 pages of a place in each language among them,
and a page of a place showed the credit and the license. Importing the same
file again, the program reported that nothing that is published had
changed; the publication was made again from the records, with 191 places.
The pages were not compared with those of 2026-12-28.

The trial also showed what a page inherits from a file. The site shows a
publisher's words as the publisher wrote them, and it does not correct
them: a correction of ours would be a statement that nobody made.

- **A reading can be wrong.** 4 of the 191 readings in `名称_カナ` begin
  コウクリツ where the name begins 江東区立 (コウトウクリツ). The page in
  Easy Japanese prints the reading above the name, so the people who rely
  on it most see the fault. It is for the publisher to correct.
- **A name can be written for machines.** All 191 names in `名称_英語`
  hold underscores in place of spaces. The English page shows them so.
  What a page should do with such a name, and what a screen reader makes
  of it, is a question for the work on experience (M2).

## Licenses

Three kinds of thing have three kinds of terms. The license of the software
says nothing about the data that a site holds, and the license of data says
nothing about the software.

| What | License | State |
|---|---|---|
| The software: code, documentation, the vocabulary and the invented data of the demonstration, which is everything in the repository | Apache License 2.0 | In force |
| A change that somebody proposes to the repository | Apache License 2.0, as its section 5 says | In force |
| Data that a site imports | The license of its publisher. Every record keeps it, and licenses are never merged | Built |
| What people state about places on a site: structured statements and their short notes | CC0 1.0: no rights are kept, anybody may use it for any purpose, and no credit is owed, so no name of a contributor has to be published | Decided by the owner on 2026-12-28. Not in effect: no site accepts observations yet, and a legal review comes before the first one |

### Licenses of imported data

A source is accepted only under a license that the platform knows, because
each license asks for something and the platform has to do it.

| Code | License | What it asks of an operator |
|---|---|---|
| `CC-BY-4.0` | Creative Commons Attribution 4.0 International | Credit the publisher; say if the data was changed |
| `CC-BY-2.1-JP` | Creative Commons Attribution 2.1 Japan | Credit the publisher |
| `CC0-1.0` | Creative Commons Zero 1.0 | Nothing. The platform credits the source all the same |
| `PDL-1.0` | Public Data License 1.0 (公共データ利用規約 第1.0版) | Credit the source; say if the data was edited |
| `Apache-2.0` | Apache License 2.0 | Used by the invented data of the demonstration |

This table is a reading aid. The text of the license and the terms on the
publisher's site decide, and the operator who imports a file is responsible
for the credit line in its manifest.

**How the platform keeps the terms**

- The license and the credit stay with every record. Licenses are never
  merged into one.
- The credit is shown on the page of every place that uses the source, and
  on the page of all sources. The list of places has no credit line of its
  own: like every page, it links to the page of all sources.
- Data under a license that requires sharing alike, such as the Open
  Database License (ODbL), cannot be mixed into a dataset that is published
  under other terms. Until exports exist that keep such sources apart,
  **such a license is not accepted**: the program refuses a manifest that
  names one. OpenStreetMap data therefore cannot be imported yet.

## Sources that are being looked at

Not read by the program. Listed so that nobody has to find them again.

| Source | Holds | Note |
|---|---|---|
| The Walking Space Network data of the Ministry of Land, Infrastructure, Transport and Tourism (歩行空間ネットワークデータ, ほこナビ) | Widths, slopes and steps of pedestrian routes, and facilities | Published under PDL 1.0. Covers few areas |
| National Land Numerical Information, administrative areas (国土数値情報 N03) | The boundaries of municipalities | For showing an area and for assigning a position to one |
| The address base registry (アドレス・ベース・レジストリ) | Addresses and their positions | For positions of records that have an address only |
| The maps of the Geospatial Information Authority (地理院タイル) | Background maps | May be displayed with credit. The site links to GSI Maps and embeds nothing |
| OpenStreetMap, Wheelmap | Wheelchair accessibility of places | Under ODbL, which is not accepted yet: see above |

## Publishing data that satorom can read

If you publish for a municipality: use the standard layout as it is defined,
keep the identifier of a record stable from one edition to the next, write
`無` where you mean "no", give both coordinates, and state the license and
the date of the last update beside the file. Those five things decide how
much of your work reaches the people who need it.
