//! The record: storing a batch in the schema `core`, and reading it back.
//!
//! Every statement here inserts or reads. Nothing on record is changed or
//! deleted.

use std::collections::{BTreeMap, HashMap};

use satorom_domain::area::{Area, LocalGovernmentCode};
use satorom_domain::geo::LonLat;
use satorom_domain::ingest::{Batch, BatchId, ExternalId};
use satorom_domain::observation::{DateBasis, Method, Observation, ObservationId, Origin};
use satorom_domain::place::{Address, Place, PlaceId, PlaceName, Whereabouts};
use satorom_domain::provenance::{HttpUrl, Source, SourceFacts, SourceId, SourceKind};
use satorom_domain::value::AttributeValue;
use satorom_domain::vocabulary::{AttributeKey, PlaceKindKey};
use serde_json::Value;
use time::{Date, OffsetDateTime};
use tokio_postgres::{GenericClient, Row};
use uuid::Uuid;

use crate::error::{StoreError, database, unreadable};
use crate::value;

/// What one batch on record says, as the domain's types.
#[derive(Debug)]
pub(crate) struct StoredBatch {
    pub(crate) source: Source,
    pub(crate) as_of: Date,
    pub(crate) places: Vec<Place>,
    pub(crate) observations: Vec<Observation>,
}

/// Stores a batch that is not on record. The source and each place are
/// recorded if no batch has named them before.
pub(crate) async fn store(client: &impl GenericClient, batch: &Batch) -> Result<(), StoreError> {
    let header = &batch.header;
    let source = &header.source;
    let source_id = source.id().as_uuid();
    client
        .execute(
            "INSERT INTO core.source (id, slug, kind) VALUES ($1, $2, $3) \
             ON CONFLICT (id) DO NOTHING",
            &[&source_id, &source.slug().as_str(), &source.kind().as_str()],
        )
        .await
        .map_err(database)?;
    let batch_id = batch.id.as_uuid();
    client
        .execute(
            "INSERT INTO core.batch (id, source_id, file_fingerprint, manifest_fingerprint, \
             title, publisher, license, attribution, url, as_of, recorded_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
            &[
                &batch_id,
                &source_id,
                &header.fingerprint.as_str(),
                &header.manifest.as_str(),
                &source.title(),
                &source.publisher(),
                &source.license().code,
                &source.attribution(),
                &source.url().map(HttpUrl::as_str),
                &header.as_of,
                &header.recorded_at,
            ],
        )
        .await
        .map_err(database)?;
    store_areas(client, batch_id, &batch.areas).await?;
    store_places(client, batch_id, source_id, &batch.places).await?;
    store_observations(client, batch_id, &batch.observations).await?;

    let records = batch
        .rejections
        .iter()
        .map(|rejection| i64::try_from(rejection.record))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| StoreError::Unstorable("a record has a number that is too large"))?;
    let reasons: Vec<String> = batch
        .rejections
        .iter()
        .map(|rejection| rejection.reason.to_string())
        .collect();
    client
        .execute(
            "INSERT INTO core.rejection (batch_id, record, reason) \
             SELECT $1::uuid, record, reason \
             FROM unnest($2::bigint[], $3::text[]) AS t(record, reason)",
            &[&batch_id, &records, &reasons],
        )
        .await
        .map_err(database)?;
    Ok(())
}

async fn store_areas(
    client: &impl GenericClient,
    batch: Uuid,
    areas: &[Area],
) -> Result<(), StoreError> {
    let codes: Vec<&str> = areas.iter().map(|area| area.code.as_str()).collect();
    let names: Vec<&str> = areas.iter().map(|area| area.name.as_str()).collect();
    client
        .execute(
            "INSERT INTO core.batch_area (batch_id, code, name) \
             SELECT $1::uuid, code, name FROM unnest($2::text[], $3::text[]) AS t(code, name)",
            &[&batch, &codes, &names],
        )
        .await
        .map_err(database)?;
    Ok(())
}

