use super::{
    AttributeKey, AttributeProblem, ChoiceKey, PlaceKindKey, RecencyPolicy, Vocabulary,
    VocabularyError, Volatility,
};
use crate::value::{AttributeValue, Unit, ValueType};

const HEADER: &str = r#"
format = 1
version = "1.2.3"

[recency.structural]
fresh_days = 365
dispute_window_days = 60

[recency.operational]
fresh_days = 90
dispute_window_days = 7

[recency.temporary]
fresh_days = 30
dispute_window_days = 3

[[place_kind]]
key = "entrance"

[[place_kind]]
key = "toilet"
"#;

fn parse(body: &str) -> Result<Vocabulary, VocabularyError> {
    Vocabulary::parse(&format!("{HEADER}\n{body}"))
}

fn problem(body: &str) -> AttributeProblem {
    match parse(body) {
        Err(VocabularyError::Attribute { problem, .. }) => problem,
        other => panic!("expected an attribute problem, got {other:?}"),
    }
}

fn attribute_key(key: &str) -> AttributeKey {
    AttributeKey::new(key).unwrap()
}

// --- keys ---------------------------------------------------------------

#[test]
fn keys_accept_lower_case_segments_only() {
    assert!(PlaceKindKey::new("toilet").is_ok());
    assert!(PlaceKindKey::new("path_segment2").is_ok());
    for refused in [
        "",
        "Toilet",
        "2nd",
        "_x",
        "toilet.x",
        "toi let",
        "トイレ",
        "a-b",
    ] {
        assert!(
            PlaceKindKey::new(refused).is_err(),
            "{refused:?} must be refused"
        );
        assert!(
            ChoiceKey::new(refused).is_err(),
            "{refused:?} must be refused"
        );
    }
}

#[test]
fn an_attribute_key_needs_a_group_and_a_name() {
    let key = attribute_key("entrance.door.clear_width");
    assert_eq!(key.group(), "entrance");
    assert_eq!(key.to_string(), "entrance.door.clear_width");
    for refused in [
        "entrance",
        "entrance.",
        ".width",
        "entrance..width",
        "Entrance.width",
    ] {
        assert!(
            AttributeKey::new(refused).is_err(),
            "{refused:?} must be refused"
        );
    }
}

#[test]
fn a_key_longer_than_the_limit_is_refused() {
    assert!(PlaceKindKey::new(&"a".repeat(64)).is_ok());
    assert!(PlaceKindKey::new(&"a".repeat(65)).is_err());
}

#[test]
fn a_key_error_names_the_refused_text() {
    let error = "No Good".parse::<ChoiceKey>().unwrap_err();
    assert_eq!(error.key(), "No Good");
    assert_eq!(error.to_string(), "`No Good` is not a valid choice key");
}

// --- the built-in vocabulary --------------------------------------------

#[test]
fn the_builtin_vocabulary_is_valid() {
    let vocabulary = Vocabulary::builtin().unwrap();
    assert_eq!(vocabulary.version(), "0.1.0");
    assert!(vocabulary.has_place_kind(&PlaceKindKey::new("toilet").unwrap()));
    assert!(vocabulary.attributes().len() >= 5);
}

#[test]
fn every_builtin_attribute_has_its_own_position_in_the_display_order() {
    let vocabulary = Vocabulary::builtin().unwrap();
    for (index, attribute) in vocabulary.attributes().iter().enumerate() {
        assert_eq!(vocabulary.position(attribute.key()), Some(index));
        assert_eq!(vocabulary.attribute(attribute.key()), Some(attribute));
    }
}

// --- reading a vocabulary -----------------------------------------------

#[test]
fn a_full_definition_is_read_as_written() {
    let vocabulary = parse(
        r#"
[[attribute]]
key = "entrance.door_clear_width"
kinds = ["entrance"]
value = "quantity"
unit = "mm"
tolerance = 20
volatility = "structural"

[[attribute]]
key = "entrance.door_type"
kinds = ["entrance", "toilet"]
value = "choice"
choices = ["manual", "automatic"]
volatility = "structural"
headline = true

[[attribute]]
key = "toilet.in_service"
kinds = ["toilet"]
value = "boolean"
volatility = "operational"
filter = true
"#,
    )
    .unwrap();

    assert_eq!(vocabulary.version(), "1.2.3");
    let entrance = PlaceKindKey::new("entrance").unwrap();
    let toilet = PlaceKindKey::new("toilet").unwrap();
    assert_eq!(vocabulary.place_kinds(), [entrance.clone(), toilet.clone()]);
    assert!(vocabulary.has_place_kind(&toilet));
    assert!(!vocabulary.has_place_kind(&PlaceKindKey::new("elevator").unwrap()));

    let width = vocabulary
        .attribute(&attribute_key("entrance.door_clear_width"))
        .unwrap();
    assert_eq!(
        width.value_type(),
        &ValueType::Quantity {
            unit: Unit::Millimeter,
            tolerance: 20
        }
    );
    assert!(width.applies_to(&entrance));
    assert!(!width.applies_to(&toilet));
    assert!(!width.is_headline());
    assert!(!width.is_filter());
    assert!(width.check(&AttributeValue::Quantity(850)).is_ok());
    assert!(width.check(&AttributeValue::Count(850)).is_err());

    let door = vocabulary
        .attribute(&attribute_key("entrance.door_type"))
        .unwrap();
    assert_eq!(door.kinds(), [entrance, toilet]);
    assert!(door.is_headline());

    let in_service = vocabulary
        .attribute(&attribute_key("toilet.in_service"))
        .unwrap();
    assert_eq!(in_service.volatility(), Volatility::Operational);
    assert!(in_service.is_filter());

    assert_eq!(vocabulary.attribute(&attribute_key("toilet.unknown")), None);
    assert_eq!(
        vocabulary.position(&attribute_key("toilet.in_service")),
        Some(2)
    );
}

