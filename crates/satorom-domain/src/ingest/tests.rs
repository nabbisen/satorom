use time::macros::date;

use super::{
    Batch, BatchId, ContentFingerprint, ExternalId, IngestError, Rejection, RejectionReason,
};
use crate::observation::{DateBasis, Method, ObservationError, ObservationId, Origin};
use crate::place::PlaceId;
use crate::testing::{
    NO, RECORDED_AT, YES, fingerprint, header, key, kind, manifest_fingerprint, mihon_city, toilet,
    vocabulary,
};
use crate::text::TextError;
use crate::value::AttributeValue;

const SLUG: &str = "mihon-city-public-toilets";

fn assemble(records: Vec<super::RecordFacts>) -> Batch {
    Batch::assemble(
        &vocabulary(),
        header(SLUG, 'a', date!(2026 - 04 - 01)),
        records,
        vec![],
    )
}

#[test]
fn a_fingerprint_is_a_sha_256_digest_in_lower_case_hex() {
    let text = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";
    assert_eq!(
        ContentFingerprint::from_hex(text).unwrap().to_string(),
        text
    );
    for refused in [
        "",
        "9f86",
        &text.to_uppercase(),
        &text[1..],
        &format!("{text}0"),
        &"g".repeat(64),
    ] {
        assert_eq!(
            ContentFingerprint::from_hex(refused),
            Err(IngestError::Fingerprint)
        );
    }
}

#[test]
fn the_same_file_under_another_manifest_is_another_batch_that_states_things_anew() {
    let records = || {
        vec![toilet(
            1,
            "12",
            "中央公園トイレ",
            "チュウオウコウエントイレ",
            &[("toilet.wheelchair_accessible", YES)],
        )]
    };
    let batch = |as_of| Batch::assemble(&vocabulary(), header(SLUG, 'a', as_of), records(), vec![]);
    let first = batch(date!(2026 - 04 - 01));
    let again = batch(date!(2026 - 04 - 01));
    let later = batch(date!(2027 - 04 - 01));

    // Read in again under the same manifest, it is the same batch.
    assert_eq!(first.id, again.id);
    assert_eq!(first.observations[0].id, again.observations[0].id);

    // Under a manifest of a later date the file is a new statement of its
    // source: another batch, with observations of its own about the same
    // place.
    assert_ne!(first.id, later.id);
    assert_ne!(first.observations[0].id, later.observations[0].id);
    assert_eq!(first.places[0].id, later.places[0].id);
    assert_eq!(later.observations[0].date, date!(2027 - 04 - 01));
}

#[test]
fn an_external_identifier_is_one_cleaned_line() {
    assert_eq!(ExternalId::new(" 0001 ").unwrap().as_str(), "0001");
    assert_eq!(ExternalId::new("a\u{1f}b").unwrap().as_str(), "ab");
    assert_eq!(ExternalId::new("　"), Err(TextError::Empty));
    assert!(ExternalId::new(&"1".repeat(ExternalId::MAX_CHARS + 1)).is_err());
}

#[test]
fn a_record_becomes_a_place_and_an_observation() {
    let batch = assemble(vec![toilet(
        1,
        "12",
        "中央公園トイレ",
        "チュウオウコウエントイレ",
        &[
            ("toilet.wheelchair_accessible", YES),
            ("toilet.stall_count", AttributeValue::Count(2)),
        ],
    )]);
    let source = batch.header.source.clone();
    let external = ExternalId::new("12").unwrap();

    assert_eq!(
        batch.id,
        BatchId::for_import(
            source.slug(),
            &fingerprint('a'),
            &manifest_fingerprint(date!(2026 - 04 - 01))
        )
    );
    assert_eq!(batch.rejections, vec![]);
    assert_eq!(batch.areas, vec![mihon_city()]);

    let [place] = batch.places.as_slice() else {
        panic!("one place expected")
    };
    assert_eq!(
        place.id,
        PlaceId::for_source_record(source.slug(), &external)
    );
    assert_eq!(place.external_id, Some(external.clone()));
    assert_eq!(place.kind, kind("toilet"));
    assert_eq!(place.name.ja(), "中央公園トイレ");
    assert_eq!(place.area, Some(mihon_city().code));
    assert_eq!(place.source, source.id());

    let [observation] = batch.observations.as_slice() else {
        panic!("one observation expected")
    };
    assert_eq!(
        observation.id,
        ObservationId::for_batch_record(batch.id, &external)
    );
    assert_eq!(observation.place, place.id);
    assert_eq!(observation.date, date!(2026 - 04 - 01));
    assert_eq!(observation.date_basis, DateBasis::Published);
    assert_eq!(observation.method, Method::OfficialDataset);
    assert_eq!(
        observation.origin,
        Origin::Dataset {
            source: source.id()
        }
    );
    assert_eq!(observation.recorded_at, RECORDED_AT);
    assert_eq!(
        observation.values.get(&key("toilet.wheelchair_accessible")),
        Some(&YES)
    );
    assert_eq!(observation.values.len(), 2);
}

#[test]
fn a_place_about_which_nothing_is_stated_is_still_a_place() {
    let batch = assemble(vec![toilet(1, "12", "中央公園トイレ", "チュウオウ", &[])]);
    assert_eq!(batch.places.len(), 1);
    assert_eq!(batch.observations, vec![]);
    assert_eq!(batch.rejections, vec![]);
}

