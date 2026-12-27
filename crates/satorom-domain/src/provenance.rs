//! Provenance: where a statement comes from, and on which terms it may be reused.
//!
//! Every observation names its source. A source is accountable for what it
//! states, it is the unit by which independent confirmations are counted,
//! and it carries the licence and the credit that the platform must show
//! wherever the statement appears. Licences are never merged: a record keeps
//! the terms of its origin.

use std::fmt;

use crate::id::{self, uuid_id};
use crate::text::{TextError, clean_line};

#[cfg(test)]
mod tests;

uuid_id!(
    /// The identifier of a source.
    SourceId
);

impl SourceId {
    /// The identifier of the source with this slug. A slug always gives the
    /// same identifier, on every installation.
    #[must_use]
    pub fn for_slug(slug: &SourceSlug) -> Self {
        Self(id::derive(&["source", slug.as_str()]))
    }
}

/// The stable, readable key of a source, such as `mihon-city-public-toilets`.
///
/// Lower-case ASCII letters and digits in groups joined by single hyphens.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourceSlug(String);

impl SourceSlug {
    /// The longest slug that is accepted, in bytes.
    pub const MAX_LENGTH: usize = 80;

    /// Checks the form of the text and makes a slug of it.
    ///
    /// # Errors
    ///
    /// Returns [`SourceError::Slug`] when the text does not have the form of
    /// a slug.
    pub fn new(text: &str) -> Result<Self, SourceError> {
        let group = |group: &str| {
            !group.is_empty()
                && group
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        };
        if text.len() <= Self::MAX_LENGTH && text.split('-').all(group) {
            Ok(Self(text.to_owned()))
        } else {
            Err(SourceError::Slug(text.to_owned()))
        }
    }

    /// The slug as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SourceSlug {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// What kind of source stands behind a statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SourceKind {
    /// A dataset that a public body published as open data.
    PublicDataset,
}

impl SourceKind {
    /// The name of the kind as it is stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PublicDataset => "public_dataset",
        }
    }

    /// Reads a kind from its stored name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "public_dataset" => Some(Self::PublicDataset),
            _ => None,
        }
    }
}

/// A licence under which a source publishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Licence {
    /// The short code by which sources name the licence.
    pub code: &'static str,
    /// The name of the licence.
    pub name: &'static str,
    /// Where the text of the licence is published.
    pub url: &'static str,
}

/// The licences that the platform knows how to honour.
///
/// A source under any other terms cannot be imported until its terms have
/// been read and the licence added here. A licence that asks for sharing
/// alike, such as the Open Database License, is not among them: the platform
/// cannot yet keep such data apart in what it publishes.
pub const LICENCES: [Licence; 5] = [
    Licence {
        code: "Apache-2.0",
        name: "Apache License 2.0",
        url: "https://www.apache.org/licenses/LICENSE-2.0",
    },
    Licence {
        code: "CC-BY-4.0",
        name: "Creative Commons Attribution 4.0 International",
        url: "https://creativecommons.org/licenses/by/4.0/",
    },
    Licence {
        code: "CC-BY-2.1-JP",
        name: "Creative Commons Attribution 2.1 Japan",
        url: "https://creativecommons.org/licenses/by/2.1/jp/",
    },
    Licence {
        code: "CC0-1.0",
        name: "Creative Commons Zero 1.0 Universal",
        url: "https://creativecommons.org/publicdomain/zero/1.0/",
    },
    Licence {
        code: "PDL-1.0",
        name: "Public Data License (Version 1.0)",
        url: "https://www.digital.go.jp/resources/open_data/public_data_license_v1.0",
    },
];

impl Licence {
    /// Codes of well-known licences that ask for sharing alike. A source
    /// under one of them is refused with that reason, so that nobody takes
    /// the refusal for a mistake in the manifest.
    pub const SHARE_ALIKE: [&'static str; 3] = ["CC-BY-SA-2.1-JP", "CC-BY-SA-4.0", "ODbL-1.0"];

    /// The licence with this code, if the platform knows it.
    #[must_use]
    pub fn by_code(code: &str) -> Option<&'static Self> {
        LICENCES.iter().find(|licence| licence.code == code)
    }

    /// The codes of the licences that are accepted, for a message.
    fn accepted_codes() -> String {
        LICENCES.map(|licence| licence.code).join(", ")
    }
}

/// The address of a web page: `https://` or `http://` and nothing that could
/// be mistaken for markup.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HttpUrl(String);

impl HttpUrl {
    /// The longest address that is accepted, in bytes.
    pub const MAX_LENGTH: usize = 500;