#[test]
fn a_quantity_without_a_tolerance_must_match_exactly() {
    let vocabulary = parse(
        r#"
[[attribute]]
key = "entrance.gradient"
kinds = ["entrance"]
value = "quantity"
unit = "permille"
volatility = "structural"
"#,
    )
    .unwrap();
    let gradient = vocabulary
        .attribute(&attribute_key("entrance.gradient"))
        .unwrap();
    assert_eq!(
        gradient.value_type(),
        &ValueType::Quantity {
            unit: Unit::Permille,
            tolerance: 0
        }
    );
}

#[test]
fn the_recency_policy_is_read_for_each_volatility() {
    let vocabulary = parse("").unwrap();
    assert_eq!(
        vocabulary.recency(Volatility::Structural),
        RecencyPolicy {
            fresh_days: 365,
            dispute_window_days: 60
        }
    );
    assert_eq!(
        vocabulary.recency(Volatility::Operational),
        RecencyPolicy {
            fresh_days: 90,
            dispute_window_days: 7
        }
    );
    assert_eq!(
        vocabulary.recency(Volatility::Temporary),
        RecencyPolicy {
            fresh_days: 30,
            dispute_window_days: 3
        }
    );
}

// --- refusing a vocabulary ----------------------------------------------

#[test]
fn text_that_is_not_the_expected_toml_is_refused() {
    assert!(matches!(
        Vocabulary::parse("format = "),
        Err(VocabularyError::Syntax(_))
    ));
    // A field that the format does not know is an error, not something to skip.
    assert!(matches!(
        parse("surprise = true"),
        Err(VocabularyError::Syntax(_))
    ));
}

#[test]
fn another_format_is_refused() {
    // An older one as well as a newer one.
    for found in [0, 2] {
        let text = HEADER.replace("format = 1", &format!("format = {found}"));
        assert_eq!(
            Vocabulary::parse(&text),
            Err(VocabularyError::UnsupportedFormat { found })
        );
    }
}

#[test]
fn a_file_of_another_format_is_refused_for_its_format_whatever_else_it_holds() {
    let text = format!("{HEADER}\nsurprise = true").replace("format = 1", "format = 2");
    assert_eq!(
        Vocabulary::parse(&text),
        Err(VocabularyError::UnsupportedFormat { found: 2 })
    );
}

#[test]
fn a_version_must_have_three_numeric_parts() {
    for refused in ["1.2", "1.2.3.4", "1.2.x", "", "1..3", "v1.2.3"] {
        let text = HEADER.replace("\"1.2.3\"", &format!("\"{refused}\""));
        assert_eq!(
            Vocabulary::parse(&text),
            Err(VocabularyError::Version {
                found: refused.to_owned()
            }),
        );
    }
}

#[test]
fn a_recency_policy_must_be_usable() {
    let no_fresh_days = HEADER.replace("fresh_days = 90", "fresh_days = 0");
    assert_eq!(
        Vocabulary::parse(&no_fresh_days),
        Err(VocabularyError::Recency {
            volatility: Volatility::Operational
        })
    );
    let window_too_long = HEADER.replace("dispute_window_days = 3", "dispute_window_days = 31");
    assert_eq!(
        Vocabulary::parse(&window_too_long),
        Err(VocabularyError::Recency {
            volatility: Volatility::Temporary
        })
    );
}

#[test]
fn duplicate_keys_are_refused() {
    assert_eq!(
        parse("[[place_kind]]\nkey = \"toilet\""),
        Err(VocabularyError::Duplicate {
            key: "toilet".to_owned()
        })
    );
    let twice = r#"
[[attribute]]
key = "toilet.in_service"
kinds = ["toilet"]
value = "boolean"
volatility = "operational"
"#
    .repeat(2);
    assert_eq!(
        parse(&twice),
        Err(VocabularyError::Duplicate {
            key: "toilet.in_service".to_owned()
        })
    );
}

#[test]
fn a_malformed_key_is_refused() {
    assert!(matches!(
        parse("[[place_kind]]\nkey = \"Elevator\""),
        Err(VocabularyError::Key(_))
    ));
    let attribute = r#"
[[attribute]]
key = "in_service"
kinds = ["toilet"]
value = "boolean"
volatility = "operational"
"#;
    assert!(matches!(parse(attribute), Err(VocabularyError::Key(_))));
}

