use satorom_domain::area::{Area, LocalGovernmentCode};
use satorom_domain::ingest::{RecordFacts, Rejection, RejectionReason};
use satorom_domain::place::{Address, PlaceName};
use satorom_domain::value::{AttributeValue, ValueType};
use satorom_domain::vocabulary::{AttributeKey, PlaceKindKey, Vocabulary};

use super::{COUNTS, FLAGS, LayoutError, PLACE_KIND, read};

/// The header of version 3 of the standard dataset: all 39 columns.
const HEADER: &str = "全国地方公共団体コード,ID,地方公共団体名,名称,名称_カナ,名称_英語,\
所在地_全国地方公共団体コード,町字ID,所在地_連結表記,所在地_都道府県,所在地_市区町村,所在地_町字,\
所在地_番地以下,建物名等(方書),設置位置,緯度,経度,高度の種別,高度の値,男性トイレ総数,\
男性トイレ数（小便器）,男性トイレ数（和式）,男性トイレ数（洋式）,女性トイレ総数,女性トイレ数（和式）,\
女性トイレ数（洋式）,男女共用トイレ総数,男女共用トイレ数（和式）,男女共用トイレ数（洋式）,\
バリアフリートイレ数,車椅子使用者用トイレ有無,乳幼児用設備設置トイレ有無,オストメイト設置トイレ有無,\
利用開始時間,利用終了時間,利用可能時間特記事項,画像,画像_ライセンス,備考";

/// A complete row of the header above for a toilet in 荒川区-like form, with
/// the cells of interest given by the caller.
struct Row {
    id: &'static str,
    name: &'static str,
    location_code: &'static str,
    municipality: &'static str,
    address: &'static str,
    building: &'static str,
    whereabouts: &'static str,
    latitude: &'static str,
    longitude: &'static str,
    shared: &'static str,
    barrier_free: &'static str,
    wheelchair: &'static str,
    baby: &'static str,
    ostomate: &'static str,
}

impl Default for Row {
    fn default() -> Self {
        Self {
            id: "0001",
            name: "見本中央公園",
            location_code: "999997",
            municipality: "見本市",
            address: "見本県見本市中央二丁目5番",
            building: "",
            whereabouts: "北口の管理事務所となり",
            latitude: "34.002000",
            longitude: "141.000000",
            shared: "1",
            barrier_free: "1",
            wheelchair: "有",
            baby: "有",
            ostomate: "無",
        }
    }
}

impl Row {
    fn line(&self) -> String {
        format!(
            "999997,{id},見本県見本市,{name},ミホンチュウオウコウエン,Mihon Central Park,\
{location_code},,{address},見本県,{municipality},中央二丁目,5番,{building},{whereabouts},\
{latitude},{longitude},,,3,,,,3,,,{shared},,,{barrier_free},{wheelchair},{baby},{ostomate},\
,,,,,",
            id = self.id,
            name = self.name,
            location_code = self.location_code,
            municipality = self.municipality,
            address = self.address,
            building = self.building,
            whereabouts = self.whereabouts,
            latitude = self.latitude,
            longitude = self.longitude,
            shared = self.shared,
            barrier_free = self.barrier_free,
            wheelchair = self.wheelchair,
            baby = self.baby,
            ostomate = self.ostomate,
        )
    }
}

fn file(rows: &[Row]) -> String {
    let mut text = format!("{HEADER}\r\n");
    for row in rows {
        text.push_str(&row.line());
        text.push_str("\r\n");
    }
    text
}

fn read_rows(rows: &[Row]) -> (Vec<RecordFacts>, Vec<Rejection>) {
    read(&file(rows), None).unwrap()
}

fn one(row: Row) -> RecordFacts {
    let (mut records, rejections) = read_rows(&[row]);
    assert_eq!(rejections, vec![]);
    assert_eq!(records.len(), 1);
    records.remove(0)
}

fn rejected(row: Row) -> RejectionReason {
    let (records, mut rejections) = read_rows(&[row]);
    assert_eq!(records, vec![], "the record must not be accepted");
    assert_eq!(rejections.len(), 1);
    rejections.remove(0).reason
}

fn key(text: &str) -> AttributeKey {
    AttributeKey::new(text).unwrap()
}

