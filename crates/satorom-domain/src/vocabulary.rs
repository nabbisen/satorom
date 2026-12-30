//! The vocabulary: what can be said about a place.
//!
//! The vocabulary lists the kinds of place that the platform knows and, for
//! each kind, the attributes that can be observed, with the type of their
//! values. It is data, not code: one reviewed, versioned file that is built
//! into the program. A change to what people can report is a change to that
//! file, made in the open and reviewed with the people whom it describes.
//!
//! The vocabulary also carries the recency policy: for how long a statement
//! is taken as current, depending on how quickly the thing that it describes
//! changes.

use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use crate::value::{AttributeValue, Unit, ValueError, ValueType};

mod key;
#[cfg(test)]
mod tests;

pub use key::{AttributeKey, ChoiceKey, KeyError, PlaceKindKey};

/// The vocabulary file that is built into the program.
const BUILTIN: &str = include_str!("../vocabulary/satorom.toml");

/// The only format of the vocabulary file that this version reads.
const FORMAT: u32 = 1;

/// How quickly the thing that an attribute describes changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Volatility {
    /// Built features, such as the width of a door or the equipment of a toilet.
    Structural,
    /// Things that work or do not, such as an elevator.
    Operational,
    /// Things that come and go, such as construction work on a path.
    Temporary,
}

impl Volatility {
    /// Every volatility, in the order of the recency table.
    pub const ALL: [Self; 3] = [Self::Structural, Self::Operational, Self::Temporary];

    /// The name of the volatility as the vocabulary file writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Structural => "structural",
            Self::Operational => "operational",
            Self::Temporary => "temporary",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|volatility| volatility.as_str() == name)
    }

    const fn index(self) -> usize {
        match self {
            Self::Structural => 0,
            Self::Operational => 1,
            Self::Temporary => 2,
        }
    }
}

/// For how long statements about one class of attribute stay current.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecencyPolicy {
    /// The number of days after its date during which a statement is current.
    pub fresh_days: u32,
    /// The number of days before the leading on-site observation within which
    /// another on-site observation that differs is a dispute, and not history.
    pub dispute_window_days: u32,
}

/// The definition of one attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeDef {
    key: AttributeKey,
    kinds: Vec<PlaceKindKey>,
    value_type: ValueType,
    volatility: Volatility,
    headline: bool,
    filter: bool,
}

impl AttributeDef {
    /// The key of the attribute.
    #[must_use]
    pub const fn key(&self) -> &AttributeKey {
        &self.key
    }

    /// The kinds of place that the attribute can describe.
    #[must_use]
    pub fn kinds(&self) -> &[PlaceKindKey] {
        &self.kinds
    }

    /// Whether the attribute can describe a place of this kind.
    #[must_use]
    pub fn applies_to(&self, kind: &PlaceKindKey) -> bool {
        self.kinds.contains(kind)
    }

    /// The type of the attribute's values.
    #[must_use]
    pub const fn value_type(&self) -> &ValueType {
        &self.value_type
    }

    /// How quickly the thing that the attribute describes changes.
    #[must_use]
    pub const fn volatility(&self) -> Volatility {
        self.volatility
    }

    /// Whether the attribute is shown where a place is only summarized.
    #[must_use]
    pub const fn is_headline(&self) -> bool {
        self.headline
    }

    /// Whether a list of places can be narrowed to those that have the attribute.
    #[must_use]
    pub const fn is_filter(&self) -> bool {
        self.filter
    }

    /// Checks that a value is acceptable for this attribute.
    ///
    /// # Errors
    ///
    /// Returns a [`ValueError`] that says what is wrong with the value.
    pub fn check(&self, value: &AttributeValue) -> Result<(), ValueError> {
        self.value_type.check(value)
    }
}

/// The vocabulary of one version of the platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vocabulary {
    version: String,
    place_kinds: Vec<PlaceKindKey>,
    attributes: Vec<AttributeDef>,
    attribute_index: HashMap<String, usize>,
    recency: [RecencyPolicy; 3],
}

