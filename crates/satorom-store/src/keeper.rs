//! The way in for `satorom_keeper`: reading a batch in, and making the
//! projection again.
//!
//! Every writer works in one transaction, takes the writers' lock first and
//! checks the schema after it has the lock.

use std::collections::{BTreeSet, HashMap};

use deadpool_postgres::{Object, Pool, Transaction};
use satorom_domain::ingest::{Batch, BatchId};
use satorom_domain::place::PlaceId;
use satorom_domain::publication::PublishedPlace;
use satorom_domain::vocabulary::Vocabulary;
use time::Date;
use tokio_postgres::IsolationLevel;

use crate::address::DatabaseAddress;
use crate::connect::{self, Role};
use crate::error::{StoreError, database};
use crate::{projection, record, schema, speaking};

#[cfg(test)]
mod tests;

/// How many names of what would be taken away are listed.
const NAMES: usize = 10;

/// A connection as the role that writes records.
#[derive(Debug)]
pub struct Keeper {
    pool: Pool,
}

/// Whether an import may take something away from the public pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Withdrawals {
    /// An import that would withdraw a place or stop making a statement
    /// stores nothing.
    Refuse,
    /// The import is made whatever it takes away.
    Allow,
}

/// What an import did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The batch was read in.
    Applied(Applied),
    /// Nothing was stored, because the import would take away what is
    /// published.
    Refused(TakenAway),
}

/// Whether the batch was new.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recorded {
    /// The batch was stored.
    Stored,
    /// The batch was on record: only the reading was added.
    ReadAgain,
}

/// What speaks for the source after an import.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Speaking {
    /// The batch that speaks.
    pub batch: BatchId,
    /// The date as of which it speaks.
    pub as_of: Date,
    /// Whether it is another batch than before.
    pub changed: bool,
}

/// How the places of a source changed, counted on the public pages.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlaceChanges {
    /// Places that were not published before.
    pub new: u64,
    /// Places that are described otherwise.
    pub described_otherwise: u64,
    /// Places that are no longer published.
    pub withdrawn: u64,
}

/// What an import changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Applied {
    /// Whether the batch was new.
    pub recorded: Recorded,
    /// The batch that speaks for the source now.
    pub speaking: Speaking,
    /// What happened to its places.
    pub places: PlaceChanges,
    /// The statements that are no longer made about places that are still
    /// published.
    pub statements_no_longer_made: u64,
}

/// What an import that was refused would have taken from the public pages.
/// The names are in the order of the public list, ten of each at most.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TakenAway {
    /// How many places would be withdrawn.
    pub places: u64,
    /// The first of their names.
    pub place_names: Vec<String>,
    /// How many statements would no longer be made about places that stay.
    pub statements: u64,
    /// On how many places.
    pub statement_places: u64,
    /// The first names of those places.
    pub statement_place_names: Vec<String>,
}

impl TakenAway {
    fn is_nothing(&self) -> bool {
        self.places == 0 && self.statements == 0
    }
}

/// What a rebuild made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rebuilt {
    /// The places that are published.
    pub places: u64,
    /// The sources that speak.
    pub sources: u64,
}

impl Keeper {
    /// Connects, and refuses every role but `satorom_keeper`.
    ///
    /// # Errors
    ///
    /// Fails when the database cannot be reached or the role is another.
    pub async fn connect(address: &DatabaseAddress) -> Result<Self, StoreError> {
        Ok(Self {
            pool: connect::pool(address, Role::Keeper).await?,
        })
    }

    /// Reads a batch in and publishes what speaks for its source afterwards,
    /// in one transaction: everything happens, or nothing.
    ///
    /// # Errors
    ///
    /// Fails when the database is not the expected one or cannot be used.
    pub async fn apply(
        &self,
        vocabulary: &Vocabulary,
        batch: &Batch,
        withdrawals: Withdrawals,
    ) -> Result<Outcome, StoreError> {
        let mut client = connect::connection(&self.pool).await?;
        let transaction = write(&mut client).await?;
        let source = batch.header.source.id();
        let before = speaking::speakers(&*transaction, Some(source)).await?.pop();

        let id = batch.id.as_uuid();
        let on_record: bool = transaction
            .query_one(
                "SELECT EXISTS (SELECT 1 FROM core.batch WHERE id = $1)",
                &[&id],
            )
            .await
            .map_err(database)?
            .get(0);
        if !on_record {
            record::store(&*transaction, batch).await?;
        }
        transaction
            .execute("INSERT INTO core.reading (batch_id) VALUES ($1)", &[&id])
            .await
            .map_err(database)?;

        let speakers = speaking::speakers(&*transaction, None).await?;
        let after = *speakers
            .iter()
            .find(|speaker| speaker.source == source)
            .ok_or_else(|| {
                StoreError::Unreadable("a source that was just read has no batch".to_owned())
            })?;
        let changed = before.is_none_or(|before| before.batch != after.batch);

        let mut places = PlaceChanges::default();
        let mut statements_no_longer_made = 0;
        if changed {
            let stored = record::load(&*transaction, after.batch).await?;
            let new = projection::published(vocabulary, &stored);
            let old = match before {
                Some(before) => {
                    let stored = record::load(&*transaction, before.batch).await?;
                    projection::published(vocabulary, &stored)
                }
                None => Vec::new(),
            };
            let (counted, taken) = compare(&old, &new);
            if !taken.is_nothing() && withdrawals == Withdrawals::Refuse {
                transaction.rollback().await.map_err(database)?;
                return Ok(Outcome::Refused(taken));
            }
            places = counted;
            statements_no_longer_made = taken.statements;
            projection::replace_source(&*transaction, &stored, &new).await?;
            projection::remake_areas(&*transaction, &speakers).await?;
        }
        // When the source speaks as before, nothing that is published
        // changes: the areas follow the batches that speak, and not the
        // order of readings.
        transaction.commit().await.map_err(database)?;

        Ok(Outcome::Applied(Applied {
            recorded: if on_record {
                Recorded::ReadAgain
            } else {
                Recorded::Stored
            },
            speaking: Speaking {
                batch: after.batch,
                as_of: after.as_of,
                changed,
            },
            places,
            statements_no_longer_made,
        }))
    }

