//! Observations: the events in which somebody stated something about a place.
//!
//! An observation records who stated what, about which place, as of which
//! date and by which method. It is an event, so it is never changed and never
//! replaced by a later one: a later observation is a new event, and what the
//! two say together is worked out in [`crate::condition`].

use std::collections::BTreeMap;

use time::{Date, OffsetDateTime};
use uuid::Uuid;

use crate::id::{self, uuid_id};
use crate::ingest::{ContentFingerprint, ExternalId};
use crate::place::PlaceId;
use crate::provenance::{SourceId, SourceSlug};
use crate::value::{AttributeValue, ValueError};
use crate::vocabulary::{AttributeKey, PlaceKindKey, Vocabulary};

#[cfg(test)]
mod tests;

uuid_id!(
    /// The identifier of an observation.
    ObservationId
);

impl ObservationId {
    /// The identifier of the observation that one record of one imported
    /// file gives. Importing the same file again gives the same observation,
    /// and a changed file gives new ones.
    #[must_use]
    pub fn for_source_record(
        source: &SourceSlug,
        fingerprint: &ContentFingerprint,
        external_id: &ExternalId,
    ) -> Self {
        Self(id::derive(&[
            "observation",
            source.as_str(),
            fingerprint.as_str(),
            external_id.as_str(),
        ]))
    }
}

/// How a statement was established.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Method {
    /// A record in a dataset that a public body published.
    OfficialDataset,
    /// A statement by the party that is responsible for the place.
    OwnerStatement,
    /// Seen in person, at the place.
    OnSite,
    /// Checked at the place by a steward, following the checking procedure.
    StewardCheck,
}

impl Method {
    /// Every method.
    pub const ALL: [Self; 4] = [
        Self::OfficialDataset,
        Self::OwnerStatement,
        Self::OnSite,
        Self::StewardCheck,
    ];

    /// What kind of evidence the method gives.
    #[must_use]
    pub const fn basis(self) -> Basis {
        match self {
            Self::OfficialDataset | Self::OwnerStatement => Basis::Declaration,
            Self::OnSite | Self::StewardCheck => Basis::Sighting,
        }
    }

    /// The name of the method as it is stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OfficialDataset => "official_dataset",
            Self::OwnerStatement => "owner_statement",
            Self::OnSite => "on_site",
            Self::StewardCheck => "steward_check",
        }
    }

    /// Reads a method from its stored name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|method| method.as_str() == name)
    }
}

/// The kind of evidence behind a statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Basis {
    /// A statement of record: somebody declares how the place is. Its date
    /// says when it was declared, not when anybody last looked.
    Declaration,
    /// Somebody was at the place and saw it, on the date of the statement.
    Sighting,
}

/// What the date of an observation means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DateBasis {
    /// The day on which the place was seen.
    Observed,
    /// The day as of which the statement was published. The place may have
    /// been seen long before.
    Published,
}

impl DateBasis {
    /// The name of the basis as it is stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Observed => "observed",
            Self::Published => "published",
        }
    }

    /// Reads a basis from its stored name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "observed" => Some(Self::Observed),
            "published" => Some(Self::Published),
            _ => None,
        }
    }
}

/// Where an observation entered the platform from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Origin {
    /// A record of an imported dataset.
    Dataset {
        /// The source that published the dataset.
        source: SourceId,
    },
}

impl Origin {
    /// The source that is shown as standing behind the observation.
    #[must_use]
    pub const fn source(self) -> SourceId {
        match self {
            Self::Dataset { source } => source,
        }
    }

    /// The unit of independence: observations with the same key are one
    /// voice, however many there are.
    #[must_use]
    pub const fn independence(self) -> Uuid {
        match self {
            Self::Dataset { source } => source.as_uuid(),
        }
    }
}

/// An observation of a place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    /// The identifier of the observation.
    pub id: ObservationId,
    /// The place that it describes.
    pub place: PlaceId,
    /// The date of the statement.
    pub date: Date,
    /// What that date means.
    pub date_basis: DateBasis,
    /// How the statement was established.
    pub method: Method,
    /// Where the observation entered the platform from.
    pub origin: Origin,
    /// When the observation entered the platform.
    pub recorded_at: OffsetDateTime,
    /// What it states: a value for each attribute that it speaks about.
    pub values: BTreeMap<AttributeKey, AttributeValue>,
}

impl Observation {
    /// Checks that the observation states something, and that everything it
    /// states can be said about a place of this kind.
    ///
    /// # Errors
    ///
    /// Returns an [`ObservationError`] that names the first problem found.
    pub fn check(
        &self,
        vocabulary: &Vocabulary,
        kind: &PlaceKindKey,
    ) -> Result<(), ObservationError> {
        if self.values.is_empty() {
            return Err(ObservationError::NoValue);
        }
        for (key, value) in &self.values {
            let attribute =
                vocabulary
                    .attribute(key)
                    .ok_or_else(|| ObservationError::UnknownAttribute {
                        attribute: key.clone(),
                    })?;
            if !attribute.applies_to(kind) {
                return Err(ObservationError::NotApplicable {
                    attribute: key.clone(),
                    kind: kind.clone(),
                });
            }
            attribute
                .check(value)
                .map_err(|error| ObservationError::Value {
                    attribute: key.clone(),
                    error,
                })?;
        }
        Ok(())
    }
}

/// Why an observation cannot be accepted.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ObservationError {
    /// The observation states nothing.
    #[error("the observation states no value")]
    NoValue,
    /// The vocabulary does not define the attribute.
    #[error("the vocabulary has no attribute `{attribute}`")]
    UnknownAttribute {
        /// The attribute that is not defined.
        attribute: AttributeKey,
    },
    /// The attribute cannot describe a place of this kind.
    #[error("the attribute `{attribute}` does not describe a place of kind `{kind}`")]
    NotApplicable {
        /// The attribute that does not apply.
        attribute: AttributeKey,
        /// The kind of the place.
        kind: PlaceKindKey,
    },
    /// The value is not acceptable for its attribute.
    #[error("the value of `{attribute}`: {error}")]
    Value {
        /// The attribute whose value was refused.
        attribute: AttributeKey,
        /// What is wrong with the value.
        error: ValueError,
    },
}
