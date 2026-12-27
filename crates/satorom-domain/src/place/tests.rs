use super::{Address, PlaceId, PlaceName, Whereabouts};
use crate::ingest::ExternalId;
use crate::provenance::SourceSlug;
use crate::text::TextError;

fn slug(text: &str) -> SourceSlug {
    SourceSlug::new(text).unwrap()
}

fn external(text: &str) -> ExternalId {
    ExternalId::new(text).unwrap()
}

#[test]
fn a_record_of_a_source_always_names_the_same_place() {
    let first = PlaceId::for_source_record(&slug("example-toilets"), &external("12"));
    let again = PlaceId::for_source_record(&slug("example-toilets"), &external("12"));
    assert_eq!(first, again);
}

#[test]
fn other_records_and_other_sources_name_other_places() {
    let place = PlaceId::for_source_record(&slug("example-toilets"), &external("12"));
    assert_ne!(
        place,
        PlaceId::for_source_record(&slug("example-toilets"), &external("13"))
    );
    assert_ne!(
        place,
        PlaceId::for_source_record(&slug("other-toilets"), &external("12"))
    );
}

#[test]
fn a_name_is_cleaned_and_blank_optional_forms_are_absent() {
    let name = PlaceName::new(
        " 中央公園　トイレ ",
        Some("　"),
        Some(" Central Park Toilet "),
    )
    .unwrap();
    assert_eq!(name.ja(), "中央公園 トイレ");
    assert_eq!(name.kana(), None);
    assert_eq!(name.en(), Some("Central Park Toilet"));
}

#[test]
fn a_name_needs_its_japanese_form() {
    assert_eq!(
        PlaceName::new("　", Some("チュウオウ"), None),
        Err(TextError::Empty)
    );
}

#[test]
fn a_name_that_is_too_long_is_refused_in_any_form() {
    let long = "あ".repeat(PlaceName::MAX_CHARS + 1);
    assert!(matches!(
        PlaceName::new(&long, None, None),
        Err(TextError::TooLong { .. })
    ));
    assert!(matches!(
        PlaceName::new("公園", Some(&long), None),
        Err(TextError::TooLong { .. })
    ));
    assert!(matches!(
        PlaceName::new("公園", None, Some(&long)),
        Err(TextError::TooLong { .. })
    ));
    assert!(PlaceName::new(&"あ".repeat(PlaceName::MAX_CHARS), None, None).is_ok());
}

#[test]
fn names_sort_by_their_reading_when_they_have_one() {
    let with_reading = PlaceName::new("中央公園", Some("チュウオウコウエン"), None).unwrap();
    let without = PlaceName::new("中央公園", None, None).unwrap();
    assert_eq!(with_reading.sort_key(), "チュウオウコウエン");
    assert_eq!(without.sort_key(), "中央公園");
}

#[test]
fn the_whereabouts_of_a_place_are_one_cleaned_line() {
    let whereabouts = Whereabouts::new("　改札階の駅員室となり ").unwrap();
    assert_eq!(whereabouts.as_str(), "改札階の駅員室となり");
    assert_eq!(Whereabouts::new(" "), Err(TextError::Empty));
    let long = "あ".repeat(Whereabouts::MAX_CHARS + 1);
    assert!(matches!(
        Whereabouts::new(&long),
        Err(TextError::TooLong { .. })
    ));
}

#[test]
fn an_address_is_one_cleaned_line() {
    assert_eq!(
        Address::new(" 見本市中央\n1-2-3 ").unwrap().as_str(),
        "見本市中央 1-2-3"
    );
    assert_eq!(Address::new(""), Err(TextError::Empty));
    let long = "a".repeat(Address::MAX_CHARS + 1);
    assert!(matches!(
        Address::new(&long),
        Err(TextError::TooLong { .. })
    ));
}
