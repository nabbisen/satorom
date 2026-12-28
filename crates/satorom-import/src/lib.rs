//! Reading published open datasets into satorom.
//!
//! A dataset arrives as two files: the data file as its publisher made it,
//! and a [`manifest`] in which the operator states who published it, under
//! which license, and as of which date. [`import`] reads both into a
//! [`Batch`] of places and observations. It performs no input or output of
//! its own: the caller reads the files and decides what happens to the batch.
//!
//! The steps, each in its own module:
//!
//! 1. [`decode`] finds out the encoding and turns bytes into text;
//! 2. a layout adapter, such as [`public_toilets`], reads the columns;
//! 3. the rules of the domain make places and observations of the records.

use satorom_domain::ingest::{Batch, BatchHeader, ContentFingerprint, IngestError};
use satorom_domain::vocabulary::Vocabulary;
use sha2::{Digest, Sha256};
use time::{Duration, OffsetDateTime};

pub mod decode;
pub mod demo;
pub mod manifest;
pub mod public_toilets;

#[cfg(test)]
mod tests;

pub use decode::{DecodeError, Encoding};
pub use manifest::{Layout, Manifest, ManifestError};
pub use public_toilets::LayoutError;

/// The largest data file that is read, in bytes.
///
/// The lists that municipalities publish are a few hundred kilobytes at
/// most. The limit keeps a wrong file from being read into memory whole.
pub const MAX_BYTES: usize = 64 * 1024 * 1024;

/// A data file that was read.
#[derive(Debug, Clone, PartialEq)]
pub struct Imported {
    /// The places and observations that the file gives, and the records
    /// that were set aside.
    pub batch: Batch,
    /// The encoding in which the file was found to be written.
    pub encoding: Encoding,
}

/// Reads a data file as its manifest describes it.
///
/// `recorded_at` is the time of the import. The observations are dated by
/// the manifest, not by this time.
///
/// # Errors
///
/// Returns an [`ImportError`] when the file as a whole cannot be read.
/// Single records that cannot be read do not fail the import: they are
/// listed in the batch with their reasons.
pub fn import(
    vocabulary: &Vocabulary,
    manifest: &Manifest,
    bytes: &[u8],
    recorded_at: OffsetDateTime,
) -> Result<Imported, ImportError> {
    if bytes.len() > MAX_BYTES {
        return Err(ImportError::TooLarge { bytes: bytes.len() });
    }
    // A day of slack: the date of the manifest is a Japanese calendar date,
    // which is ahead of the UTC date for nine hours of every day.
    if manifest.as_of > recorded_at.date().saturating_add(Duration::days(1)) {
        return Err(ImportError::DateInFuture);
    }
    let (text, encoding) = decode::decode(bytes)?;
    let (records, rejections) = match manifest.layout {
        Layout::PublicToilets => public_toilets::read(&text, manifest.default_area.as_ref())?,
    };
    let header = BatchHeader {
        source: manifest.source.clone(),
        fingerprint: fingerprint(bytes)?,
        manifest: manifest.fingerprint()?,
        as_of: manifest.as_of,
        recorded_at,
    };
    Ok(Imported {
        batch: Batch::assemble(vocabulary, header, records, rejections),
        encoding,
    })
}

/// The SHA-256 digest of the bytes of a file.
pub(crate) fn fingerprint(bytes: &[u8]) -> Result<ContentFingerprint, IngestError> {
    use std::fmt::Write as _;

    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest.as_slice() {
        // Writing to a `String` cannot fail.
        let _ = write!(hex, "{byte:02x}");
    }
    ContentFingerprint::from_hex(&hex)
}

/// Why a data file could not be read at all.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ImportError {
    /// The file is larger than [`MAX_BYTES`].
    #[error("the file has {bytes} bytes, more than the {MAX_BYTES} that are read")]
    TooLarge {
        /// The size of the file.
        bytes: usize,
    },
    /// The manifest dates the dataset later than the day of the import.
    #[error("the manifest dates the dataset in the future")]
    DateInFuture,
    /// The bytes of the file cannot be turned into text.
    #[error(transparent)]
    Decode(#[from] DecodeError),
    /// The file does not have the layout that the manifest names.
    #[error(transparent)]
    Layout(#[from] LayoutError),
    /// A fingerprint, of the file or of its manifest, could not be made.
    #[error(transparent)]
    Fingerprint(#[from] IngestError),
}