async fn store_places(
    client: &impl GenericClient,
    batch: Uuid,
    source: Uuid,
    places: &[Place],
) -> Result<(), StoreError> {
    let ids: Vec<Uuid> = places.iter().map(|place| place.id.as_uuid()).collect();
    let external_ids = places
        .iter()
        .map(|place| place.external_id.as_ref().map(ExternalId::as_str))
        .collect::<Option<Vec<_>>>()
        .ok_or(StoreError::Unstorable(
            "a place has no identifier of its publisher",
        ))?;
    client
        .execute(
            "INSERT INTO core.place (id, source_id, external_id) \
             SELECT id, $1::uuid, external_id \
             FROM unnest($2::uuid[], $3::text[]) AS t(id, external_id) \
             ON CONFLICT (id) DO NOTHING",
            &[&source, &ids, &external_ids],
        )
        .await
        .map_err(database)?;

    let kinds: Vec<&str> = places.iter().map(|place| place.kind.as_str()).collect();
    let names_ja: Vec<&str> = places.iter().map(|place| place.name.ja()).collect();
    let names_kana: Vec<Option<&str>> = places.iter().map(|place| place.name.kana()).collect();
    let names_en: Vec<Option<&str>> = places.iter().map(|place| place.name.en()).collect();
    let areas: Vec<Option<&str>> = places
        .iter()
        .map(|place| place.area.as_ref().map(LocalGovernmentCode::as_str))
        .collect();
    let addresses: Vec<Option<&str>> = places
        .iter()
        .map(|place| place.address.as_ref().map(Address::as_str))
        .collect();
    let whereabouts: Vec<Option<&str>> = places
        .iter()
        .map(|place| place.whereabouts.as_ref().map(Whereabouts::as_str))
        .collect();
    let lons: Vec<Option<f64>> = places
        .iter()
        .map(|place| place.location.map(LonLat::lon))
        .collect();
    let lats: Vec<Option<f64>> = places
        .iter()
        .map(|place| place.location.map(LonLat::lat))
        .collect();
    client
        .execute(
            "INSERT INTO core.batch_place (batch_id, place_id, kind, name_ja, name_kana, \
             name_en, area_code, address, whereabouts, position) \
             SELECT $1::uuid, place_id, kind, name_ja, name_kana, name_en, area_code, address, \
             whereabouts, ST_SetSRID(ST_MakePoint(lon, lat), 4326)::geography \
             FROM unnest($2::uuid[], $3::text[], $4::text[], $5::text[], $6::text[], \
             $7::text[], $8::text[], $9::text[], $10::float8[], $11::float8[]) \
             AS t(place_id, kind, name_ja, name_kana, name_en, area_code, address, whereabouts, \
             lon, lat)",
            &[
                &batch,
                &ids,
                &kinds,
                &names_ja,
                &names_kana,
                &names_en,
                &areas,
                &addresses,
                &whereabouts,
                &lons,
                &lats,
            ],
        )
        .await
        .map_err(database)?;
    Ok(())
}

async fn store_observations(
    client: &impl GenericClient,
    batch: Uuid,
    observations: &[Observation],
) -> Result<(), StoreError> {
    let ids: Vec<Uuid> = observations.iter().map(|one| one.id.as_uuid()).collect();
    let places: Vec<Uuid> = observations.iter().map(|one| one.place.as_uuid()).collect();
    let origins: Vec<Uuid> = observations
        .iter()
        .map(|one| one.origin.source().as_uuid())
        .collect();
    let dates: Vec<Date> = observations.iter().map(|one| one.date).collect();
    let bases: Vec<&str> = observations
        .iter()
        .map(|one| one.date_basis.as_str())
        .collect();
    let methods: Vec<&str> = observations.iter().map(|one| one.method.as_str()).collect();
    let recorded: Vec<OffsetDateTime> = observations.iter().map(|one| one.recorded_at).collect();
    client
        .execute(
            "INSERT INTO core.observation (id, batch_id, place_id, origin_source_id, date, \
             date_basis, method, recorded_at) \
             SELECT id, $1::uuid, place_id, origin, date, date_basis, method, recorded_at \
             FROM unnest($2::uuid[], $3::uuid[], $4::uuid[], $5::date[], $6::text[], \
             $7::text[], $8::timestamptz[]) \
             AS t(id, place_id, origin, date, date_basis, method, recorded_at)",
            &[
                &batch, &ids, &places, &origins, &dates, &bases, &methods, &recorded,
            ],
        )
        .await
        .map_err(database)?;

    let mut of = Vec::new();
    let mut attributes = Vec::new();
    let mut values = Vec::new();
    for observation in observations {
        for (attribute, stated) in &observation.values {
            of.push(observation.id.as_uuid());
            attributes.push(attribute.as_str());
            values.push(value::to_json(stated));
        }
    }
    client
        .execute(
            "INSERT INTO core.observation_value (observation_id, attribute, value) \
             SELECT observation_id, attribute, value \
             FROM unnest($1::uuid[], $2::text[], $3::jsonb[]) \
             AS t(observation_id, attribute, value)",
            &[&of, &attributes, &values],
        )
        .await
        .map_err(database)?;
    Ok(())
}

