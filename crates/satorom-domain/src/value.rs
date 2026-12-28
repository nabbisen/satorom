//! Attribute values and the types that constrain them.
//!
//! A value never stands alone: the [`ValueType`] of its attribute says what
//! kind of value is acceptable and when two values count as saying the same
//! thing. Quantities are whole numbers in a fixed unit, so that values can be
//! compared exactly and no rounding is hidden in storage.

use std::collections::BTreeSet;

use crate::vocabulary::ChoiceKey;

#[cfg(test)]
mod tests;

/// The unit in which a quantity is recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    /// A length in millimeters.
    Millimeter,
    /// A gradient in parts per thousand: a rise of 1 in 12 is 83.
    Permille,
}

impl Unit {
    /// The name of the unit as the vocabulary file writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Millimeter => "mm",
            Self::Permille => "permille",
        }
    }

    /// Reads a unit from its name in the vocabulary file.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "mm" => Some(Self::Millimeter),
            "permille" => Some(Self::Permille),
            _ => None,
        }
    }
}

/// What kind of value an attribute takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueType {
    /// Something is present or true, or it is not.
    Boolean,
    /// A whole number of things.
    Count,
    /// A measurement in a fixed unit.
    Quantity {
        /// The unit of every value of this attribute.
        unit: Unit,
        /// How far two measurements may differ and still agree.
        tolerance: u32,
    },
    /// Exactly one of a fixed list of choices.
    Choice {
        /// The choices that the attribute offers, in display order.
        choices: Vec<ChoiceKey>,
    },
    /// One or more of a fixed list of choices.
    Choices {
        /// The choices that the attribute offers, in display order.
        choices: Vec<ChoiceKey>,
    },
}

impl ValueType {
    /// The name of the type as the vocabulary file writes it.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Boolean => "boolean",
            Self::Count => "count",
            Self::Quantity { .. } => "quantity",
            Self::Choice { .. } => "choice",
            Self::Choices { .. } => "choices",
        }
    }

    /// Checks that a value is acceptable for this type.
    ///
    /// # Errors
    ///
    /// Returns a [`ValueError`] that says what is wrong with the value.
    pub fn check(&self, value: &AttributeValue) -> Result<(), ValueError> {
        match (self, value) {
            (Self::Boolean, AttributeValue::Boolean(_))
            | (Self::Count, AttributeValue::Count(_))
            | (Self::Quantity { .. }, AttributeValue::Quantity(_)) => Ok(()),
            (Self::Choice { choices }, AttributeValue::Choice(choice)) => {
                known_choice(choices, choice)
            }
            (Self::Choices { choices }, AttributeValue::Choices(selected)) => {
                if selected.is_empty() {
                    return Err(ValueError::NoChoice);
                }
                selected
                    .iter()
                    .try_for_each(|choice| known_choice(choices, choice))
            }
            _ => Err(ValueError::WrongType {
                expected: self.name(),
                found: value.type_name(),
            }),
        }
    }

    /// Whether two values of this type say the same thing.
    ///
    /// Quantities agree when they differ by no more than the tolerance of the
    /// attribute; every other value agrees only with an equal value.
    #[must_use]
    pub fn agree(&self, left: &AttributeValue, right: &AttributeValue) -> bool {
        match (self, left, right) {
            (
                Self::Quantity { tolerance, .. },
                AttributeValue::Quantity(left),
                AttributeValue::Quantity(right),
            ) => left.abs_diff(*right) <= *tolerance,
            _ => left == right,
        }
    }
}

fn known_choice(choices: &[ChoiceKey], choice: &ChoiceKey) -> Result<(), ValueError> {
    if choices.contains(choice) {
        Ok(())
    } else {
        Err(ValueError::UnknownChoice {
            choice: choice.clone(),
        })
    }
}

/// One value of one attribute.
///
/// The ordering has no meaning in the domain. It exists so that a tie between
/// values is always broken the same way.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AttributeValue {
    /// Something is present or true, or it is not.
    Boolean(bool),
    /// A whole number of things.
    Count(u32),
    /// A measurement, in the unit of its attribute.
    Quantity(u32),
    /// One choice of the attribute's list.
    Choice(ChoiceKey),
    /// One or more choices of the attribute's list.
    Choices(BTreeSet<ChoiceKey>),
}

impl AttributeValue {
    /// The name of the value's type as the vocabulary file writes it.
    #[must_use]
    pub const fn type_name(&self) -> &'static str {
        match self {
            Self::Boolean(_) => "boolean",
            Self::Count(_) => "count",
            Self::Quantity(_) => "quantity",
            Self::Choice(_) => "choice",
            Self::Choices(_) => "choices",
        }
    }
}

/// Why a value is not acceptable for its attribute.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValueError {
    /// The value is of another type than the attribute.
    #[error("expected a {expected} value, found a {found} value")]
    WrongType {
        /// The type of the attribute.
        expected: &'static str,
        /// The type of the value.
        found: &'static str,
    },
    /// The value names a choice that the attribute does not offer.
    #[error("`{choice}` is not a choice of this attribute")]
    UnknownChoice {
        /// The choice that the attribute does not offer.
        choice: ChoiceKey,
    },
    /// A value of several choices names none.
    #[error("at least one choice is required")]
    NoChoice,
}
