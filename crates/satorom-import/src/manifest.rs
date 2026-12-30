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
//! license = "CC-BY-4.0"
//! attribution = "見本市「公衆トイレ一覧」（CC BY 4.0）を加工して作成"
//! url = "https://example.org/opendata/public-toilets"
//!
//! [dataset]
//! layout = "public-toilets"
//! as_of = "2026-10-01"
//! ```
//!
//! The manifest is where the duties of a license are met: the credit line is
//! written as the terms of the publisher ask, and it is shown wherever the
//! data is shown.

use satorom_domain::area::{Area, AreaCodeError, LocalGovernmentCode};
use satorom_domain::ingest::{ContentFingerprint, IngestError};
use satorom_domain::provenance::{HttpUrl, Source, SourceError, SourceFacts, SourceKind};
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
        let syntax = |error: toml::de::Error| ManifestError::Syntax(error.to_string());
        // The format is read first and by itself: a file of another format is
        // refused for that, whatever else it holds.
        let RawFormat { format } = toml::from_str(text).map_err(syntax)?;
        if format != FORMAT {
            return Err(ManifestError::UnsupportedFormat { found: format });
        }
        let raw: RawManifest = toml::from_str(text).map_err(syntax)?;
        let source = Source::new(SourceFacts {
            slug: &raw.source.slug,
            kind: SourceKind::PublicDataset,
            title: &raw.source.title,
            publisher: &raw.source.publisher,
            license: &raw.source.license,
            attribution: &raw.source.attribution,
            url: raw.source.url.as_deref(),
        })?;
        let layout = Layout::from_name(&raw.dataset.layout)
            .ok_or_else(|| ManifestError::UnknownLayout(raw.dataset.layout.clone()))?;
        let toml::Value::String(written) = &raw.dataset.as_of else {
            return Err(ManifestError::DateNotQuoted);
        };
        let as_of = Date::parse(written, format_description!("[year]-[month]-[day]"))
            .map_err(|_| ManifestError::Date(written.clone()))?;
        let default_area = match (raw.dataset.area_code, raw.dataset.area_name) {
            (None, None) => None,
            (Some(code), Some(name)) => {
                let code = LocalGovernmentCode::parse(&code)?;
                if code.is_prefecture() {
                    return Err(ManifestError::PrefectureAsArea);
                }
                let name =
                    clean_line(&name, AREA_NAME_MAX_CHARS).map_err(ManifestError::AreaName)?;
                Some(Area { code, name })
            }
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

impl Manifest {
    /// The fingerprint of what the manifest states.
    ///
    /// It is made from what was read, not from the bytes of the file, so
    /// that spacing and comments do not count. Two manifests that state the
    /// same have the same fingerprint, and a manifest that states anything
    /// else, a later date or a corrected credit line among it, has another.
    /// With the fingerprint of the data file it names the batch.
    ///
    /// # Errors
    ///
    /// Returns an [`IngestError`] when the digest cannot be written as a
    /// fingerprint, which does not happen.
    pub fn fingerprint(&self) -> Result<ContentFingerprint, IngestError> {
        let as_of = self.as_of.to_string();
        let area = self.default_area.as_ref();
        // Text that was read from a manifest holds no control character,
        // so the separator cannot be part of a statement.
        let stated = [
            "manifest",
            self.source.slug().as_str(),
            self.source.title(),
            self.source.publisher(),
            self.source.license().code,
            self.source.attribution(),
            self.source.url().map_or("", HttpUrl::as_str),
            self.layout.as_str(),
            as_of.as_str(),
            area.map_or("", |area| area.code.as_str()),
            area.map_or("", |area| area.name.as_str()),
        ]
        .join("\u{1f}");
        crate::fingerprint(stated.as_bytes())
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
    /// The date is written as a date of the file's own language, or as a
    /// number, and not as text.
    #[error("`as_of` is written in quotation marks, as in `as_of = \"2026-10-01\"`")]
    DateNotQuoted,
    /// The default area names a whole prefecture, which says too little.
    #[error(
        "the default area is a whole prefecture, which is no area: \
         leave `area_code` and `area_name` out, and the rows say where each place lies"
    )]
    PrefectureAsArea,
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

/// What says how the rest of a manifest is to be read.
#[derive(Deserialize)]
struct RawFormat {
    format: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawManifest {
    /// Read by itself, before the rest.
    #[serde(rename = "format")]
    _format: u32,
    source: RawSource,
    dataset: RawDataset,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSource {
    slug: String,
    title: String,
    publisher: String,
    license: String,
    attribution: String,
    url: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDataset {
    layout: String,
    /// Any value, so that a date without quotation marks gets an answer in
    /// words of the manifest.
    as_of: toml::Value,
    area_code: Option<String>,
    area_name: Option<String>,
}
