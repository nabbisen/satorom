use std::collections::BTreeSet;
use std::num::NonZeroU32;

use time::Date;
use time::macros::date;

use super::{
    AreaCount, Catalog, CatalogError, MemoryCatalog, PER_PAGE, PlaceDetail, PlacePage, PlaceQuery,
    SourceListing,
};
use crate::area::{Area, LocalGovernmentCode};
use crate::ingest::{Batch, ExternalId, RecordFacts};
use crate::place::PlaceId;
use crate::testing::{NO, YES, header, key, kind, mihon_city, source, toilet, vocabulary};

const SLUG: &str = "mihon-city-public-toilets";

fn page(number: u32) -> NonZeroU32 {
    NonZeroU32::new(number).unwrap()
}

fn batch(slug: &str, digit: char, records: Vec<RecordFacts>) -> Batch {
    Batch::assemble(
        &vocabulary(),
        header(slug, digit, date!(2026 - 04 - 01)),
        records,
        vec![],
    )
}

/// Three toilets in the fictional city, written out of reading order.
fn three_toilets() -> Vec<RecordFacts> {
    vec![
        toilet(
            1,
            "1",
            "西公園トイレ",
            "ニシコウエントイレ",
            &[
                ("toilet.wheelchair_accessible", NO),
                ("toilet.ostomate_facility", NO),
            ],
        ),
        toilet(
            2,
            "2",
            "東公園トイレ",
            "ヒガシコウエントイレ",
            &[
                ("toilet.wheelchair_accessible", YES),
                ("toilet.ostomate_facility", YES),
            ],
        ),
        toilet(
            3,
            "3",
            "駅前トイレ",
            "エキマエトイレ",
            &[("toilet.wheelchair_accessible", YES)],
        ),
    ]
}

fn catalog() -> MemoryCatalog {
    MemoryCatalog::new(&vocabulary(), &[batch(SLUG, 'a', three_toilets())])
}

/// A file of the source of the fictional city, as of a date of its own.
fn edition(digit: char, as_of: Date, records: Vec<RecordFacts>) -> Batch {
    Batch::assemble(&vocabulary(), header(SLUG, digit, as_of), records, vec![])
}

/// The station toilet under a new name, and no longer usable in a wheelchair.
fn station_renamed() -> RecordFacts {
    toilet(
        3,
        "3",
        "駅前広場トイレ",
        "エキマエヒロバトイレ",
        &[("toilet.wheelchair_accessible", NO)],
    )
}

/// Everything that a catalog answers, for the records `1` to `4`.
type Answers = (
    Vec<AreaCount>,
    PlacePage,
    Vec<Option<PlaceDetail>>,
    Vec<SourceListing>,
);

async fn answers(catalog: &MemoryCatalog) -> Answers {
    let mut details = Vec::new();
    for external in ["1", "2", "3", "4"] {
        details.push(catalog.place(id(external)).await.unwrap());
    }
    (
        catalog.areas().await.unwrap(),
        catalog.places(&PlaceQuery::default()).await.unwrap(),
        details,
        catalog.sources().await.unwrap(),
    )
}

fn names(page: &PlacePage) -> Vec<&str> {
    page.places.iter().map(|place| place.name.ja()).collect()
}

fn id(external: &str) -> PlaceId {
    PlaceId::for_source_record(source(SLUG).slug(), &ExternalId::new(external).unwrap())
}

#[tokio::test]
async fn an_empty_catalog_answers_with_nothing() {
    let catalog = MemoryCatalog::default();
    assert_eq!(catalog.areas().await.unwrap(), vec![]);
    let listed = catalog.places(&PlaceQuery::default()).await.unwrap();
    assert_eq!(listed.total, 0);
    assert_eq!(listed.pages(), 0);
    assert_eq!(listed.places, vec![]);
    assert_eq!(catalog.place(id("1")).await.unwrap(), None);
    assert_eq!(catalog.sources().await.unwrap(), vec![]);
}

