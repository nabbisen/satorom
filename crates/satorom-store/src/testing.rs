//! Fixtures that the tests of this crate share: databases, a vocabulary with
//! every type of value, and histories of imports built from public items of
//! the domain.

use std::collections::BTreeMap;
use std::str::FromStr;
use std::time::{Duration, Instant};

use satorom_domain::area::{Area, LocalGovernmentCode};
use satorom_domain::catalog::PER_PAGE;
use satorom_domain::geo::LonLat;
use satorom_domain::ingest::{Batch, BatchHeader, ContentFingerprint, ExternalId, RecordFacts};
use satorom_domain::place::{Address, PlaceName, Whereabouts};
use satorom_domain::provenance::{Source, SourceFacts, SourceKind};
use satorom_domain::value::AttributeValue;
use satorom_domain::vocabulary::{AttributeKey, ChoiceKey, PlaceKindKey, Vocabulary};
use time::macros::{date, datetime};
use time::{Date, OffsetDateTime};
use tokio_postgres::Client;

pub(crate) mod server;
pub(crate) mod stops;
#[cfg(test)]
mod tests;

use self::server::{Arranged, Template, TestDatabase};
use crate::{DatabaseAddress, Keeper, Outcome, Owner, PgCatalog, Withdrawals};

pub(crate) const RECORDED_AT: OffsetDateTime = datetime!(2026-12-01 03:00 UTC);
pub(crate) const YES: AttributeValue = AttributeValue::Boolean(true);
pub(crate) const NO: AttributeValue = AttributeValue::Boolean(false);
pub(crate) const CITY: &str = "mihon-city-public-toilets";
pub(crate) const TOWN: &str = "another-town-toilets";

/// An attribute of every type, on two kinds of place. It does not change
/// when the built-in vocabulary does.
pub(crate) fn vocabulary() -> Vocabulary {
    Vocabulary::parse(
        r#"
format = 1
version = "0.0.1"

[recency.structural]
fresh_days = 365
dispute_window_days = 60

[recency.operational]
fresh_days = 90
dispute_window_days = 7

[recency.temporary]
fresh_days = 30
dispute_window_days = 3

[[place_kind]]
key = "toilet"

[[place_kind]]
key = "entrance"

[[attribute]]
key = "toilet.wheelchair_accessible"
kinds = ["toilet"]
value = "boolean"
volatility = "structural"
headline = true
filter = true

[[attribute]]
key = "toilet.ostomate_facility"
kinds = ["toilet"]
value = "boolean"
volatility = "structural"
headline = true
filter = true

[[attribute]]
key = "toilet.stall_count"
kinds = ["toilet"]
value = "count"
volatility = "structural"

[[attribute]]
key = "toilet.flush"
kinds = ["toilet"]
value = "choice"
choices = ["button", "sensor"]
volatility = "operational"

[[attribute]]
key = "toilet.handrails"
kinds = ["toilet"]
value = "choices"
choices = ["left", "right"]
volatility = "structural"

[[attribute]]
key = "entrance.door_clear_width"
kinds = ["entrance"]
value = "quantity"
unit = "mm"
tolerance = 20
volatility = "temporary"
"#,
    )
    .unwrap()
}

pub(crate) fn key(text: &str) -> AttributeKey {
    AttributeKey::new(text).unwrap()
}

pub(crate) fn choice(text: &str) -> ChoiceKey {
    ChoiceKey::new(text).unwrap()
}

pub(crate) fn source(slug: &str) -> Source {
    retitled(slug, "公衆トイレ一覧")
}

/// The same source as a manifest with another title states it.
pub(crate) fn retitled(slug: &str, title: &str) -> Source {
    Source::new(SourceFacts {
        slug,
        kind: SourceKind::PublicDataset,
        title,
        publisher: "見本市",
        license: "CC-BY-4.0",
        attribution: "見本市「公衆トイレ一覧」",
        url: Some("https://example.org/opendata/toilets"),
    })
    .unwrap()
}

/// A header. The manifest differs when the date does, as a real one.
pub(crate) fn header(slug: &str, digit: char, as_of: Date) -> BatchHeader {
    BatchHeader {
        source: source(slug),
        fingerprint: ContentFingerprint::from_hex(&digit.to_string().repeat(64)).unwrap(),
        manifest: ContentFingerprint::from_hex(&format!("{:064}", as_of.to_julian_day())).unwrap(),
        as_of,
        recorded_at: RECORDED_AT,
    }
}

pub(crate) fn mihon_city() -> Area {
    Area {
        code: LocalGovernmentCode::parse("99999").unwrap(),
        name: "見本市".to_owned(),
    }
}

