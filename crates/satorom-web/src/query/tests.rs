use std::num::NonZeroU32;

use satorom_domain::area::LocalGovernmentCode;
use satorom_domain::catalog::PlaceQuery;
use satorom_domain::vocabulary::{AttributeKey, Vocabulary};

use super::{QueryError, parse};

fn read(raw: &str) -> Result<PlaceQuery, QueryError> {
    parse(
        Some(raw),
        &Vocabulary::builtin().expect("a valid vocabulary"),
    )
}

fn keys(query: &PlaceQuery) -> Vec<&str> {
    query.having.iter().map(AttributeKey::as_str).collect()
}

#[test]
fn no_query_asks_for_everything() {
    let vocabulary = Vocabulary::builtin().expect("a valid vocabulary");
    assert_eq!(parse(None, &vocabulary), Ok(PlaceQuery::default()));
    assert_eq!(read(""), Ok(PlaceQuery::default()));
    assert_eq!(read("&&"), Ok(PlaceQuery::default()));
}

#[test]
fn an_area_is_a_local_government_code_with_or_without_its_check_digit() {
    let five = read("area=13118").expect("a query");
    let six = read("area=131181").expect("a query");
    assert_eq!(
        five.area.as_ref().map(LocalGovernmentCode::as_str),
        Some("13118")
    );
    assert_eq!(five, six);
}

#[test]
fn an_empty_area_means_every_area() {
    // The form sends an empty value for "all areas".
    assert_eq!(read("area="), Ok(PlaceQuery::default()));
    assert_eq!(
        read("area=&having=toilet.ostomate_facility").map(|query| query.area),
        Ok(None)
    );
}

#[test]
fn an_area_that_is_not_a_code_is_refused() {
    for raw in [
        "area=abc",
        "area=1311",
        "area=1311811",
        "area=131180",
        "area=%E6%9D%B1",
        "area=+13118",
    ] {
        assert_eq!(read(raw), Err(QueryError::Area), "{raw}");
    }
}

#[test]
fn a_page_is_a_number_from_one() {
    assert_eq!(read("page=1").map(|query| query.page.get()), Ok(1));
    assert_eq!(read("page=27").map(|query| query.page.get()), Ok(27));
    assert_eq!(read("page=007").map(|query| query.page.get()), Ok(7));
    assert_eq!(
        read("page=4294967295").map(|query| query.page),
        Ok(NonZeroU32::MAX)
    );
    for raw in [
        "page=0",
        "page=",
        "page=-1",
        "page=+1",
        "page=1.5",
        "page=x",
        "page=4294967296",
        "page=%EF%BC%91",
    ] {
        assert_eq!(read(raw), Err(QueryError::Page), "{raw}");
    }
}

#[test]
fn what_can_be_said_once_is_not_read_twice() {
    assert_eq!(
        read("area=13118&area=13118"),
        Err(QueryError::Repeated("area"))
    );
    assert_eq!(read("area=&area=13118"), Err(QueryError::Repeated("area")));
    assert_eq!(read("page=1&page=2"), Err(QueryError::Repeated("page")));
}

#[test]
fn filters_of_the_vocabulary_are_collected() {
    let query = read("having=toilet.wheelchair_accessible&having=toilet.ostomate_facility")
        .expect("a query");
    assert_eq!(
        keys(&query),
        ["toilet.ostomate_facility", "toilet.wheelchair_accessible"]
    );
    // The same filter twice is the filter once.
    let query =
        read("having=toilet.ostomate_facility&having=toilet.ostomate_facility").expect("a query");
    assert_eq!(keys(&query), ["toilet.ostomate_facility"]);
}

#[test]
fn what_is_not_a_filter_is_passed_over() {
    // Not a key at all, a key that the vocabulary lacks, and an attribute
    // that is not a filter.
    for raw in [
        "having=",
        "having=Toilet",
        "having=%3Cscript%3E",
        "having=toilet.no_such_thing",
        "having=toilet.accessible_stall_count",
    ] {
        assert_eq!(read(raw), Ok(PlaceQuery::default()), "{raw}");
    }
    let query = read("having=nonsense&having=toilet.baby_care_facility").expect("a query");
    assert_eq!(keys(&query), ["toilet.baby_care_facility"]);
}

#[test]
fn anything_else_is_passed_over() {
    assert_eq!(
        read("utm_source=x&kind=toilet&q=%E3%83%88%E3%82%A4%E3%83%AC"),
        Ok(PlaceQuery::default())
    );
    assert_eq!(read("AREA=abc&Page=0"), Ok(PlaceQuery::default()));
}

#[test]
fn a_query_is_read_whatever_its_order_and_its_encoding() {
    let query = read("page=2&having=toilet%2Ewheelchair_accessible&area=131181").expect("a query");
    assert_eq!(query.page.get(), 2);
    assert_eq!(keys(&query), ["toilet.wheelchair_accessible"]);
    assert_eq!(
        query.area.map(|code| code.with_check_digit()),
        Some("131181".to_owned())
    );
}

#[test]
fn a_very_long_query_is_read_without_trouble() {
    let raw = "having=toilet.ostomate_facility&".repeat(20_000) + "x=" + &"y".repeat(100_000);
    assert_eq!(read(&raw).map(|query| query.having.len()), Ok(1));
}