#[tokio::test]
async fn places_are_listed_in_the_order_of_their_reading() {
    let listed = catalog().places(&PlaceQuery::default()).await.unwrap();
    assert_eq!(listed.total, 3);
    assert_eq!(listed.pages(), 1);
    assert_eq!(
        names(&listed),
        ["駅前トイレ", "西公園トイレ", "東公園トイレ"]
    );
}

#[tokio::test]
async fn a_summary_carries_the_area_and_only_the_headline_conditions() {
    let mut records = three_toilets();
    records[1].values.insert(
        key("toilet.stall_count"),
        crate::value::AttributeValue::Count(4),
    );
    let catalog = MemoryCatalog::new(&vocabulary(), &[batch(SLUG, 'a', records)]);
    let listed = catalog.places(&PlaceQuery::default()).await.unwrap();
    let east = listed
        .places
        .iter()
        .find(|place| place.name.ja() == "東公園トイレ")
        .unwrap();
    assert_eq!(east.id, id("2"));
    assert_eq!(east.kind, kind("toilet"));
    assert_eq!(east.area, Some(mihon_city()));
    assert_eq!(
        east.address.as_ref().unwrap().as_str(),
        "見本市中央一丁目1番"
    );
    let headlines: Vec<_> = east
        .headlines
        .iter()
        .map(|c| c.attribute.as_str())
        .collect();
    assert_eq!(
        headlines,
        ["toilet.wheelchair_accessible", "toilet.ostomate_facility"]
    );
}

#[tokio::test]
async fn a_list_can_be_narrowed_to_places_that_have_every_named_feature() {
    let catalog = catalog();
    let having = |attributes: &[&str]| PlaceQuery {
        having: attributes
            .iter()
            .map(|attribute| key(attribute))
            .collect::<BTreeSet<_>>(),
        ..PlaceQuery::default()
    };

    let accessible = catalog
        .places(&having(&["toilet.wheelchair_accessible"]))
        .await
        .unwrap();
    assert_eq!(names(&accessible), ["駅前トイレ", "東公園トイレ"]);
    assert_eq!(accessible.total, 2);

    let both = catalog
        .places(&having(&[
            "toilet.wheelchair_accessible",
            "toilet.ostomate_facility",
        ]))
        .await
        .unwrap();
    assert_eq!(names(&both), ["東公園トイレ"]);

    // "Not reported" is not "yes": the station toilet says nothing about ostomates.
    let ostomate = catalog
        .places(&having(&["toilet.ostomate_facility"]))
        .await
        .unwrap();
    assert_eq!(names(&ostomate), ["東公園トイレ"]);

    let unknown = catalog
        .places(&having(&["toilet.has_music"]))
        .await
        .unwrap();
    assert_eq!(unknown.total, 0);
}

#[tokio::test]
async fn a_list_can_be_narrowed_by_area_and_by_kind() {
    let mut elsewhere = toilet(4, "4", "隣町トイレ", "トナリマチトイレ", &[]);
    elsewhere.area = Some(Area {
        code: LocalGovernmentCode::parse("99998").unwrap(),
        name: "隣町".to_owned(),
    });
    let mut records = three_toilets();
    records.push(elsewhere);
    let catalog = MemoryCatalog::new(&vocabulary(), &[batch(SLUG, 'a', records)]);

    let in_city = PlaceQuery {
        area: Some(mihon_city().code),
        ..PlaceQuery::default()
    };
    assert_eq!(catalog.places(&in_city).await.unwrap().total, 3);
    let next_town = PlaceQuery {
        area: Some(LocalGovernmentCode::parse("99998").unwrap()),
        ..PlaceQuery::default()
    };
    assert_eq!(
        names(&catalog.places(&next_town).await.unwrap()),
        ["隣町トイレ"]
    );
    let nowhere = PlaceQuery {
        area: Some(LocalGovernmentCode::parse("13101").unwrap()),
        ..PlaceQuery::default()
    };
    assert_eq!(catalog.places(&nowhere).await.unwrap().total, 0);

    let toilets = PlaceQuery {
        kind: Some(kind("toilet")),
        ..PlaceQuery::default()
    };
    assert_eq!(catalog.places(&toilets).await.unwrap().total, 4);
    let entrances = PlaceQuery {
        kind: Some(kind("entrance")),
        ..PlaceQuery::default()
    };
    assert_eq!(catalog.places(&entrances).await.unwrap().total, 0);

    let areas = catalog.areas().await.unwrap();
    let counts: Vec<_> = areas
        .iter()
        .map(|a| (a.area.name.as_str(), a.places))
        .collect();
    assert_eq!(counts, [("隣町", 1), ("見本市", 3)]);
}

