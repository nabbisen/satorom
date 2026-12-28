use satorom_domain::observation::Method;
use satorom_domain::value::{Unit, ValueType};
use satorom_domain::vocabulary::{AttributeKey, ChoiceKey, PlaceKindKey, Vocabulary};

use crate::locale::Locale;
use crate::messages::{MISSING_OPEN, Messages};

#[test]
fn an_identifier_follows_from_a_key() {
    let attribute = AttributeKey::new("toilet.wheelchair_accessible").expect("a key");
    let choice = ChoiceKey::new("sliding").expect("a key");
    let kind = PlaceKindKey::new("toilet").expect("a key");
    assert_eq!(super::kind(&kind), "kind-toilet");
    assert_eq!(
        super::attribute(&attribute),
        "attribute-toilet-wheelchair_accessible"
    );
    assert_eq!(
        super::choice(&attribute, &choice),
        "choice-toilet-wheelchair_accessible-sliding"
    );
    assert_eq!(super::method(Method::OnSite), "method-on_site");
    assert_eq!(super::unit(Unit::Millimeter), "unit-mm");
}

/// The vocabulary that is built into the program has a name for everything
/// in every language. A new kind, attribute, choice or method without a name
/// fails here, and not on a page in front of a visitor.
#[test]
fn everything_in_the_vocabulary_has_a_name_in_every_language() {
    let vocabulary = Vocabulary::builtin().expect("a valid vocabulary");
    let mut identifiers: Vec<String> = Vec::new();
    identifiers.extend(vocabulary.place_kinds().iter().map(super::kind));
    for def in vocabulary.attributes() {
        identifiers.push(super::attribute(def.key()));
        match def.value_type() {
            ValueType::Choice { choices } | ValueType::Choices { choices } => {
                identifiers.extend(
                    choices
                        .iter()
                        .map(|choice| super::choice(def.key(), choice)),
                );
            }
            ValueType::Quantity { unit, .. } => identifiers.push(super::unit(*unit)),
            ValueType::Boolean | ValueType::Count => {}
        }
    }
    identifiers.extend(Method::ALL.into_iter().map(super::method));
    identifiers.extend(
        [Unit::Millimeter, Unit::Permille]
            .into_iter()
            .map(super::unit),
    );

    let messages = Messages::load().expect("catalogs that load");
    let mut nameless = Vec::new();
    for locale in Locale::ALL {
        let words = messages.in_locale(locale);
        for identifier in &identifiers {
            if words
                .plain_with(identifier, &[("value", 1)])
                .contains(MISSING_OPEN)
            {
                nameless.push((locale.tag(), identifier.clone()));
            }
        }
    }
    assert!(nameless.is_empty(), "without a name: {nameless:#?}");
    assert!(
        identifiers.len() >= 12,
        "the vocabulary is suspiciously small"
    );
}
