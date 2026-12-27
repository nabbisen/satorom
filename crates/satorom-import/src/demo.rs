//! Demonstration data: two invented municipalities and their public toilets.
//!
//! The data lets the platform be shown and tested without the data of any
//! real place. Everything in it is made up, and it says so wherever it is
//! credited. The positions lie in the open sea, so that nobody is sent to a
//! real place by a map.
//!
//! The files are complete examples of the public-toilets layout, and of the
//! manifest that belongs to each data file.

use satorom_domain::ingest::Batch;
use satorom_domain::vocabulary::Vocabulary;
use time::{Date, Duration, OffsetDateTime};

use crate::{ImportError, Manifest, ManifestError, import};

#[cfg(test)]
mod tests;

/// The data file and the manifest of the invented city.
const CITY: (&[u8], &str) = (
    include_bytes!("../demo/999997_public_toilet.csv"),
    include_str!("../demo/999997_public_toilet.toml"),
);

/// The data file and the manifest of the invented town.
const TOWN: (&[u8], &str) = (
    include_bytes!("../demo/999989_public_toilet.csv"),
    include_str!("../demo/999989_public_toilet.toml"),
);

/// How long before the demonstration the city is said to have published:
/// recently, so that its statements are current.
const CITY_AGE: Duration = Duration::days(30);

/// How long before the demonstration the town is said to have published:
/// long enough ago for its statements to have gone out of date.
const TOWN_AGE: Duration = Duration::days(500);

/// Reads the demonstration data as if it were imported now.
///
/// The dates of the two datasets are set relative to `today`, so that a
/// demonstration always shows both current information and information that
/// has gone out of date.
///
/// # Errors
///
/// Returns a [`DemoError`] when the built-in files cannot be read. The tests
/// of this crate fail in that case, so a released program never meets it.
pub fn batches(
    vocabulary: &Vocabulary,
    today: Date,
    recorded_at: OffsetDateTime,
) -> Result<Vec<Batch>, DemoError> {
    [(CITY, CITY_AGE), (TOWN, TOWN_AGE)]
        .into_iter()
        .map(|((bytes, manifest), age)| {
            let manifest = Manifest {
                as_of: today.saturating_sub(age),
                ..Manifest::parse(manifest)?
            };
            Ok(import(vocabulary, &manifest, bytes, recorded_at)?.batch)
        })
        .collect()
}

/// Why the demonstration data could not be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DemoError {
    /// A built-in manifest is not valid.
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    /// A built-in data file cannot be read.
    #[error(transparent)]
    Import(#[from] ImportError),
}