    /// Makes the whole projection again from the records.
    ///
    /// # Errors
    ///
    /// Fails when the database is not the expected one or cannot be used.
    pub async fn rebuild(&self, vocabulary: &Vocabulary) -> Result<Rebuilt, StoreError> {
        let mut client = connect::connection(&self.pool).await?;
        let transaction = write(&mut client).await?;
        // `DELETE`, not `TRUNCATE`, which would wait for those who read.
        transaction
            .batch_execute(
                "DELETE FROM pub.condition; DELETE FROM pub.place_source; \
                 DELETE FROM pub.place; DELETE FROM pub.source; DELETE FROM pub.area",
            )
            .await
            .map_err(database)?;
        let speakers = speaking::speakers(&*transaction, None).await?;
        let mut places = 0;
        for speaker in &speakers {
            let stored = record::load(&*transaction, speaker.batch).await?;
            let published = projection::published(vocabulary, &stored);
            places += published.len() as u64;
            projection::replace_source(&*transaction, &stored, &published).await?;
        }
        projection::remake_areas(&*transaction, &speakers).await?;
        transaction.commit().await.map_err(database)?;
        Ok(Rebuilt {
            places,
            sources: speakers.len() as u64,
        })
    }
}

/// Starts the transaction of a writer: it takes the writers' lock and then
/// checks the schema, which then stays as it is until the transaction ends.
async fn write(client: &mut Object) -> Result<Transaction<'_>, StoreError> {
    // Before the lock, so that a database that was never migrated is told so:
    // it has no table to lock.
    schema::check_expected(&***client).await?;
    let transaction = client
        .build_transaction()
        .isolation_level(IsolationLevel::ReadCommitted)
        .start()
        .await
        .map_err(database)?;
    transaction
        .batch_execute("LOCK TABLE core.writing IN SHARE ROW EXCLUSIVE MODE")
        .await
        .map_err(database)?;
    schema::check_expected(&*transaction).await?;
    Ok(transaction)
}

/// Compares what is published of a source with what would be.
fn compare(old: &[PublishedPlace], new: &[PublishedPlace]) -> (PlaceChanges, TakenAway) {
    let by_id: HashMap<PlaceId, &PublishedPlace> =
        new.iter().map(|place| (place.id, place)).collect();
    let mut ordered: Vec<&PublishedPlace> = old.iter().collect();
    ordered.sort_by(|left, right| {
        (left.name.sort_key(), left.id).cmp(&(right.name.sort_key(), right.id))
    });

    let mut changes = PlaceChanges {
        new: (new.len() as u64).saturating_sub(
            old.iter()
                .filter(|place| by_id.contains_key(&place.id))
                .count() as u64,
        ),
        ..PlaceChanges::default()
    };
    let mut taken = TakenAway::default();
    let name_in = |names: &mut Vec<String>, place: &PublishedPlace| {
        if names.len() < NAMES {
            names.push(place.name.ja().to_owned());
        }
    };
    for place in ordered {
        let Some(after) = by_id.get(&place.id) else {
            changes.withdrawn += 1;
            taken.places += 1;
            name_in(&mut taken.place_names, place);
            continue;
        };
        if (
            &place.kind,
            &place.name,
            &place.area,
            &place.address,
            &place.whereabouts,
            place.location,
        ) != (
            &after.kind,
            &after.name,
            &after.area,
            &after.address,
            &after.whereabouts,
            after.location,
        ) {
            changes.described_otherwise += 1;
        }
        let stated: BTreeSet<_> = after.conditions.iter().map(|one| &one.attribute).collect();
        let lost = place
            .conditions
            .iter()
            .filter(|one| !stated.contains(&one.attribute))
            .count() as u64;
        if lost > 0 {
            taken.statements += lost;
            taken.statement_places += 1;
            name_in(&mut taken.statement_place_names, place);
        }
    }
    (changes, taken)
}
