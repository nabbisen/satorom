//! Ingest: turning the records of a published dataset into places and
//! observations.
//!
//! Reading a file is the work of an adapter outside this crate. What an
//! adapter extracts from each record is handed over here as plain
//! [`RecordFacts`], and [`Batch::assemble`] applies the rules that hold for
//! every dataset: identifiers are derived from public names, so that the same
//! file under the same manifest always gives the same places and
//! observations; every value is checked
//! against the vocabulary; and a record that cannot be accepted is set aside
//! with its reason instead of being repaired by guessing.

use std::collections::{BTreeMap, HashSet};
use std::fmt;

use time::{Date, OffsetDateTime};

use crate::area::Area;
use crate::geo::LonLat;
use crate::id::{self, uuid_id};
use crate::observation::{DateBasis, Method, Observation, ObservationError, ObservationId, Origin};
use crate::place::{Address, Place, PlaceId, PlaceName, Whereabouts};
use crate::provenance::{Source, SourceSlug};
use crate::text::{TextError, clean_line};
use crate::value::AttributeValue;
use crate::vocabulary::{AttributeKey, PlaceKindKey, Vocabulary};

#[cfg(test)]
mod tests;

/// The fingerprint of the content of an imported file: its SHA-256 digest,
/// written as 64 lower-case hexadecimal digits.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ContentFingerprint(String);

impl ContentFingerprint {
    /// Reads a fingerprint from its hexadecimal form.
    ///
    /// # Errors
    ///
    /// Returns [`IngestError::Fingerprint`] when the text is not 64 lower-case
    /// hexadecimal digits.
    pub fn from_hex(text: &str) -> Result<Self, IngestError> {
        let is_hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        if text.len() == 64 && text.bytes().all(is_hex) {
            Ok(Self(text.to_owned()))
        } else {
            Err(IngestError::Fingerprint)
        }
    }

    /// The fingerprint as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ContentFingerprint {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// The identifier that a source gives to one of its records.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExternalId(String);

impl ExternalId {
    /// The longest identifier that is accepted, in characters.
    pub const MAX_CHARS: usize = 100;

    /// Cleans the text and makes an identifier of it.
    ///
    /// # Errors
    ///
    /// Returns a [`TextError`] when the text is blank or longer than
    /// [`Self::MAX_CHARS`].
    pub fn new(text: &str) -> Result<Self, TextError> {
        clean_line(text, Self::MAX_CHARS).map(Self)
    }

    /// The identifier as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ExternalId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

uuid_id!(
    /// The identifier of a batch: one file of one source, as one manifest
    /// describes it.
    BatchId
);

impl BatchId {
    /// The identifier of the batch that one file of one source gives under
    /// one manifest.
    ///
    /// The same file under the same manifest is the same batch, however
    /// often it is read in. Under another manifest it is another batch: a
    /// later date, or a corrected credit line, is a new statement about the
    /// file, and it has to be able to speak for the source.
    #[must_use]
    pub fn for_import(
        source: &SourceSlug,
        file: &ContentFingerprint,
        manifest: &ContentFingerprint,
    ) -> Self {
        Self(id::derive(&[
            "batch",
            source.as_str(),
            file.as_str(),
            manifest.as_str(),
        ]))
    }
}

/// What an adapter extracted from one record of a dataset.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordFacts {
    /// The number of the record in its file, counted from one.
    pub record: u64,
    /// The identifier that the source gives to the record.
    pub external_id: ExternalId,
    /// The kind of place that the record describes.
    pub kind: PlaceKindKey,
    /// The name of the place.
    pub name: PlaceName,
    /// The local government area in which the place lies, when stated.
    pub area: Option<Area>,
    /// The address of the place, when stated.
    pub address: Option<Address>,
    /// Where at the address the place is found, when stated.
    pub whereabouts: Option<Whereabouts>,
    /// The position of the place, when stated.
    pub location: Option<LonLat>,
    /// What the record states about the place. It may be empty: a place
    /// about which nothing is known is still a place.
    pub values: BTreeMap<AttributeKey, AttributeValue>,
}

/// A record that was not accepted, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    /// The number of the record in its file, counted from one.
    pub record: u64,
    /// Why it was not accepted.
    pub reason: RejectionReason,
}

