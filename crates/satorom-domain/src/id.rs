//! Identifiers.
//!
//! Every record is identified by a UUID. An identifier never carries a
//! timestamp, because identifiers appear in public addresses and a creation
//! time is one more detail by which a contribution could be traced to a
//! person: they are either random, or derived from names that are public
//! anyway, such as the key of a dataset and the identifier of one of its rows.

use uuid::Uuid;

#[cfg(test)]
mod tests;

/// The namespace in which the platform derives identifiers from names.
const NAMESPACE: Uuid = Uuid::from_u128(0xeb00_6ffa_908e_4c44_833e_9463_8238_f4ee);

/// The character that separates the parts of a name. It is a control
/// character, which cleaned text never contains.
const SEPARATOR: char = '\u{1f}';

/// Derives an identifier from the parts of a name.
///
/// The same parts always give the same identifier, and different lists of
/// parts give different identifiers as long as no part contains a control
/// character.
pub(crate) fn derive(parts: &[&str]) -> Uuid {
    let mut name = String::new();
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            name.push(SEPARATOR);
        }
        name.push_str(part);
    }
    Uuid::new_v5(&NAMESPACE, name.as_bytes())
}

/// Text that is not an identifier.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not an identifier")]
pub struct IdError(pub(crate) String);

macro_rules! uuid_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(::uuid::Uuid);

        impl $name {
            /// Wraps a UUID that is known to identify such a record.
            #[must_use]
            pub const fn from_uuid(uuid: ::uuid::Uuid) -> Self {
                Self(uuid)
            }

            /// The identifier as a UUID.
            #[must_use]
            pub const fn as_uuid(self) -> ::uuid::Uuid {
                self.0
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                ::std::fmt::Display::fmt(&self.0.as_hyphenated(), formatter)
            }
        }

        impl ::std::str::FromStr for $name {
            type Err = $crate::id::IdError;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                // Only the canonical, hyphenated, lower-case form is an
                // identifier, so that one record has one address.
                match ::uuid::Uuid::try_parse(text) {
                    Ok(uuid) if uuid.as_hyphenated().to_string() == text => Ok(Self(uuid)),
                    _ => Err($crate::id::IdError(text.to_owned())),
                }
            }
        }
    };
}

pub(crate) use uuid_id;