    /// Checks the text and makes an address of it.
    ///
    /// # Errors
    ///
    /// Returns [`SourceError::Url`] when the text is not a plain web address.
    pub fn new(text: &str) -> Result<Self, SourceError> {
        let rest = text
            .strip_prefix("https://")
            .or_else(|| text.strip_prefix("http://"));
        let plain = |byte: u8| byte.is_ascii_graphic() && !b"\"'<>\\^`{|}".contains(&byte);
        match rest {
            Some(rest)
                if !rest.is_empty()
                    && text.len() <= Self::MAX_LENGTH
                    && text.bytes().all(plain) =>
            {
                Ok(Self(text.to_owned()))
            }
            _ => Err(SourceError::Url(text.to_owned())),
        }
    }

    /// The address as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A source of statements about places.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    id: SourceId,
    slug: SourceSlug,
    kind: SourceKind,
    title: String,
    publisher: String,
    licence: &'static Licence,
    attribution: String,
    url: Option<HttpUrl>,
}

/// What describes a source before it is checked.
#[derive(Debug, Clone, Copy)]
pub struct SourceFacts<'a> {
    /// The stable key of the source.
    pub slug: &'a str,
    /// What kind of source it is.
    pub kind: SourceKind,
    /// The title of the dataset or collection.
    pub title: &'a str,
    /// Who publishes it and answers for it.
    pub publisher: &'a str,
    /// The code of its licence.
    pub licence: &'a str,
    /// The credit that its terms require wherever it is shown.
    pub attribution: &'a str,
    /// Where it is published, when it has a page.
    pub url: Option<&'a str>,
}

impl Source {
    /// The longest title or publisher name that is accepted, in characters.
    pub const MAX_NAME_CHARS: usize = 200;
    /// The longest credit line that is accepted, in characters.
    pub const MAX_ATTRIBUTION_CHARS: usize = 500;

    /// Checks the description of a source and makes a source of it.
    ///
    /// # Errors
    ///
    /// Returns a [`SourceError`] that names the first part that was refused.
    pub fn new(facts: SourceFacts<'_>) -> Result<Self, SourceError> {
        let slug = SourceSlug::new(facts.slug)?;
        let line = |field, text, max| {
            clean_line(text, max).map_err(|error| SourceError::Text { field, error })
        };
        Ok(Self {
            id: SourceId::for_slug(&slug),
            slug,
            kind: facts.kind,
            title: line("title", facts.title, Self::MAX_NAME_CHARS)?,
            publisher: line("publisher", facts.publisher, Self::MAX_NAME_CHARS)?,
            licence: Licence::by_code(facts.licence).ok_or_else(|| {
                if Licence::SHARE_ALIKE.contains(&facts.licence) {
                    SourceError::ShareAlikeLicence(facts.licence.to_owned())
                } else {
                    SourceError::UnknownLicence(facts.licence.to_owned())
                }
            })?,
            attribution: line(
                "attribution",
                facts.attribution,
                Self::MAX_ATTRIBUTION_CHARS,
            )?,
            url: facts.url.map(HttpUrl::new).transpose()?,
        })
    }

    /// The identifier of the source.
    #[must_use]
    pub const fn id(&self) -> SourceId {
        self.id
    }

    /// The stable key of the source.
    #[must_use]
    pub const fn slug(&self) -> &SourceSlug {
        &self.slug
    }

    /// What kind of source it is.
    #[must_use]
    pub const fn kind(&self) -> SourceKind {
        self.kind
    }

    /// The title of the dataset or collection.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Who publishes the source and answers for it.
    #[must_use]
    pub fn publisher(&self) -> &str {
        &self.publisher
    }

    /// The licence under which the source publishes.
    #[must_use]
    pub const fn licence(&self) -> &'static Licence {
        self.licence
    }

    /// The credit that the terms of the source require wherever it is shown.
    #[must_use]
    pub fn attribution(&self) -> &str {
        &self.attribution
    }

    /// Where the source is published, when it has a page.
    #[must_use]
    pub const fn url(&self) -> Option<&HttpUrl> {
        self.url.as_ref()
    }
}

/// Why the description of a source was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SourceError {
    /// The slug does not have the required form.
    #[error("`{0}` is not a source slug: use lower-case letters and digits joined by hyphens")]
    Slug(String),
    /// A text field is blank or too long.
    #[error("the {field} of the source: {error}")]
    Text {
        /// The field that was refused.
        field: &'static str,
        /// What is wrong with it.
        error: TextError,
    },
    /// The licence is not one that the platform knows how to honour.
    #[error("the licence `{0}` is not known to the platform, which accepts: {accepted}", accepted = Licence::accepted_codes())]
    UnknownLicence(String),
    /// The licence asks for sharing alike, which the platform cannot keep.
    #[error(
        "the licence `{0}` is not accepted yet: it asks that what is made from the data is \
         shared under the same terms, and the platform cannot yet keep such data apart in \
         what it publishes"
    )]
    ShareAlikeLicence(String),
    /// The address is not a plain web address.
    #[error("`{0}` is not a web address starting with https:// or http://")]
    Url(String),
}