#[tokio::test]
async fn a_long_list_comes_in_pages() {
    let count = PER_PAGE * 2 + 5;
    let records = (1..=count)
        .map(|number| {
            let reading = format!("トイレ{number:03}");
            toilet(
                u64::from(number),
                &number.to_string(),
                &format!("トイレ{number}"),
                &reading,
                &[],
            )
        })
        .collect();
    let catalog = MemoryCatalog::new(&vocabulary(), &[batch(SLUG, 'a', records)]);

    let first = catalog.places(&PlaceQuery::default()).await.unwrap();
    assert_eq!(first.total, u64::from(count));
    assert_eq!(first.pages(), 3);
    assert_eq!(first.page, page(1));
    assert_eq!(first.places.len(), PER_PAGE as usize);
    assert_eq!(first.places[0].name.ja(), "トイレ1");

    let last = catalog
        .places(&PlaceQuery {
            page: page(3),
            ..PlaceQuery::default()
        })
        .await
        .unwrap();
    assert_eq!(last.places.len(), 5);
    assert_eq!(last.places[4].name.ja(), format!("トイレ{count}"));
    assert_eq!(last.total, u64::from(count));

    let beyond = catalog
        .places(&PlaceQuery {
            page: page(4),
            ..PlaceQuery::default()
        })
        .await
        .unwrap();
    assert_eq!(beyond.places, vec![]);
    assert_eq!(beyond.total, u64::from(count));
    let far_beyond = PlaceQuery {
        page: page(u32::MAX),
        ..PlaceQuery::default()
    };
    assert_eq!(catalog.places(&far_beyond).await.unwrap().places, vec![]);
}

#[tokio::test]
async fn the_page_of_a_place_has_its_conditions_its_area_and_its_sources() {
    let detail = catalog().place(id("2")).await.unwrap().unwrap();
    assert_eq!(detail.place.name.ja(), "東公園トイレ");
    assert_eq!(detail.place.conditions.len(), 2);
    assert_eq!(detail.area, Some(mihon_city()));
    assert_eq!(detail.sources, vec![source(SLUG)]);
    assert_eq!(catalog().place(id("404")).await.unwrap(), None);
}

#[tokio::test]
async fn a_later_file_of_a_source_speaks_for_it_from_then_on() {
    let first = batch(SLUG, 'a', three_toilets());
    let mut renamed = three_toilets();
    renamed[2] = station_renamed();
    let second = edition('b', date!(2027 - 04 - 01), renamed);
    let catalog = MemoryCatalog::new(&vocabulary(), &[first, second]);

    let listed = catalog.places(&PlaceQuery::default()).await.unwrap();
    assert_eq!(listed.total, 3, "the same records are the same places");
    let station = catalog.place(id("3")).await.unwrap().unwrap();
    assert_eq!(station.place.name.ja(), "駅前広場トイレ");
    // The source says what its newest file says, and nothing stands against
    // it: what it said before is history.
    let condition = &station.place.conditions[0].condition;
    assert_eq!(condition.value, NO);
    assert_eq!(condition.supporting_sources, 1);
    assert_eq!(condition.last_confirmed_on, date!(2027 - 04 - 01));
    assert_eq!(condition.differences, vec![]);

    let sources = catalog.sources().await.unwrap();
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].as_of, date!(2027 - 04 - 01));
    assert_eq!(sources[0].places, 3);
}

