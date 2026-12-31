//! The catalog over the store: it reads the schema `pub` and nothing else.
//!
//! For every history of imports it answers what the catalog in memory
//! answers for the same readings. Every statement has parameters only.

use std::collections::HashMap;

use deadpool_postgres::{Object, Transaction};
use satorom_domain::area::{Area, LocalGovernmentCode};
use satorom_domain::catalog::{
    AreaCount, Catalog, CatalogError, PER_PAGE, PlaceDetail, PlacePage, PlaceQuery, PlaceSummary,
    SourceListing,
};
use satorom_domain::condition::{Agreement, Condition, Difference, Standing};
use satorom_domain::geo::LonLat;
use satorom_domain::observation::Method;
use satorom_domain::place::{Address, PlaceId, PlaceName, Whereabouts};
use satorom_domain::provenance::{Source, SourceId};
use satorom_domain::publication::{PublishedCondition, PublishedPlace};
use satorom_domain::value::AttributeValue;
use satorom_domain::vocabulary::{AttributeKey, PlaceKindKey, Vocabulary};
use serde_json::Value;
use time::{Date, format_description};
use tokio_postgres::{IsolationLevel, Row};
use uuid::Uuid;

use crate::address::DatabaseAddress;
use crate::connect::{self, Pool};
use crate::error::{StoreError, database, unreadable};
use crate::{record, value, website};

#[cfg(test)]
mod tests;

/// The published places, as the website reads them.
#[derive(Debug)]
pub struct PgCatalog {
    pool: Pool,
    vocabulary: Vocabulary,
}

/// Which places a list holds. The four statements that use it have the same
/// first four parameters.
macro_rules! matching {
    () => {
        "FROM pub.place p LEFT JOIN pub.area a ON a.code = p.area_code \
         WHERE ($1::text IS NULL OR p.area_code = $1) \
         AND ($2::text IS NULL OR p.kind = $2) \
         AND NOT EXISTS (SELECT 1 FROM unnest($3::text[]) AS wanted(attribute) \
             WHERE NOT EXISTS (SELECT 1 FROM pub.condition c WHERE c.place_id = p.id \
                 AND c.attribute = wanted.attribute AND c.value = $4)) "
    };
}

impl PgCatalog {
    /// Connects as the website does, and only after every check of the start
    /// has passed: the role is `satorom_web`, it is no administrator and a
    /// member of no other role, it has no right on the records, the schema is
    /// the expected one and the projection can be read.
    ///
    /// # Errors
    ///
    /// Fails with the check that did not pass.
    pub async fn open(
        address: &DatabaseAddress,
        vocabulary: Vocabulary,
    ) -> Result<Self, StoreError> {
        Ok(Self {
            pool: website::pool(address).await?,
            vocabulary,
        })
    }

    async fn read_areas(&self) -> Result<Vec<AreaCount>, StoreError> {
        let client = connect::connection(&self.pool).await?;
        client
            .query(
                "SELECT code, name, places FROM pub.area ORDER BY code COLLATE \"C\"",
                &[],
            )
            .await
            .map_err(database)?
            .iter()
            .map(|row| {
                Ok(AreaCount {
                    area: area(row.get(0), row.get(1))?,
                    places: count(row.get(2))?,
                })
            })
            .collect()
    }

    async fn read_places(&self, query: &PlaceQuery) -> Result<PlacePage, StoreError> {
        let mut client = connect::connection(&self.pool).await?;
        let transaction = read(&mut client).await?;
        let wanted_area = query.area.as_ref().map(LocalGovernmentCode::as_str);
        let wanted_kind = query.kind.as_ref().map(PlaceKindKey::as_str);
        let having: Vec<&str> = query.having.iter().map(AttributeKey::as_str).collect();
        let yes = value::to_json(&AttributeValue::Boolean(true));
        let total = transaction
            .query_one(
                concat!("SELECT count(*) ", matching!()),
                &[&wanted_area, &wanted_kind, &having, &yes],
            )
            .await
            .map_err(database)?;
        let skip = i64::from(query.page.get() - 1) * i64::from(PER_PAGE);
        let rows = transaction
            .query(
                concat!(
                    "SELECT p.id, p.kind, p.name_ja, p.name_kana, p.name_en, p.area_code, \
                     a.name AS area_name, p.address ",
                    matching!(),
                    "ORDER BY p.sort_key COLLATE \"C\", p.id LIMIT $5 OFFSET $6"
                ),
                &[
                    &wanted_area,
                    &wanted_kind,
                    &having,
                    &yes,
                    &i64::from(PER_PAGE),
                    &skip,
                ],
            )
            .await
            .map_err(database)?;
        let ids: Vec<Uuid> = rows.iter().map(|row| row.get("id")).collect();
        let mut conditions = self.conditions(&transaction, &ids).await?;
        let places = rows
            .iter()
            .map(|row| {
                let id: Uuid = row.get("id");
                let mut headlines = conditions.remove(&id).unwrap_or_default();
                headlines.retain(|published| {
                    self.vocabulary
                        .attribute(&published.attribute)
                        .is_some_and(satorom_domain::vocabulary::AttributeDef::is_headline)
                });
                Ok(PlaceSummary {
                    id: PlaceId::from_uuid(id),
                    kind: kind(row)?,
                    name: name(row)?,
                    area: area_of(row)?,
                    address: address_of(row)?,
                    headlines,
                })
            })
            .collect::<Result<Vec<_>, StoreError>>()?;
        Ok(PlacePage {
            places,
            total: count(total.get(0))?,
            page: query.page,
        })
    }

