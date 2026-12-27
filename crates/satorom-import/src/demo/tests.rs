use satorom_domain::catalog::{Catalog, MemoryCatalog, PlaceQuery};
use satorom_domain::condition::Freshness;
use satorom_domain::vocabulary::{AttributeKey, Vocabulary};
use time::macros::{date, datetime};

use super::batches;

const TODAY: time::Date = date!(2026 - 12 - 27);

fn demo() -> Vec<satorom_domain::ingest::Batch> {
    batches(
        &Vocabulary::builtin().unwrap(),
        TODAY,
        datetime!(2026-12-27 01:00 UTC),
    )
    .unwrap()
}

#[test]
fn the_demonstration_data_is_read_without_a_single_rejection() {
    let batches = demo();
    assert_eq!(batches.len(), 2);
    for batch in &batches {
        assert_eq!(batch.rejections, vec![], "{}", batch.header.source.slug());
        assert_ne!(batch.places.len(), 0);
        assert_eq!(batch.areas.len(), 1);
    }
    assert_eq!(batches[0].places.len(), 24);
    assert_eq!(batches[1].places.len(), 5);
}

#[test]
fn the_demonstration_data_says_that_it_is_invented() {
    for batch in &demo() {
        let source = &batch.header.source;
        assert!(source.slug().as_str().starts_with("demo-"));
        assert!(source.title().contains("架空"));
        assert!(source.publisher().contains("架空"));
        assert!(source.attribution().contains("架空"));
    }
}

#[test]
fn nobody_is_sent_to_a_real_place() {
    // Every position lies east of the Izu Islands, in the open sea.
    for place in demo().iter().flat_map(|batch| &batch.places) {
        if let Some(location) = place.location {
            assert!(location.is_within_japan());
            assert!(
                location.lon() >= 141.0 && location.lat() <= 34.2,
                "{}",
                place.name.ja()
            );
        }
    }
}

#[test]
fn the_city_is_current_and_the_town_has_gone_out_of_date() {
    let batches = demo();
    assert_eq!(batches[0].header.as_of, date!(2026 - 11 - 27));
    assert_eq!(batches[1].header.as_of, date!(2025 - 08 - 14));

    let vocabulary = Vocabulary::builtin().unwrap();
    for (batch, expected) in batches.iter().zip([Freshness::Current, Freshness::Stale]) {
        let place = &batch.places[0];
        let published =
            satorom_domain::publication::publish(&vocabulary, place, &batch.observations);
        assert_ne!(published.conditions, vec![]);
        for condition in &published.conditions {
            assert_eq!(condition.condition.freshness(TODAY), expected);
        }
    }
}

#[tokio::test]
async fn the_demonstration_shows_filters_pages_and_missing_information() {
    let vocabulary = Vocabulary::builtin().unwrap();
    let catalog = MemoryCatalog::new(&vocabulary, &demo());

    let all = catalog.places(&PlaceQuery::default()).await.unwrap();
    assert_eq!(all.total, 29);
    assert_eq!(all.pages(), 2);
    assert_eq!(catalog.areas().await.unwrap().len(), 2);
    assert_eq!(catalog.sources().await.unwrap().len(), 2);

    let having = |attribute: &str| PlaceQuery {
        having: [AttributeKey::new(attribute).unwrap()].into(),
        ..PlaceQuery::default()
    };
    let accessible = catalog
        .places(&having("toilet.wheelchair_accessible"))
        .await
        .unwrap();
    let ostomate = catalog
        .places(&having("toilet.ostomate_facility"))
        .await
        .unwrap();
    assert!(
        0 < ostomate.total && ostomate.total < accessible.total && accessible.total < all.total
    );

    // Some toilets state nothing at all, and one has no position.
    let batches = demo();
    assert!(
        batches[0].places.len()
            > batches[0]
                .observations
                .iter()
                .filter(|o| o.values.len() >= 3)
                .count()
    );
    assert_eq!(
        batches[0]
            .places
            .iter()
            .filter(|place| place.location.is_none())
            .count(),
        1
    );
}
