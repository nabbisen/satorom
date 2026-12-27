use satorom_domain::area::{Area, LocalGovernmentCode};
use satorom_domain::ingest::{RecordFacts, Rejection, RejectionReason};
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
    // Without a location code, the managing body is the area.
    let facts = one(Row {
        location_code: "",
        ..Row::default()
    });
    assert_eq!(facts.area, Some(mihon_city()));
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
            field: "所在地_市区町村".to_owned()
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
fn rows_of_separators_are_passed_over_and_short_rows_are_read() {
    let text = format!(
        "{HEADER}\r\n{}\r\n{}\r\n999997,0003,見本市,港町児童公園\r\n",
        Row::default().line(),
        ",".repeat(38)
    );
    let (records, rejections) = read(&text, None).unwrap();
    assert_eq!(rejections, vec![]);
    assert_eq!(records.len(), 2);
    // The record number counts every row of the file, so that it can be found again.
    assert_eq!(records[1].record, 3);
    assert_eq!(records[1].name.ja(), "港町児童公園");
    assert_eq!(records[1].values.len(), 0);
}

#[test]
fn a_cell_may_hold_separators_and_line_breaks_when_quoted() {
    let text = "ID,名称,設置位置\r\n1,\"見本中央公園, 北\",\"北口の\r\n管理事務所となり\"\r\n";
    let (records, _) = read(text, None).unwrap();
    assert_eq!(records[0].name.ja(), "見本中央公園, 北");
    assert_eq!(
        records[0].whereabouts.as_ref().unwrap().as_str(),
        "北口の 管理事務所となり"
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