#[tokio::test]
async fn the_newest_file_describes_in_whatever_order_the_files_were_read_in() {
    let older = || batch(SLUG, 'a', three_toilets());
    let newer = || {
        let mut renamed = three_toilets();
        renamed[2] = station_renamed();
        edition('b', date!(2027 - 04 - 01), renamed)
    };
    let in_order = MemoryCatalog::new(&vocabulary(), &[older(), newer()]);
    let reversed = MemoryCatalog::new(&vocabulary(), &[newer(), older()]);

    assert_eq!(answers(&reversed).await, answers(&in_order).await);
    let station = reversed.place(id("3")).await.unwrap().unwrap();
    assert_eq!(station.place.name.ja(), "駅前広場トイレ");
    assert_eq!(station.place.conditions[0].condition.value, NO);
    assert_eq!(
        reversed.sources().await.unwrap()[0].as_of,
        date!(2027 - 04 - 01)
    );
}

#[tokio::test]
async fn of_two_files_of_one_date_the_one_that_was_read_in_later_describes() {
    let first = batch(SLUG, 'a', three_toilets());
    let mut renamed = three_toilets();
    renamed[2] = station_renamed();
    let second = batch(SLUG, 'b', renamed);

    let catalog = MemoryCatalog::new(&vocabulary(), &[first.clone(), second.clone()]);
    let station = catalog.place(id("3")).await.unwrap().unwrap();
    assert_eq!(station.place.name.ja(), "駅前広場トイレ");

    let catalog = MemoryCatalog::new(&vocabulary(), &[second, first]);
    let station = catalog.place(id("3")).await.unwrap().unwrap();
    assert_eq!(station.place.name.ja(), "駅前トイレ");
}

#[tokio::test]
async fn a_place_that_the_newest_file_of_its_source_no_longer_lists_is_withdrawn() {
    let first = batch(SLUG, 'a', three_toilets());
    let mut without_station = three_toilets();
    without_station.truncate(2);
    let second = edition('b', date!(2027 - 04 - 01), without_station);
    let catalog = MemoryCatalog::new(&vocabulary(), &[first, second]);

    let listed = catalog.places(&PlaceQuery::default()).await.unwrap();
    assert_eq!(names(&listed), ["西公園トイレ", "東公園トイレ"]);
    assert_eq!(catalog.place(id("3")).await.unwrap(), None);
    assert_eq!(catalog.sources().await.unwrap()[0].places, 2);
    assert_eq!(catalog.areas().await.unwrap()[0].places, 2);
}

#[tokio::test]
async fn a_place_that_is_listed_again_is_published_again() {
    let first = batch(SLUG, 'a', three_toilets());
    let mut without_station = three_toilets();
    without_station.truncate(2);
    let second = edition('b', date!(2027 - 04 - 01), without_station);
    let mut again = three_toilets();
    again[2] = station_renamed();
    let third = edition('c', date!(2028 - 04 - 01), again);
    let catalog = MemoryCatalog::new(&vocabulary(), &[first, second, third]);

    assert_eq!(
        catalog.places(&PlaceQuery::default()).await.unwrap().total,
        3
    );
    let station = catalog.place(id("3")).await.unwrap().unwrap();
    assert_eq!(station.place.name.ja(), "駅前広場トイレ");
    // What the source said before the gap is history, not a second voice.
    let condition = &station.place.conditions[0].condition;
    assert_eq!(condition.value, NO);
    assert_eq!(condition.supporting_sources, 1);
    assert_eq!(condition.last_confirmed_on, date!(2028 - 04 - 01));
}

