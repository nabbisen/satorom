//! The catalog over the store against the catalog in memory, which is the
//! reference: no answer is written down here.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::num::NonZeroU32;

use satorom_domain::area::LocalGovernmentCode;
use satorom_domain::catalog::{Catalog, MemoryCatalog, PlaceQuery};
use satorom_domain::ingest::{Batch, ExternalId};
use satorom_domain::place::PlaceId;
use satorom_domain::vocabulary::{AttributeKey, PlaceKindKey, Vocabulary};

use super::PgCatalog;
use crate::testing::stops::again_if_stopped;
use crate::testing::{History, Store, histories, key};
use crate::{Outcome, Withdrawals};

/// Every set of the attributes that lists can be narrowed by, with one that
/// is no filter and one that does not exist.
fn every_set_of_filters(vocabulary: &Vocabulary) -> Vec<BTreeSet<AttributeKey>> {
    let filters: Vec<&AttributeKey> = vocabulary
        .attributes()
        .iter()
        .filter(|attribute| attribute.is_filter())
        .map(satorom_domain::vocabulary::AttributeDef::key)
        .collect();
    let mut sets: Vec<BTreeSet<AttributeKey>> = vec![BTreeSet::new()];
    for filter in filters {
        let with: Vec<_> = sets
            .iter()
            .map(|set| {
                let mut set = set.clone();
                set.insert(filter.clone());
                set
            })
            .collect();
        sets.extend(with);
    }
    sets.push([key("toilet.stall_count")].into());
    sets.push([key("toilet.has_music")].into());
    sets
}

fn place_ids(readings: &[Batch]) -> BTreeSet<PlaceId> {
    let unknown = PlaceId::for_source_record(
        readings[0].header.source.slug(),
        &ExternalId::new("404").unwrap(),
    );
    readings
        .iter()
        .flat_map(|batch| &batch.places)
        .map(|place| place.id)
        .chain([unknown])
        .collect()
}

/// Asks both catalogs everything that the website can ask.
async fn assert_same_answers(
    name: &str,
    vocabulary: &Vocabulary,
    readings: &[Batch],
    stored: &PgCatalog,
) {
    let memory = MemoryCatalog::new(vocabulary, readings);
    assert_eq!(
        stored.areas().await.unwrap(),
        memory.areas().await.unwrap(),
        "{name}: areas"
    );
    assert_eq!(
        stored.sources().await.unwrap(),
        memory.sources().await.unwrap(),
        "{name}: sources"
    );
    for id in place_ids(readings) {
        assert_eq!(
            stored.place(id).await.unwrap(),
            memory.place(id).await.unwrap(),
            "{name}: place {id}"
        );
    }

    let areas: BTreeSet<LocalGovernmentCode> = readings
        .iter()
        .flat_map(|batch| &batch.areas)
        .map(|area| area.code.clone())
        .chain([LocalGovernmentCode::parse("13101").unwrap()])
        .collect();
    let areas: Vec<Option<LocalGovernmentCode>> = [None]
        .into_iter()
        .chain(areas.into_iter().map(Some))
        .collect();
    let kinds: Vec<Option<PlaceKindKey>> = [None]
        .into_iter()
        .chain(vocabulary.place_kinds().iter().cloned().map(Some))
        .collect();
    for area in &areas {
        for kind in &kinds {
            for having in every_set_of_filters(vocabulary) {
                let mut query = PlaceQuery {
                    area: area.clone(),
                    kind: kind.clone(),
                    having,
                    ..PlaceQuery::default()
                };
                // Every page, and one beyond the last.
                let mut page = 1;
                loop {
                    query.page = NonZeroU32::new(page).unwrap();
                    let expected = memory.places(&query).await.unwrap();
                    assert_eq!(
                        stored.places(&query).await.unwrap(),
                        expected,
                        "{name}: {query:?}"
                    );
                    if u64::from(page) > expected.pages() {
                        break;
                    }
                    page += 1;
                }
                query.page = NonZeroU32::MAX;
                assert_eq!(
                    stored.places(&query).await.unwrap(),
                    memory.places(&query).await.unwrap(),
                    "{name}: {query:?}"
                );
            }
        }
    }
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn pg_catalog_answers_exactly_as_memory_catalog_does() -> io::Result<()> {
    again_if_stopped(async || {
        // How often each of the two answers of the writer occurred, so that the
        // histories are known to exercise what they are meant to.
        let mut outcomes = BTreeMap::new();
        for History {
            name,
            vocabulary,
            readings,
        } in histories()
        {
            let store = Store::new().await.unwrap();
            let catalog = store.catalog(vocabulary.clone()).await.unwrap();
            for number in 1..=readings.len() {
                let outcome = store
                    .keeper
                    .apply(&vocabulary, &readings[number - 1], Withdrawals::Allow)
                    .await
                    .unwrap();
                let Outcome::Applied(applied) = outcome else {
                    panic!("{name}: an import that was allowed everything was refused")
                };
                *outcomes.entry(applied.speaking.changed).or_insert(0) += 1;
                // After each reading, not only at the end of the history.
                assert_same_answers(name, &vocabulary, &readings[..number], &catalog).await;
            }
        }
        assert!(outcomes[&true] > 0 && outcomes[&false] > 0, "{outcomes:?}");
    })
}
