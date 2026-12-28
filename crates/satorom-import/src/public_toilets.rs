//! The list of public toilets (公衆トイレ一覧).
//!
//! The layout is defined by the Digital Agency of Japan as part of the
//! standard open dataset for local governments (自治体標準オープンデータセット).
//! This adapter reads version 3 of that definition and the layout of its
//! predecessor, the recommended dataset (推奨データセット), which many
//! municipalities still publish. Columns are found by their Japanese
//! headers, so their order does not matter and columns that the platform
//! does not use are passed over.
//!
//! What is read strictly, because guessing would put words into the mouth of
//! the publisher:
//!
//! * "有" means yes and "無" means no. An empty cell means that the publisher
//!   said nothing, which is not "no".
//! * A count is a whole number in ASCII digits.
//! * A position is given by both a latitude and a longitude, in degrees, and
//!   lies in Japan.
//!
//! A record with a cell that cannot be read in this way is set aside whole.

use std::collections::{BTreeMap, HashMap};

use csv::StringRecord;
use satorom_domain::area::{Area, LocalGovernmentCode};
use satorom_domain::geo::LonLat;
use satorom_domain::ingest::{ExternalId, RecordFacts, Rejection, RejectionReason};
use satorom_domain::place::{Address, PlaceName, Whereabouts};
use satorom_domain::text::{TextError, clean_optional_line};
use satorom_domain::value::AttributeValue;
use satorom_domain::vocabulary::{AttributeKey, KeyError, PlaceKindKey};

use crate::manifest::AREA_NAME_MAX_CHARS;

#[cfg(test)]
mod tests;

/// The kind of place that every record of this layout describes.
pub(crate) const PLACE_KIND: &str = "toilet";

/// The columns that say whether a toilet has a feature, and the attribute
/// that each of them states.
pub(crate) const FLAGS: [(&str, &str); 3] = [
    ("車椅子使用者用トイレ有無", "toilet.wheelchair_accessible"),
    ("オストメイト設置トイレ有無", "toilet.ostomate_facility"),
    ("乳幼児用設備設置トイレ有無", "toilet.baby_care_facility"),
];

/// The columns that count toilets, under each of their headers, and the
/// attribute that each of them states.
pub(crate) const COUNTS: [(&[&str], &str); 2] = [
    (
        &["バリアフリートイレ数", "多機能トイレ数"],
        "toilet.accessible_stall_count",
    ),
    (&["男女共用トイレ総数"], "toilet.all_gender_stall_count"),
];

const ID: [&str; 2] = ["ID", "NO"];
const NAME: &str = "名称";
const NAME_KANA: &str = "名称_カナ";
const NAME_ENGLISH: &str = "名称_英語";
const LOCATION_CODE: &str = "所在地_全国地方公共団体コード";
const BODY_CODE: [&str; 2] = ["全国地方公共団体コード", "都道府県コード又は市区町村コード"];
const BODY_NAME: &str = "地方公共団体名";
const MUNICIPALITY: [&str; 2] = ["所在地_市区町村", "市区町村名"];
const ADDRESS: [&str; 2] = ["所在地_連結表記", "住所"];
const ADDRESS_PARTS: [&str; 4] = [
    "所在地_都道府県",
    "所在地_市区町村",
    "所在地_町字",
    "所在地_番地以下",
];
const BUILDING: [&str; 2] = ["建物名等(方書)", "方書"];
const WHEREABOUTS: &str = "設置位置";
const LATITUDE: &str = "緯度";
const LONGITUDE: &str = "経度";