    async fn read_place(&self, id: PlaceId) -> Result<Option<PlaceDetail>, StoreError> {
        let mut client = connect::connection(&self.pool).await?;
        let transaction = read(&mut client).await?;
        let id = id.as_uuid();
        let Some(row) = transaction
            .query_opt(
                "SELECT p.id, p.kind, p.name_ja, p.name_kana, p.name_en, p.area_code, \
                 a.name AS area_name, p.address, p.whereabouts, p.lon, p.lat \
                 FROM pub.place p LEFT JOIN pub.area a ON a.code = p.area_code \
                 WHERE p.id = $1",
                &[&id],
            )
            .await
            .map_err(database)?
        else {
            return Ok(None);
        };
        let sources = transaction
            .query(
                "SELECT s.slug, s.kind, s.title, s.publisher, s.license, s.attribution, s.url \
                 FROM pub.place_source ps JOIN pub.source s ON s.slug = ps.source_slug \
                 WHERE ps.place_id = $1 ORDER BY ps.position",
                &[&id],
            )
            .await
            .map_err(database)?
            .iter()
            .map(record::source_from)
            .collect::<Result<Vec<Source>, _>>()?;
        let conditions = self
            .conditions(&transaction, &[id])
            .await?
            .remove(&id)
            .unwrap_or_default();
        let optional = |column: &str| row.get::<_, Option<&str>>(column);
        let area = area_of(&row)?;
        let place = PublishedPlace {
            id: PlaceId::from_uuid(id),
            kind: kind(&row)?,
            name: name(&row)?,
            area: area.as_ref().map(|area| area.code.clone()),
            address: address_of(&row)?,
            whereabouts: optional("whereabouts")
                .map(Whereabouts::new)
                .transpose()
                .map_err(unreadable)?,
            location: match (row.get("lon"), row.get("lat")) {
                (Some(lon), Some(lat)) => Some(LonLat::new(lon, lat).map_err(unreadable)?),
                _ => None,
            },
            conditions,
            sources: sources.iter().map(Source::id).collect::<Vec<SourceId>>(),
        };
        Ok(Some(PlaceDetail {
            place,
            area,
            sources,
        }))
    }

    async fn read_sources(&self) -> Result<Vec<SourceListing>, StoreError> {
        let client = connect::connection(&self.pool).await?;
        client
            .query(
                "SELECT slug, kind, title, publisher, license, attribution, url, as_of, places \
                 FROM pub.source ORDER BY slug COLLATE \"C\"",
                &[],
            )
            .await
            .map_err(database)?
            .iter()
            .map(|row| {
                Ok(SourceListing {
                    source: record::source_from(row)?,
                    as_of: row.get("as_of"),
                    places: count(row.get("places"))?,
                })
            })
            .collect()
    }

    /// The conditions of the places, in the display order of the vocabulary.
    async fn conditions(
        &self,
        transaction: &Transaction<'_>,
        places: &[Uuid],
    ) -> Result<HashMap<Uuid, Vec<PublishedCondition>>, StoreError> {
        let rows = transaction
            .query(
                "SELECT place_id, attribute, value, agreement, last_confirmed_on, fresh_until, \
                 supporting_sources, methods, differences \
                 FROM pub.condition WHERE place_id = ANY($1)",
                &[&places],
            )
            .await
            .map_err(database)?;
        let mut by_place: HashMap<Uuid, Vec<PublishedCondition>> = HashMap::new();
        for row in &rows {
            by_place
                .entry(row.get("place_id"))
                .or_default()
                .push(condition(row)?);
        }
        for conditions in by_place.values_mut() {
            conditions.sort_by_key(|one| {
                self.vocabulary
                    .position(&one.attribute)
                    .unwrap_or(usize::MAX)
            });
        }
        Ok(by_place)
    }
}

