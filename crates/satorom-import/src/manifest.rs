//! Source manifests: what an operator states about a dataset before it is
//! taken in.
//!
//! A data file does not say who published it or under which terms. The
//! operator who obtained the file writes that down in a manifest, a small
//! TOML file that is kept beside it:
//!
//! ```toml
//! format = 1
//!
//! [source]
//! slug = "mihon-city-public-toilets"
//! title = "公衆トイレ一覧"
//! publisher = "見本市"
//! licence = "CC-BY-4.0"
//! attribution = "見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成"
//! url = "https://example.org/opendata/public-toilets"
//!
//! [dataset]
//! layout = "public-toilets"
//! as_of = "2026-10-01"
//! ```
//!
//! The manifest is where the duties of a licence are met: the credit line is
//! written as the terms of the publisher ask, and it is shown wherever the
//! data is shown.

use satorom_domain::area::{Area, AreaCodeError, LocalGovernmentCode};
use satorom_domain::provenance::{Source, SourceError, SourceFacts, SourceKind};
use satorom_domain::text::{TextError, clean_line};
use serde::Deserialize;
use time::Date;
use time::macros::format_description;

#[cfg(test)]
mod tests;

/// The only format of the manifest that this version reads.
const FORMAT: u32 = 1;

/// The arrangement of the columns of a data file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Layout {
    /// The list of public toilets (公衆トイレ一覧) of the standard open
    /// dataset for local governments (自治体標準オープンデータセット), and of
    /// its predecessor, the recommended dataset (推奨データセット).
    PublicToilets,
}

impl Layout {
    /// The name of the layout as a manifest writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PublicToilets => "public-toilets",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        match name {
            "public-toilets" => Some(Self::PublicToilets),
            _ => None,
        }
    }
}

/// What an operator states about one data file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// The source that published the file.
    pub source: Source,
    /// The arrangement of its columns.
    pub layout: Layout,
    /// The date as of which the source stated what the file says: its date
    /// of publication or of last update.
    pub as_of: Date,
    /// The area of every record that does not name its own, for a file that
    /// covers a single municipality and does not repeat it in each row.
    pub default_area: Option<Area>,
}

impl Manifest {
    /// Reads a manifest from its text.
    ///
    /// # Errors
    ///
    /// Returns a [`ManifestError`] that names the first problem found.
    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        let raw: RawManifest =
            toml::from_str(text).map_err(|error| ManifestError::Syntax(error.to_string()))?;
        if raw.format != FORMAT {
            return Err(ManifestError::UnsupportedFormat { found: raw.format });
        }
        let source = Source::new(SourceFacts {
            slug: &raw.source.slug,
            kind: SourceKind::PublicDataset,
            title: &raw.source.title,
            publisher: &raw.source.publisher,
            licence: &raw.source.licence,
            attribution: &raw.source.attribution,
            url: raw.source.url.as_deref(),
        })?;
        let layout = Layout::from_name(&raw.dataset.layout)
            .ok_or_else(|| ManifestError::UnknownLayout(raw.dataset.layout.clone()))?;
        let as_of = Date::parse(
            &raw.dataset.as_of,
            format_description!("[year]-[month]-[day]"),
        )
        .map_err(|_| ManifestError::Date(raw.dataset.as_of.clone()))?;
        let default_area = match (raw.dataset.area_code, raw.dataset.area_name) {
            (None, None) => None,
            (Some(code), Some(name)) => Some(Area {
                code: LocalGovernmentCode::parse(&code)?,
                name: clean_line(&name, AREA_NAME_MAX_CHARS).map_err(ManifestError::AreaName)?,
            }),
            _ => return Err(ManifestError::HalfAnArea),
        };
        Ok(Self {
            source,
            layout,
            as_of,
            default_area,
        })
    }
}

/// The longest name of an area that is accepted, in characters.
pub(crate) const AREA_NAME_MAX_CHARS: usize = 60;

/// Why a manifest was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ManifestError {
    /// The file is not TOML of the expected shape.
    #[error("the manifest cannot be read: {0}")]
    Syntax(String),
    /// The file declares a format that this version does not read.
    #[error("manifest format {found} is not supported")]
    UnsupportedFormat {
        /// The format that the file declares.
        found: u32,
    },
    /// The description of the source is not acceptable.
    #[error(transparent)]
    Source(#[from] SourceError),
    /// The layout is not one that this version reads.
    #[error("`{0}` is not a layout that this version reads")]
    UnknownLayout(String),
    /// The date is not a calendar date of the form `2026-10-01`.
    #[error("`{0}` is not a date of the form 2026-10-01")]
    Date(String),
    /// The code of the default area is not acceptable.
    #[error("the default area: {0}")]
    AreaCode(#[from] AreaCodeError),
    /// The name of the default area is not acceptable.
    #[error("the name of the default area: {0}")]
    AreaName(TextError),
    /// Only one of the code and the name of the default area is given.
    #[error("the default area needs both `area_code` and `area_name`")]
    HalfAnArea,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    format: u32,
    source: RawSource,
    dataset: RawDataset,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSource {
    slug: String,
    title: String,
    publisher: String,
    licence: String,
    attribution: String,
    url: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDataset {
    layout: String,
    as_of: String,
    area_code: Option<String>,
    area_name: Option<String>,
}