impl Vocabulary {
    /// Reads the vocabulary that is built into the program.
    ///
    /// # Errors
    ///
    /// Returns a [`VocabularyError`] when the built-in file is not valid. The
    /// tests of this crate fail in that case, so a released program never
    /// meets it.
    pub fn builtin() -> Result<Self, VocabularyError> {
        Self::parse(BUILTIN)
    }

    /// Reads a vocabulary from the text of a vocabulary file.
    ///
    /// # Errors
    ///
    /// Returns a [`VocabularyError`] that names the first problem found.
    pub fn parse(text: &str) -> Result<Self, VocabularyError> {
        let syntax = |error: toml::de::Error| VocabularyError::Syntax(error.to_string());
        // The format is read first and by itself: a file of another format is
        // refused for that, whatever else it holds.
        let RawFormat { format } = toml::from_str(text).map_err(syntax)?;
        if format != FORMAT {
            return Err(VocabularyError::UnsupportedFormat { found: format });
        }
        let raw: RawVocabulary = toml::from_str(text).map_err(syntax)?;
        if !is_version(&raw.version) {
            return Err(VocabularyError::Version { found: raw.version });
        }

        let recency = [
            policy(Volatility::Structural, &raw.recency.structural)?,
            policy(Volatility::Operational, &raw.recency.operational)?,
            policy(Volatility::Temporary, &raw.recency.temporary)?,
        ];

        let mut seen = HashSet::new();
        let mut place_kinds = Vec::with_capacity(raw.place_kinds.len());
        for kind in &raw.place_kinds {
            let key = PlaceKindKey::new(&kind.key)?;
            if !seen.insert(kind.key.clone()) {
                return Err(VocabularyError::Duplicate {
                    key: kind.key.clone(),
                });
            }
            place_kinds.push(key);
        }

        let mut attributes = Vec::with_capacity(raw.attributes.len());
        let mut attribute_index = HashMap::with_capacity(raw.attributes.len());
        for raw_attribute in &raw.attributes {
            let attribute = attribute(raw_attribute, &place_kinds)?;
            let key = attribute.key.as_str().to_owned();
            if attribute_index
                .insert(key.clone(), attributes.len())
                .is_some()
            {
                return Err(VocabularyError::Duplicate { key });
            }
            attributes.push(attribute);
        }

        Ok(Self {
            version: raw.version,
            place_kinds,
            attributes,
            attribute_index,
            recency,
        })
    }

    /// The version of the vocabulary itself.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// The kinds of place, in the order of the file.
    #[must_use]
    pub fn place_kinds(&self) -> &[PlaceKindKey] {
        &self.place_kinds
    }

    /// Whether the vocabulary defines this kind of place.
    #[must_use]
    pub fn has_place_kind(&self, kind: &PlaceKindKey) -> bool {
        self.place_kinds.contains(kind)
    }

    /// The attributes, in the order of the file, which is the display order.
    #[must_use]
    pub fn attributes(&self) -> &[AttributeDef] {
        &self.attributes
    }

    /// The definition of one attribute, if the vocabulary has it.
    #[must_use]
    pub fn attribute(&self, key: &AttributeKey) -> Option<&AttributeDef> {
        self.attribute_index
            .get(key.as_str())
            .and_then(|index| self.attributes.get(*index))
    }

    /// The position of an attribute in the display order, if the vocabulary has it.
    #[must_use]
    pub fn position(&self, key: &AttributeKey) -> Option<usize> {
        self.attribute_index.get(key.as_str()).copied()
    }

    /// The recency policy for one class of attribute.
    #[must_use]
    pub const fn recency(&self, volatility: Volatility) -> RecencyPolicy {
        self.recency[volatility.index()]
    }
}

