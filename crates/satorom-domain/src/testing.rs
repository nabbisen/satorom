//! Fixtures that the tests of this crate share.

use std::collections::BTreeMap;

use time::macros::datetime;
use time::{Date, OffsetDateTime};

use crate::area::{Area, LocalGovernmentCode};
use crate::geo::LonLat;
use crate::ingest::{BatchHeader, ContentFingerprint, ExternalId, RecordFacts};
use crate::place::{Address, PlaceName, Whereabouts};
use crate::provenance::{Source, SourceFacts, SourceKind};
use crate::value::AttributeValue;
use crate::vocabulary::{AttributeKey, PlaceKindKey, Vocabulary};

/// When the fixtures say that they were read in.
pub(crate) const RECORDED_AT: OffsetDateTime = datetime!(2026-12-01 03:00 UTC);

pub(crate) const YES: AttributeValue = AttributeValue::Boolean(true);
pub(crate) const NO: AttributeValue = AttributeValue::Boolean(false);

/// A small vocabulary that does not change when the built-in one does.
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
key = "entrance.door_clear_width"
kinds = ["entrance"]
value = "quantity"
unit = "mm"
tolerance = 20
volatility = "structural"
"#,
    )
    .unwrap()
}

pub(crate) fn key(text: &str) -> AttributeKey {
    AttributeKey::new(text).unwrap()
}

pub(crate) fn kind(text: &str) -> PlaceKindKey {
    PlaceKindKey::new(text).unwrap()
}

pub(crate) fn source(slug: &str) -> Source {
    Source::new(SourceFacts {
        slug,
        kind: SourceKind::PublicDataset,
        title: "公衆トイレ一覧",
        publisher: "見本市",
        license: "CC-BY-4.0",
        attribution: "見本市「公衆トイレ一覧」",
        url: Some("https://example.org/opendata/toilets"),
    })
    .unwrap()
}

/// The fingerprint of a file of which only one digit is of interest.
pub(crate) fn fingerprint(digit: char) -> ContentFingerprint {
    ContentFingerprint::from_hex(&digit.to_string().repeat(64)).unwrap()
}

/// The fingerprint of a manifest that dates its file so: as a real
/// manifest, it differs when the date does.
pub(crate) fn manifest_fingerprint(as_of: Date) -> ContentFingerprint {
    ContentFingerprint::from_hex(&format!("{:064}", as_of.to_julian_day())).unwrap()
}

pub(crate) fn header(slug: &str, digit: char, as_of: Date) -> BatchHeader {
    BatchHeader {
        source: source(slug),
        fingerprint: fingerprint(digit),
        manifest: manifest_fingerprint(as_of),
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
        kind: kind("toilet"),
        name: PlaceName::new(name, Some(kana), None).unwrap(),
        area: Some(mihon_city()),
        address: Some(Address::new("見本市中央一丁目1番").unwrap()),
        whereabouts: Some(Whereabouts::new("公園の北口の横").unwrap()),
        location: Some(LonLat::new(139.75, 35.68).unwrap()),
        values: values
            .iter()
            .map(|(attribute, value)| (key(attribute), value.clone()))
            .collect(),
    }
}

pub(crate) fn values(pairs: &[(&str, AttributeValue)]) -> BTreeMap<AttributeKey, AttributeValue> {
    pairs
        .iter()
        .map(|(attribute, value)| (key(attribute), value.clone()))
        .collect()
}
