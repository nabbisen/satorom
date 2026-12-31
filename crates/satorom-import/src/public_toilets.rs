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
//! * A record lies on one line. A cell may be written in quotation marks, but
//!   a mark that is never closed would make one cell of every row after it,
//!   so a record with a line break inside a cell is set aside, and a header
//!   row with one refuses the file.
//! * A record has as many cells as the header row. With a cell more or less,
//!   every answer after it would be read from another column.
//! * A name of an area is taken only from where its code is.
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
const MUNICIPALITY: &str = "所在地_市区町村";
const BODY_CODE: &str = "全国地方公共団体コード";
const BODY_NAME: &str = "地方公共団体名";
const OLDER_CODE: &str = "都道府県コード又は市区町村コード";
const OLDER_NAME: &str = "市区町村名";

/// The pairs of a code and a name by which a list names an area, in the order
/// in which their codes count: where the place lies; the body that manages
/// it; and, in the older layout, the municipality.
const AREA_PAIRS: [(&str, &str); 3] = [
    (LOCATION_CODE, MUNICIPALITY),
    (BODY_CODE, BODY_NAME),
    (OLDER_CODE, OLDER_NAME),
];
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
    /// A cell of the header row holds a line break, so where the header ends
    /// and the records begin cannot be known.
    #[error(
        "the header row holds a line break inside a cell: \
         look for a quotation mark that is not closed"
    )]
    LineBreakInHeader,
    /// The header row is one cell that holds what other tables use between
    /// cells.
    #[error("the cells of the header row are not separated by commas")]
    NotSeparatedByCommas,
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
    /// Where each of [`AREA_PAIRS`] is: its code and its name.
    areas: [(Option<usize>, Option<usize>); 3],
    address: Option<(usize, &'static str)>,
    address_parts: Vec<(usize, &'static str)>,
    building: Option<(usize, &'static str)>,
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
            areas: AREA_PAIRS.map(|(code, name)| (one(code), one(name))),
            address: first(&ADDRESS),
            address_parts: ADDRESS_PARTS
                .iter()
                .filter_map(|header| one(header).map(|index| (index, *header)))
                .collect(),
            building: first(&BUILDING),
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
    if headers.iter().any(holds_line_break) {
        return Err(LayoutError::LineBreakInHeader);
    }
    if headers.len() == 1 && headers.iter().any(|header| header.contains(['\t', ';'])) {
        return Err(LayoutError::NotSeparatedByCommas);
    }
    let columns = Columns::find(&headers)?;
    let kind = PlaceKindKey::new(PLACE_KIND)?;

    let mut records = Vec::new();
    let mut rejections = Vec::new();
    let mut lines = Lines::new(text);
    let mut row = StringRecord::new();
    for record in 1.. {
        let start = byte_of(reader.position());
        let reason = match reader.read_record(&mut row) {
            Ok(false) => break,
            // Spreadsheet programs write rows of nothing but separators after
            // the data.
            Ok(true) if row.iter().all(blank) => continue,
            Ok(true) if row.iter().any(holds_line_break) => {
                let (first, last) = lines.of(start, byte_of(reader.position()));
                RejectionReason::LineBreak { first, last }
            }
            Ok(true) if row.len() != headers.len() => RejectionReason::CellCount {
                found: row.len(),
                expected: headers.len(),
            },
            Ok(true) => match facts(&columns, &kind, record, &row, default_area) {
                Ok(facts) => {
                    records.push(facts);
                    continue;
                }
                Err(reason) => reason,
            },
            Err(error) => RejectionReason::Invalid {
                field: "record".to_owned(),
                problem: error.to_string(),
            },
        };
        rejections.push(Rejection { record, reason });
    }
    Ok((records, rejections))
}

/// How far into the text a position of the reader is.
fn byte_of(position: &csv::Position) -> usize {
    usize::try_from(position.byte()).unwrap_or(usize::MAX)
}

fn holds_line_break(cell: &str) -> bool {
    cell.contains(['\r', '\n'])
}

/// Says on which lines of the file a record lies. The lines are counted here,
/// because the reader of cells counts only one of the three ways in which a
/// line can end.
struct Lines<'a> {
    text: &'a str,
    /// How far the lines have been counted, and the number of the line there.
    counted: usize,
    line: u64,
}

impl<'a> Lines<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            counted: 0,
            line: 1,
        }
    }

    /// The first and the last line of a record that was read from between
    /// these two places of the text. Records are asked for in their order, so
    /// that the whole text is counted once, however many records it holds.
    fn of(&mut self, start: usize, end: usize) -> (u64, u64) {
        let ends_a_line = ['\r', '\n'];
        // Before the record there can be empty lines, and the second half of
        // the end of the line before it.
        let rest = self.text.get(start..end).unwrap_or("");
        let record = rest.trim_start_matches(ends_a_line);
        let begins = start + (rest.len() - record.len());
        self.line += line_breaks(self.text.get(self.counted..begins).unwrap_or(""));
        self.counted = begins;
        let last = self.line + line_breaks(record.trim_end_matches(ends_a_line));
        (self.line, last)
    }
}