fn mihon_city() -> Area {
    Area {
        code: LocalGovernmentCode::parse("99999").unwrap(),
        name: "見本市".to_owned(),
    }
}

#[test]
fn the_header_of_the_test_file_has_the_39_columns_of_the_standard() {
    assert_eq!(HEADER.split(',').count(), 39);
    assert_eq!(Row::default().line().split(',').count(), 39);
}

#[test]
fn everything_that_the_adapter_states_is_in_the_built_in_vocabulary() {
    let vocabulary = Vocabulary::builtin().unwrap();
    let kind = PlaceKindKey::new(PLACE_KIND).unwrap();
    assert!(vocabulary.has_place_kind(&kind));
    for (_, attribute) in FLAGS {
        let definition = vocabulary.attribute(&key(attribute)).expect(attribute);
        assert_eq!(definition.value_type(), &ValueType::Boolean);
        assert!(definition.applies_to(&kind));
    }
    for (_, attribute) in COUNTS {
        let definition = vocabulary.attribute(&key(attribute)).expect(attribute);
        assert_eq!(definition.value_type(), &ValueType::Count);
        assert!(definition.applies_to(&kind));
    }
}

#[test]
fn a_complete_record_is_read() {
    let facts = one(Row {
        building: "管理棟1階",
        ..Row::default()
    });
    assert_eq!(facts.record, 1);
    assert_eq!(facts.external_id.as_str(), "0001");
    assert_eq!(facts.kind.as_str(), "toilet");
    assert_eq!(facts.name.ja(), "見本中央公園");
    assert_eq!(facts.name.kana(), Some("ミホンチュウオウコウエン"));
    assert_eq!(facts.name.en(), Some("Mihon Central Park"));
    assert_eq!(facts.area, Some(mihon_city()));
    assert_eq!(
        facts.address.unwrap().as_str(),
        "見本県見本市中央二丁目5番 管理棟1階"
    );
    assert_eq!(
        facts.whereabouts.unwrap().as_str(),
        "北口の管理事務所となり"
    );
    let location = facts.location.unwrap();
    assert!((location.lat() - 34.002).abs() < 1e-9);
    assert!((location.lon() - 141.0).abs() < 1e-9);
    assert_eq!(
        facts.values.into_iter().collect::<Vec<_>>(),
        vec![
            (
                key("toilet.accessible_stall_count"),
                AttributeValue::Count(1)
            ),
            (
                key("toilet.all_gender_stall_count"),
                AttributeValue::Count(1)
            ),
            (
                key("toilet.baby_care_facility"),
                AttributeValue::Boolean(true)
            ),
            (
                key("toilet.ostomate_facility"),
                AttributeValue::Boolean(false)
            ),
            (
                key("toilet.wheelchair_accessible"),
                AttributeValue::Boolean(true)
            ),
        ]
    );
}

#[test]
fn an_empty_cell_states_nothing() {
    let facts = one(Row {
        shared: "",
        barrier_free: " ",
        wheelchair: "",
        baby: "　",
        ostomate: "",
        whereabouts: "",
        ..Row::default()
    });
    assert_eq!(facts.values.len(), 0, "an empty cell is not a \"no\"");
    assert_eq!(facts.whereabouts, None);
}

#[test]
fn only_the_words_of_the_standard_are_read_as_yes_and_no() {
    for unexpected in ["○", "×", "あり", "なし", "1", "yes", "有り"] {
        let reason = rejected(Row {
            wheelchair: unexpected,
            ..Row::default()
        });
        assert_eq!(
            reason,
            RejectionReason::Invalid {
                field: "車椅子使用者用トイレ有無".to_owned(),
                problem: "expected 有 or 無".to_owned(),
            },
            "{unexpected:?}"
        );
    }
    let facts = one(Row {
        wheelchair: " 無 ",
        ..Row::default()
    });
    assert_eq!(
        facts.values.get(&key("toilet.wheelchair_accessible")),
        Some(&AttributeValue::Boolean(false))
    );
}

