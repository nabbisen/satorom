//! The names of the vocabulary in the catalogs.
//!
//! The vocabulary names kinds of place, attributes, choices and methods by
//! keys. Every catalog gives each of them a name, under an identifier that
//! follows from the key. A test checks that no name is missing.

use satorom_domain::observation::Method;
use satorom_domain::value::Unit;
use satorom_domain::vocabulary::{AttributeKey, ChoiceKey, PlaceKindKey};

#[cfg(test)]
mod tests;

/// The identifier of the name of a kind of place.
pub(crate) fn kind(kind: &PlaceKindKey) -> String {
    format!("kind-{}", kind.as_str())
}

/// The identifier of the name of an attribute.
pub(crate) fn attribute(attribute: &AttributeKey) -> String {
    format!("attribute-{}", dashed(attribute))
}

/// The identifier of the name of one choice of an attribute.
pub(crate) fn choice(attribute: &AttributeKey, choice: &ChoiceKey) -> String {
    format!("choice-{}-{}", dashed(attribute), choice.as_str())
}

/// The identifier of the name of a way of establishing a statement.
pub(crate) fn method(method: Method) -> String {
    format!("method-{}", method.as_str())
}

/// The identifier of the message that writes a quantity in a unit.
pub(crate) fn unit(unit: Unit) -> String {
    format!("unit-{}", unit.as_str())
}

/// The key of an attribute with the dots between its parts turned into
/// hyphens, because an identifier in a catalog has no dots.
fn dashed(attribute: &AttributeKey) -> String {
    attribute.as_str().replace('.', "-")
}
