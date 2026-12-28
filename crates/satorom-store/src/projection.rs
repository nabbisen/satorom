//! The publication step: what the public may read, written to the schema
//! `pub`.
//!
//! What is published about a place is what `publish` of the domain returns.
//! No rule of publication or of deriving a condition is written here or in
//! SQL.

use std::collections::{BTreeMap, HashMap};

use satorom_domain::area::LocalGovernmentCode;
use satorom_domain::condition::{Agreement, Standing};
use satorom_domain::geo::LonLat;
use satorom_domain::observation::Observation;
use satorom_domain::place::{Address, PlaceId, Whereabouts};
use satorom_domain::provenance::HttpUrl;
use satorom_domain::publication::{PublishedCondition, PublishedPlace, publish};
use satorom_domain::vocabulary::Vocabulary;
use serde_json::{Value, json};
use tokio_postgres::GenericClient;
use uuid::Uuid;

use crate::error::{StoreError, database, unreadable};
use crate::record::StoredBatch;
use crate::speaking::Speaker;
use crate::value;

/// Every place of a batch as the public would see it, in no order of note.
pub(crate) fn published(vocabulary: &Vocabulary, batch: &StoredBatch) -> Vec<PublishedPlace> {
    let mut observations: HashMap<PlaceId, Vec<Observation>> = HashMap::new();
    for observation in &batch.observations {
        observations
            .entry(observation.place)
            .or_default()
            .push(observation.clone());
    }
    batch
        .places
        .iter()
        .map(|place| {
            let observed = observations.get(&place.id).map_or(&[][..], Vec::as_slice);
            publish(vocabulary, place, observed)
        })
        .collect()
}

/// Replaces what is published of one source by what the batch that speaks
/// for it gives. The names and counts of areas are made afterwards, by
/// [`remake_areas`].
pub(crate) async fn replace_source(
    client: &impl GenericClient,
    batch: &StoredBatch,
    places: &[PublishedPlace],
) -> Result<(), StoreError> {
    let source = &batch.source;
    let slug = source.slug().as_str();
    // The places whose description comes from this source; their conditions
    // and sources go with them.
    client
        .execute(
            "DELETE FROM pub.place WHERE id IN (SELECT place_id FROM pub.place_source \
             WHERE source_slug = $1 AND position = 0)",
            &[&slug],
        )
        .await
        .map_err(database)?;
    let count = i64::try_from(places.len())
        .map_err(|_| StoreError::Unstorable("there are too many places"))?;
    client
        .execute(
            "INSERT INTO pub.source (slug, kind, title, publisher, license, attribution, url, \
             as_of, places) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
             ON CONFLICT (slug) DO UPDATE SET kind = EXCLUDED.kind, title = EXCLUDED.title, \
             publisher = EXCLUDED.publisher, license = EXCLUDED.license, \
             attribution = EXCLUDED.attribution, url = EXCLUDED.url, as_of = EXCLUDED.as_of, \
             places = EXCLUDED.places",
            &[
                &slug,
                &source.kind().as_str(),
                &source.title(),
                &source.publisher(),
                &source.license().code,
                &source.attribution(),
                &source.url().map(HttpUrl::as_str),
                &batch.as_of,
                &count,
            ],
        )
        .await
        .map_err(database)?;
    insert_places(client, places).await?;
    insert_conditions(client, places).await?;
    insert_sources(client, places).await
}

async fn insert_places(
    client: &impl GenericClient,
    places: &[PublishedPlace],
) -> Result<(), StoreError> {
    let ids: Vec<Uuid> = places.iter().map(|place| place.id.as_uuid()).collect();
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
    let sort_keys: Vec<&str> = places.iter().map(|place| place.name.sort_key()).collect();
    client
        .execute(
            "INSERT INTO pub.place (id, kind, name_ja, name_kana, name_en, area_code, address, \
             whereabouts, lon, lat, sort_key) \
             SELECT * FROM unnest($1::uuid[], $2::text[], $3::text[], $4::text[], $5::text[], \
             $6::text[], $7::text[], $8::text[], $9::float8[], $10::float8[], $11::text[])",
            &[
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
                &sort_keys,
            ],
        )
        .await
        .map_err(database)?;
    Ok(())
}