/// A record of a toilet in the fictional city, with a reading and values.
pub(crate) fn toilet(
    record: u64,
    id: &str,
    name: &str,
    kana: &str,
    values: &[(&str, AttributeValue)],
) -> RecordFacts {
    RecordFacts {
        record,
        external_id: ExternalId::new(id).unwrap(),
        kind: PlaceKindKey::new("toilet").unwrap(),
        name: PlaceName::new(name, Some(kana), None).unwrap(),
        area: Some(mihon_city()),
        address: Some(Address::new("見本市中央一丁目1番").unwrap()),
        whereabouts: None,
        location: None,
        values: values
            .iter()
            .map(|(attribute, value)| (key(attribute), value.clone()))
            .collect::<BTreeMap<_, _>>(),
    }
}

pub(crate) fn batch(slug: &str, digit: char, as_of: Date, records: Vec<RecordFacts>) -> Batch {
    Batch::assemble(&vocabulary(), header(slug, digit, as_of), records, vec![])
}

/// A file of the fictional city, as of a date.
pub(crate) fn edition(digit: char, as_of: Date, records: Vec<RecordFacts>) -> Batch {
    batch(CITY, digit, as_of, records)
}

pub(crate) const APRIL_2026: Date = date!(2026 - 04 - 01);
pub(crate) const APRIL_2027: Date = date!(2027 - 04 - 01);
pub(crate) const APRIL_2028: Date = date!(2028 - 04 - 01);

/// Three toilets in the fictional city, written out of reading order.
pub(crate) fn three_toilets() -> Vec<RecordFacts> {
    vec![
        toilet(
            1,
            "1",
            "西公園トイレ",
            "ニシコウエントイレ",
            &[
                ("toilet.wheelchair_accessible", NO),
                ("toilet.ostomate_facility", NO),
            ],
        ),
        toilet(
            2,
            "2",
            "東公園トイレ",
            "ヒガシコウエントイレ",
            &[
                ("toilet.wheelchair_accessible", YES),
                ("toilet.ostomate_facility", YES),
            ],
        ),
        toilet(
            3,
            "3",
            "駅前トイレ",
            "エキマエトイレ",
            &[("toilet.wheelchair_accessible", YES)],
        ),
    ]
}

pub(crate) fn two_toilets() -> Vec<RecordFacts> {
    let mut records = three_toilets();
    records.truncate(2);
    records
}

/// The station toilet under a new name, and no longer usable in a wheelchair.
pub(crate) fn station_renamed() -> RecordFacts {
    toilet(
        3,
        "3",
        "駅前広場トイレ",
        "エキマエヒロバトイレ",
        &[("toilet.wheelchair_accessible", NO)],
    )
}

fn renamed_station_file() -> Vec<RecordFacts> {
    let mut records = three_toilets();
    records[2] = station_renamed();
    records
}

/// Places of both kinds, in two areas and in none, with a value of every
/// type, an English name, a description of the whereabouts and a position,
/// and records that are set aside.
pub(crate) fn every_kind_of_thing() -> Vec<RecordFacts> {
    let mut records = three_toilets();
    records[0].values.extend([
        (key("toilet.stall_count"), AttributeValue::Count(4)),
        (
            key("toilet.flush"),
            AttributeValue::Choice(choice("sensor")),
        ),
        (
            key("toilet.handrails"),
            AttributeValue::Choices([choice("left"), choice("right")].into()),
        ),
    ]);
    records[0].name = PlaceName::new("西公園トイレ", None, Some("West Park")).unwrap();
    records[0].whereabouts = Some(Whereabouts::new("改札階の駅務室の隣").unwrap());
    records[0].location = Some(LonLat::new(139.691_706_2, 35.689_487_5).unwrap());
    let mut entrance = toilet(4, "4", "北口", "キタグチ", &[]);
    entrance.kind = PlaceKindKey::new("entrance").unwrap();
    entrance.values = [(
        key("entrance.door_clear_width"),
        AttributeValue::Quantity(850),
    )]
    .into();
    let mut elsewhere = toilet(5, "5", "隣町トイレ", "トナリマチトイレ", &[]);
    elsewhere.area = Some(Area {
        code: LocalGovernmentCode::parse("99998").unwrap(),
        name: "隣町".to_owned(),
    });
    let mut nowhere = toilet(6, "6", "どこかのトイレ", "ドコカノトイレ", &[]);
    nowhere.area = None;
    nowhere.address = None;
    // A record that repeats an identifier is set aside.
    let repeated = toilet(7, "6", "二度目のトイレ", "ニドメノトイレ", &[]);
    records.extend([entrance, elsewhere, nowhere, repeated]);
    records
}