fn attribute_with(lines: &str) -> String {
    format!("[[attribute]]\nkey = \"toilet.example\"\n{lines}\n")
}

#[test]
fn an_attribute_must_apply_to_defined_kinds_of_place() {
    assert_eq!(
        problem(&attribute_with(
            "kinds = []\nvalue = \"boolean\"\nvolatility = \"structural\""
        )),
        AttributeProblem::NoPlaceKind
    );
    assert_eq!(
        problem(&attribute_with(
            "kinds = [\"elevator\"]\nvalue = \"boolean\"\nvolatility = \"structural\""
        )),
        AttributeProblem::UnknownPlaceKind("elevator".to_owned())
    );
    assert_eq!(
        problem(&attribute_with(
            "kinds = [\"toilet\", \"toilet\"]\nvalue = \"boolean\"\nvolatility = \"structural\""
        )),
        AttributeProblem::DuplicatePlaceKind("toilet".to_owned())
    );
}

#[test]
fn an_attribute_must_name_a_known_type_and_volatility() {
    assert_eq!(
        problem(&attribute_with(
            "kinds = [\"toilet\"]\nvalue = \"text\"\nvolatility = \"structural\""
        )),
        AttributeProblem::UnknownValueType("text".to_owned())
    );
    assert_eq!(
        problem(&attribute_with(
            "kinds = [\"toilet\"]\nvalue = \"boolean\"\nvolatility = \"eternal\""
        )),
        AttributeProblem::UnknownVolatility("eternal".to_owned())
    );
}

#[test]
fn a_quantity_needs_a_known_unit() {
    let base = "kinds = [\"toilet\"]\nvalue = \"quantity\"\nvolatility = \"structural\"";
    assert_eq!(
        problem(&attribute_with(base)),
        AttributeProblem::MissingUnit
    );
    assert_eq!(
        problem(&attribute_with(&format!("{base}\nunit = \"cm\""))),
        AttributeProblem::UnknownUnit("cm".to_owned())
    );
}

#[test]
fn a_choice_needs_a_list_of_distinct_well_formed_choices() {
    let base = "kinds = [\"toilet\"]\nvalue = \"choice\"\nvolatility = \"structural\"";
    assert_eq!(
        problem(&attribute_with(base)),
        AttributeProblem::MissingChoices
    );
    assert_eq!(
        problem(&attribute_with(&format!("{base}\nchoices = []"))),
        AttributeProblem::MissingChoices
    );
    assert_eq!(
        problem(&attribute_with(&format!(
            "{base}\nchoices = [\"a\", \"a\"]"
        ))),
        AttributeProblem::DuplicateChoice("a".to_owned())
    );
    assert_eq!(
        problem(&attribute_with(&format!(
            "{base}\nchoices = [\"Not Good\"]"
        ))),
        AttributeProblem::InvalidChoice("Not Good".to_owned())
    );
}

#[test]
fn a_field_without_meaning_for_the_type_is_refused() {
    let boolean = "kinds = [\"toilet\"]\nvalue = \"boolean\"\nvolatility = \"structural\"";
    assert_eq!(
        problem(&attribute_with(&format!("{boolean}\nunit = \"mm\""))),
        AttributeProblem::UnexpectedField("unit")
    );
    assert_eq!(
        problem(&attribute_with(&format!("{boolean}\ntolerance = 5"))),
        AttributeProblem::UnexpectedField("tolerance")
    );
    assert_eq!(
        problem(&attribute_with(&format!("{boolean}\nchoices = [\"a\"]"))),
        AttributeProblem::UnexpectedField("choices")
    );
    let quantity =
        "kinds = [\"toilet\"]\nvalue = \"quantity\"\nunit = \"mm\"\nvolatility = \"structural\"";
    assert_eq!(
        problem(&attribute_with(&format!("{quantity}\nchoices = [\"a\"]"))),
        AttributeProblem::UnexpectedField("choices")
    );
    let choice =
        "kinds = [\"toilet\"]\nvalue = \"choices\"\nchoices = [\"a\"]\nvolatility = \"structural\"";
    assert_eq!(
        problem(&attribute_with(&format!("{choice}\nunit = \"mm\""))),
        AttributeProblem::UnexpectedField("unit")
    );
}

#[test]
fn only_a_boolean_attribute_can_be_a_filter() {
    assert_eq!(
        problem(&attribute_with(
            "kinds = [\"toilet\"]\nvalue = \"count\"\nvolatility = \"structural\"\nfilter = true"
        )),
        AttributeProblem::FilterNotBoolean
    );
}

#[test]
fn an_error_says_which_attribute_is_wrong() {
    let error = parse(&attribute_with(
        "kinds = [\"toilet\"]\nvalue = \"text\"\nvolatility = \"structural\"",
    ))
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "attribute `toilet.example`: `text` is not a value type"
    );
}
