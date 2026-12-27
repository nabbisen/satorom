use std::collections::BTreeSet;

use super::{AttributeValue, Unit, ValueError, ValueType};
use crate::vocabulary::ChoiceKey;

fn choice(key: &str) -> ChoiceKey {
    ChoiceKey::new(key).unwrap()
}

fn door_types() -> Vec<ChoiceKey> {
    vec![choice("manual"), choice("automatic")]
}

#[test]
fn a_value_of_the_right_type_is_accepted() {
    assert_eq!(
        ValueType::Boolean.check(&AttributeValue::Boolean(false)),
        Ok(())
    );
    assert_eq!(ValueType::Count.check(&AttributeValue::Count(0)), Ok(()));
    let width = ValueType::Quantity {
        unit: Unit::Millimetre,
        tolerance: 20,
    };
    assert_eq!(width.check(&AttributeValue::Quantity(850)), Ok(()));
}

#[test]
fn a_value_of_another_type_is_refused_and_both_types_are_named() {
    assert_eq!(
        ValueType::Boolean.check(&AttributeValue::Count(1)),
        Err(ValueError::WrongType {
            expected: "boolean",
            found: "count"
        })
    );
    // A count and a quantity are both numbers, and still not interchangeable.
    assert_eq!(
        ValueType::Count.check(&AttributeValue::Quantity(1)),
        Err(ValueError::WrongType {
            expected: "count",
            found: "quantity"
        })
    );
}

#[test]
fn a_choice_must_be_one_that_the_attribute_offers() {
    let door = ValueType::Choice {
        choices: door_types(),
    };
    assert_eq!(
        door.check(&AttributeValue::Choice(choice("manual"))),
        Ok(())
    );
    assert_eq!(
        door.check(&AttributeValue::Choice(choice("revolving"))),
        Err(ValueError::UnknownChoice {
            choice: choice("revolving")
        })
    );
}

#[test]
fn several_choices_need_at_least_one_and_only_known_ones() {
    let doors = ValueType::Choices {
        choices: door_types(),
    };
    assert_eq!(
        doors.check(&AttributeValue::Choices(BTreeSet::new())),
        Err(ValueError::NoChoice)
    );
    let known: BTreeSet<_> = [choice("manual"), choice("automatic")].into();
    assert_eq!(doors.check(&AttributeValue::Choices(known)), Ok(()));
    let unknown: BTreeSet<_> = [choice("manual"), choice("revolving")].into();
    assert_eq!(
        doors.check(&AttributeValue::Choices(unknown)),
        Err(ValueError::UnknownChoice {
            choice: choice("revolving")
        })
    );
}

#[test]
fn quantities_agree_within_the_tolerance_and_not_beyond_it() {
    let width = ValueType::Quantity {
        unit: Unit::Millimetre,
        tolerance: 20,
    };
    let measured = |millimetres| AttributeValue::Quantity(millimetres);
    assert!(width.agree(&measured(850), &measured(870)));
    assert!(width.agree(&measured(870), &measured(850)));
    assert!(!width.agree(&measured(850), &measured(871)));
}

#[test]
fn other_values_agree_only_when_equal() {
    assert!(ValueType::Count.agree(&AttributeValue::Count(1), &AttributeValue::Count(1)));
    assert!(!ValueType::Count.agree(&AttributeValue::Count(1), &AttributeValue::Count(2)));
    assert!(!ValueType::Boolean.agree(
        &AttributeValue::Boolean(true),
        &AttributeValue::Boolean(false)
    ));
}

#[test]
fn units_round_trip_through_their_names() {
    for unit in [Unit::Millimetre, Unit::Permille] {
        assert_eq!(Unit::from_name(unit.as_str()), Some(unit));
    }
    assert_eq!(Unit::from_name("cm"), None);
}
