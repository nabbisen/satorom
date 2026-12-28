use satorom_domain::observation::{DateBasis, Method};
use satorom_domain::vocabulary::Vocabulary;
use time::OffsetDateTime;
use time::macros::{date, datetime};

use super::{DecodeError, Encoding, ImportError, LayoutError, MAX_BYTES, Manifest, import};

const RECORDED_AT: OffsetDateTime = datetime!(2026-12-01 03:00 UTC);

const MANIFEST: &str = r#"
format = 1

[source]
slug = "mihon-city-public-toilets"
title = "公衆トイレ一覧"
publisher = "見本市"
license = "CC-BY-4.0"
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

fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).unwrap()
}

fn vocabulary() -> Vocabulary {
    Vocabulary::builtin().unwrap()
}

#[test]
fn a_file_becomes_a_batch_of_places_and_observations() {
    let imported = import(&vocabulary(), &manifest(), FILE.as_bytes(), RECORDED_AT).unwrap();
    assert_eq!(imported.encoding, Encoding::Utf8);
    let batch = imported.batch;

    assert_eq!(batch.header.source, manifest().source);
    assert_eq!(batch.header.as_of, date!(2026 - 10 - 01));
    assert_eq!(batch.header.recorded_at, RECORDED_AT);
    assert_eq!(batch.areas.len(), 1);
    assert_eq!(batch.areas[0].name, "見本市");

    let names: Vec<_> = batch.places.iter().map(|place| place.name.ja()).collect();
    assert_eq!(names, ["見本中央公園", "見本駅南口", "川ぞい緑道"]);
    // The third toilet states nothing: a place without an observation.
    assert_eq!(batch.observations.len(), 2);
    for observation in &batch.observations {
        assert_eq!(
            observation.date,
            date!(2026 - 10 - 01),
            "dated by the manifest"
        );
        assert_eq!(observation.date_basis, DateBasis::Published);
        assert_eq!(observation.method, Method::OfficialDataset);
    }

    // A duplicate identifier and a missing name: set aside, in file order.
    let rejected: Vec<_> = batch
        .rejections
        .iter()
        .map(|r| (r.record, r.reason.to_string()))
        .collect();
    assert_eq!(
        rejected,
        [
            (
                4,
                "the identifier `3` was already used by an earlier record".to_owned()
            ),
            (5, "the field `名称` is missing".to_owned()),
        ]
    );
}

#[test]
fn a_manifest_has_the_fingerprint_of_what_it_states_whatever_its_spacing() {
    let stated = manifest().fingerprint().unwrap();

    // Spacing and comments state nothing.
    let spaced = MANIFEST.replace("[dataset]", "# The file itself.\n\n[dataset]");
    assert_ne!(spaced, MANIFEST);
    assert_eq!(
        Manifest::parse(&spaced).unwrap().fingerprint().unwrap(),
        stated
    );

    // A later date, a corrected credit line and an area for the whole file
    // each state something else.
    for (old, new) in [
        ("2026-10-01", "2026-10-02"),
        ("を加工して作成", "を加工して作成。"),
        (
            "as_of = \"2026-10-01\"",
            "as_of = \"2026-10-01\"\narea_code = \"999997\"\narea_name = \"見本市\"",
        ),
    ] {
        let other = MANIFEST.replace(old, new);
        assert_ne!(other, MANIFEST);
        assert_ne!(
            Manifest::parse(&other).unwrap().fingerprint().unwrap(),
            stated,
            "{new}"
        );
    }
}

#[test]
fn the_same_file_under_a_corrected_manifest_is_another_batch() {
    let read = |manifest: &Manifest| {
        import(&vocabulary(), manifest, FILE.as_bytes(), RECORDED_AT)
            .unwrap()
            .batch
    };
    let first = read(&manifest());
    let again = read(&manifest());
    let corrected =
        read(&Manifest::parse(&MANIFEST.replace("を加工して作成", "をもとに作成")).unwrap());

    assert_eq!(first.id, again.id);
    assert_eq!(first.header.fingerprint, corrected.header.fingerprint);
    assert_ne!(first.header.manifest, corrected.header.manifest);
    assert_ne!(first.id, corrected.id);
}

