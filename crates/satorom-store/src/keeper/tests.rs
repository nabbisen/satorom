use satorom_domain::catalog::{Catalog, PlaceQuery, SourceListing};
use satorom_domain::ingest::{Batch, ContentFingerprint, ExternalId};
use satorom_domain::place::PlaceId;
use satorom_domain::publication::publish;
use std::io;
use time::macros::date;
use tokio_postgres::Client;
use tokio_postgres::error::SqlState;

use super::{Applied, Keeper, Outcome, PlaceChanges, Recorded, TakenAway, Withdrawals, compare};
use crate::PgCatalog;
use crate::testing::stops::again_if_stopped;
use crate::testing::{
    APRIL_2026, APRIL_2027, APRIL_2028, CITY, History, NO, Store, TOWN, address, batch, edition,
    every_kind_of_thing, header, histories, projection, retitled, rows, source, station_renamed,
    three_toilets, toilet, two_toilets, until_waiting, vocabulary,
};

fn id(external: &str) -> PlaceId {
    PlaceId::for_source_record(source(CITY).slug(), &ExternalId::new(external).unwrap())
}

async fn applied(store: &Store, batch: &Batch) -> Applied {
    match store.import(batch).await.unwrap() {
        Outcome::Applied(applied) => applied,
        Outcome::Refused(taken) => panic!("refused: {taken:?}"),
    }
}

async fn counts(client: &Client) -> Vec<i64> {
    let mut counts = Vec::new();
    for table in [
        "core.source",
        "core.batch",
        "core.reading",
        "core.batch_area",
        "core.place",
        "core.batch_place",
        "core.observation",
        "core.observation_value",
        "core.rejection",
    ] {
        counts.push(rows(client, table).await);
    }
    counts
}

async fn name_of(catalog: &PgCatalog, external: &str) -> Option<String> {
    catalog
        .place(id(external))
        .await
        .unwrap()
        .map(|detail| detail.place.name.ja().to_owned())
}

async fn city(catalog: &PgCatalog) -> SourceListing {
    catalog.sources().await.unwrap().remove(0)
}