/// Why a file does not have this layout.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LayoutError {
    /// The file has no header row.
    #[error("the file has no header row")]
    NoHeader,
    /// A column that the layout cannot do without is absent.
    #[error("the column `{0}` is missing: this is not a list of public toilets")]
    MissingColumn(&'static str),
    /// The vocabulary key that the adapter uses is malformed.
    #[error(transparent)]
    Key(#[from] KeyError),
}

/// Where the columns of interest are in a file.
struct Columns {
    id: (usize, &'static str),
    name: usize,
    name_kana: Option<usize>,
    name_english: Option<usize>,
    location_code: Option<usize>,
    body_code: Option<(usize, &'static str)>,
    body_name: Option<usize>,
    municipality: Option<usize>,
    address: Option<usize>,
    address_parts: Vec<usize>,
    building: Option<usize>,
    whereabouts: Option<usize>,
    latitude: Option<usize>,
    longitude: Option<usize>,
    flags: Vec<(usize, &'static str, AttributeKey)>,
    counts: Vec<(usize, &'static str, AttributeKey)>,
}

impl Columns {
    fn find(headers: &StringRecord) -> Result<Self, LayoutError> {
        let mut positions: HashMap<String, usize> = HashMap::new();
        for (index, header) in headers.iter().enumerate() {
            // The first of two columns with the same header is the one that counts.
            positions.entry(normalize_header(header)).or_insert(index);
        }
        let one = |header: &str| positions.get(header).copied();
        let first = |headers: &[&'static str]| {
            headers
                .iter()
                .find_map(|header| one(header).map(|index| (index, *header)))
        };

        let mut flags = Vec::new();
        for (header, attribute) in FLAGS {
            if let Some(index) = one(header) {
                flags.push((index, header, AttributeKey::new(attribute)?));
            }
        }
        let mut counts = Vec::new();
        for (headers, attribute) in COUNTS {
            if let Some((index, header)) = first(headers) {
                counts.push((index, header, AttributeKey::new(attribute)?));
            }
        }

        Ok(Self {
            id: first(&ID).ok_or(LayoutError::MissingColumn(ID[0]))?,
            name: one(NAME).ok_or(LayoutError::MissingColumn(NAME))?,
            name_kana: one(NAME_KANA),
            name_english: one(NAME_ENGLISH),
            location_code: one(LOCATION_CODE),
            body_code: first(&BODY_CODE),
            body_name: one(BODY_NAME),
            municipality: first(&MUNICIPALITY).map(|(index, _)| index),
            address: first(&ADDRESS).map(|(index, _)| index),
            address_parts: ADDRESS_PARTS
                .iter()
                .filter_map(|header| one(header))
                .collect(),
            building: first(&BUILDING).map(|(index, _)| index),
            whereabouts: one(WHEREABOUTS),
            latitude: one(LATITUDE),
            longitude: one(LONGITUDE),
            flags,
            counts,
        })
    }
}

/// A header without the differences that do not matter: surrounding
/// whitespace and the width of its parentheses.
fn normalize_header(header: &str) -> String {
    header
        .chars()
        .filter(|character| !character.is_whitespace() && *character != '\u{feff}')
        .map(|character| match character {
            '（' => '(',
            '）' => ')',
            other => other,
        })
        .collect()
}

/// Reads the records of a list of public toilets.
///
/// Returns what was read of each record, and the records that could not be
/// read with the reason for each.
///
/// # Errors
///
/// Returns a [`LayoutError`] when the file as a whole is not such a list.
pub fn read(
    text: &str,
    default_area: Option<&Area>,
) -> Result<(Vec<RecordFacts>, Vec<Rejection>), LayoutError> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(text.as_bytes());
    let headers = reader.headers().map_err(|_| LayoutError::NoHeader)?.clone();
    if headers.iter().all(|header| header.trim().is_empty()) {
        return Err(LayoutError::NoHeader);
    }
    let columns = Columns::find(&headers)?;
    let kind = PlaceKindKey::new(PLACE_KIND)?;

    let mut records = Vec::new();
    let mut rejections = Vec::new();
    for (index, row) in reader.records().enumerate() {
        let record = index as u64 + 1;
        let row = match row {
            Ok(row) => row,
            Err(error) => {
                let reason = RejectionReason::Invalid {
                    field: "record".to_owned(),
                    problem: error.to_string(),
                };
                rejections.push(Rejection { record, reason });
                continue;
            }
        };
        // Spreadsheet programs write rows of nothing but separators after the data.
        if row.iter().all(blank) {
            continue;
        }
        match facts(&columns, &kind, record, &row, default_area) {
            Ok(facts) => records.push(facts),
            Err(reason) => rejections.push(Rejection { record, reason }),
        }
    }
    Ok((records, rejections))
}

fn blank(cell: &str) -> bool {
    cell.chars().all(char::is_whitespace)
}

fn missing(field: &str) -> RejectionReason {
    RejectionReason::Missing {
        field: field.to_owned(),
    }
}

fn invalid(field: &str, problem: impl Into<String>) -> RejectionReason {
    RejectionReason::Invalid {
        field: field.to_owned(),
        problem: problem.into(),
    }
}

fn text_problem(field: &str, error: &TextError) -> RejectionReason {
    match error {
        TextError::Empty => missing(field),
        TextError::TooLong { .. } => invalid(field, error.to_string()),
    }
}

fn facts(
    columns: &Columns,
    kind: &PlaceKindKey,
    record: u64,
    row: &StringRecord,
    default_area: Option<&Area>,
) -> Result<RecordFacts, RejectionReason> {
    let cell = |index: usize| row.get(index).unwrap_or("");
    let optional = |index: Option<usize>| index.map_or("", cell);

    let (id_index, id_header) = columns.id;
    let external_id =
        ExternalId::new(cell(id_index)).map_err(|error| text_problem(id_header, &error))?;
    if blank(cell(columns.name)) {
        return Err(missing(NAME));
    }
    let name = PlaceName::new(
        cell(columns.name),
        Some(optional(columns.name_kana)),
        Some(optional(columns.name_english)),
    )
    .map_err(|error| text_problem(NAME, &error))?;

    let address = address(columns, row).map_err(|error| text_problem(ADDRESS[0], &error))?;
    let whereabouts = match optional(columns.whereabouts) {
        text if blank(text) => None,
        text => Some(Whereabouts::new(text).map_err(|error| text_problem(WHEREABOUTS, &error))?),
    };

    let mut values = BTreeMap::new();
    for (index, header, attribute) in &columns.flags {
        let value = match cell(*index).trim() {
            "" => continue,
            "有" => true,
            "無" => false,
            _ => return Err(invalid(header, "expected 有 or 無")),
        };
        values.insert(attribute.clone(), AttributeValue::Boolean(value));
    }
    for (index, header, attribute) in &columns.counts {
        let text = cell(*index).trim();
        if text.is_empty() {
            continue;
        }
        let digits = text.bytes().all(|byte| byte.is_ascii_digit());
        let count = text.parse::<u32>().ok().filter(|_| digits);
        let count = count.ok_or_else(|| invalid(header, "expected a whole number"))?;
        values.insert(attribute.clone(), AttributeValue::Count(count));
    }

    Ok(RecordFacts {
        record,
        external_id,
        kind: kind.clone(),
        name,
        area: area(columns, row, default_area)?,
        address,
        whereabouts,
        location: location(columns, row)?,
        values,
    })
}

/// The address: the joined form when the file has one, else its parts put
/// together, and then the name of the building.
fn address(columns: &Columns, row: &StringRecord) -> Result<Option<Address>, TextError> {
    let cell = |index: usize| row.get(index).unwrap_or("");
    let mut text = columns.address.map_or_default(cell).trim().to_owned();
    if text.is_empty() {
        text = columns
            .address_parts
            .iter()
            .map(|index| cell(*index).trim())
            .collect();
    }
    if let Some(building) = columns.building.map(cell)
        && !blank(building)
    {
        text.push(' ');
        text.push_str(building);
    }
    if blank(&text) {
        Ok(None)
    } else {
        Address::new(&text).map(Some)
    }
}

/// The local government area of a record.
///
/// The code of where the toilet is counts before the code of the body that
/// manages it, and both count before the default of the file. A code that
/// names a whole prefecture says too little and gives no area.
fn area(
    columns: &Columns,
    row: &StringRecord,
    default_area: Option<&Area>,
) -> Result<Option<Area>, RejectionReason> {
    let cell = |index: usize| row.get(index).unwrap_or("");
    let stated = [
        columns.location_code.map(|index| (index, LOCATION_CODE)),
        columns.body_code,
    ]
    .into_iter()
    .flatten()
    .find(|(index, _)| !blank(cell(*index)));
    let code = match stated {
        Some((index, header)) => LocalGovernmentCode::parse(cell(index).trim())
            .map_err(|error| invalid(header, error.to_string()))?,
        None => return Ok(default_area.cloned()),
    };
    if code.is_prefecture() {
        return Ok(None);
    }
    if let Some(default) = default_area
        && default.code == code
    {
        return Ok(Some(default.clone()));
    }

    let municipality = columns.municipality.map_or_default(cell);
    let name = if blank(municipality) {
        // 「北海道札幌市」 names the prefecture too: the code says that already.
        let body = columns.body_name.map_or_default(cell).trim();
        code.prefecture()
            .and_then(|prefecture| body.strip_prefix(prefecture.name_ja))
            .unwrap_or(body)
    } else {
        municipality
    };
    match clean_optional_line(name, AREA_NAME_MAX_CHARS) {
        Ok(Some(name)) => Ok(Some(Area { code, name })),
        Ok(None) => Err(missing(MUNICIPALITY[0])),
        Err(error) => Err(invalid(MUNICIPALITY[0], error.to_string())),
    }
}

fn location(columns: &Columns, row: &StringRecord) -> Result<Option<LonLat>, RejectionReason> {
    let cell = |index: Option<usize>| index.and_then(|index| row.get(index)).unwrap_or("").trim();
    let (latitude, longitude) = (cell(columns.latitude), cell(columns.longitude));
    if latitude.is_empty() && longitude.is_empty() {
        return Ok(None);
    }
    let degrees = |header: &str, text: &str| {
        if text.is_empty() {
            return Err(missing(header));
        }
        // Only plain decimal numbers: `f64` would also read "inf" and "1e2".
        let plain = text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'-'));
        text.parse::<f64>()
            .ok()
            .filter(|_| plain)
            .ok_or_else(|| invalid(header, "expected a number of degrees"))
    };
    let latitude = degrees(LATITUDE, latitude)?;
    let longitude = degrees(LONGITUDE, longitude)?;
    let position =
        LonLat::new(longitude, latitude).map_err(|error| invalid(LATITUDE, error.to_string()))?;
    if position.is_within_japan() {
        Ok(Some(position))
    } else {
        Err(invalid(
            LATITUDE,
            "the position is not in Japan; are latitude and longitude swapped?",
        ))
    }
}