#[test]
fn the_same_file_always_gives_the_same_batch() {
    let records = || {
        vec![
            toilet(
                1,
                "1",
                "東公園トイレ",
                "ヒガシ",
                &[("toilet.wheelchair_accessible", YES)],
            ),
            toilet(
                2,
                "2",
                "西公園トイレ",
                "ニシ",
                &[("toilet.wheelchair_accessible", NO)],
            ),
        ]
    };
    assert_eq!(assemble(records()), assemble(records()));
}

#[test]
fn a_changed_file_keeps_its_places_and_states_things_anew() {
    let record = || {
        toilet(
            1,
            "1",
            "東公園トイレ",
            "ヒガシ",
            &[("toilet.wheelchair_accessible", YES)],
        )
    };
    let first = assemble(vec![record()]);
    let second = Batch::assemble(
        &vocabulary(),
        header(SLUG, 'b', date!(2027 - 04 - 01)),
        vec![record()],
        vec![],
    );
    assert_ne!(first.id, second.id);
    assert_eq!(first.places[0].id, second.places[0].id);
    assert_ne!(first.observations[0].id, second.observations[0].id);
    assert_eq!(second.observations[0].date, date!(2027 - 04 - 01));
}

#[test]
fn a_second_record_with_the_same_identifier_is_set_aside() {
    let batch = assemble(vec![
        toilet(
            1,
            "7",
            "東公園トイレ",
            "ヒガシ",
            &[("toilet.wheelchair_accessible", YES)],
        ),
        toilet(
            2,
            "7",
            "西公園トイレ",
            "ニシ",
            &[("toilet.wheelchair_accessible", NO)],
        ),
    ]);
    assert_eq!(batch.places.len(), 1);
    assert_eq!(batch.places[0].name.ja(), "東公園トイレ");
    assert_eq!(batch.observations.len(), 1);
    assert_eq!(
        batch.rejections,
        vec![Rejection {
            record: 2,
            reason: RejectionReason::DuplicateId(ExternalId::new("7").unwrap()),
        }]
    );
}

#[test]
fn a_record_that_does_not_fit_the_vocabulary_is_set_aside_whole() {
    let mut unknown_kind = toilet(1, "1", "駅前広場", "エキマエ", &[]);
    unknown_kind.kind = kind("plaza");
    let wrong_value = toilet(
        2,
        "2",
        "西公園トイレ",
        "ニシ",
        &[("toilet.stall_count", YES)],
    );
    let fine = toilet(
        3,
        "3",
        "南公園トイレ",
        "ミナミ",
        &[("toilet.ostomate_facility", YES)],
    );

    let batch = assemble(vec![unknown_kind, wrong_value, fine]);
    assert_eq!(batch.places.len(), 1);
    assert_eq!(batch.places[0].name.ja(), "南公園トイレ");
    assert_eq!(batch.observations.len(), 1);
    assert_eq!(batch.rejections.len(), 2);
    assert_eq!(batch.rejections[0].record, 1);
    assert_eq!(
        batch.rejections[0].reason,
        RejectionReason::UnknownPlaceKind(kind("plaza"))
    );
    assert_eq!(batch.rejections[1].record, 2);
    assert!(matches!(
        batch.rejections[1].reason,
        RejectionReason::Observation(ObservationError::Value { .. })
    ));
}

#[test]
fn a_refused_record_does_not_block_a_later_record_with_its_identifier() {
    let batch = assemble(vec![
        toilet(
            1,
            "7",
            "西公園トイレ",
            "ニシ",
            &[("toilet.stall_count", YES)],
        ),
        toilet(
            2,
            "7",
            "西公園トイレ",
            "ニシ",
            &[("toilet.stall_count", AttributeValue::Count(1))],
        ),
    ]);
    assert_eq!(batch.places.len(), 1);
    assert_eq!(batch.rejections.len(), 1);
    assert_eq!(batch.rejections[0].record, 1);
}

#[test]
fn rejections_of_the_adapter_and_of_the_rules_are_listed_in_file_order() {
    let unreadable = Rejection {
        record: 2,
        reason: RejectionReason::Missing {
            field: "名称".to_owned(),
        },
    };
    let mut unknown_kind = toilet(1, "1", "駅前広場", "エキマエ", &[]);
    unknown_kind.kind = kind("plaza");
    let batch = Batch::assemble(
        &vocabulary(),
        header(SLUG, 'a', date!(2026 - 04 - 01)),
        vec![unknown_kind, toilet(3, "3", "南公園トイレ", "ミナミ", &[])],
        vec![unreadable.clone()],
    );
    assert_eq!(
        batch
            .rejections
            .iter()
            .map(|r| r.record)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert_eq!(batch.rejections[1], unreadable);
    assert_eq!(
        batch.rejections[1].reason.to_string(),
        "the field `名称` is missing"
    );
}

#[test]
fn an_area_keeps_the_first_name_that_the_file_gives_it() {
    let mut renamed = toilet(2, "2", "西公園トイレ", "ニシ", &[]);
    renamed.area.as_mut().unwrap().name = "みほんし".to_owned();
    let mut nowhere = toilet(3, "3", "南公園トイレ", "ミナミ", &[]);
    nowhere.area = None;
    let batch = assemble(vec![
        toilet(1, "1", "東公園トイレ", "ヒガシ", &[]),
        renamed,
        nowhere,
    ]);
    assert_eq!(batch.areas, vec![mihon_city()]);
    assert_eq!(batch.places[2].area, None);
}