/// Why a record was not accepted.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RejectionReason {
    /// A field that every record needs is empty or absent.
    #[error("the field `{field}` is missing")]
    Missing {
        /// The field as the source names it.
        field: String,
    },
    /// A field has a value that cannot be read.
    #[error("the field `{field}` cannot be read: {problem}")]
    Invalid {
        /// The field as the source names it.
        field: String,
        /// What is wrong with the value.
        problem: String,
    },
    /// A cell of the record holds a line break. A record lies on one line:
    /// a quotation mark that is not closed would otherwise take the records
    /// after it into one cell.
    #[error("it covers lines {first} to {last} of the file, with a line break inside a cell")]
    LineBreak {
        /// The first line of the file that the record covers.
        first: u64,
        /// The last line of the file that the record covers.
        last: u64,
    },
    /// The record has another number of cells than the header row.
    #[error("it has {found} cells and the header row has {expected}")]
    CellCount {
        /// The number of cells of the record.
        found: usize,
        /// The number of cells of the header row.
        expected: usize,
    },
    /// An earlier record of the same file has the same identifier.
    #[error("the identifier `{0}` was already used by an earlier record")]
    DuplicateId(ExternalId),
    /// The vocabulary does not define the kind of place.
    #[error("the vocabulary has no place kind `{0}`")]
    UnknownPlaceKind(PlaceKindKey),
    /// What the record states does not fit the vocabulary.
    #[error(transparent)]
    Observation(#[from] ObservationError),
}

/// What identifies one file of one source, as one manifest describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchHeader {
    /// The source that published the file.
    pub source: Source,
    /// The fingerprint of the content of the file.
    pub fingerprint: ContentFingerprint,
    /// The fingerprint of what the operator stated about the file: its
    /// manifest. The same file under another manifest is another batch.
    pub manifest: ContentFingerprint,
    /// The date as of which the source stated what the file says: its date of
    /// publication or of last update. It is not the day of the import.
    pub as_of: Date,
    /// When the file was read into the platform.
    pub recorded_at: OffsetDateTime,
}

/// One file of one source, read into places and observations.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    /// The identifier of the batch.
    pub id: BatchId,
    /// What identifies the file.
    pub header: BatchHeader,
    /// The areas that the records name, in the order of their codes.
    pub areas: Vec<Area>,
    /// The places that the records describe, in the order of the file.
    pub places: Vec<Place>,
    /// What the records state: at most one observation for each place.
    pub observations: Vec<Observation>,
    /// The records that were not accepted, in the order of the file.
    pub rejections: Vec<Rejection>,
}

impl Batch {
    /// Makes places and observations of the records of one file.
    ///
    /// `rejections` are the records that the adapter itself could not read;
    /// the records that are refused here are added to them.
    #[must_use]
    pub fn assemble(
        vocabulary: &Vocabulary,
        header: BatchHeader,
        records: Vec<RecordFacts>,
        mut rejections: Vec<Rejection>,
    ) -> Self {
        let slug = header.source.slug();
        let id = BatchId::for_import(slug, &header.fingerprint, &header.manifest);
        let origin = Origin::Dataset {
            source: header.source.id(),
        };
        let mut seen = HashSet::with_capacity(records.len());
        let mut areas = BTreeMap::new();
        let mut places = Vec::with_capacity(records.len());
        let mut observations = Vec::with_capacity(records.len());

        for facts in records {
            let record = facts.record;
            let mut reject = |reason| rejections.push(Rejection { record, reason });

            if !vocabulary.has_place_kind(&facts.kind) {
                reject(RejectionReason::UnknownPlaceKind(facts.kind));
                continue;
            }
            if seen.contains(&facts.external_id) {
                reject(RejectionReason::DuplicateId(facts.external_id));
                continue;
            }

            let place = PlaceId::for_source_record(slug, &facts.external_id);
            let observation = (!facts.values.is_empty()).then(|| Observation {
                id: ObservationId::for_batch_record(id, &facts.external_id),
                place,
                date: header.as_of,
                date_basis: DateBasis::Published,
                method: Method::OfficialDataset,
                origin,
                recorded_at: header.recorded_at,
                values: facts.values,
            });
            if let Some(observation) = &observation
                && let Err(error) = observation.check(vocabulary, &facts.kind)
            {
                reject(RejectionReason::Observation(error));
                continue;
            }

            seen.insert(facts.external_id.clone());
            if let Some(area) = &facts.area {
                // The first name that a file gives to a code is kept.
                areas
                    .entry(area.code.clone())
                    .or_insert_with(|| area.clone());
            }
            places.push(Place {
                id: place,
                external_id: Some(facts.external_id),
                kind: facts.kind,
                name: facts.name,
                area: facts.area.map(|area| area.code),
                address: facts.address,
                whereabouts: facts.whereabouts,
                location: facts.location,
                source: header.source.id(),
            });
            observations.extend(observation);
        }

        rejections.sort_by_key(|rejection| rejection.record);
        Self {
            id,
            header,
            areas: areas.into_values().collect(),
            places,
            observations,
            rejections,
        }
    }
}

/// Why something could not be taken in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum IngestError {
    /// The text is not a SHA-256 digest in lower-case hexadecimal digits.
    #[error("a content fingerprint is 64 lower-case hexadecimal digits")]
    Fingerprint,
}
