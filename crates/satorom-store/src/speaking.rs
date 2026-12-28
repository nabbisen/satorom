//! Which batch speaks for a source.
//!
//! This is the one place of the crate that holds the rule, and the only rule
//! of publication that is written in SQL. What was read in last about a data
//! file holds for that file. A source speaks through its newest file: the
//! one with the latest date, and among files of one date the one that was
//! read in last. Everything else is history.

use satorom_domain::ingest::BatchId;
use satorom_domain::provenance::SourceId;
use time::Date;
use tokio_postgres::GenericClient;
use uuid::Uuid;

use crate::error::{StoreError, database};

/// The batch through which a source speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Speaker {
    pub(crate) source: SourceId,
    pub(crate) batch: BatchId,
    pub(crate) as_of: Date,
}

/// The batches that speak, one for each source that has one, in the order
/// in which a later one decides the name of an area: by their date, and
/// among equal dates the source whose key comes first is the last. The
/// order of readings decides nothing between sources.
///
/// With a source, only its batch is looked for.
pub(crate) async fn speakers(
    client: &impl GenericClient,
    source: Option<SourceId>,
) -> Result<Vec<Speaker>, StoreError> {
    let source = source.map(SourceId::as_uuid);
    let rows = client
        .query(
            "SELECT source_id, batch_id, as_of FROM ( \
                 SELECT DISTINCT ON (source_id) source_id, batch_id, as_of, number FROM ( \
                     SELECT DISTINCT ON (b.source_id, b.file_fingerprint) \
                            b.source_id, b.id AS batch_id, b.as_of, r.number \
                     FROM core.reading r JOIN core.batch b ON b.id = r.batch_id \
                     WHERE $1::uuid IS NULL OR b.source_id = $1 \
                     ORDER BY b.source_id, b.file_fingerprint, r.number DESC \
                 ) AS last_reading_of_each_file \
                 ORDER BY source_id, as_of DESC, number DESC \
             ) AS newest_file_of_each_source \
             JOIN core.source s ON s.id = source_id \
             ORDER BY as_of, s.slug COLLATE \"C\" DESC",
            &[&source],
        )
        .await
        .map_err(database)?;
    Ok(rows
        .iter()
        .map(|row| Speaker {
            source: SourceId::from_uuid(row.get::<_, Uuid>(0)),
            batch: BatchId::from_uuid(row.get::<_, Uuid>(1)),
            as_of: row.get(2),
        })
        .collect())
}
