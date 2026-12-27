use std::num::NonZeroU32;

use satorom_domain::area::LocalGovernmentCode;
use satorom_domain::catalog::PlaceQuery;
use satorom_domain::place::PlaceId;
use satorom_domain::vocabulary::{AttributeKey, Vocabulary};

use super::{EVERY_PLACE, Route};
use crate::locale::Locale;
use crate::query;

fn key(text: &str) -> AttributeKey {
    AttributeKey::new(text).expect("a key")
}

#[test]
fn the_query_of_every_place_is_the_default_query() {
    assert_eq!(EVERY_PLACE, PlaceQuery::default());
}

#[test]
fn every_page_has_one_address_in_each_language() {
    let id: PlaceId = "0f1e2d3c-4b5a-4978-8695-a4b3c2d1e0f9"
        .parse()
        .expect("an id");
    assert_eq!(Route::Home.path(Locale::Ja), "/ja/");
    assert_eq!(Route::Home.path(Locale::JaSimple), "/ja-simple/");
    assert_eq!(Route::Places(&EVERY_PLACE).path(Locale::En), "/en/places");
    assert_eq!(
        Route::Place(id).path(Locale::Ja),
        "/ja/places/0f1e2d3c-4b5a-4978-8695-a4b3c2d1e0f9"
    );
    assert_eq!(Route::About.path(Locale::En), "/en/about");
    assert_eq!(Route::Sources.path(Locale::Ja), "/ja/sources");
    assert_eq!(
        Route::Accessibility.path(Locale::JaSimple),
        "/ja-simple/accessibility"
    );
}

#[test]
fn a_list_says_in_its_address_what_it_is_narrowed_to() {
    let query = PlaceQuery {
        area: Some(LocalGovernmentCode::parse("13118").expect("a code")),
        having: [
            key("toilet.wheelchair_accessible"),
            key("toilet.ostomate_facility"),
        ]
        .into(),
        page: NonZeroU32::new(3).expect("not zero"),
        ..PlaceQuery::default()
    };
    assert_eq!(
        Route::Places(&query).path(Locale::Ja),
        "/ja/places?area=131181&having=toilet.ostomate_facility\
         &having=toilet.wheelchair_accessible&page=3"
    );
    // The first page is the list itself.
    let first = PlaceQuery {
        page: NonZeroU32::MIN,
        area: None,
        ..query
    };
    assert_eq!(
        Route::Places(&first).path(Locale::En),
        "/en/places?having=toilet.ostomate_facility&having=toilet.wheelchair_accessible"
    );
}

#[test]
fn an_address_that_was_written_is_read_back_as_the_same_query() {
    let vocabulary = Vocabulary::builtin().expect("a valid vocabulary");
    let queries = [
        PlaceQuery::default(),
        PlaceQuery {
            area: Some(LocalGovernmentCode::parse("01100").expect("a code")),
            ..PlaceQuery::default()
        },
        PlaceQuery {
            area: Some(LocalGovernmentCode::parse("47201").expect("a code")),
            having: [key("toilet.baby_care_facility")].into(),
            page: NonZeroU32::new(12).expect("not zero"),
            ..PlaceQuery::default()
        },
    ];
    for query in queries {
        let path = Route::Places(&query).path(Locale::Ja);
        let raw = path.split_once('?').map(|(_, raw)| raw);
        assert_eq!(query::parse(raw, &vocabulary), Ok(query), "{path}");
    }
}

#[test]
fn routes_are_compared_by_the_kind_of_page() {
    let narrowed = PlaceQuery {
        page: NonZeroU32::new(2).expect("not zero"),
        ..PlaceQuery::default()
    };
    let id: PlaceId = "0f1e2d3c-4b5a-4978-8695-a4b3c2d1e0f9"
        .parse()
        .expect("an id");
    assert!(Route::Home.is(Route::Home));
    assert!(Route::Places(&narrowed).is(Route::Places(&EVERY_PLACE)));
    assert!(!Route::Place(id).is(Route::Places(&EVERY_PLACE)));
    assert!(!Route::About.is(Route::Sources));
    assert!(!Route::Home.is(Route::Accessibility));
}