#[test]
fn a_count_is_a_whole_number_in_ascii_digits() {
    for unexpected in ["一", "２", "1.0", "-1", "+1", "約2", "99999999999"] {
        let reason = rejected(Row {
            barrier_free: unexpected,
            ..Row::default()
        });
        assert_eq!(
            reason,
            RejectionReason::Invalid {
                field: "バリアフリートイレ数".to_owned(),
                problem: "expected a whole number".to_owned(),
            },
            "{unexpected:?}"
        );
    }
    let facts = one(Row {
        barrier_free: "0",
        ..Row::default()
    });
    assert_eq!(
        facts.values.get(&key("toilet.accessible_stall_count")),
        Some(&AttributeValue::Count(0))
    );
}

#[test]
fn a_record_needs_an_identifier_and_a_name() {
    assert_eq!(
        rejected(Row {
            id: " ",
            ..Row::default()
        }),
        RejectionReason::Missing {
            field: "ID".to_owned()
        }
    );
    assert_eq!(
        rejected(Row {
            name: "",
            ..Row::default()
        }),
        RejectionReason::Missing {
            field: "名称".to_owned()
        }
    );
}

#[test]
fn a_position_needs_both_parts_and_lies_in_japan() {
    assert_eq!(
        one(Row {
            latitude: "",
            longitude: "",
            ..Row::default()
        })
        .location,
        None
    );
    assert_eq!(
        rejected(Row {
            latitude: "",
            ..Row::default()
        }),
        RejectionReason::Missing {
            field: "緯度".to_owned()
        }
    );
    assert_eq!(
        rejected(Row {
            longitude: "",
            ..Row::default()
        }),
        RejectionReason::Missing {
            field: "経度".to_owned()
        }
    );
    // The second is a quoted cell with a decimal comma.
    for unexpected in ["北緯34度", "\"34,002\"", "inf", "NaN", "3.4e1", "３４"] {
        assert!(
            matches!(
                rejected(Row { latitude: unexpected, ..Row::default() }),
                RejectionReason::Invalid { field, .. } if field == "緯度"
            ),
            "{unexpected:?}"
        );
    }
    // Swapped: a longitude of Japan is not a latitude of anywhere.
    assert!(matches!(
        rejected(Row { latitude: "141.0", longitude: "34.0", ..Row::default() }),
        RejectionReason::Invalid { field, .. } if field == "緯度"
    ));
    // A position of zero is a common placeholder.
    let reason = rejected(Row {
        latitude: "0",
        longitude: "0",
        ..Row::default()
    });
    assert_eq!(
        reason.to_string(),
        "the field `緯度` cannot be read: the position is not in Japan; \
         are latitude and longitude swapped?"
    );
}

#[test]
fn the_area_is_where_the_toilet_is() {
    // The location code counts before the code of the managing body.
    let facts = one(Row {
        location_code: "999989",
        municipality: "架空町",
        ..Row::default()
    });
    assert_eq!(
        facts.area,
        Some(Area {
            code: LocalGovernmentCode::parse("99998").unwrap(),
            name: "架空町".to_owned()
        })
    );
    // Without a location code, the managing body is the area, under its own
    // name: the name of where the toilet is states no code.
    let facts = one(Row {
        location_code: "",
        ..Row::default()
    });
    assert_eq!(
        facts.area,
        Some(Area {
            code: mihon_city().code,
            name: "見本県見本市".to_owned()
        })
    );
}

#[test]
fn a_wrong_area_code_is_not_repaired() {
    assert!(matches!(
        rejected(Row { location_code: "999990", ..Row::default() }),
        RejectionReason::Invalid { field, .. } if field == "所在地_全国地方公共団体コード"
    ));
}

#[test]
fn an_area_without_a_municipality_cell_takes_its_name_from_the_managing_body() {
    // 「見本県見本市」 is kept whole: the invented code has no prefecture to strip.
    let facts = one(Row {
        municipality: "",
        ..Row::default()
    });
    assert_eq!(facts.area.unwrap().name, "見本県見本市");
}

#[test]
fn the_name_of_the_prefecture_is_stripped_from_the_name_of_the_managing_body() {
    let text =
        "全国地方公共団体コード,ID,地方公共団体名,名称\r\n011002,1,北海道札幌市,大通公園\r\n";
    let (records, rejections) = read(text, None).unwrap();
    assert_eq!(rejections, vec![]);
    let area = records[0].area.clone().unwrap();
    assert_eq!(area.code.as_str(), "01100");
    assert_eq!(area.name, "札幌市");
}

