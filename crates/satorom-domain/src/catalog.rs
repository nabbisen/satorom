//! The catalog: the questions that the public side may ask.
//!
//! The catalog is the only way in which a public page learns about places.
//! It answers from what [`crate::publication`] has published and from
//! nothing else, so that a public page cannot show a record that was never
//! published, however the page is written.
//!
//! This module defines the questions and the shape of the answers. Who
//! answers is decided elsewhere: the database in a real installation, and
//! [`MemoryCatalog`] in tests and demonstrations.

use std::collections::BTreeSet;
use std::error::Error;
use std::num::NonZeroU32;

use time::Date;

use crate::area::{Area, LocalGovernmentCode};
use crate::place::{Address, PlaceId, PlaceName};
use crate::provenance::Source;
use crate::publication::{PublishedCondition, PublishedPlace};
use crate::vocabulary::{AttributeKey, PlaceKindKey};

mod memory;
#[cfg(test)]
mod tests;

pub use memory::MemoryCatalog;

/// The number of places on one page of a list.
pub const PER_PAGE: u32 = 20;

/// Which places to list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceQuery {
    /// Only places in this local government area.
    pub area: Option<LocalGovernmentCode>,
    /// Only places of this kind.
    pub kind: Option<PlaceKindKey>,
    /// Only places that are reported to have every one of these features:
    /// the leading value of the attribute is "yes". A place whose report is
    /// disputed or out of date is still listed, and shown as such.
    pub having: BTreeSet<AttributeKey>,
    /// The page of the list, counted from one.
    pub page: NonZeroU32,
}

impl Default for PlaceQuery {
    fn default() -> Self {
        Self {
            area: None,
            kind: None,
            having: BTreeSet::new(),
            page: NonZeroU32::MIN,
        }
    }
}

/// A place as it appears in a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceSummary {
    /// The identifier of the place.
    pub id: PlaceId,
    /// What kind of place it is.
    pub kind: PlaceKindKey,
    /// Its name.
    pub name: PlaceName,
    /// The local government area in which it lies, when known.
    pub area: Option<Area>,
    /// Its address, when known.
    pub address: Option<Address>,
    /// The conditions of its headline attributes, in display order.
    pub headlines: Vec<PublishedCondition>,
}

/// One page of a list of places.
///
/// Places are listed in the order of their reading in kana, or of their name
/// where no reading is known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacePage {
    /// The places on this page.
    pub places: Vec<PlaceSummary>,
    /// The number of places on all pages together.
    pub total: u64,
    /// The number of this page, counted from one.
    pub page: NonZeroU32,
}

impl PlacePage {
    /// The number of pages of the whole list. A list without places has none.
    #[must_use]
    pub fn pages(&self) -> u64 {
        self.total.div_ceil(u64::from(PER_PAGE))
    }
}

/// A place with everything that its page shows.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceDetail {
    /// The place as published.
    pub place: PublishedPlace,
    /// The local government area in which it lies, when known.
    pub area: Option<Area>,
    /// The sources to credit, in the order in which the place names them.
    pub sources: Vec<Source>,
}

/// A local government area and the number of places published in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AreaCount {
    /// The area.
    pub area: Area,
    /// The number of places published in it.
    pub places: u64,
}

/// A source and what the platform holds from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceListing {
    /// The source.
    pub source: Source,
    /// The date as of which the source stated what was last taken in from it.
    pub as_of: Date,
    /// The number of published places whose description comes from it.
    pub places: u64,
}

/// The questions that the public side may ask.
pub trait Catalog: Send + Sync + 'static {
    /// The areas in which places are published, in the order of their codes.
    fn areas(&self) -> impl Future<Output = Result<Vec<AreaCount>, CatalogError>> + Send;

    /// One page of the places that match a query.
    fn places(
        &self,
        query: &PlaceQuery,
    ) -> impl Future<Output = Result<PlacePage, CatalogError>> + Send;

    /// One place, if it is published.
    fn place(
        &self,
        id: PlaceId,
    ) -> impl Future<Output = Result<Option<PlaceDetail>, CatalogError>> + Send;

    /// Every source that speaks on the site, in the order of their slugs:
    /// also one whose newest file lists no place, with a count of none, so
    /// that a reader sees that the list was read and is empty.
    fn sources(&self) -> impl Future<Output = Result<Vec<SourceListing>, CatalogError>> + Send;
}

/// The catalog could not answer.
///
/// The cause is kept for the log of the operator. It is not for the page of
/// a visitor.
#[derive(Debug, thiserror::Error)]
#[error("the catalog cannot be read")]
pub struct CatalogError {
    #[source]
    cause: Box<dyn Error + Send + Sync + 'static>,
}

impl CatalogError {
    /// Wraps the failure that kept the catalog from answering.
    pub fn new(cause: impl Into<Box<dyn Error + Send + Sync + 'static>>) -> Self {
        Self {
            cause: cause.into(),
        }
    }
}