#[test]
fn what_an_import_would_take_away_is_counted_and_named_in_the_order_of_the_list() {
    let place = |batch: &Batch| {
        batch
            .places
            .iter()
            .map(|place| publish(&vocabulary(), place, &batch.observations))
            .collect::<Vec<_>>()
    };
    let old = edition('a', APRIL_2026, three_toilets());
    let mut records = two_toilets();
    records[1].values.clear();
    records.push(toilet(9, "9", "新しいトイレ", "アタラシイトイレ", &[]));
    let new = edition('b', APRIL_2027, records);

    let (changes, taken) = compare(&place(&old), &place(&new));
    assert_eq!(
        changes,
        PlaceChanges {
            new: 1,
            described_otherwise: 0,
            withdrawn: 1
        }
    );
    assert_eq!(
        taken,
        TakenAway {
            places: 1,
            place_names: vec!["駅前トイレ".to_owned()],
            statements: 2,
            statement_places: 1,
            statement_place_names: vec!["東公園トイレ".to_owned()],
        }
    );

    // Ten names of each kind, at most.
    let many = |count: u32| {
        (1..=count)
            .map(|number| {
                let name = format!("トイレ{number:02}");
                toilet(u64::from(number), &number.to_string(), &name, &name, &[])
            })
            .collect()
    };
    let (_, taken) = compare(
        &place(&edition('a', APRIL_2026, many(12))),
        &place(&edition('b', APRIL_2027, vec![])),
    );
    assert_eq!(taken.places, 12);
    assert_eq!(taken.place_names.len(), 10);
    assert_eq!(taken.place_names[9], "トイレ10");
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn importing_a_file_stores_it_and_records_the_reading_and_again_stores_a_reading_and_nothing_else()
-> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let superuser = store.superuser().await.unwrap();
        let file = edition('a', APRIL_2026, every_kind_of_thing());

        let first = applied(&store, &file).await;
        assert_eq!(first.recorded, Recorded::Stored);
        assert!(first.speaking.changed);
        assert_eq!(first.speaking.batch, file.id);
        assert_eq!(first.places.new, 6);
        let stored = counts(&superuser).await;
        assert_eq!(stored, [1, 1, 1, 2, 6, 6, 4, 9, 1]);

        let again = applied(&store, &file).await;
        assert_eq!(again.recorded, Recorded::ReadAgain);
        assert!(!again.speaking.changed);
        let mut expected = stored;
        expected[2] += 1;
        assert_eq!(counts(&superuser).await, expected);
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn the_same_file_under_a_corrected_manifest_is_a_new_batch_and_the_source_is_described_by_it()
-> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let catalog = store.catalog(vocabulary()).await.unwrap();
        let superuser = store.superuser().await.unwrap();
        let file = edition('a', APRIL_2026, three_toilets());
        applied(&store, &file).await;
        assert_eq!(city(&catalog).await.source.title(), "公衆トイレ一覧");

        let mut corrected_header = header(CITY, 'a', APRIL_2026);
        corrected_header.source = retitled(CITY, "公衆便所一覧");
        corrected_header.manifest = ContentFingerprint::from_hex(&"f".repeat(64)).unwrap();
        let corrected = Batch::assemble(&vocabulary(), corrected_header, three_toilets(), vec![]);
        assert_ne!(corrected.id, file.id);

        let done = applied(&store, &corrected).await;
        assert_eq!(done.recorded, Recorded::Stored);
        assert_eq!(done.speaking.batch, corrected.id);
        assert_eq!(rows(&superuser, "core.batch").await, 2);
        assert_eq!(city(&catalog).await.source.title(), "公衆便所一覧");
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn a_newer_edition_speaks_for_its_source_and_an_older_one_imported_afterwards_changes_nothing()
-> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let catalog = store.catalog(vocabulary()).await.unwrap();
        let superuser = store.superuser().await.unwrap();
        let mut renamed = three_toilets();
        renamed[2] = station_renamed();
        applied(
            &store,
            &edition('c', date!(2026 - 01 - 01), three_toilets()),
        )
        .await;
        let newer = applied(&store, &edition('b', APRIL_2027, renamed)).await;
        assert!(newer.speaking.changed);
        assert_eq!(name_of(&catalog, "3").await.unwrap(), "駅前広場トイレ");
        let published = projection(&superuser).await;

        let older = edition('a', APRIL_2026, three_toilets());
        let done = applied(&store, &older).await;
        assert_eq!(done.recorded, Recorded::Stored);
        assert!(!done.speaking.changed);
        assert_eq!(done.speaking.as_of, APRIL_2027);
        assert_eq!(projection(&superuser).await, published);
        assert_eq!(name_of(&catalog, "3").await.unwrap(), "駅前広場トイレ");
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn a_file_that_comes_back_under_a_later_date_speaks_for_its_source_again() -> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let catalog = store.catalog(vocabulary()).await.unwrap();
        applied(&store, &edition('a', APRIL_2026, three_toilets())).await;
        applied(&store, &edition('b', APRIL_2027, two_toilets())).await;
        assert_eq!(name_of(&catalog, "3").await, None);

        let back = applied(&store, &edition('a', APRIL_2028, three_toilets())).await;
        assert_eq!(back.recorded, Recorded::Stored);
        assert!(back.speaking.changed);
        assert_eq!(back.places.new, 1);
        assert_eq!(name_of(&catalog, "3").await.unwrap(), "駅前トイレ");
        assert_eq!(city(&catalog).await.as_of, APRIL_2028);
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn a_file_whose_date_is_corrected_to_an_earlier_one_is_described_by_it_or_lets_an_edition_between_speak()
-> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let catalog = store.catalog(vocabulary()).await.unwrap();
        let mut renamed = three_toilets();
        renamed[2] = station_renamed();
        // The edition between the two dates was hidden by the wrong date.
        let between = edition('b', date!(2026 - 10 - 01), renamed);
        applied(&store, &between).await;
        applied(&store, &edition('a', APRIL_2027, three_toilets())).await;
        assert_eq!(name_of(&catalog, "3").await.unwrap(), "駅前トイレ");

        let corrected = applied(&store, &edition('a', APRIL_2026, three_toilets())).await;
        assert!(corrected.speaking.changed);
        assert_eq!(corrected.speaking.batch, between.id);
        assert_eq!(corrected.places.described_otherwise, 1);
        assert_eq!(name_of(&catalog, "3").await.unwrap(), "駅前広場トイレ");
        let station = catalog.place(id("3")).await.unwrap().unwrap();
        assert_eq!(station.place.conditions[0].condition.value, NO);

        // Without an edition between, the correction describes the source.
        let other = batch(
            TOWN,
            'c',
            APRIL_2028,
            vec![toilet(1, "1", "港", "ミナト", &[])],
        );
        applied(&store, &other).await;
        let right = batch(
            TOWN,
            'c',
            APRIL_2026,
            vec![toilet(1, "1", "港", "ミナト", &[])],
        );
        let done = applied(&store, &right).await;
        assert_eq!(done.speaking.batch, right.id);
        assert_eq!(done.speaking.as_of, APRIL_2026);
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn a_newer_edition_that_drops_a_place_or_a_statement_is_refused_without_the_option_and_stores_nothing()
-> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let catalog = store.catalog(vocabulary()).await.unwrap();
        let superuser = store.superuser().await.unwrap();
        applied(&store, &edition('a', APRIL_2026, three_toilets())).await;
        let recorded = counts(&superuser).await;
        let published = projection(&superuser).await;

        let mut silent = three_toilets();
        silent[1]
            .values
            .remove(&crate::testing::key("toilet.ostomate_facility"));
        for (dropping, places, statements) in [
            (edition('b', APRIL_2027, two_toilets()), 1, 0),
            (edition('c', APRIL_2027, silent), 0, 1),
        ] {
            let outcome = store
                .keeper
                .apply(&vocabulary(), &dropping, Withdrawals::Refuse)
                .await
                .unwrap();
            let Outcome::Refused(taken) = outcome else {
                panic!("{outcome:?}")
            };
            assert_eq!((taken.places, taken.statements), (places, statements));
            assert_eq!(counts(&superuser).await, recorded);
            assert_eq!(projection(&superuser).await, published);
        }
        assert!(name_of(&catalog, "3").await.is_some());
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn with_the_option_a_dropped_place_is_withdrawn_and_an_edition_that_lists_it_again_publishes_it_again()
-> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let catalog = store.catalog(vocabulary()).await.unwrap();
        applied(&store, &edition('a', APRIL_2026, three_toilets())).await;

        let mut fewer = two_toilets();
        fewer[1]
            .values
            .remove(&crate::testing::key("toilet.ostomate_facility"));
        let done = applied(&store, &edition('b', APRIL_2027, fewer)).await;
        assert_eq!(done.places.withdrawn, 1);
        assert_eq!(done.statements_no_longer_made, 1);
        assert_eq!(catalog.place(id("3")).await.unwrap(), None);
        let park = catalog.place(id("2")).await.unwrap().unwrap();
        assert_eq!(
            park.place.conditions.len(),
            1,
            "not known is not shown as no"
        );
        assert_eq!(
            catalog.places(&PlaceQuery::default()).await.unwrap().total,
            2
        );

        applied(&store, &edition('c', APRIL_2028, three_toilets())).await;
        assert!(name_of(&catalog, "3").await.is_some());
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn an_import_that_fails_half_way_leaves_nothing_behind() -> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let superuser = store.superuser().await.unwrap();
        // The publication fails after the records have been inserted.
        superuser
            .batch_execute(
                "CREATE FUNCTION public.fail() RETURNS trigger LANGUAGE plpgsql \
             AS $$ BEGIN RAISE EXCEPTION 'made to fail'; END $$; \
             CREATE TRIGGER fail BEFORE INSERT ON pub.condition \
             FOR EACH ROW EXECUTE FUNCTION public.fail()",
            )
            .await
            .unwrap();
        let file = edition('a', APRIL_2026, every_kind_of_thing());
        store.import(&file).await.unwrap_err();
        assert_eq!(counts(&superuser).await, [0; 9]);
        assert_eq!(projection(&superuser).await, Vec::<String>::new());
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn publication_rebuild_on_an_emptied_projection_gives_the_same_projection_as_before()
-> io::Result<()> {
    again_if_stopped(async || {
        for History {
            name,
            vocabulary,
            readings,
        } in histories()
        {
            let store = Store::new().await.unwrap();
            for batch in &readings {
                store
                    .keeper
                    .apply(&vocabulary, batch, Withdrawals::Allow)
                    .await
                    .unwrap();
            }
            let superuser = store.superuser().await.unwrap();
            let before = projection(&superuser).await;
            superuser
                .batch_execute(
                    "DELETE FROM pub.condition; DELETE FROM pub.place_source; \
                 DELETE FROM pub.place; DELETE FROM pub.source; DELETE FROM pub.area",
                )
                .await
                .unwrap();
            let made = store.keeper.rebuild(&vocabulary).await.unwrap();
            assert_eq!(projection(&superuser).await, before, "{name}");
            assert_eq!(
                made.places,
                u64::try_from(rows(&superuser, "pub.place").await).unwrap()
            );
            assert_eq!(
                made.sources,
                u64::try_from(rows(&superuser, "pub.source").await).unwrap()
            );
        }
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn two_writers_do_not_work_at_once_a_second_import_of_another_source_waits_for_the_first()
-> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let superuser = store.superuser().await.unwrap();
        // The first import is held where it publishes, after it took the lock.
        let holder = store.superuser().await.unwrap();
        holder
            .batch_execute("BEGIN; LOCK TABLE pub.source IN EXCLUSIVE MODE")
            .await
            .unwrap();
        let keeper = address(&store.database, "satorom_keeper");
        let import = |batch: Batch| {
            let keeper = keeper.clone();
            tokio::spawn(async move {
                Keeper::connect(&keeper)
                    .await
                    .unwrap()
                    .apply(&vocabulary(), &batch, Withdrawals::Refuse)
                    .await
                    .unwrap()
            })
        };
        let first = import(edition('a', APRIL_2026, three_toilets()));
        until_waiting(&superuser, "pub.source").await;
        let second = import(batch(
            TOWN,
            'c',
            APRIL_2026,
            vec![toilet(1, "1", "港", "ミナト", &[])],
        ));
        until_waiting(&superuser, "core.writing").await;
        assert!(!first.is_finished() && !second.is_finished());

        holder.batch_execute("ROLLBACK").await.unwrap();
        assert!(matches!(first.await.unwrap(), Outcome::Applied(_)));
        assert!(matches!(second.await.unwrap(), Outcome::Applied(_)));
        assert_eq!(rows(&superuser, "pub.source").await, 2);
    })
}

#[test]
#[ignore = "needs a database: run the gate db"]
fn the_role_of_the_website_cannot_take_the_writers_lock() -> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let superuser = store.superuser().await.unwrap();
        let web = store.database.client("satorom_web").await.unwrap();
        let take = "BEGIN; LOCK TABLE core.writing IN SHARE ROW EXCLUSIVE MODE";
        for right in [
            "",
            "GRANT USAGE ON SCHEMA core TO satorom_web; \
                      GRANT SELECT ON core.writing TO satorom_web",
        ] {
            superuser.batch_execute(right).await.unwrap();
            let error = web.batch_execute(take).await.unwrap_err();
            assert_eq!(
                error.code(),
                Some(&SqlState::INSUFFICIENT_PRIVILEGE),
                "{error}"
            );
            web.batch_execute("ROLLBACK").await.unwrap();
        }
    })
}