/// The number of lines that end in a text: "\r\n", "\n" and "\r" each end one.
fn line_breaks(text: &str) -> u64 {
    let ends = text.matches(['\r', '\n']).count() - text.matches("\r\n").count();
    u64::try_from(ends).unwrap_or(u64::MAX)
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

/// What a cell that may be empty says. Text of signs alone, such as a dash for
/// "none", says nothing: the cell is read as an empty one.
fn said(cell: &str) -> &str {
    // Of any length: a text that is too long says something.
    if matches!(clean_optional_line(cell, usize::MAX), Ok(None)) {
        ""
    } else {
        cell
    }
}

fn text_problem(field: &str, error: &TextError) -> RejectionReason {
    match error {
        TextError::Empty => missing(field),
        TextError::NoLetterOrDigit | TextError::TooLong { .. } => invalid(field, error.to_string()),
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
    let (kana, english) = (optional(columns.name_kana), optional(columns.name_english));
    let name = PlaceName::new(cell(columns.name), Some(kana), Some(english)).map_err(|error| {
        // The name is looked at first, then the reading, then the English
        // name.
        let column = if PlaceName::new(cell(columns.name), None, None).is_err() {
            NAME
        } else if clean_optional_line(kana, PlaceName::MAX_CHARS).is_err() {
            NAME_KANA
        } else {
            NAME_ENGLISH
        };
        text_problem(column, &error)
    })?;

    let address = address(columns, row)?;
    let whereabouts = match said(optional(columns.whereabouts)) {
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
/// together, and then the name of the building. A refusal names every column
/// of the file from which the text was taken.
fn address(columns: &Columns, row: &StringRecord) -> Result<Option<Address>, RejectionReason> {
    let cell = |index: usize| said(row.get(index).unwrap_or("")).trim();
    let mut from = Vec::new();
    let mut text = String::new();
    let mut take = |column: (usize, &'static str), text: &mut String| {
        let part = cell(column.0);
        if !part.is_empty() {
            text.push_str(part);
            from.push(column.1);
        }
    };
    if let Some(joined) = columns.address {
        take(joined, &mut text);
    }
    if text.is_empty() {
        for part in &columns.address_parts {
            take(*part, &mut text);
        }
    }
    if let Some((index, header)) = columns.building
        && !cell(index).is_empty()
    {
        text.push(' ');
        take((index, header), &mut text);
    }
    if blank(&text) {
        Ok(None)
    } else {
        Address::new(&text)
            .map(Some)
            .map_err(|error| text_problem(&from.join(" + "), &error))
    }
}

/// The local government area of a record.
///
/// The first of [`AREA_PAIRS`] whose code the row states gives the code, and
/// every code counts before the default of the file. A code that names a
/// whole prefecture says too little and gives no area.
///
/// The name is taken only from where the code is: from the manifest where it
/// names the same code, else from the pair itself, else from another pair of
/// the row that states the same code.
fn area(
    columns: &Columns,
    row: &StringRecord,
    default_area: Option<&Area>,
) -> Result<Option<Area>, RejectionReason> {
    let cell = |index: Option<usize>| index.and_then(|index| row.get(index)).unwrap_or("");
    let stated: Vec<usize> = (0..AREA_PAIRS.len())
        .filter(|pair| !blank(cell(columns.areas[*pair].0)))
        .collect();
    let Some(&chosen) = stated.first() else {
        return Ok(default_area.cloned());
    };
    let code_of = |pair: usize| LocalGovernmentCode::parse(cell(columns.areas[pair].0).trim());
    let code = code_of(chosen).map_err(|error| invalid(AREA_PAIRS[chosen].0, error.to_string()))?;
    if code.is_prefecture() {
        return Ok(None);
    }
    if let Some(default) = default_area
        && default.code == code
    {
        return Ok(Some(default.clone()));
    }

    for pair in stated {
        if code_of(pair).as_ref() != Ok(&code) {
            continue;
        }
        let mut name = cell(columns.areas[pair].1).trim();
        // 「北海道札幌市」 names the prefecture too: the code says that already.
        if AREA_PAIRS[pair].1 == BODY_NAME {
            name = code
                .prefecture()
                .and_then(|prefecture| name.strip_prefix(prefecture.name_ja))
                .unwrap_or(name);
        }
        match clean_optional_line(name, AREA_NAME_MAX_CHARS) {
            Ok(Some(name)) => return Ok(Some(Area { code, name })),
            Ok(None) => {}
            Err(error) => return Err(invalid(AREA_PAIRS[pair].1, error.to_string())),
        }
    }
    Err(missing(AREA_PAIRS[chosen].1))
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