/// What is published is what the newest file of each source says, and
/// nothing else. Two sites that hold the same newest files show the same,
/// whatever older files either of them holds.
#[tokio::test]
async fn an_older_file_changes_nothing_that_is_published() {
    // The older file names a place that the newer one does not, calls the
    // city by another name, and states more about the east park toilet.
    let mut older_records = three_toilets();
    let mut closed = toilet(4, "4", "旧庁舎トイレ", "キュウチョウシャトイレ", &[]);
    closed.area = Some(Area {
        code: mihon_city().code,
        name: "旧見本市".to_owned(),
    });
    older_records.push(closed);
    let older = batch(SLUG, 'a', older_records);

    let mut newer_records = three_toilets();
    newer_records[1] = toilet(
        2,
        "2",
        "東公園 北トイレ",
        "ヒガシコウエン キタトイレ",
        &[("toilet.wheelchair_accessible", YES)],
    );
    newer_records[2] = station_renamed();
    let newer = edition('b', date!(2027 - 04 - 01), newer_records);

    let alone = MemoryCatalog::new(&vocabulary(), std::slice::from_ref(&newer));
    let expected = answers(&alone).await;
    for batches in [
        [older.clone(), newer.clone()],
        [newer.clone(), older.clone()],
    ] {
        let with_history = MemoryCatalog::new(&vocabulary(), &batches);
        assert_eq!(answers(&with_history).await, expected);
    }
}

/// A publisher takes a wrong edition back by putting the earlier file up
/// again. Under a manifest of the later date it is a new statement of the
/// source, and the newest.
#[tokio::test]
async fn a_file_that_comes_back_at_a_later_date_speaks_for_its_source_again() {
    let first = edition('a', date!(2026 - 04 - 01), three_toilets());
    let mut without_station = three_toilets();
    without_station.truncate(2);
    let second = edition('b', date!(2027 - 04 - 01), without_station);
    let back = edition('a', date!(2028 - 04 - 01), three_toilets());
    assert_ne!(first.id, back.id);
    let catalog = MemoryCatalog::new(&vocabulary(), &[first, second, back]);

    assert_eq!(
        catalog.places(&PlaceQuery::default()).await.unwrap().total,
        3
    );
    let station = catalog.place(id("3")).await.unwrap().unwrap();
    let condition = &station.place.conditions[0].condition;
    assert_eq!(condition.last_confirmed_on, date!(2028 - 04 - 01));
    let sources = catalog.sources().await.unwrap();
    assert_eq!(sources[0].as_of, date!(2028 - 04 - 01));
}

/// What was read in last about a file holds. Among files of one date, the
/// one that was read in last speaks, also when that reading is a second
/// one of the same batch.
#[tokio::test]
async fn a_batch_that_is_read_in_again_counts_as_read_in_last() {
    let day = date!(2026 - 04 - 01);
    let first = edition('a', day, three_toilets());
    let mut without_station = three_toilets();
    without_station.truncate(2);
    let second = edition('b', day, without_station);
    let again = edition('a', day, three_toilets());
    assert_eq!(first.id, again.id);

    let total = async |batches: &[Batch]| {
        let catalog = MemoryCatalog::new(&vocabulary(), batches);
        catalog.places(&PlaceQuery::default()).await.unwrap().total
    };
    assert_eq!(total(&[first.clone(), second.clone()]).await, 2);
    assert_eq!(total(&[first.clone(), second.clone(), again]).await, 3);

    // Read in twice in a row, it is what it was after the first time.
    let once = MemoryCatalog::new(&vocabulary(), &[second.clone(), first.clone()]);
    let twice = MemoryCatalog::new(&vocabulary(), &[second, first.clone(), first]);
    assert_eq!(answers(&twice).await, answers(&once).await);
}