/// Why a vocabulary file was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VocabularyError {
    /// The file is not TOML of the expected shape.
    #[error("the vocabulary file cannot be read: {0}")]
    Syntax(String),
    /// The file declares a format that this version does not read.
    #[error("vocabulary format {found} is not supported")]
    UnsupportedFormat {
        /// The format that the file declares.
        found: u32,
    },
    /// The version of the vocabulary is not of the form `1.2.3`.
    #[error("`{found}` is not a vocabulary version of the form 1.2.3")]
    Version {
        /// The version that the file declares.
        found: String,
    },
    /// A key does not have the required form.
    #[error(transparent)]
    Key(#[from] KeyError),
    /// Two entries have the same key.
    #[error("`{key}` is defined twice")]
    Duplicate {
        /// The key that occurs twice.
        key: String,
    },
    /// The definition of an attribute is wrong.
    #[error("attribute `{attribute}`: {problem}")]
    Attribute {
        /// The key of the attribute.
        attribute: String,
        /// What is wrong with it.
        problem: AttributeProblem,
    },
    /// A recency policy is not usable.
    #[error(
        "the recency policy `{}` needs at least one fresh day and a dispute window that is not longer",
        .volatility.as_str()
    )]
    Recency {
        /// The class of attribute whose policy is wrong.
        volatility: Volatility,
    },
}

/// What is wrong with the definition of an attribute.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AttributeProblem {
    /// The attribute names no kind of place.
    #[error("it applies to no kind of place")]
    NoPlaceKind,
    /// The attribute names a kind of place that the vocabulary does not define.
    #[error("the place kind `{0}` is not defined")]
    UnknownPlaceKind(String),
    /// The attribute names a kind of place twice.
    #[error("the place kind `{0}` is listed twice")]
    DuplicatePlaceKind(String),
    /// The value type is not one that the platform knows.
    #[error("`{0}` is not a value type")]
    UnknownValueType(String),
    /// The volatility is not one that the platform knows.
    #[error("`{0}` is not a volatility")]
    UnknownVolatility(String),
    /// The unit is not one that the platform knows.
    #[error("`{0}` is not a unit")]
    UnknownUnit(String),
    /// A quantity has no unit.
    #[error("a quantity needs a unit")]
    MissingUnit,
    /// A choice attribute offers no choices.
    #[error("a choice needs a list of choices")]
    MissingChoices,
    /// A choice does not have the form of a choice key.
    #[error("`{0}` is not a valid choice key")]
    InvalidChoice(String),
    /// A choice attribute offers the same choice twice.
    #[error("the choice `{0}` is listed twice")]
    DuplicateChoice(String),
    /// A field is given that the value type does not use.
    #[error("`{0}` has no meaning for this value type")]
    UnexpectedField(&'static str),
    /// Only a boolean attribute can narrow a list of places.
    #[error("only a boolean attribute can be a filter")]
    FilterNotBoolean,
}