#[test]
fn a_prefecture_alone_is_no_area() {
    let text = "全国地方公共団体コード,ID,地方公共団体名,名称\r\n130001,1,東京都,都庁前広場\r\n";
    let (records, rejections) = read(text, None).unwrap();
    assert_eq!(rejections, vec![]);
    assert_eq!(records[0].area, None);
}

#[test]
fn the_default_area_of_the_manifest_serves_records_that_name_none() {
    let text = "ID,名称\r\n1,見本中央公園\r\n";
    let (records, _) = read(text, Some(&mihon_city())).unwrap();
    assert_eq!(records[0].area, Some(mihon_city()));
    let (records, _) = read(text, None).unwrap();
    assert_eq!(records[0].area, None);

    // A record that names the same code takes the name of the manifest.
    let text = "全国地方公共団体コード,ID,名称\r\n999997,1,見本中央公園\r\n";
    let (records, _) = read(text, Some(&mihon_city())).unwrap();
    assert_eq!(records[0].area, Some(mihon_city()));
    // Without a name from anywhere, the record is set aside.
    let (records, rejections) = read(text, None).unwrap();
    assert_eq!(records, vec![]);
    assert_eq!(
        rejections[0].reason,
        RejectionReason::Missing {
            field: "地方公共団体名".to_owned()
        }
    );
}

#[test]
fn the_layout_of_the_recommended_dataset_is_read_too() {
    let text = "都道府県コード又は市区町村コード,NO,都道府県名,市区町村名,名称,名称_カナ,名称_英語,\
住所,方書,設置位置,緯度,経度,男性トイレ総数,多機能トイレ数,車椅子使用者用トイレ有無\r\n\
999997,12,見本県,見本市,見本駅前広場,ミホンエキマエヒロバ,,見本県見本市駅前一丁目1番,,\
バスのりば3番の前,34.0,141.0,5,2,有\r\n";
    let (records, rejections) = read(text, None).unwrap();
    assert_eq!(rejections, vec![]);
    let facts = &records[0];
    assert_eq!(facts.external_id.as_str(), "12");
    assert_eq!(facts.area, Some(mihon_city()));
    assert_eq!(facts.name.en(), None);
    assert_eq!(
        facts.address.as_ref().unwrap().as_str(),
        "見本県見本市駅前一丁目1番"
    );
    assert_eq!(
        facts.values.get(&key("toilet.accessible_stall_count")),
        Some(&AttributeValue::Count(2))
    );
    assert_eq!(
        facts.values.get(&key("toilet.wheelchair_accessible")),
        Some(&AttributeValue::Boolean(true))
    );
}

#[test]
fn an_address_is_put_together_from_its_parts_when_the_joined_form_is_empty() {
    let facts = one(Row {
        address: "",
        ..Row::default()
    });
    assert_eq!(facts.address.unwrap().as_str(), "見本県見本市中央二丁目5番");
    let text = "ID,名称\r\n1,見本中央公園\r\n";
    assert_eq!(read(text, None).unwrap().0[0].address, None);
}

#[test]
fn columns_are_found_by_their_headers_in_any_order_and_form() {
    // Another order, full-width parentheses, spaces and a byte order mark.
    let text = "\u{feff}名称, ID ,建物名等（方書）,所在地_連結表記\r\n見本市役所,7,本庁舎1階,見本市中央一丁目1番1号\r\n";
    let (records, rejections) = read(text, None).unwrap();
    assert_eq!(rejections, vec![]);
    assert_eq!(records[0].external_id.as_str(), "7");
    assert_eq!(
        records[0].address.as_ref().unwrap().as_str(),
        "見本市中央一丁目1番1号 本庁舎1階"
    );
}

#[test]
fn a_file_without_the_essential_columns_is_not_this_layout() {
    assert_eq!(read("", None), Err(LayoutError::NoHeader));
    assert_eq!(read(",,\r\n", None), Err(LayoutError::NoHeader));
    assert_eq!(
        read("名称,緯度,経度\r\n公園,34,141\r\n", None),
        Err(LayoutError::MissingColumn("ID"))
    );
    assert_eq!(
        read("ID,施設名\r\n1,公園\r\n", None),
        Err(LayoutError::MissingColumn("名称"))
    );
    assert_eq!(
        LayoutError::MissingColumn("名称").to_string(),
        "the column `名称` is missing: this is not a list of public toilets"
    );
}