impl Catalog for PgCatalog {
    async fn areas(&self) -> Result<Vec<AreaCount>, CatalogError> {
        self.read_areas().await.map_err(CatalogError::new)
    }

    async fn places(&self, query: &PlaceQuery) -> Result<PlacePage, CatalogError> {
        self.read_places(query).await.map_err(CatalogError::new)
    }

    async fn place(&self, id: PlaceId) -> Result<Option<PlaceDetail>, CatalogError> {
        self.read_place(id).await.map_err(CatalogError::new)
    }

    async fn sources(&self) -> Result<Vec<SourceListing>, CatalogError> {
        self.read_sources().await.map_err(CatalogError::new)
    }
}

/// A transaction that sees one state of the projection throughout, so that a
/// list and its count agree while an import is under way.
async fn read(client: &mut Object) -> Result<Transaction<'_>, StoreError> {
    client
        .build_transaction()
        .isolation_level(IsolationLevel::RepeatableRead)
        .read_only(true)
        .start()
        .await
        .map_err(database)
}

fn count(number: i64) -> Result<u64, StoreError> {
    u64::try_from(number).map_err(|_| unreadable("a count below zero"))
}

fn area(code: &str, name: String) -> Result<Area, StoreError> {
    Ok(Area {
        code: LocalGovernmentCode::parse(code).map_err(unreadable)?,
        name,
    })
}

/// The area of a place, from the columns `area_code` and `area_name`.
fn area_of(row: &Row) -> Result<Option<Area>, StoreError> {
    match (
        row.get::<_, Option<&str>>("area_code"),
        row.get::<_, Option<String>>("area_name"),
    ) {
        (Some(code), Some(name)) => area(code, name).map(Some),
        (None, _) => Ok(None),
        (Some(code), None) => Err(unreadable(format_args!("the area {code} has no name"))),
    }
}

fn kind(row: &Row) -> Result<PlaceKindKey, StoreError> {
    PlaceKindKey::new(row.get("kind")).map_err(unreadable)
}

fn name(row: &Row) -> Result<PlaceName, StoreError> {
    PlaceName::new(row.get("name_ja"), row.get("name_kana"), row.get("name_en")).map_err(unreadable)
}

fn address_of(row: &Row) -> Result<Option<Address>, StoreError> {
    row.get::<_, Option<&str>>("address")
        .map(Address::new)
        .transpose()
        .map_err(unreadable)
}

fn date(text: &str) -> Result<Date, StoreError> {
    let format =
        format_description::parse_borrowed::<2>("[year]-[month]-[day]").map_err(unreadable)?;
    Date::parse(text, &format).map_err(unreadable)
}

fn method(name: &str) -> Result<Method, StoreError> {
    Method::from_name(name).ok_or_else(|| unreadable(format_args!("the method {name}")))
}

fn difference(stored: &Value) -> Result<Difference, StoreError> {
    let text = |member: &str| {
        stored
            .get(member)
            .and_then(Value::as_str)
            .ok_or_else(|| unreadable(format_args!("the difference {stored}")))
    };
    Ok(Difference {
        value: value::from_json(
            stored
                .get("value")
                .ok_or_else(|| unreadable(format_args!("the difference {stored}")))?,
        )?,
        date: date(text("date")?)?,
        method: method(text("method")?)?,
        standing: match text("standing")? {
            "current" => Standing::Current,
            "earlier" => Standing::Earlier,
            other => return Err(unreadable(format_args!("the standing {other}"))),
        },
    })
}

fn condition(row: &Row) -> Result<PublishedCondition, StoreError> {
    let agreement = match row.get("agreement") {
        "agreed" => Agreement::Agreed,
        "disputed" => Agreement::Disputed,
        other => return Err(unreadable(format_args!("the agreement {other}"))),
    };
    let differences: Value = row.get("differences");
    let supporting: i64 = row.get("supporting_sources");
    Ok(PublishedCondition {
        attribute: AttributeKey::new(row.get("attribute")).map_err(unreadable)?,
        condition: Condition {
            value: value::from_json(&row.get::<_, Value>("value"))?,
            agreement,
            last_confirmed_on: row.get("last_confirmed_on"),
            fresh_until: row.get("fresh_until"),
            supporting_sources: u32::try_from(supporting).map_err(unreadable)?,
            methods: row
                .get::<_, Vec<&str>>("methods")
                .into_iter()
                .map(method)
                .collect::<Result<_, _>>()?,
            differences: differences
                .as_array()
                .ok_or_else(|| unreadable("the differences of a condition"))?
                .iter()
                .map(difference)
                .collect::<Result<_, _>>()?,
        },
    })
}
