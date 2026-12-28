//! A catalog that is held in memory.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::future::ready;

use time::Date;

use super::{
    AreaCount, Catalog, CatalogError, PER_PAGE, PlaceDetail, PlacePage, PlaceQuery, PlaceSummary,
    SourceListing,
};
use crate::area::{Area, LocalGovernmentCode};
use crate::ingest::Batch;
use crate::observation::Observation;
use crate::place::PlaceId;
use crate::provenance::{Source, SourceId};
use crate::publication::{PublishedCondition, PublishedPlace, publish};
use crate::value::AttributeValue;
use crate::vocabulary::Vocabulary;

/// A catalog that answers from memory.
///
/// It publishes the batches that it is given, by the same rules as a real
/// installation, and keeps the result. It serves the tests and the
/// demonstration mode; it stores nothing.
#[derive(Debug, Clone, Default)]
pub struct MemoryCatalog {
    /// The published places, in list order.
    places: Vec<Entry>,
    areas: BTreeMap<LocalGovernmentCode, Area>,
    sources: BTreeMap<SourceId, (Source, Date)>,
}

#[derive(Debug, Clone)]
struct Entry {
    place: PublishedPlace,
    headlines: Vec<PublishedCondition>,
}

impl MemoryCatalog {
    /// Publishes the batches and keeps the result.
    ///
    /// The batches are the history of what was read in, in the order in
    /// which it was read in. One rule decides what of it is published, and
    /// a catalog over a store follows the same rule:
    ///
    /// **A source speaks through its newest batch.** A batch is newer than
    /// another when its date is later, or when the dates are equal and it
    /// comes later in the list. The newest batch of a source describes the
    /// source, lists its places and makes its statements. An older batch is
    /// history: it is kept, and nothing of it is published.
    ///
    /// The same file under the same manifest is one batch, however often it
    /// was read in: its first reading counts, and a later one changes
    /// nothing.
    ///
    /// So a place that the newest batch does not name is withdrawn, and a
    /// statement that it does not make is no longer published, whatever an
    /// older batch says. An area that several sources name is described by
    /// the newest of their newest batches.
    #[must_use]
    pub fn new(vocabulary: &Vocabulary, batches: &[Batch]) -> Self {
        // A batch that was read in before is not read in again.
        let mut read = BTreeSet::new();
        // Oldest first. The sort keeps batches of one date in their order.
        let mut history: Vec<&Batch> = batches
            .iter()
            .filter(|batch| read.insert(batch.id))
            .collect();
        history.sort_by_key(|batch| batch.header.as_of);

        // The newest batch of each source, still oldest first.
        let mut spoken = BTreeSet::new();
        let mut newest: Vec<&Batch> = history
            .into_iter()
            .rev()
            .filter(|batch| spoken.insert(batch.header.source.id()))
            .collect();
        newest.reverse();

        let mut sources: BTreeMap<SourceId, (Source, Date)> = BTreeMap::new();
        let mut areas = BTreeMap::new();
        let mut observations: HashMap<PlaceId, Vec<Observation>> = HashMap::new();
        for batch in &newest {
            let source = &batch.header.source;
            sources.insert(source.id(), (source.clone(), batch.header.as_of));
            for area in &batch.areas {
                areas.insert(area.code.clone(), area.clone());
            }
            for observation in &batch.observations {
                observations
                    .entry(observation.place)
                    .or_default()
                    .push(observation.clone());
            }
        }

        let mut entries: Vec<Entry> = newest
            .iter()
            .flat_map(|batch| &batch.places)
            .map(|place| {
                let observed = observations.get(&place.id).map_or(&[][..], Vec::as_slice);
                let place = publish(vocabulary, place, observed);
                let headlines = place
                    .conditions
                    .iter()
                    .filter(|published| {
                        vocabulary
                            .attribute(&published.attribute)
                            .is_some_and(crate::vocabulary::AttributeDef::is_headline)
                    })
                    .cloned()
                    .collect();
                Entry { place, headlines }
            })
            .collect();
        entries.sort_by(|left, right| {
            let key = |entry: &Entry| (entry.place.name.sort_key().to_owned(), entry.place.id);
            key(left).cmp(&key(right))
        });

        Self {
            places: entries,
            areas,
            sources,
        }
    }