#[test]
fn rows_of_separators_are_passed_over_and_counted() {
    let second = Row {
        id: "0003",
        name: "港町児童公園",
        ..Row::default()
    };
    let text = format!(
        "{HEADER}\r\n{}\r\n{}\r\n{}\r\n",
        Row::default().line(),
        ",".repeat(38),
        second.line()
    );
    let (records, rejections) = read(&text, None).unwrap();
    assert_eq!(rejections, vec![]);
    assert_eq!(records.len(), 2);
    // The record number counts every row of the file, so that it can be found again.
    assert_eq!(records[1].record, 3);
    assert_eq!(records[1].name.ja(), "港町児童公園");
}

#[test]
fn a_cell_may_hold_separators_when_quoted() {
    let text =
        "ID,名称,設置位置\r\n1,\"見本中央公園, 北\",\"北口の \"\"管理事務所\"\" となり\"\r\n";
    let (records, rejections) = read(text, None).unwrap();
    assert_eq!(rejections, vec![]);
    assert_eq!(records[0].name.ja(), "見本中央公園, 北");
    assert_eq!(
        records[0].whereabouts.as_ref().unwrap().as_str(),
        "北口の \"管理事務所\" となり"
    );
}

#[test]
fn each_record_is_judged_on_its_own() {
    let (records, rejections) = read_rows(&[
        Row::default(),
        Row {
            id: "0002",
            wheelchair: "不明",
            ..Row::default()
        },
        Row {
            id: "0003",
            ..Row::default()
        },
    ]);
    assert_eq!(
        records.iter().map(|facts| facts.record).collect::<Vec<_>>(),
        vec![1, 3]
    );
    assert_eq!(rejections.len(), 1);
    assert_eq!(rejections[0].record, 2);
}

// A list is read strictly (RFC 001, section 6, "What the rest of the second
// reading changed in the design").

/// Six columns, for the rules about rows.
const SHORT_HEADER: &str = "ID,名称,全国地方公共団体コード,地方公共団体名,\
車椅子使用者用トイレ有無,オストメイト設置トイレ有無";

/// The records that are read, by their numbers, and each record that is set
/// aside, with its reason as an operator reads it.
fn outcome(text: &str) -> (Vec<u64>, Vec<(u64, String)>) {
    let (records, rejections) = read(text, None).unwrap();
    (
        records.iter().map(|facts| facts.record).collect(),
        rejections
            .iter()
            .map(|rejection| (rejection.record, rejection.reason.to_string()))
            .collect(),
    )
}

fn lines(rows: &[&str], end: &str) -> String {
    let mut text = String::new();
    for row in rows {
        text.push_str(row);
        text.push_str(end);
    }
    text
}

#[test]
fn a_quotation_mark_that_is_never_closed_loses_no_line_without_a_word() {
    let rows = ["ID,名称,備考", "1,駅前,", "2,公園,\"古い", "3,橋,", "4,港,"];
    // Every way of ending a line that the reader of cells knows.
    for end in ["\r\n", "\n", "\r"] {
        let (records, rejections) = outcome(&lines(&rows, end));
        assert_eq!(records, [1], "{end:?}");
        assert_eq!(
            rejections,
            [(
                2,
                "it covers lines 3 to 5 of the file, with a line break inside a cell".to_owned()
            )],
            "{end:?}"
        );
    }
}

#[test]
fn two_stray_quotation_marks_that_close_each_other_set_the_rows_aside() {
    let text = lines(
        &[
            "ID,名称,備考",
            "1,駅前,",
            "2,公園,\"古い",
            "3,橋,",
            "4,港,新しい\"",
            "5,森,",
        ],
        "\r\n",
    );
    let (records, rejections) = outcome(&text);
    assert_eq!(records, [1, 3]);
    assert_eq!(
        rejections,
        [(
            2,
            "it covers lines 3 to 5 of the file, with a line break inside a cell".to_owned()
        )]
    );
}

