//! Places: the lasting things in the world that can be observed.
//!
//! A place is public by nature: a toilet in a park, the entrance of a
//! station, a stretch of sidewalk. A person's home is never a place. What
//! is known about the state of a place is not kept here but in the
//! observations that refer to it.

use crate::area::LocalGovernmentCode;
use crate::geo::LonLat;
use crate::id::{self, uuid_id};
use crate::ingest::ExternalId;
use crate::provenance::{SourceId, SourceSlug};
use crate::text::{TextError, clean_line, clean_optional_line};
use crate::vocabulary::PlaceKindKey;

#[cfg(test)]
mod tests;

uuid_id!(
    /// The identifier of a place.
    PlaceId
);

impl PlaceId {
    /// The identifier of the place that one record of a dataset describes.
    ///
    /// The same record of the same source always gives the same place, so
    /// that a dataset can be imported again without the addresses of its
    /// places changing.
    #[must_use]
    pub fn for_source_record(source: &SourceSlug, external_id: &ExternalId) -> Self {
        Self(id::derive(&[
            "place",
            source.as_str(),
            external_id.as_str(),
        ]))
    }
}

/// The name of a place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceName {
    ja: String,
    kana: Option<String>,
    en: Option<String>,
}

impl PlaceName {
    /// The longest name that is accepted, in characters.
    pub const MAX_CHARS: usize = 120;

    /// Makes a name from its Japanese form, its reading in kana and its
    /// English form. The text is cleaned; a blank reading or English form is
    /// taken as absent.
    ///
    /// # Errors
    ///
    /// Returns a [`TextError`] when the Japanese form is blank or a form is
    /// longer than [`Self::MAX_CHARS`].
    pub fn new(ja: &str, kana: Option<&str>, en: Option<&str>) -> Result<Self, TextError> {
        let optional = |text: Option<&str>| match text {
            Some(text) => clean_optional_line(text, Self::MAX_CHARS),
            None => Ok(None),
        };
        Ok(Self {
            ja: clean_line(ja, Self::MAX_CHARS)?,
            kana: optional(kana)?,
            en: optional(en)?,
        })
    }

    /// The name in Japanese.
    #[must_use]
    pub fn ja(&self) -> &str {
        &self.ja
    }

    /// The reading of the Japanese name in kana, when the source gave one.
    #[must_use]
    pub fn kana(&self) -> Option<&str> {
        self.kana.as_deref()
    }

    /// The name in English, when the source gave one.
    #[must_use]
    pub fn en(&self) -> Option<&str> {
        self.en.as_deref()
    }

    /// The text by which names are put in order: the reading when there is
    /// one, because Japanese names sort by their reading, else the name.
    #[must_use]
    pub fn sort_key(&self) -> &str {
        self.kana.as_deref().unwrap_or(&self.ja)
    }
}

/// The address of a place as one line of text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address(String);

impl Address {
    /// The longest address that is accepted, in characters.
    pub const MAX_CHARS: usize = 200;

    /// Cleans the text and makes an address of it.
    ///
    /// # Errors
    ///
    /// Returns a [`TextError`] when the text is blank or longer than
    /// [`Self::MAX_CHARS`].
    pub fn new(text: &str) -> Result<Self, TextError> {
        clean_line(text, Self::MAX_CHARS).map(Self)
    }

    /// The address as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where at its address a place is found, in the words of its source: "next
/// to the staff room on the ticket gate floor".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Whereabouts(String);

impl Whereabouts {
    /// The longest description that is accepted, in characters.
    pub const MAX_CHARS: usize = 200;

    /// Cleans the text and makes a description of it.
    ///
    /// # Errors
    ///
    /// Returns a [`TextError`] when the text is blank or longer than
    /// [`Self::MAX_CHARS`].
    pub fn new(text: &str) -> Result<Self, TextError> {
        clean_line(text, Self::MAX_CHARS).map(Self)
    }

    /// The description as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A place.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// The identifier of the place.
    pub id: PlaceId,
    /// The identifier that the publisher gave the record, when the place was
    /// read from one. It is kept so that a publisher can be told exactly
    /// which record is meant.
    pub external_id: Option<ExternalId>,
    /// What kind of place it is.
    pub kind: PlaceKindKey,
    /// Its name.
    pub name: PlaceName,
    /// The local government area in which it lies, when known.
    pub area: Option<LocalGovernmentCode>,
    /// Its address, when known.
    pub address: Option<Address>,
    /// Where at the address it is found, when the source says so.
    pub whereabouts: Option<Whereabouts>,
    /// Its position, when known.
    pub location: Option<LonLat>,
    /// The source of this description: its name, address and position are
    /// shown with the credit and under the license of that source.
    pub source: SourceId,
}