/// Reads back what a batch on record says.
pub(crate) async fn load(
    client: &impl GenericClient,
    batch: BatchId,
) -> Result<StoredBatch, StoreError> {
    let batch = batch.as_uuid();
    let row = client
        .query_one(
            "SELECT s.slug, s.kind, b.title, b.publisher, b.license, b.attribution, b.url, \
             b.as_of \
             FROM core.batch b JOIN core.source s ON s.id = b.source_id WHERE b.id = $1",
            &[&batch],
        )
        .await
        .map_err(database)?;
    let source = source_from(&row)?;
    let as_of = row.get("as_of");

    let places = client
        .query(
            "SELECT p.id, p.external_id, d.kind, d.name_ja, d.name_kana, d.name_en, \
             d.area_code, d.address, d.whereabouts, ST_X(d.position::geometry) AS lon, \
             ST_Y(d.position::geometry) AS lat \
             FROM core.batch_place d JOIN core.place p ON p.id = d.place_id \
             WHERE d.batch_id = $1 ORDER BY p.id",
            &[&batch],
        )
        .await
        .map_err(database)?
        .iter()
        .map(|row| place_from(row, source.id()))
        .collect::<Result<Vec<_>, _>>()?;

    let mut values: HashMap<Uuid, BTreeMap<AttributeKey, AttributeValue>> = HashMap::new();
    let rows = client
        .query(
            "SELECT v.observation_id, v.attribute, v.value \
             FROM core.observation_value v \
             JOIN core.observation o ON o.id = v.observation_id WHERE o.batch_id = $1",
            &[&batch],
        )
        .await
        .map_err(database)?;
    for row in &rows {
        let attribute = AttributeKey::new(row.get::<_, &str>("attribute")).map_err(unreadable)?;
        let stated = value::from_json(&row.get::<_, Value>("value"))?;
        values
            .entry(row.get("observation_id"))
            .or_default()
            .insert(attribute, stated);
    }

    let observations = client
        .query(
            "SELECT id, place_id, origin_source_id, date, date_basis, method, recorded_at \
             FROM core.observation WHERE batch_id = $1 ORDER BY id",
            &[&batch],
        )
        .await
        .map_err(database)?
        .iter()
        .map(|row| {
            let id: Uuid = row.get("id");
            let basis: &str = row.get("date_basis");
            let method: &str = row.get("method");
            Ok(Observation {
                id: ObservationId::from_uuid(id),
                place: PlaceId::from_uuid(row.get("place_id")),
                date: row.get("date"),
                date_basis: DateBasis::from_name(basis)
                    .ok_or_else(|| unreadable(format_args!("the basis of a date {basis}")))?,
                method: Method::from_name(method)
                    .ok_or_else(|| unreadable(format_args!("the method {method}")))?,
                origin: Origin::Dataset {
                    source: SourceId::from_uuid(row.get("origin_source_id")),
                },
                recorded_at: row.get("recorded_at"),
                values: values.remove(&id).unwrap_or_default(),
            })
        })
        .collect::<Result<Vec<_>, StoreError>>()?;

    Ok(StoredBatch {
        source,
        as_of,
        places,
        observations,
    })
}

/// A source, from a row that holds what a manifest states of it, with the
/// columns named as the tables name them.
pub(crate) fn source_from(row: &Row) -> Result<Source, StoreError> {
    let kind: &str = row.get("kind");
    Source::new(SourceFacts {
        slug: row.get("slug"),
        kind: SourceKind::from_name(kind)
            .ok_or_else(|| unreadable(format_args!("the kind of source {kind}")))?,
        title: row.get("title"),
        publisher: row.get("publisher"),
        license: row.get("license"),
        attribution: row.get("attribution"),
        url: row.get("url"),
    })
    .map_err(unreadable)
}

fn place_from(row: &Row, source: SourceId) -> Result<Place, StoreError> {
    let optional = |column: &str| row.get::<_, Option<&str>>(column);
    Ok(Place {
        id: PlaceId::from_uuid(row.get("id")),
        external_id: Some(ExternalId::new(row.get("external_id")).map_err(unreadable)?),
        kind: PlaceKindKey::new(row.get::<_, &str>("kind")).map_err(unreadable)?,
        name: PlaceName::new(
            row.get("name_ja"),
            optional("name_kana"),
            optional("name_en"),
        )
        .map_err(unreadable)?,
        area: optional("area_code")
            .map(LocalGovernmentCode::parse)
            .transpose()
            .map_err(unreadable)?,
        address: optional("address")
            .map(Address::new)
            .transpose()
            .map_err(unreadable)?,
        whereabouts: optional("whereabouts")
            .map(Whereabouts::new)
            .transpose()
            .map_err(unreadable)?,
        location: match (row.get("lon"), row.get("lat")) {
            (Some(lon), Some(lat)) => Some(LonLat::new(lon, lat).map_err(unreadable)?),
            _ => None,
        },
        source,
    })
}