#[test]
fn a_record_that_lies_on_more_than_one_line_is_set_aside_wherever_it_stands() {
    // A cell that is written over two lines on purpose, after empty lines,
    // which count as lines of the file and as no record.
    let text =
        "ID,名称,設置位置\n\n\n1,公園,\"北口の\n管理事務所となり\"\n2,橋,\n3,港,\"南\r\n口\"\n";
    let (records, rejections) = outcome(text);
    assert_eq!(records, [2]);
    assert_eq!(
        rejections,
        [
            (
                1,
                "it covers lines 4 to 5 of the file, with a line break inside a cell".to_owned()
            ),
            (
                3,
                "it covers lines 7 to 8 of the file, with a line break inside a cell".to_owned()
            ),
        ]
    );
}

#[test]
fn a_header_row_with_a_line_break_refuses_the_file() {
    // The mark that is never closed, in the last cell of the header row: the
    // whole file would be one row of headers.
    for text in [
        "ID,名称,\"備考\r\n1,駅前,\r\n2,公園,\r\n",
        "ID,\"名称\n（施設）\",備考\n1,駅前,\n",
    ] {
        assert_eq!(
            read(text, None).map_err(|error| error.to_string()),
            Err("the header row holds a line break inside a cell: \
                 look for a quotation mark that is not closed"
                .to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn a_record_has_as_many_cells_as_the_header_row() {
    let text = lines(
        &[
            SHORT_HEADER,
            "1,駅前,999997,架空町,有,無",
            // A doubled comma: the answers would move to other columns.
            "2,公園,999997,架空町,,有,無",
            // A cell too few: the answer would become the name of the area.
            "3,橋,999997,有,無",
            // A blank cell at the end is a cell, and the answers have moved.
            "4,港,999997,架空町,,有,",
            "5,森,999997,架空町,有,無,",
        ],
        "\r\n",
    );
    let (records, rejections) = outcome(&text);
    assert_eq!(records, [1]);
    let cells = |found: u8| format!("it has {found} cells and the header row has 6");
    assert_eq!(
        rejections,
        [(2, cells(7)), (3, cells(5)), (4, cells(7)), (5, cells(7))]
    );
}

#[test]
fn a_row_of_blank_cells_is_passed_over_whatever_its_length() {
    let text = lines(
        &[
            SHORT_HEADER,
            ",,",
            ",,,,,,,,,,",
            "　",
            "1,駅前,999997,架空町,有,無",
        ],
        "\r\n",
    );
    assert_eq!(outcome(&text), (vec![4], vec![]));
}

#[test]
fn a_header_row_whose_cells_are_not_separated_by_commas_says_so() {
    for text in [
        "ID\t名称\t緯度\t経度\r\n1\t公園\t34\t141\r\n",
        "ID;名称\r\n1;公園\r\n",
    ] {
        assert_eq!(
            read(text, None).map_err(|error| error.to_string()),
            Err("the cells of the header row are not separated by commas".to_owned()),
            "{text:?}"
        );
    }
    // A file of one column has nothing to separate.
    assert_eq!(
        read("ID\r\n1\r\n", None),
        Err(LayoutError::MissingColumn("名称"))
    );
}

/// The three pairs of a code and a name that a list may hold.
const AREA_HEADER: &str = "ID,名称,所在地_全国地方公共団体コード,所在地_市区町村,\
全国地方公共団体コード,地方公共団体名,都道府県コード又は市区町村コード,市区町村名";

/// The area of the one record that has these six cells, or why it is set
/// aside.
fn area_of(cells: &str, default: Option<&Area>) -> Result<Option<(String, String)>, String> {
    let text = format!("{AREA_HEADER}\r\n1,公園,{cells}\r\n");
    let (records, rejections) = read(&text, default).unwrap();
    match (records.first(), rejections.first()) {
        (Some(facts), None) => Ok(facts
            .area
            .as_ref()
            .map(|area| (area.code.as_str().to_owned(), area.name.clone()))),
        (None, Some(rejection)) => Err(rejection.reason.to_string()),
        other => panic!("one record or one rejection: {other:?}"),
    }
}

fn area_is(code: &str, name: &str) -> (String, String) {
    (code.to_owned(), name.to_owned())
}

fn no_name(column: &str) -> Result<Option<(String, String)>, String> {
    Err(format!("the field `{column}` is missing"))
}

#[test]
fn a_name_of_an_area_is_taken_only_from_where_its_code_is() {
    // The code of where the place lies, without its name: the name of the
    // body that manages it is another municipality's.
    assert_eq!(
        area_of("999989,,999997,架空町,,", None),
        no_name("所在地_市区町村")
    );
    // The mirror: the name of where the place lies states no code.
    assert_eq!(
        area_of(",架空町,999997,見本市,,", None),
        Ok(Some(area_is("99999", "見本市")))
    );
    assert_eq!(
        area_of(",架空町,999997,,,", None),
        no_name("地方公共団体名")
    );
    // The older layout has a pair of its own.
    assert_eq!(
        area_of(",,,,999997,見本市", None),
        Ok(Some(area_is("99999", "見本市")))
    );
    assert_eq!(area_of(",架空町,,,999997,", None), no_name("市区町村名"));
    // A name without any code decides nothing: an area is known by its code.
    assert_eq!(area_of(",架空町,,,,見本市", None), Ok(None));
}

#[test]
fn a_name_is_taken_from_another_pair_that_states_the_same_code() {
    // The two codes are equal, and one of them alone is named.
    assert_eq!(
        area_of("999997,,999997,見本市,,", None),
        Ok(Some(area_is("99999", "見本市")))
    );
    assert_eq!(
        area_of("999997,,,,99999,見本市", None),
        Ok(Some(area_is("99999", "見本市")))
    );
    // The name of the pair that gives the code counts first.
    assert_eq!(
        area_of("999997,架空町,999997,見本市,,", None),
        Ok(Some(area_is("99999", "架空町")))
    );
}

#[test]
fn the_name_in_the_manifest_is_taken_where_it_names_the_same_code() {
    let manifest = mihon_city();
    for cells in [
        "999997,,,,,",
        "999997,架空町,,,,",
        ",,999997,架空町,,",
        ",,,,999997,",
    ] {
        assert_eq!(
            area_of(cells, Some(&manifest)),
            Ok(Some(area_is("99999", "見本市"))),
            "{cells}"
        );
    }
    // Another code takes nothing from the manifest.
    assert_eq!(
        area_of("999989,,,,,", Some(&manifest)),
        no_name("所在地_市区町村")
    );
}

#[test]
fn a_name_that_nobody_can_see_sets_the_record_aside() {
    let text = lines(&["ID,名称", "1,\u{200B}\u{200B}", "2,－", "3,公園"], "\r\n");
    let reason = "the field `名称` cannot be read: the text holds no letter and no digit";
    assert_eq!(
        outcome(&text),
        (
            vec![3],
            vec![(1, reason.to_owned()), (2, reason.to_owned())]
        )
    );
}

const OPTIONAL_HEADER: &str = "ID,名称,名称_カナ,名称_英語,設置位置,所在地_連結表記,所在地_都道府県,\
所在地_市区町村,所在地_町字,所在地_番地以下,建物名等(方書),所在地_全国地方公共団体コード,\
全国地方公共団体コード,地方公共団体名,車椅子使用者用トイレ有無,バリアフリートイレ数";

/// The one record that has these cells after its number and its name.
fn with_cells(cells: &str) -> (Vec<RecordFacts>, Vec<String>) {
    let text = format!("{OPTIONAL_HEADER}\r\n1,公園,{cells}\r\n");
    let (records, rejections) = read(&text, None).unwrap();
    let reasons = rejections
        .iter()
        .map(|rejection| rejection.reason.to_string())
        .collect();
    (records, reasons)
}

/// Lists write a dash for "none". Where a cell may be empty, that is an empty
/// cell, and the place is not lost for it.
#[test]
fn text_of_signs_alone_in_a_cell_that_may_be_empty_is_read_as_an_empty_cell() {
    for sign in ["－", "-", "…", "（）", "\u{200B}"] {
        // The reading, the English name, the place at the address, the
        // address, each of its four parts, the building, and the name of an
        // area in its pair, which another pair then gives.
        let cells = format!(
            "{sign},{sign},{sign},{sign},{sign},{sign},{sign},{sign},{sign},\
             999997,999997,架空町,,"
        );
        let (records, reasons) = with_cells(&cells);
        assert_eq!(reasons, Vec::<String>::new(), "{sign:?}");
        let facts = records.first().unwrap();
        assert_eq!(facts.name.kana(), None, "{sign:?}");
        assert_eq!(facts.name.en(), None, "{sign:?}");
        assert_eq!(facts.whereabouts, None, "{sign:?}");
        assert_eq!(facts.address, None, "{sign:?}");
        assert_eq!(
            facts.area.as_ref().map(|area| area.name.as_str()),
            Some("架空町"),
            "{sign:?}"
        );
    }

    let address = |cells: &str| {
        let (records, reasons) = with_cells(&format!(",,,{cells},,,,,"));
        assert_eq!(reasons, Vec::<String>::new(), "{cells}");
        records
            .first()
            .and_then(|facts| facts.address.as_ref())
            .map(|address| address.as_str().to_owned())
    };
    // A sign in the joined form leaves the parts to say the address.
    assert_eq!(
        address("－,架空県,架空町,北,1-2,－").as_deref(),
        Some("架空県架空町北1-2")
    );
    // A sign in a part, or in the name of the building, adds nothing.
    assert_eq!(address(",架空県,－,北,-,－").as_deref(), Some("架空県北"));
    assert_eq!(address(",－,,,,駅ビル").as_deref(), Some("駅ビル"));
}

#[test]
fn a_sign_is_no_name_of_an_area_and_no_answer() {
    // No pair names the area: it is missing, as with empty cells.
    let (records, reasons) = with_cells(",,,,,－,,,,999997,,,,");
    assert_eq!(records, vec![]);
    assert_eq!(reasons, ["the field `所在地_市区町村` is missing"]);

    for (cells, column) in [
        (",,,,,,,,,,,,－,", "車椅子使用者用トイレ有無"),
        (",,,,,,,,,,,,,－", "バリアフリートイレ数"),
    ] {
        let (records, reasons) = with_cells(cells);
        assert_eq!(records, vec![], "{column}");
        assert!(
            reasons
                .first()
                .is_some_and(|reason| reason.contains(column) && reason.contains("expected")),
            "{reasons:?}"
        );
    }
}

/// Why the one record that has these cells under these headers is set aside.
fn refusal_under(headers: &str, cells: &str) -> String {
    let text = format!("ID,名称,{headers}\r\n1,公園,{cells}\r\n");
    let (records, rejections) = read(&text, None).unwrap();
    assert_eq!(records, vec![]);
    rejections
        .iter()
        .map(|rejection| rejection.reason.to_string())
        .collect()
}

fn too_long(column: &str, found: usize, max: usize) -> String {
    format!(
        "the field `{column}` cannot be read: the text has {found} characters, \
         more than the {max} allowed"
    )
}

#[test]
fn a_reading_that_is_refused_is_reported_under_its_column() {
    let long = "あ".repeat(PlaceName::MAX_CHARS + 1);
    assert_eq!(
        refusal_under("名称_カナ,名称_英語", &format!("{long},Park")),
        too_long("名称_カナ", PlaceName::MAX_CHARS + 1, PlaceName::MAX_CHARS)
    );
}

#[test]
fn an_english_name_that_is_refused_is_reported_under_its_column() {
    let long = "a".repeat(PlaceName::MAX_CHARS + 1);
    assert_eq!(
        refusal_under("名称_カナ,名称_英語", &format!("こうえん,{long}")),
        too_long("名称_英語", PlaceName::MAX_CHARS + 1, PlaceName::MAX_CHARS)
    );
}

#[test]
fn an_address_that_is_refused_is_reported_under_the_columns_it_came_from() {
    let max = Address::MAX_CHARS;
    let long = "北".repeat(max + 1);
    // Read from one column, under whichever header the file has for it.
    assert_eq!(refusal_under("住所", &long), too_long("住所", max + 1, max));
    assert_eq!(
        refusal_under("所在地_連結表記,所在地_町字", &format!("{long},南")),
        too_long("所在地_連結表記", max + 1, max)
    );
    // Put together with a building.
    assert_eq!(
        refusal_under("所在地_連結表記,方書", &format!("{long},駅ビル")),
        too_long("所在地_連結表記 + 方書", max + 5, max)
    );
    // Put together from its parts. An empty one gives nothing, and is not
    // named.
    assert_eq!(
        refusal_under(
            "所在地_連結表記,所在地_都道府県,所在地_市区町村,所在地_町字,建物名等(方書)",
            &format!(",架空県,－,{long},駅ビル"),
        ),
        too_long(
            "所在地_都道府県 + 所在地_町字 + 建物名等(方書)",
            max + 8,
            max
        )
    );
}