/// An operator who gave a file a date that is too late corrects it by
/// reading the file in again under the right manifest. The wrong
/// description is taken back, although its date is the later one.
#[tokio::test]
async fn a_date_that_is_corrected_to_an_earlier_one_takes_effect() {
    let wrong = edition('a', date!(2027 - 04 - 01), three_toilets());
    let right = edition('a', date!(2026 - 04 - 01), three_toilets());
    let catalog = MemoryCatalog::new(&vocabulary(), &[wrong.clone(), right.clone()]);
    let sources = catalog.sources().await.unwrap();
    assert_eq!(sources[0].as_of, date!(2026 - 04 - 01));
    let station = catalog.place(id("3")).await.unwrap().unwrap();
    assert_eq!(
        station.place.conditions[0].condition.last_confirmed_on,
        date!(2026 - 04 - 01)
    );

    // An edition between the two dates was hidden by the wrong date. With
    // the correction it is the newest file, and speaks.
    let mut without_station = three_toilets();
    without_station.truncate(2);
    let between = edition('b', date!(2026 - 10 - 01), without_station);
    let catalog = MemoryCatalog::new(&vocabulary(), &[between, wrong.clone(), right.clone()]);
    let sources = catalog.sources().await.unwrap();
    assert_eq!(sources[0].as_of, date!(2026 - 10 - 01));
    assert_eq!(sources[0].places, 2);

    // The first description holds again when it is read in again.
    let catalog = MemoryCatalog::new(&vocabulary(), &[wrong.clone(), right, wrong]);
    let sources = catalog.sources().await.unwrap();
    assert_eq!(sources[0].as_of, date!(2027 - 04 - 01));
}

/// A source whose newest file lists nothing is still shown, with its date
/// and no places: a reader sees that the list was read and is empty.
#[tokio::test]
async fn a_source_whose_newest_file_lists_no_place_is_shown_with_none() {
    let first = edition('a', date!(2026 - 04 - 01), three_toilets());
    let empty = edition('b', date!(2027 - 04 - 01), vec![]);
    let catalog = MemoryCatalog::new(&vocabulary(), &[first, empty]);

    assert_eq!(
        catalog.places(&PlaceQuery::default()).await.unwrap().total,
        0
    );
    assert_eq!(catalog.areas().await.unwrap(), vec![]);
    let sources = catalog.sources().await.unwrap();
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].as_of, date!(2027 - 04 - 01));
    assert_eq!(sources[0].places, 0);
}

/// A source that no longer states something no longer says it. The site
/// then shows the attribute as not known, which is never read as "no".
#[tokio::test]
async fn what_the_newest_file_no_longer_states_is_no_longer_published() {
    let older = batch(SLUG, 'a', three_toilets());
    // The newer file no longer says whether the east park toilet has
    // facilities for ostomates.
    let mut silent = three_toilets();
    silent[1] = toilet(
        2,
        "2",
        "東公園トイレ",
        "ヒガシコウエントイレ",
        &[("toilet.wheelchair_accessible", YES)],
    );
    let newer = edition('b', date!(2027 - 04 - 01), silent);

    for batches in [
        [older.clone(), newer.clone()],
        [newer.clone(), older.clone()],
    ] {
        let catalog = MemoryCatalog::new(&vocabulary(), &batches);
        let park = catalog.place(id("2")).await.unwrap().unwrap();
        let stated: Vec<_> = park
            .place
            .conditions
            .iter()
            .map(|published| {
                (
                    published.attribute.as_str(),
                    published.condition.value.clone(),
                    published.condition.last_confirmed_on,
                )
            })
            .collect();
        assert_eq!(
            stated,
            [("toilet.wheelchair_accessible", YES, date!(2027 - 04 - 01))]
        );
    }
}

#[tokio::test]
async fn an_area_is_described_by_the_newest_file_that_names_it() {
    let renamed_city = Area {
        code: mihon_city().code,
        name: "新見本市".to_owned(),
    };
    let mut harbor = toilet(1, "1", "港トイレ", "ミナトトイレ", &[]);
    harbor.area = Some(renamed_city.clone());
    let older = batch(SLUG, 'a', three_toilets());
    let newer = Batch::assemble(
        &vocabulary(),
        header("another-town-toilets", 'c', date!(2027 - 04 - 01)),
        vec![harbor],
        vec![],
    );

    for batches in [
        [older.clone(), newer.clone()],
        [newer.clone(), older.clone()],
    ] {
        let catalog = MemoryCatalog::new(&vocabulary(), &batches);
        let areas = catalog.areas().await.unwrap();
        assert_eq!(
            areas,
            vec![AreaCount {
                area: renamed_city.clone(),
                places: 4
            }]
        );
        let park = catalog.place(id("1")).await.unwrap().unwrap();
        assert_eq!(park.area, Some(renamed_city.clone()));
    }
}