async fn insert_conditions(
    client: &impl GenericClient,
    places: &[PublishedPlace],
) -> Result<(), StoreError> {
    let statement = client
        .prepare(
            "INSERT INTO pub.condition (place_id, attribute, value, agreement, \
             last_confirmed_on, fresh_until, supporting_sources, methods, differences) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .await
        .map_err(database)?;
    for place in places {
        for PublishedCondition {
            attribute,
            condition,
        } in &place.conditions
        {
            let methods: Vec<&str> = condition.methods.iter().map(|one| one.as_str()).collect();
            client
                .execute(
                    &statement,
                    &[
                        &place.id.as_uuid(),
                        &attribute.as_str(),
                        &value::to_json(&condition.value),
                        &agreement_name(condition.agreement),
                        &condition.last_confirmed_on,
                        &condition.fresh_until,
                        &i64::from(condition.supporting_sources),
                        &methods,
                        &differences_to_json(condition),
                    ],
                )
                .await
                .map_err(database)?;
        }
    }
    Ok(())
}

async fn insert_sources(
    client: &impl GenericClient,
    places: &[PublishedPlace],
) -> Result<(), StoreError> {
    let slugs: HashMap<Uuid, String> = client
        .query("SELECT id, slug FROM core.source", &[])
        .await
        .map_err(database)?
        .iter()
        .map(|row| (row.get(0), row.get(1)))
        .collect();
    let mut ids = Vec::new();
    let mut names = Vec::new();
    let mut positions = Vec::new();
    for place in places {
        for (position, source) in place.sources.iter().enumerate() {
            ids.push(place.id.as_uuid());
            names.push(
                slugs
                    .get(&source.as_uuid())
                    .ok_or_else(|| unreadable("a source of a place is not on record"))?
                    .as_str(),
            );
            positions.push(
                i32::try_from(position)
                    .map_err(|_| StoreError::Unstorable("a place has too many sources"))?,
            );
        }
    }
    client
        .execute(
            "INSERT INTO pub.place_source (place_id, source_slug, position) \
             SELECT * FROM unnest($1::uuid[], $2::text[], $3::int4[])",
            &[&ids, &names, &positions],
        )
        .await
        .map_err(database)?;
    Ok(())
}

/// Makes the areas of the projection again: those in which places are
/// published, with their number, and named as the newest of the speaking
/// batches that name them does.
///
/// `speakers` come in the order in which a later one is the newer one.
pub(crate) async fn remake_areas(
    client: &impl GenericClient,
    speakers: &[Speaker],
) -> Result<(), StoreError> {
    let batches: Vec<Uuid> = speakers.iter().map(|one| one.batch.as_uuid()).collect();
    let mut named: HashMap<Uuid, Vec<(String, String)>> = HashMap::new();
    let rows = client
        .query(
            "SELECT batch_id, code, name FROM core.batch_area WHERE batch_id = ANY($1)",
            &[&batches],
        )
        .await
        .map_err(database)?;
    for row in &rows {
        named
            .entry(row.get(0))
            .or_default()
            .push((row.get(1), row.get(2)));
    }
    let mut newest = BTreeMap::new();
    for batch in &batches {
        newest.extend(named.remove(batch).unwrap_or_default());
    }

    let counts = client
        .query(
            "SELECT area_code, count(*) FROM pub.place WHERE area_code IS NOT NULL \
             GROUP BY area_code",
            &[],
        )
        .await
        .map_err(database)?;
    let mut codes = Vec::new();
    let mut area_names = Vec::new();
    let mut places: Vec<i64> = Vec::new();
    for row in &counts {
        let code: String = row.get(0);
        let name = newest
            .get(&code)
            .ok_or_else(|| unreadable(format_args!("no batch names the area {code}")))?;
        area_names.push(name.clone());
        codes.push(code);
        places.push(row.get(1));
    }
    client
        .execute("DELETE FROM pub.area", &[])
        .await
        .map_err(database)?;
    client
        .execute(
            "INSERT INTO pub.area (code, name, places) \
             SELECT * FROM unnest($1::text[], $2::text[], $3::int8[])",
            &[&codes, &area_names, &places],
        )
        .await
        .map_err(database)?;
    Ok(())
}

pub(crate) const fn agreement_name(agreement: Agreement) -> &'static str {
    match agreement {
        Agreement::Agreed => "agreed",
        Agreement::Disputed => "disputed",
    }
}

pub(crate) const fn standing_name(standing: Standing) -> &'static str {
    match standing {
        Standing::Current => "current",
        Standing::Earlier => "earlier",
    }
}

fn differences_to_json(condition: &satorom_domain::condition::Condition) -> Value {
    Value::Array(
        condition
            .differences
            .iter()
            .map(|difference| {
                json!({
                    "value": value::to_json(&difference.value),
                    "date": difference.date.to_string(),
                    "method": difference.method.as_str(),
                    "standing": standing_name(difference.standing),
                })
            })
            .collect(),
    )
}