/// More places than fit on two pages, some with each feature.
fn many_toilets() -> Vec<RecordFacts> {
    (1..=PER_PAGE * 2 + 5)
        .map(|number| {
            let values: &[(&str, AttributeValue)] = match number % 4 {
                0 => &[("toilet.wheelchair_accessible", YES)],
                1 => &[("toilet.ostomate_facility", YES)],
                2 => &[
                    ("toilet.wheelchair_accessible", YES),
                    ("toilet.ostomate_facility", YES),
                ],
                _ => &[("toilet.wheelchair_accessible", NO)],
            };
            // Names that are equal in their reading are ordered by identifier.
            let reading = format!("トイレ{:03}", number / 3);
            toilet(
                u64::from(number),
                &number.to_string(),
                &format!("トイレ{number}"),
                &reading,
                values,
            )
        })
        .collect()
}

/// A history of readings, and the vocabulary that reads it.
pub(crate) struct History {
    pub(crate) name: &'static str,
    pub(crate) vocabulary: Vocabulary,
    pub(crate) readings: Vec<Batch>,
}

/// Every history that the tests of the catalog in memory use, the datasets
/// of the demonstration, and some more.
pub(crate) fn histories() -> Vec<History> {
    let mut histories = of_editions();
    histories.extend(of_corrections());
    histories.extend(of_areas_and_sources());
    histories.extend(of_much_content());
    histories
}

/// A history that the vocabulary of the tests reads.
fn history(name: &'static str, readings: Vec<Batch>) -> History {
    History {
        name,
        vocabulary: vocabulary(),
        readings,
    }
}

fn older() -> Batch {
    edition('a', APRIL_2026, three_toilets())
}

fn of_editions() -> Vec<History> {
    let newer = || edition('b', APRIL_2027, renamed_station_file());

    let mut with_a_closed_place = three_toilets();
    let mut closed = toilet(4, "4", "旧庁舎トイレ", "キュウチョウシャトイレ", &[]);
    closed.area = Some(Area {
        code: mihon_city().code,
        name: "旧見本市".to_owned(),
    });
    with_a_closed_place.push(closed);
    let long_ago = edition('a', APRIL_2026, with_a_closed_place);
    let mut moved_on = three_toilets();
    moved_on[1] = toilet(
        2,
        "2",
        "東公園 北トイレ",
        "ヒガシコウエン キタトイレ",
        &[("toilet.wheelchair_accessible", YES)],
    );
    moved_on[2] = station_renamed();
    let recent = edition('b', APRIL_2027, moved_on);

    let mut silent = three_toilets();
    silent[1] = toilet(
        2,
        "2",
        "東公園トイレ",
        "ヒガシコウエントイレ",
        &[("toilet.wheelchair_accessible", YES)],
    );
    let silent = edition('b', APRIL_2027, silent);

    vec![
        history("one file", vec![older()]),
        history("a later file", vec![older(), newer()]),
        history("the same files in the other order", vec![newer(), older()]),
        history(
            "two files of one date",
            vec![older(), edition('b', APRIL_2026, renamed_station_file())],
        ),
        history(
            "two files of one date, the other order",
            vec![edition('b', APRIL_2026, renamed_station_file()), older()],
        ),
        history(
            "a place that is no longer listed",
            vec![older(), edition('b', APRIL_2027, two_toilets())],
        ),
        history(
            "a place that is listed again",
            vec![
                older(),
                edition('b', APRIL_2027, two_toilets()),
                edition('c', APRIL_2028, renamed_station_file()),
            ],
        ),
        history(
            "an older file that comes later",
            vec![recent.clone(), long_ago.clone()],
        ),
        history("an older file that came first", vec![long_ago, recent]),
        history(
            "a newest file that no longer makes a statement",
            vec![older(), silent.clone()],
        ),
        history("the same, in the other order", vec![silent, older()]),
        history(
            "a source whose newest file lists nothing",
            vec![older(), edition('b', APRIL_2027, vec![])],
        ),
    ]
}

/// Files that are read in again, under the same manifest or another.
fn of_corrections() -> Vec<History> {
    let wrong = edition('a', APRIL_2027, three_toilets());
    let right = edition('a', APRIL_2026, three_toilets());
    let between = edition('b', date!(2026 - 10 - 01), two_toilets());
    vec![
        history(
            "a file that comes back at a later date",
            vec![
                older(),
                edition('b', APRIL_2027, two_toilets()),
                edition('a', APRIL_2028, three_toilets()),
            ],
        ),
        history(
            "a batch that is read in again",
            vec![older(), edition('b', APRIL_2026, two_toilets()), older()],
        ),
        history(
            "a batch that is read in twice in a row",
            vec![edition('b', APRIL_2026, two_toilets()), older(), older()],
        ),
        history(
            "a date that is corrected to an earlier one",
            vec![wrong.clone(), right.clone()],
        ),
        history(
            "a correction that lets an edition between speak",
            vec![between, wrong.clone(), right.clone()],
        ),
        history(
            "a correction that is corrected back",
            vec![wrong.clone(), right, wrong],
        ),
    ]
}

