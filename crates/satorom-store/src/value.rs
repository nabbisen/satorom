//! How a value is kept: as JSON with exactly one key, which names its type.
//!
//! Reading back something of another shape is an error. Nothing is guessed.

use std::collections::BTreeSet;

use satorom_domain::value::AttributeValue;
use satorom_domain::vocabulary::ChoiceKey;
use serde_json::{Value, json};

use crate::error::{StoreError, unreadable};

#[cfg(test)]
mod tests;

/// The value as it is stored.
pub(crate) fn to_json(value: &AttributeValue) -> Value {
    let kind = value.type_name();
    let content = match value {
        AttributeValue::Boolean(yes) => json!(yes),
        AttributeValue::Count(number) | AttributeValue::Quantity(number) => json!(number),
        AttributeValue::Choice(choice) => json!(choice.as_str()),
        AttributeValue::Choices(choices) => {
            json!(choices.iter().map(ChoiceKey::as_str).collect::<Vec<_>>())
        }
    };
    let mut stored = serde_json::Map::new();
    stored.insert(kind.to_owned(), content);
    Value::Object(stored)
}

/// Reads a stored value.
pub(crate) fn from_json(stored: &Value) -> Result<AttributeValue, StoreError> {
    let shape = || unreadable(format_args!("the value {stored} has no shape of a value"));
    let object = stored.as_object().ok_or_else(shape)?;
    let mut members = object.iter();
    let (Some((kind, content)), None) = (members.next(), members.next()) else {
        return Err(shape());
    };
    let number = || {
        content
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .ok_or_else(shape)
    };
    let choice = |content: &Value| {
        content
            .as_str()
            .and_then(|text| ChoiceKey::new(text).ok())
            .ok_or_else(shape)
    };
    match kind.as_str() {
        "boolean" => content
            .as_bool()
            .map(AttributeValue::Boolean)
            .ok_or_else(shape),
        "count" => number().map(AttributeValue::Count),
        "quantity" => number().map(AttributeValue::Quantity),
        "choice" => choice(content).map(AttributeValue::Choice),
        "choices" => {
            let listed = content.as_array().ok_or_else(shape)?;
            let choices = listed
                .iter()
                .map(choice)
                .collect::<Result<BTreeSet<_>, _>>()?;
            // A set of choices names each of them once, and at least one.
            if choices.is_empty() || choices.len() != listed.len() {
                return Err(shape());
            }
            Ok(AttributeValue::Choices(choices))
        }
        _ => Err(shape()),
    }
}
