use satorom_domain::value::AttributeValue;
use serde_json::json;
use std::io;

use super::{from_json, to_json};
use crate::error::StoreError;
use crate::record;
use crate::testing::stops::again_if_stopped;
use crate::testing::{APRIL_2026, Store, choice, edition, every_kind_of_thing};

fn one_of_each_type() -> [AttributeValue; 6] {
    [
        AttributeValue::Boolean(true),
        AttributeValue::Boolean(false),
        AttributeValue::Count(2),
        AttributeValue::Quantity(850),
        AttributeValue::Choice(choice("sensor")),
        AttributeValue::Choices([choice("left"), choice("right")].into()),
    ]
}

#[test]
fn a_value_is_written_with_exactly_one_key_that_names_its_type() {
    let written: Vec<_> = one_of_each_type().iter().map(to_json).collect();
    assert_eq!(
        written,
        [
            json!({"boolean": true}),
            json!({"boolean": false}),
            json!({"count": 2}),
            json!({"quantity": 850}),
            json!({"choice": "sensor"}),
            json!({"choices": ["left", "right"]}),
        ]
    );
    for value in one_of_each_type() {
        assert_eq!(from_json(&to_json(&value)).unwrap(), value);
    }
}

#[test]
fn something_of_another_shape_is_an_error_and_never_a_guess() {
    for wrong in [
        json!(true),
        json!("yes"),
        json!({}),
        json!({"boolean": true, "count": 1}),
        json!({"boolean": "true"}),
        json!({"boolean": 1}),
        json!({"count": -1}),
        json!({"count": 1.5}),
        json!({"count": "2"}),
        json!({"count": 4_294_967_296_u64}),
        json!({"quantity": null}),
        json!({"choice": ["a"]}),
        json!({"choice": "Not a key"}),
        json!({"choices": []}),
        json!({"choices": ["left", "left"]}),
        json!({"choices": "left"}),
        json!({"text": "free words"}),
    ] {
        assert!(
            matches!(from_json(&wrong), Err(StoreError::Unreadable(_))),
            "{wrong}"
        );
    }
}

/// Test 9 of unit 001/07: through the database, both ways.
#[test]
#[ignore = "needs a database: run the gate db"]
fn a_stored_value_of_each_of_the_five_types_is_read_back_equal_and_another_shape_is_an_error()
-> io::Result<()> {
    again_if_stopped(async || {
        let store = Store::new().await.unwrap();
        let batch = edition('a', APRIL_2026, every_kind_of_thing());
        store.import(&batch).await.unwrap();

        let superuser = store.superuser().await.unwrap();
        let read = record::load(&superuser, batch.id).await.unwrap();
        let mut stored = batch.observations.clone();
        stored.sort_by_key(|observation| observation.id);
        assert_eq!(read.observations, stored);
        let types: std::collections::BTreeSet<_> = read
            .observations
            .iter()
            .flat_map(|observation| observation.values.values())
            .map(AttributeValue::type_name)
            .collect();
        assert_eq!(types.len(), 5, "{types:?}");

        // The record cannot be written by the program's roles, so the superuser
        // puts something there that the program never would.
        superuser
            .execute(
                "INSERT INTO core.observation_value (observation_id, attribute, value) \
             VALUES ($1, 'toilet.other', '{\"boolean\": \"yes\"}')",
                &[&stored[0].id.as_uuid()],
            )
            .await
            .unwrap();
        assert!(matches!(
            record::load(&superuser, batch.id).await,
            Err(StoreError::Unreadable(_))
        ));
    })
}