/// What says how the rest of a vocabulary file is to be read.
#[derive(Deserialize)]
struct RawFormat {
    format: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawVocabulary {
    /// Read by itself, before the rest.
    #[serde(rename = "format")]
    _format: u32,
    version: String,
    recency: RawRecency,
    #[serde(default, rename = "place_kind")]
    place_kinds: Vec<RawPlaceKind>,
    #[serde(default, rename = "attribute")]
    attributes: Vec<RawAttribute>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRecency {
    structural: RawPolicy,
    operational: RawPolicy,
    temporary: RawPolicy,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPolicy {
    fresh_days: u32,
    dispute_window_days: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPlaceKind {
    key: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAttribute {
    key: String,
    kinds: Vec<String>,
    value: String,
    volatility: String,
    #[serde(default)]
    headline: bool,
    #[serde(default)]
    filter: bool,
    unit: Option<String>,
    tolerance: Option<u32>,
    choices: Option<Vec<String>>,
}

fn is_version(text: &str) -> bool {
    let mut parts = 0;
    text.split('.').all(|part| {
        parts += 1;
        !part.is_empty() && part.len() <= 9 && part.bytes().all(|byte| byte.is_ascii_digit())
    }) && parts == 3
}

fn policy(volatility: Volatility, raw: &RawPolicy) -> Result<RecencyPolicy, VocabularyError> {
    if raw.fresh_days == 0 || raw.dispute_window_days > raw.fresh_days {
        return Err(VocabularyError::Recency { volatility });
    }
    Ok(RecencyPolicy {
        fresh_days: raw.fresh_days,
        dispute_window_days: raw.dispute_window_days,
    })
}

fn attribute(
    raw: &RawAttribute,
    place_kinds: &[PlaceKindKey],
) -> Result<AttributeDef, VocabularyError> {
    let key = AttributeKey::new(&raw.key)?;
    let fail = |problem| VocabularyError::Attribute {
        attribute: raw.key.clone(),
        problem,
    };

    if raw.kinds.is_empty() {
        return Err(fail(AttributeProblem::NoPlaceKind));
    }
    let mut kinds = Vec::with_capacity(raw.kinds.len());
    for kind in &raw.kinds {
        let kind_key = PlaceKindKey::new(kind)?;
        if !place_kinds.contains(&kind_key) {
            return Err(fail(AttributeProblem::UnknownPlaceKind(kind.clone())));
        }
        if kinds.contains(&kind_key) {
            return Err(fail(AttributeProblem::DuplicatePlaceKind(kind.clone())));
        }
        kinds.push(kind_key);
    }

    let volatility = Volatility::from_name(&raw.volatility)
        .ok_or_else(|| fail(AttributeProblem::UnknownVolatility(raw.volatility.clone())))?;

    let value_type = value_type(raw).map_err(fail)?;
    if raw.filter && value_type != ValueType::Boolean {
        return Err(fail(AttributeProblem::FilterNotBoolean));
    }

    Ok(AttributeDef {
        key,
        kinds,
        value_type,
        volatility,
        headline: raw.headline,
        filter: raw.filter,
    })
}

fn value_type(raw: &RawAttribute) -> Result<ValueType, AttributeProblem> {
    let no_unit = || match (&raw.unit, raw.tolerance) {
        (Some(_), _) => Err(AttributeProblem::UnexpectedField("unit")),
        (None, Some(_)) => Err(AttributeProblem::UnexpectedField("tolerance")),
        (None, None) => Ok(()),
    };
    let no_choices = || match raw.choices {
        Some(_) => Err(AttributeProblem::UnexpectedField("choices")),
        None => Ok(()),
    };

    match raw.value.as_str() {
        "boolean" => {
            no_unit()?;
            no_choices()?;
            Ok(ValueType::Boolean)
        }
        "count" => {
            no_unit()?;
            no_choices()?;
            Ok(ValueType::Count)
        }
        "quantity" => {
            no_choices()?;
            let name = raw.unit.as_deref().ok_or(AttributeProblem::MissingUnit)?;
            let unit = Unit::from_name(name)
                .ok_or_else(|| AttributeProblem::UnknownUnit(name.to_owned()))?;
            Ok(ValueType::Quantity {
                unit,
                tolerance: raw.tolerance.unwrap_or(0),
            })
        }
        "choice" => {
            no_unit()?;
            Ok(ValueType::Choice {
                choices: choices(raw)?,
            })
        }
        "choices" => {
            no_unit()?;
            Ok(ValueType::Choices {
                choices: choices(raw)?,
            })
        }
        other => Err(AttributeProblem::UnknownValueType(other.to_owned())),
    }
}

fn choices(raw: &RawAttribute) -> Result<Vec<ChoiceKey>, AttributeProblem> {
    let names = raw.choices.as_deref().unwrap_or_default();
    if names.is_empty() {
        return Err(AttributeProblem::MissingChoices);
    }
    let mut keys = Vec::with_capacity(names.len());
    for name in names {
        let key =
            ChoiceKey::new(name).map_err(|_| AttributeProblem::InvalidChoice(name.clone()))?;
        if keys.contains(&key) {
            return Err(AttributeProblem::DuplicateChoice(name.clone()));
        }
        keys.push(key);
    }
    Ok(keys)
}
