//! The checks that the website makes at its start.
//!
//! What the website may read is decided by the rights of its role and not by
//! its queries. So it looks at those rights before it serves, and does not
//! start when they are wider than they should be.

use deadpool_postgres::Pool;
use tokio_postgres::Client;

use crate::address::DatabaseAddress;
use crate::connect::{self, Role};
use crate::error::{StoreError, database};
use crate::schema;

/// A pool as the role of the website, once every check has passed.
pub(crate) async fn pool(address: &DatabaseAddress) -> Result<Pool, StoreError> {
    let pool = connect::pool(address, Role::Web).await?;
    let client = connect::connection(&pool).await?;
    schema::check_encoding(&**client).await?;
    check_no_administrator(&client).await?;
    check_no_member(&client).await?;
    check_no_right_on_records(&client).await?;
    schema::check_expected(&**client).await?;
    check_projection(&client).await?;
    Ok(pool)
}

async fn check_no_administrator(client: &Client) -> Result<(), StoreError> {
    let row = client
        .query_one(
            "SELECT rolsuper, rolcreaterole, rolcreatedb, rolreplication, rolbypassrls \
             FROM pg_roles WHERE rolname = current_user",
            &[],
        )
        .await
        .map_err(database)?;
    let attributes: Vec<&str> = [
        "superuser",
        "may create roles",
        "may create databases",
        "may replicate",
        "bypasses row security",
    ]
    .into_iter()
    .enumerate()
    .filter_map(|(column, what)| row.get::<_, bool>(column).then_some(what))
    .collect();
    if attributes.is_empty() {
        Ok(())
    } else {
        Err(StoreError::Administrator {
            attributes: attributes.join(", "),
        })
    }
}

async fn check_no_member(client: &Client) -> Result<(), StoreError> {
    // A membership through another role begins with a direct one.
    let roles: Vec<String> = client
        .query(
            "SELECT quote_ident(r.rolname) FROM pg_auth_members m \
             JOIN pg_roles r ON r.oid = m.roleid JOIN pg_roles w ON w.oid = m.member \
             WHERE w.rolname = current_user ORDER BY r.rolname",
            &[],
        )
        .await
        .map_err(database)?
        .iter()
        .map(|row| row.get(0))
        .collect();
    if roles.is_empty() {
        Ok(())
    } else {
        Err(StoreError::Member {
            roles: roles.join(", "),
        })
    }
}

/// Any right on the schema `core` or on anything in it: each is asked about,
/// because a right on a table can be held without one on its schema.
async fn check_no_right_on_records(client: &Client) -> Result<(), StoreError> {
    let has: bool = client
        .query_one(
            "WITH core AS (SELECT oid FROM pg_namespace WHERE nspname = 'core'), \
             me AS (SELECT oid FROM pg_roles WHERE rolname = current_user), \
             relations AS (SELECT c.oid, c.relkind, c.relacl FROM pg_class c \
                 JOIN core ON c.relnamespace = core.oid) \
             SELECT \
                 EXISTS (SELECT 1 FROM core \
                     WHERE has_schema_privilege(core.oid, 'USAGE, CREATE')) \
                 OR EXISTS (SELECT 1 FROM relations WHERE relkind IN ('r', 'p', 'v', 'm', 'f') \
                     AND (has_table_privilege(oid, \
                             'SELECT, INSERT, UPDATE, DELETE, TRUNCATE, REFERENCES, TRIGGER') \
                         OR has_any_column_privilege(oid, 'SELECT, INSERT, UPDATE, REFERENCES'))) \
                 OR EXISTS (SELECT 1 FROM relations \
                     WHERE CASE WHEN relkind = 'S' \
                         THEN has_sequence_privilege(oid, 'USAGE, SELECT, UPDATE') END) \
                 OR EXISTS (SELECT 1 FROM relations, aclexplode(relations.relacl) AS granted, me \
                     WHERE granted.grantee IN (me.oid, 0)) \
                 OR EXISTS (SELECT 1 FROM pg_proc p JOIN core ON p.pronamespace = core.oid \
                     WHERE has_function_privilege(p.oid, 'EXECUTE'))",
            &[],
        )
        .await
        .map_err(database)?
        .get(0);
    if has {
        Err(StoreError::RightOnRecords)
    } else {
        Ok(())
    }
}

async fn check_projection(client: &Client) -> Result<(), StoreError> {
    client
        .batch_execute(
            "SELECT 1 FROM pub.place LIMIT 0; SELECT 1 FROM pub.condition LIMIT 0; \
             SELECT 1 FROM pub.place_source LIMIT 0; SELECT 1 FROM pub.source LIMIT 0; \
             SELECT 1 FROM pub.area LIMIT 0",
        )
        .await
        .map_err(|error| StoreError::UnreadableProjection(error.into()))
}
