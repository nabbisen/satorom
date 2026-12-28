//! A catalog that is held in memory.

use std::collections::{BTreeMap, HashMap};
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
    /// Publishes what was read in and keeps the result.
    ///
    /// The batches are the readings: every time that a file was read in
    /// with its manifest, in that order. A batch that was read in more
    /// than once stands in the list more than once. Three rules decide what
    /// of it is published, and a catalog over a store follows the same
    /// rules:
    ///
    /// 1. **What was read in last about a file holds for that file.** Of
    ///    the batches that one data file of a source gave under different
    ///    manifests, the one that was read in last describes the file. The
    ///    others are descriptions that were taken back.
    /// 2. **A source speaks through its newest file.** A file is newer than
    ///    another when the date of its description is later, or when the
    ///    dates are equal and it was read in later. The newest file of a
    ///    source describes the source, lists its places and makes its
    ///    statements.
    /// 3. **Everything else is history.** It is kept, and nothing of it is
    ///    published.
    ///
    /// So a place that the newest file does not name is withdrawn, and a
    /// statement that it does not make is no longer published, whatever an
    /// older file says. A manifest that was wrong is corrected by reading
    /// the file in again under the right one, also when the right date is
    /// the earlier one.
    ///
    /// An area that several sources name is called what the newest of
    /// their newest files calls it, by the date alone. Between files of one
    /// date, the source whose key comes first decides: the order of
    /// readings decides nothing between sources, so that reading a batch in
    /// again which speaks already changes nothing that is published.
    #[must_use]
    pub fn new(vocabulary: &Vocabulary, batches: &[Batch]) -> Self {
        // What was read in last about a file describes it. The number is
        // the place of that reading in the list.
        let mut described = BTreeMap::new();
        for (reading, batch) in batches.iter().enumerate() {
            let file = (batch.header.source.id(), &batch.header.fingerprint);
            described.insert(file, (reading, batch));
        }

        // The newest file of each source. For the names of areas the one
        // that decides comes last: the latest date, and among equal dates
        // the source whose key comes first.
        let mut speaking: BTreeMap<SourceId, (Date, usize, &Batch)> = BTreeMap::new();
        for (reading, batch) in described.into_values() {
            let candidate = (batch.header.as_of, reading, batch);
            let newest = speaking
                .entry(batch.header.source.id())
                .or_insert(candidate);
            if (candidate.0, candidate.1) > (newest.0, newest.1) {
                *newest = candidate;
            }
        }
        let mut newest: Vec<&Batch> = speaking.into_values().map(|(_, _, batch)| batch).collect();
        newest.sort_by(|left, right| {
            let (left, right) = (&left.header, &right.header);
            left.as_of
                .cmp(&right.as_of)
                .then_with(|| right.source.slug().cmp(left.source.slug()))
        });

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
