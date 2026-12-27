use time::macros::date;

use super::publish;
use crate::condition::{Agreement, Standing};
use crate::ingest::Batch;
use crate::observation::{DateBasis, Method, Observation, ObservationId, Origin};
use crate::place::Place;
use crate::provenance::SourceId;
use crate::testing::{NO, RECORDED_AT, YES, header, key, source, toilet, values, vocabulary};
use crate::value::AttributeValue;

const SLUG: &str = "mihon-city-public-toilets";

/// One place of the fictional city with the observation of its record.
fn place_and_observation(pairs: &[(&str, AttributeValue)]) -> (Place, Vec<Observation>) {
    let batch = Batch::assemble(
        &vocabulary(),
        header(SLUG, 'a', date!(2026 - 04 - 01)),
        vec![toilet(
            1,
            "1",
            "中央公園トイレ",
            "チュウオウコウエントイレ",
            pairs,
        )],
        vec![],
    );
    (batch.places[0].clone(), batch.observations)
}

/// Somebody saw the place: an observation that does not come from a dataset
/// of the place's own source.
fn sighting(
    place: &Place,
    number: u128,
    on: time::Date,
    pairs: &[(&str, AttributeValue)],
) -> Observation {
    Observation {
        id: ObservationId::from_uuid(uuid::Uuid::from_u128(number)),
        place: place.id,
        date: on,
        date_basis: DateBasis::Observed,
        method: Method::OnSite,
        origin: Origin::Dataset {
            source: SourceId::from_uuid(uuid::Uuid::from_u128(number)),
        },
        recorded_at: RECORDED_AT,
        values: values(pairs),
    }
}

#[test]
fn the_description_of_a_place_is_published_with_its_source() {
    let (place, observations) = place_and_observation(&[("toilet.wheelchair_accessible", YES)]);
    let published = publish(&vocabulary(), &place, &observations);
    assert_eq!(published.id, place.id);
    assert_eq!(published.kind, place.kind);
    assert_eq!(published.name, place.name);
    assert_eq!(published.area, place.area);
    assert_eq!(published.address, place.address);
    assert_eq!(published.whereabouts, place.whereabouts);
    assert!(published.whereabouts.is_some());
    assert_eq!(published.location, place.location);
    assert_eq!(published.sources, vec![source(SLUG).id()]);
}

#[test]
fn conditions_follow_the_display_order_of_the_vocabulary() {
    let (place, observations) = place_and_observation(&[
        ("toilet.stall_count", AttributeValue::Count(2)),
        ("toilet.ostomate_facility", NO),
        ("toilet.wheelchair_accessible", YES),
    ]);
    let published = publish(&vocabulary(), &place, &observations);
    let attributes: Vec<_> = published
        .conditions
        .iter()
        .map(|c| c.attribute.as_str())
        .collect();
    assert_eq!(
        attributes,
        [
            "toilet.wheelchair_accessible",
            "toilet.ostomate_facility",
            "toilet.stall_count"
        ]
    );
    let accessible = &published.conditions[0].condition;
    assert_eq!(accessible.value, YES);
    assert_eq!(accessible.agreement, Agreement::Agreed);
    assert_eq!(accessible.last_confirmed_on, date!(2026 - 04 - 01));
    assert_eq!(accessible.supporting_sources, 1);
}

#[test]
fn a_place_without_observations_is_published_without_conditions() {
    let (place, observations) = place_and_observation(&[]);
    assert_eq!(observations, vec![]);
    let published = publish(&vocabulary(), &place, &observations);
    assert_eq!(published.conditions, vec![]);
    assert_eq!(published.sources, vec![place.source]);
}

#[test]
fn an_attribute_that_nobody_spoke_about_has_no_condition() {
    let (place, observations) = place_and_observation(&[("toilet.wheelchair_accessible", YES)]);
    let published = publish(&vocabulary(), &place, &observations);
    assert_eq!(published.conditions.len(), 1);
    assert!(
        published
            .conditions
            .iter()
            .all(|c| c.attribute != key("toilet.ostomate_facility"))
    );
}

