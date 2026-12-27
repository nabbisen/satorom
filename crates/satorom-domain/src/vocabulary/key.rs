//! The keys by which the vocabulary names its entries.
//!
//! Keys are written once and then travel far: into the database, into
//! message catalogues and into exports. They are therefore restricted to a
//! form that is safe everywhere: lower-case ASCII letters, digits and
//! underscores, each segment starting with a letter.

use std::fmt;
use std::str::FromStr;

/// A key that does not have the required form.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{key}` is not a valid {what} key")]
pub struct KeyError {
    what: &'static str,
    key: String,
}

impl KeyError {
    /// The text that was refused.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }
}

/// Whether the text is one key segment: a lower-case letter followed by
/// lower-case letters, digits or underscores.
fn is_segment(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_lowercase())
        && characters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The longest key that is accepted, in bytes.
const MAX_KEY_LENGTH: usize = 64;

macro_rules! key_type {
    ($(#[$doc:meta])* $name:ident, $what:literal, $valid:expr) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// Checks the form of the text and makes a key of it.
            ///
            /// # Errors
            ///
            /// Returns a [`KeyError`] when the text does not have the form of
            /// this kind of key.
            pub fn new(key: &str) -> Result<Self, KeyError> {
                let valid: fn(&str) -> bool = $valid;
                if key.len() <= MAX_KEY_LENGTH && valid(key) {
                    Ok(Self(key.to_owned()))
                } else {
                    Err(KeyError { what: $what, key: key.to_owned() })
                }
            }

            /// The key as text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.0)
            }
        }

        impl FromStr for $name {
            type Err = KeyError;

            fn from_str(key: &str) -> Result<Self, Self::Err> {
                Self::new(key)
            }
        }
    };
}

key_type!(
    /// The key of a kind of place, such as `toilet`. One segment.
    PlaceKindKey,
    "place kind",
    is_segment
);

key_type!(
    /// The key of an attribute, such as `toilet.wheelchair_accessible`.
    ///
    /// Two or more segments joined by dots. The first segment is the group
    /// under which the attribute is shown.
    AttributeKey,
    "attribute",
    |key| key.contains('.') && key.split('.').all(is_segment)
);

key_type!(
    /// The key of one choice of an attribute, such as `automatic`. One segment.
    ChoiceKey,
    "choice",
    is_segment
);

impl AttributeKey {
    /// The group of the attribute: the first segment of its key.
    #[must_use]
    pub fn group(&self) -> &str {
        self.0.split('.').next().unwrap_or(&self.0)
    }
}