#[test]
fn the_fingerprint_is_the_sha_256_digest_of_the_bytes() {
    let batch = import(
        &vocabulary(),
        &manifest(),
        b"ID,\xE5\x90\x8D\xE7\xA7\xB0\r\n",
        RECORDED_AT,
    )
    .unwrap()
    .batch;
    // Computed independently: printf 'ID,名称\r\n' | sha256sum
    assert_eq!(
        batch.header.fingerprint.as_str(),
        "e597f8954ad6359091e0f782f7b005720cee543fc9b07f382fee0479514100bb"
    );
}

#[test]
fn the_same_bytes_always_give_the_same_batch() {
    let first = import(&vocabulary(), &manifest(), FILE.as_bytes(), RECORDED_AT).unwrap();
    let again = import(&vocabulary(), &manifest(), FILE.as_bytes(), RECORDED_AT).unwrap();
    assert_eq!(first, again);
    // One changed byte is another file: the same places, stated anew.
    let changed = FILE.replace("見本駅南口,無", "見本駅南口,有");
    let other = import(&vocabulary(), &manifest(), changed.as_bytes(), RECORDED_AT).unwrap();
    assert_ne!(first.batch.id, other.batch.id);
    assert_eq!(first.batch.places[1].id, other.batch.places[1].id);
    assert_ne!(
        first.batch.observations[1].id,
        other.batch.observations[1].id
    );
}

#[test]
fn a_file_in_shift_jis_gives_the_same_places_as_in_utf_8() {
    let (shift_jis, _, unmappable) = encoding_rs::SHIFT_JIS.encode(FILE);
    assert!(!unmappable);
    let from_shift_jis = import(&vocabulary(), &manifest(), &shift_jis, RECORDED_AT).unwrap();
    let from_utf_8 = import(&vocabulary(), &manifest(), FILE.as_bytes(), RECORDED_AT).unwrap();
    assert_eq!(from_shift_jis.encoding, Encoding::ShiftJis);
    assert_eq!(from_shift_jis.batch.places, from_utf_8.batch.places);
    assert_eq!(from_shift_jis.batch.rejections, from_utf_8.batch.rejections);
}

#[test]
fn a_file_that_cannot_be_read_as_a_whole_fails_the_import() {
    let vocabulary = vocabulary();
    assert_eq!(
        import(
            &vocabulary,
            &manifest(),
            &[0xFF, 0xFE, 0x49, 0x00],
            RECORDED_AT
        ),
        Err(ImportError::Decode(DecodeError::Utf16))
    );
    assert_eq!(
        import(
            &vocabulary,
            &manifest(),
            b"name,lat,lon\r\npark,34,141\r\n",
            RECORDED_AT
        ),
        Err(ImportError::Layout(LayoutError::MissingColumn("ID")))
    );
    let huge = vec![b','; MAX_BYTES + 1];
    assert_eq!(
        import(&vocabulary, &manifest(), &huge, RECORDED_AT),
        Err(ImportError::TooLarge {
            bytes: MAX_BYTES + 1
        })
    );
}

#[test]
fn a_dataset_cannot_be_dated_after_its_import() {
    let vocabulary = vocabulary();
    let dated = |as_of| Manifest {
        as_of,
        ..manifest()
    };
    // The day after the UTC date of the import is still today in Japan.
    assert!(
        import(
            &vocabulary,
            &dated(date!(2026 - 12 - 02)),
            FILE.as_bytes(),
            RECORDED_AT
        )
        .is_ok()
    );
    assert_eq!(
        import(
            &vocabulary,
            &dated(date!(2026 - 12 - 03)),
            FILE.as_bytes(),
            RECORDED_AT
        ),
        Err(ImportError::DateInFuture)
    );
}
