//! Publication: the explicit step that decides what the public may see.
//!
//! Nothing reaches a public page straight from the records that the platform
//! keeps. A place is published by [`publish`], and the public side reads only
//! what that function returns. Every rule about what is withheld, generalized
//! or reworded belongs here, in one place that can be reviewed and tested.
//!
//! What is published about a place today:
//!
//! * its description, which comes from a public source and is shown with the
//!   credit of that source;
//! * for each attribute, the [`Condition`] that its observations give
//!   together: values, dates, methods and counts, and never who observed.
//!
//! The keys by which independent sources are told apart stay behind: they
//! will identify contributors once people can contribute.

use std::collections::BTreeSet;

use crate::area::LocalGovernmentCode;
use crate::condition::{self, Claim, Condition};
use crate::geo::LonLat;
use crate::observation::Observation;
use crate::place::{Address, Place, PlaceId, PlaceName, Whereabouts};
use crate::provenance::SourceId;
use crate::vocabulary::{AttributeKey, PlaceKindKey, Vocabulary};

#[cfg(test)]
mod tests;

/// The condition of one attribute of a place, as published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedCondition {
    /// The attribute.
    pub attribute: AttributeKey,
    /// What its observations say together.
    pub condition: Condition,
}

/// A place as the public sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct PublishedPlace {
    /// The identifier of the place.
    pub id: PlaceId,
    /// What kind of place it is.
    pub kind: PlaceKindKey,
    /// Its name.
    pub name: PlaceName,
    /// The local government area in which it lies, when known.
    pub area: Option<LocalGovernmentCode>,
    /// Its address, when known.
    pub address: Option<Address>,
    /// Where at the address it is found, when the source says so.
    pub whereabouts: Option<Whereabouts>,
    /// Its position, when known.
    pub location: Option<LonLat>,
    /// The conditions of its attributes, in the display order of the vocabulary.
    pub conditions: Vec<PublishedCondition>,
    /// The sources to credit: first the source of the description, then the
    /// sources of the observations.
    pub sources: Vec<SourceId>,
}

/// Publishes a place from its description and its observations.
///
/// Observations of other places are ignored. So is a value that the
/// vocabulary no longer accepts, because the kind of place does not have the
/// attribute any more or the value does not fit its type: it stays on record
/// and is not shown.
#[must_use]
pub fn publish(
    vocabulary: &Vocabulary,
    place: &Place,
    observations: &[Observation],
) -> PublishedPlace {
    let own: Vec<&Observation> = observations
        .iter()
        .filter(|observation| observation.place == place.id)
        .collect();

    let mut conditions = Vec::new();
    let mut observed_by = BTreeSet::new();
    for attribute in vocabulary.attributes() {
        if !attribute.applies_to(&place.kind) {
            continue;
        }
        let mut claims = Vec::new();
        for observation in &own {
            let Some(value) = observation.values.get(attribute.key()) else {
                continue;
            };
            if attribute.check(value).is_err() {
                continue;
            }
            observed_by.insert(observation.origin.source());
            claims.push(Claim {
                value: value.clone(),
                date: observation.date,
                method: observation.method,
                independence: observation.origin.independence(),
                recorded_at: observation.recorded_at,
            });
        }
        let policy = vocabulary.recency(attribute.volatility());
        if let Some(condition) = condition::derive(attribute.value_type(), policy, &claims) {
            conditions.push(PublishedCondition {
                attribute: attribute.key().clone(),
                condition,
            });
        }
    }

    observed_by.remove(&place.source);
    let mut sources = vec![place.source];
    sources.extend(observed_by);

    PublishedPlace {
        id: place.id,
        kind: place.kind.clone(),
        name: place.name.clone(),
        area: place.area.clone(),
        address: place.address.clone(),
        whereabouts: place.whereabouts.clone(),
        location: place.location,
        conditions,
        sources,
    }
}