/// Two sources of one date give one area two names. The source whose key
/// comes first decides, in whatever order the files were read in, and
/// reading one of them in again changes nothing: between sources, the order
/// of readings decides nothing.
#[tokio::test]
async fn between_sources_of_one_date_the_first_key_names_an_area_whatever_was_read_in_last() {
    let other = "another-town-toilets";
    assert!(other < SLUG);
    let renamed_city = Area {
        code: mihon_city().code,
        name: "新見本市".to_owned(),
    };
    let mut harbor = toilet(1, "1", "港トイレ", "ミナトトイレ", &[]);
    harbor.area = Some(renamed_city.clone());
    let city = batch(SLUG, 'a', three_toilets());
    let town = batch(other, 'c', vec![harbor]);
    assert_eq!(city.header.as_of, town.header.as_of);

    let mut expected = None;
    for readings in [
        vec![city.clone(), town.clone()],
        vec![town.clone(), city.clone()],
        vec![city.clone(), town.clone(), city.clone()],
        vec![town.clone(), city.clone(), town.clone()],
    ] {
        let catalog = MemoryCatalog::new(&vocabulary(), &readings);
        assert_eq!(
            catalog.areas().await.unwrap(),
            vec![AreaCount {
                area: renamed_city.clone(),
                places: 4
            }]
        );
        let all = answers(&catalog).await;
        assert_eq!(expected.get_or_insert_with(|| all.clone()), &all);
    }
}

/// Areas are shared by sources. When the source that named an area last no
/// longer names it, the area is called what another source calls it.
#[tokio::test]
async fn an_area_takes_the_name_of_another_source_when_the_last_one_no_longer_names_it() {
    let other = "another-town-toilets";
    let renamed_city = Area {
        code: mihon_city().code,
        name: "新見本市".to_owned(),
    };
    let mut harbor = toilet(1, "1", "港トイレ", "ミナトトイレ", &[]);
    harbor.area = Some(renamed_city.clone());
    let city = batch(SLUG, 'a', three_toilets());
    let town = Batch::assemble(
        &vocabulary(),
        header(other, 'c', date!(2027 - 04 - 01)),
        vec![harbor.clone()],
        vec![],
    );
    // The newest file of the town names no area any more.
    harbor.area = None;
    let town_without_area = Batch::assemble(
        &vocabulary(),
        header(other, 'd', date!(2028 - 04 - 01)),
        vec![harbor],
        vec![],
    );

    let catalog = MemoryCatalog::new(&vocabulary(), &[city, town, town_without_area]);
    assert_eq!(
        catalog.areas().await.unwrap(),
        vec![AreaCount {
            area: mihon_city(),
            places: 3
        }]
    );
    let park = catalog.place(id("1")).await.unwrap().unwrap();
    assert_eq!(park.area, Some(mihon_city()));
}

#[tokio::test]
async fn sources_are_listed_by_slug_with_what_is_held_from_each() {
    let other = "another-town-toilets";
    let catalog = MemoryCatalog::new(
        &vocabulary(),
        &[
            batch(SLUG, 'a', three_toilets()),
            batch(
                other,
                'c',
                vec![toilet(1, "1", "港トイレ", "ミナトトイレ", &[])],
            ),
        ],
    );
    let sources = catalog.sources().await.unwrap();
    let listed: Vec<_> = sources
        .iter()
        .map(|s| (s.source.slug().as_str(), s.places))
        .collect();
    assert_eq!(listed, [(other, 1), (SLUG, 3)]);
    assert_eq!(sources[0].as_of, date!(2026 - 04 - 01));
}

#[test]
fn a_catalog_error_keeps_its_cause_for_the_operator_only() {
    let error = CatalogError::new("connection refused");
    assert_eq!(error.to_string(), "the catalog cannot be read");
    let cause = std::error::Error::source(&error).unwrap();
    assert_eq!(cause.to_string(), "connection refused");
}