fn of_areas_and_sources() -> Vec<History> {
    let renamed_city = Area {
        code: mihon_city().code,
        name: "新見本市".to_owned(),
    };
    let mut harbor = toilet(1, "1", "港トイレ", "ミナトトイレ", &[]);
    harbor.area = Some(renamed_city);
    let town = batch(TOWN, 'c', APRIL_2027, vec![harbor.clone()]);
    let town_of_the_same_day = batch(TOWN, 'c', APRIL_2026, vec![harbor.clone()]);
    harbor.area = None;
    let town_without_area = batch(TOWN, 'd', APRIL_2028, vec![harbor]);
    let plain_town = batch(
        TOWN,
        'c',
        APRIL_2026,
        vec![toilet(1, "1", "港トイレ", "ミナトトイレ", &[])],
    );
    vec![
        history("an area that two sources name", vec![older(), town.clone()]),
        history("the same, read the other way", vec![town.clone(), older()]),
        history(
            "an area that takes the name of another source",
            vec![older(), town, town_without_area],
        ),
        history(
            "an area that two sources of one date name, and one is read again",
            vec![older(), town_of_the_same_day, older()],
        ),
        history("two sources", vec![older(), plain_town]),
    ]
}

fn of_much_content() -> Vec<History> {
    let builtin = Vocabulary::builtin().unwrap();
    let demonstration =
        satorom_import::demo::batches(&builtin, date!(2026 - 12 - 28), RECORDED_AT).unwrap();
    assert_eq!(demonstration.len(), 2);
    vec![
        history(
            "every kind of thing",
            vec![edition('a', APRIL_2026, every_kind_of_thing())],
        ),
        history(
            "a list of several pages",
            vec![edition('a', APRIL_2026, many_toilets())],
        ),
        History {
            name: "the datasets of the demonstration",
            vocabulary: builtin,
            readings: demonstration,
        },
    ]
}

/// A migrated database, and the way into it that writes.
pub(crate) struct Store {
    pub(crate) database: TestDatabase,
    pub(crate) keeper: Keeper,
}

pub(crate) fn address(database: &TestDatabase, role: &str) -> DatabaseAddress {
    DatabaseAddress::from_str(&database.url(role)).unwrap()
}

/// Applies the migrations to a database that is ready for them.
pub(crate) async fn migrate(database: &TestDatabase) -> Arranged<()> {
    Owner::connect(&address(database, "satorom_owner"))
        .await?
        .migrate()
        .await?;
    Ok(())
}

impl Store {
    pub(crate) async fn new() -> Arranged<Self> {
        Self::in_database(TestDatabase::create(Template::Ready).await?).await
    }

    pub(crate) async fn in_database(database: TestDatabase) -> Arranged<Self> {
        migrate(&database).await?;
        let keeper = Keeper::connect(&address(&database, "satorom_keeper")).await?;
        Ok(Self { database, keeper })
    }

    /// Imports a batch, whatever it takes away.
    pub(crate) async fn import(&self, batch: &Batch) -> Arranged<Outcome> {
        Ok(self
            .keeper
            .apply(&vocabulary(), batch, Withdrawals::Allow)
            .await?)
    }

    pub(crate) async fn catalog(&self, vocabulary: Vocabulary) -> Arranged<PgCatalog> {
        Ok(PgCatalog::open(&address(&self.database, "satorom_web"), vocabulary).await?)
    }

    pub(crate) async fn superuser(&self) -> Arranged<Client> {
        self.database.superuser().await
    }
}

/// Waits until a session of the database waits for a lock on a table.
pub(crate) async fn until_waiting(client: &Client, table: &str) {
    let deadline = Instant::now() + Duration::from_secs(600);
    loop {
        let waits: bool = client
            .query_one(
                "SELECT EXISTS (SELECT 1 FROM pg_locks \
                 WHERE NOT granted AND relation = to_regclass($1)::oid)",
                &[&table],
            )
            .await
            .unwrap()
            .get(0);
        if waits {
            return;
        }
        assert!(Instant::now() < deadline, "nothing waits for {table}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// How many rows a table holds.
pub(crate) async fn rows(client: &Client, table: &str) -> i64 {
    client
        .query_one(&format!("SELECT count(*) FROM {table}"), &[])
        .await
        .unwrap()
        .get(0)
}

/// Every row of the projection, as text.
pub(crate) async fn projection(client: &Client) -> Vec<String> {
    let mut all = Vec::new();
    for table in ["area", "source", "place", "condition", "place_source"] {
        let rows = client
            .query(
                &format!("SELECT t::text FROM pub.{table} t ORDER BY 1"),
                &[],
            )
            .await
            .unwrap();
        all.extend(
            rows.iter()
                .map(|row| format!("{table} {}", row.get::<_, String>(0))),
        );
    }
    all
}