#[test]
fn observations_of_other_places_are_ignored() {
    let (place, mut observations) = place_and_observation(&[("toilet.wheelchair_accessible", YES)]);
    let mut elsewhere = sighting(
        &place,
        7,
        date!(2026 - 05 - 01),
        &[("toilet.wheelchair_accessible", NO)],
    );
    elsewhere.place = crate::place::PlaceId::from_uuid(uuid::Uuid::from_u128(99));
    observations.push(elsewhere);
    let published = publish(&vocabulary(), &place, &observations);
    assert_eq!(published.conditions[0].condition.value, YES);
    assert_eq!(published.conditions[0].condition.differences, vec![]);
    assert_eq!(published.sources.len(), 1);
}

#[test]
fn observations_are_read_together_and_differences_are_published() {
    let (place, mut observations) = place_and_observation(&[("toilet.wheelchair_accessible", YES)]);
    observations.push(sighting(
        &place,
        7,
        date!(2026 - 06 - 01),
        &[("toilet.wheelchair_accessible", NO)],
    ));
    let published = publish(&vocabulary(), &place, &observations);
    let condition = &published.conditions[0].condition;
    assert_eq!(
        condition.value, NO,
        "what somebody saw leads over the dataset"
    );
    assert_eq!(condition.agreement, Agreement::Agreed);
    assert_eq!(condition.differences.len(), 1);
    assert_eq!(condition.differences[0].value, YES);
    assert_eq!(condition.differences[0].standing, Standing::Earlier);
}

#[test]
fn every_source_behind_a_published_value_is_credited_once_and_the_describing_source_first() {
    let (place, mut observations) = place_and_observation(&[("toilet.wheelchair_accessible", YES)]);
    observations.push(sighting(
        &place,
        9,
        date!(2026 - 06 - 01),
        &[("toilet.wheelchair_accessible", YES)],
    ));
    observations.push(sighting(
        &place,
        3,
        date!(2026 - 06 - 02),
        &[("toilet.ostomate_facility", YES)],
    ));
    observations.push(sighting(
        &place,
        3,
        date!(2026 - 06 - 03),
        &[("toilet.ostomate_facility", YES)],
    ));
    let published = publish(&vocabulary(), &place, &observations);
    assert_eq!(
        published.sources,
        vec![
            place.source,
            SourceId::from_uuid(uuid::Uuid::from_u128(3)),
            SourceId::from_uuid(uuid::Uuid::from_u128(9)),
        ]
    );
}

#[test]
fn a_value_that_the_vocabulary_no_longer_accepts_is_not_shown_and_its_source_not_credited() {
    let (place, mut observations) = place_and_observation(&[("toilet.wheelchair_accessible", YES)]);
    // Statements that were valid under an earlier vocabulary: an attribute
    // that is gone, an attribute of another kind of place, and a value of a
    // type that the attribute no longer has.
    observations.push(sighting(
        &place,
        5,
        date!(2026 - 06 - 01),
        &[("toilet.has_music", YES)],
    ));
    observations.push(sighting(
        &place,
        6,
        date!(2026 - 06 - 01),
        &[("entrance.door_clear_width", AttributeValue::Quantity(800))],
    ));
    observations.push(sighting(
        &place,
        8,
        date!(2026 - 06 - 01),
        &[("toilet.stall_count", YES)],
    ));
    let published = publish(&vocabulary(), &place, &observations);
    assert_eq!(published.conditions.len(), 1);
    assert_eq!(
        published.conditions[0].attribute,
        key("toilet.wheelchair_accessible")
    );
    assert_eq!(published.sources, vec![place.source]);
}

#[test]
fn publishing_does_not_depend_on_the_order_of_the_observations() {
    let (place, mut observations) = place_and_observation(&[("toilet.wheelchair_accessible", YES)]);
    observations.push(sighting(
        &place,
        7,
        date!(2026 - 06 - 01),
        &[("toilet.wheelchair_accessible", NO)],
    ));
    observations.push(sighting(
        &place,
        8,
        date!(2026 - 06 - 20),
        &[("toilet.wheelchair_accessible", YES)],
    ));
    let forwards = publish(&vocabulary(), &place, &observations);
    observations.reverse();
    assert_eq!(publish(&vocabulary(), &place, &observations), forwards);
}
