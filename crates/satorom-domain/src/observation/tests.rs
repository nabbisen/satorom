use time::macros::date;

use super::{Basis, DateBasis, Method, Observation, ObservationError, ObservationId, Origin};
use crate::ingest::{BatchId, ExternalId};
use crate::place::PlaceId;
use crate::provenance::SourceId;
use crate::testing::{
    NO, RECORDED_AT, YES, fingerprint, key, kind, manifest_fingerprint, source, values, vocabulary,
};
use crate::value::{AttributeValue, ValueError};

/// The batch that a file gives of which only one digit is of interest.
fn batch_of(digit: char) -> BatchId {
    BatchId::for_import(
        source("mihon-city-public-toilets").slug(),
        &fingerprint(digit),
        &manifest_fingerprint(date!(2026 - 04 - 01)),
    )
}

fn observation(pairs: &[(&str, AttributeValue)]) -> Observation {
    let source = source("mihon-city-public-toilets");
    let external = ExternalId::new("1").unwrap();
    Observation {
        id: ObservationId::for_batch_record(batch_of('a'), &external),
        place: PlaceId::for_source_record(source.slug(), &external),
        date: date!(2026 - 04 - 01),
        date_basis: DateBasis::Published,
        method: Method::OfficialDataset,
        origin: Origin::Dataset {
            source: source.id(),
        },
        recorded_at: RECORDED_AT,
        values: values(pairs),
    }
}

#[test]
fn an_observation_that_fits_the_vocabulary_is_accepted() {
    let observation = observation(&[
        ("toilet.wheelchair_accessible", YES),
        ("toilet.ostomate_facility", NO),
        ("toilet.stall_count", AttributeValue::Count(3)),
    ]);
    assert_eq!(observation.check(&vocabulary(), &kind("toilet")), Ok(()));
}

#[test]
fn an_observation_must_state_something() {
    assert_eq!(
        observation(&[]).check(&vocabulary(), &kind("toilet")),
        Err(ObservationError::NoValue)
    );
}

#[test]
fn an_attribute_outside_the_vocabulary_is_refused() {
    assert_eq!(
        observation(&[("toilet.has_music", YES)]).check(&vocabulary(), &kind("toilet")),
        Err(ObservationError::UnknownAttribute {
            attribute: key("toilet.has_music")
        })
    );
}

#[test]
fn an_attribute_of_another_kind_of_place_is_refused() {
    let width = [("entrance.door_clear_width", AttributeValue::Quantity(850))];
    assert_eq!(
        observation(&width).check(&vocabulary(), &kind("toilet")),
        Err(ObservationError::NotApplicable {
            attribute: key("entrance.door_clear_width"),
            kind: kind("toilet"),
        })
    );
    assert_eq!(
        observation(&width).check(&vocabulary(), &kind("entrance")),
        Ok(())
    );
}

#[test]
fn a_value_of_the_wrong_type_is_refused() {
    let error = observation(&[("toilet.stall_count", YES)])
        .check(&vocabulary(), &kind("toilet"))
        .unwrap_err();
    assert_eq!(
        error,
        ObservationError::Value {
            attribute: key("toilet.stall_count"),
            error: ValueError::WrongType {
                expected: "count",
                found: "boolean"
            },
        }
    );
    assert_eq!(
        error.to_string(),
        "the value of `toilet.stall_count`: expected a count value, found a boolean value"
    );
}

#[test]
fn the_same_record_of_the_same_batch_is_the_same_observation() {
    let record = ExternalId::new("1").unwrap();
    let first = ObservationId::for_batch_record(batch_of('a'), &record);
    assert_eq!(
        first,
        ObservationId::for_batch_record(batch_of('a'), &record)
    );
    // A changed file states things anew.
    assert_ne!(
        first,
        ObservationId::for_batch_record(batch_of('b'), &record)
    );
    let other = ExternalId::new("2").unwrap();
    assert_ne!(
        first,
        ObservationId::for_batch_record(batch_of('a'), &other)
    );
}

#[test]
fn seeing_and_declaring_are_told_apart_by_the_method() {
    assert_eq!(Method::OfficialDataset.basis(), Basis::Declaration);
    assert_eq!(Method::OwnerStatement.basis(), Basis::Declaration);
    assert_eq!(Method::OnSite.basis(), Basis::Sighting);
    assert_eq!(Method::StewardCheck.basis(), Basis::Sighting);
}

#[test]
fn methods_and_date_bases_round_trip_through_their_stored_names() {
    for method in Method::ALL {
        assert_eq!(Method::from_name(method.as_str()), Some(method));
    }
    assert_eq!(Method::from_name("hearsay"), None);
    for basis in [DateBasis::Observed, DateBasis::Published] {
        assert_eq!(DateBasis::from_name(basis.as_str()), Some(basis));
    }
    assert_eq!(DateBasis::from_name("guessed"), None);
}

#[test]
fn a_dataset_is_one_voice_and_is_shown_as_its_source() {
    let id = SourceId::for_slug(source("mihon-city-public-toilets").slug());
    let origin = Origin::Dataset { source: id };
    assert_eq!(origin.source(), id);
    assert_eq!(origin.independence(), id.as_uuid());
}
