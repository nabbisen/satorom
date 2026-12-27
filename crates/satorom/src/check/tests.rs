use time::OffsetDateTime;
use time::macros::datetime;

use super::report;

const NOW: OffsetDateTime = datetime!(2026-12-27 03:00 UTC);

const MANIFEST: &str = r#"
format = 1

[source]
slug = "mihon-city-public-toilets"
title = "公衆トイレ一覧"
publisher = "見本市"
licence = "CC-BY-4.0"
attribution = "見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成"

[dataset]
layout = "public-toilets"
as_of = "2026-10-01"
"#;

const FILE: &str = "全国地方公共団体コード,ID,地方公共団体名,名称,車椅子使用者用トイレ有無\r\n\
999997,1,見本市,見本中央公園,有\r\n\
999997,2,見本市,見本駅南口,無\r\n\
999997,3,見本市,川ぞい緑道,\r\n\
999997,3,見本市,川ぞい緑道 南,有\r\n\
999997,5,見本市,,有\r\n";

#[test]
fn the_report_says_what_an_import_would_bring_in() {
    let text = report(MANIFEST, FILE.as_bytes(), NOW).unwrap();
    let expected = "\
Source        公衆トイレ一覧 (mihon-city-public-toilets)
Publisher     見本市
Licence       CC-BY-4.0
Credit        見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成
Data as of    2026-10-01
Encoding      UTF-8
Fingerprint   ";
    assert!(text.starts_with(expected), "{text}");
    let rest = &text[expected.len()..];
    let (fingerprint, rest) = rest.split_once('\n').unwrap();
    assert_eq!(fingerprint.len(), 64);
    assert_eq!(
        rest,
        "
Places        3
  with a statement about accessibility     2
  without any (shown as \"no information\")  1
Statements
  toilet.wheelchair_accessible       yes 1, no 1, not stated 1
  toilet.ostomate_facility           stated 0, not stated 3
  toilet.baby_care_facility          stated 0, not stated 3
  toilet.accessible_stall_count      stated 0, not stated 3
  toilet.all_gender_stall_count      stated 0, not stated 3
Areas         1
  999997 見本市
Set aside     2
  record 4: the identifier `3` was already used by an earlier record
  record 5: the field `名称` is missing

Nothing was stored.
"
    );
}

#[test]
fn the_same_file_gives_the_same_report_whenever_it_is_read() {
    let later = datetime!(2027-03-01 12:00 UTC);
    assert_eq!(
        report(MANIFEST, FILE.as_bytes(), NOW).unwrap(),
        report(MANIFEST, FILE.as_bytes(), later).unwrap()
    );
}

#[test]
fn a_manifest_that_is_not_valid_is_reported_with_its_reason() {
    let newer = MANIFEST.replace("format = 1", "format = 2");
    let error = report(&newer, FILE.as_bytes(), NOW).unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        "the manifest is not valid: manifest format 2 is not supported"
    );
    let error = report("format = 1", FILE.as_bytes(), NOW).unwrap_err();
    let message = format!("{error:#}");
    assert!(
        message.starts_with("the manifest is not valid: "),
        "{message}"
    );
    assert!(message.contains("missing field `source`"), "{message}");
}

#[test]
fn a_dataset_that_cannot_be_read_is_reported_with_its_reason() {
    let error = report(MANIFEST, b"\xff\xfeI\x00D\x00", NOW).unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        "the dataset cannot be read: the file is UTF-16; save it as CSV in UTF-8 instead"
    );
    let error = report(MANIFEST, "名称\r\n見本中央公園\r\n".as_bytes(), NOW).unwrap_err();
    assert!(
        format!("{error:#}").starts_with("the dataset cannot be read: "),
        "{error:#}"
    );
}

#[test]
fn a_dataset_from_the_future_is_refused() {
    let early = datetime!(2026-09-01 00:00 UTC);
    let error = report(MANIFEST, FILE.as_bytes(), early).unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        "the dataset cannot be read: the manifest dates the dataset in the future"
    );
}