    fn area(&self, code: Option<&LocalGovernmentCode>) -> Option<Area> {
        code.and_then(|code| self.areas.get(code)).cloned()
    }

    fn matches(entry: &Entry, query: &PlaceQuery) -> bool {
        let place = &entry.place;
        query
            .area
            .as_ref()
            .is_none_or(|area| place.area.as_ref() == Some(area))
            && query.kind.as_ref().is_none_or(|kind| &place.kind == kind)
            && query.having.iter().all(|attribute| {
                place.conditions.iter().any(|published| {
                    &published.attribute == attribute
                        && published.condition.value == AttributeValue::Boolean(true)
                })
            })
    }
}

// The answers themselves. They cannot fail: everything is in memory.
impl MemoryCatalog {
    fn list_areas(&self) -> Vec<AreaCount> {
        let mut counts: BTreeMap<&LocalGovernmentCode, u64> = BTreeMap::new();
        for entry in &self.places {
            if let Some(code) = &entry.place.area {
                *counts.entry(code).or_default() += 1;
            }
        }
        counts
            .into_iter()
            .filter_map(|(code, places)| {
                self.areas.get(code).map(|area| AreaCount {
                    area: area.clone(),
                    places,
                })
            })
            .collect()
    }

    fn list_places(&self, query: &PlaceQuery) -> PlacePage {
        let matching: Vec<&Entry> = self
            .places
            .iter()
            .filter(|entry| Self::matches(entry, query))
            .collect();
        let skip = usize::try_from(u64::from(query.page.get() - 1) * u64::from(PER_PAGE))
            .unwrap_or(usize::MAX);
        let places = matching
            .iter()
            .skip(skip)
            .take(PER_PAGE as usize)
            .map(|entry| PlaceSummary {
                id: entry.place.id,
                kind: entry.place.kind.clone(),
                name: entry.place.name.clone(),
                area: self.area(entry.place.area.as_ref()),
                address: entry.place.address.clone(),
                headlines: entry.headlines.clone(),
            })
            .collect();
        PlacePage {
            places,
            total: matching.len() as u64,
            page: query.page,
        }
    }

    fn find_place(&self, id: PlaceId) -> Option<PlaceDetail> {
        self.places
            .iter()
            .find(|entry| entry.place.id == id)
            .map(|entry| PlaceDetail {
                place: entry.place.clone(),
                area: self.area(entry.place.area.as_ref()),
                sources: entry
                    .place
                    .sources
                    .iter()
                    .filter_map(|source| self.sources.get(source))
                    .map(|(source, _)| source.clone())
                    .collect(),
            })
    }

    fn list_sources(&self) -> Vec<SourceListing> {
        let mut listings: Vec<SourceListing> = self
            .sources
            .iter()
            .map(|(id, (source, as_of))| SourceListing {
                source: source.clone(),
                as_of: *as_of,
                places: self
                    .places
                    .iter()
                    .filter(|entry| entry.place.sources.first() == Some(id))
                    .count() as u64,
            })
            .collect();
        listings.sort_by(|left, right| left.source.slug().cmp(right.source.slug()));
        listings
    }
}

impl Catalog for MemoryCatalog {
    fn areas(&self) -> impl Future<Output = Result<Vec<AreaCount>, CatalogError>> + Send {
        ready(Ok(self.list_areas()))
    }

    fn places(
        &self,
        query: &PlaceQuery,
    ) -> impl Future<Output = Result<PlacePage, CatalogError>> + Send {
        ready(Ok(self.list_places(query)))
    }

    fn place(
        &self,
        id: PlaceId,
    ) -> impl Future<Output = Result<Option<PlaceDetail>, CatalogError>> + Send {
        ready(Ok(self.find_place(id)))
    }

    fn sources(&self) -> impl Future<Output = Result<Vec<SourceListing>, CatalogError>> + Send {
        ready(Ok(self.list_sources()))
    }
}
