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
    // Before the records: it also finds what the role owns among them, and
    // says how to give that back.
    check_can_change_nothing(&client).await?;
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

/// The website may read what is published and change nothing: not `pub`, not
/// `meta`, and not the database by creating a schema in it. It owns nothing in
/// the three schemas, because an owner can give itself every right.
///
/// What is too much comes back as the statements that take it away.
async fn check_can_change_nothing(client: &Client) -> Result<(), StoreError> {
    let statements: Vec<String> = client
        .query(CHANGES, &[])
        .await
        .map_err(database)?
        .iter()
        .map(|row| format!("  {}", row.get::<_, &str>(0)))
        .collect();
    if statements.is_empty() {
        Ok(())
    } else {
        Err(StoreError::CanChange {
            statements: statements.join("\n"),
        })
    }
}

/// Lists, as statements, what the role of the session owns in the three
/// schemas, and every right but to read that it or everybody has on `pub`, on
/// `meta`, on what they hold, and to create a schema in the database.
const CHANGES: &str = "\
WITH me AS (SELECT oid FROM pg_roles WHERE rolname = current_user), \
spaces AS (SELECT oid, nspname, nspowner, coalesce(nspacl, acldefault('n', nspowner)) AS acl \
    FROM pg_namespace WHERE nspname IN ('pub', 'meta')), \
relations AS (SELECT c.oid, c.relkind, c.relowner, c.relacl, \
        format('%I.%I', s.nspname, c.relname) AS name \
    FROM pg_class c JOIN spaces s ON c.relnamespace = s.oid \
    WHERE c.relkind IN ('r', 'p', 'v', 'm', 'f', 'S')), \
owned AS (SELECT o.type, o.identity, coalesce(o.schema, o.identity) AS space \
    FROM pg_shdepend d, me, pg_identify_object(d.classid, d.objid, d.objsubid) o \
    WHERE d.refclassid = 'pg_authid'::regclass AND d.refobjid = me.oid AND d.deptype = 'o' \
        AND d.dbid = (SELECT oid FROM pg_database WHERE datname = current_database()) \
        AND (o.schema IN ('core', 'pub', 'meta') \
            OR o.type = 'schema' AND o.identity IN ('core', 'pub', 'meta'))), \
held (owner, object, grantee, privilege, grantable, reading, columns) AS ( \
    SELECT s.nspowner, 'SCHEMA ' || quote_ident(s.nspname), a.grantee, a.privilege_type, \
        a.is_grantable, 'USAGE', '' \
    FROM spaces s, aclexplode(s.acl) a \
    UNION ALL \
    SELECT r.relowner, CASE r.relkind WHEN 'S' THEN 'SEQUENCE ' ELSE 'TABLE ' END || r.name, \
        a.grantee, a.privilege_type, a.is_grantable, 'SELECT', '' \
    FROM relations r, aclexplode(r.relacl) a \
    UNION ALL \
    SELECT r.relowner, 'TABLE ' || r.name, a.grantee, a.privilege_type, a.is_grantable, \
        'SELECT', ' (' || quote_ident(c.attname) || ')' \
    FROM relations r JOIN pg_attribute c ON c.attrelid = r.oid, aclexplode(c.attacl) a \
    UNION ALL \
    SELECT p.proowner, format('ROUTINE %I.%I(%s)', s.nspname, p.proname, \
        pg_get_function_identity_arguments(p.oid)), a.grantee, a.privilege_type, \
        a.is_grantable, '', '' \
    FROM pg_proc p JOIN spaces s ON p.pronamespace = s.oid, \
        aclexplode(coalesce(p.proacl, acldefault('f', p.proowner))) a \
    UNION ALL \
    SELECT d.datdba, 'DATABASE ' || quote_ident(d.datname), a.grantee, a.privilege_type, \
        a.is_grantable, '', '' \
    FROM pg_database d, aclexplode(coalesce(d.datacl, acldefault('d', d.datdba))) a \
    WHERE d.datname = current_database() AND a.privilege_type = 'CREATE'), \
statements (step, statement) AS ( \
    SELECT 1, format('ALTER DATABASE %I OWNER TO CURRENT_USER;', d.datname) \
    FROM pg_database d, me WHERE d.datname = current_database() AND d.datdba = me.oid \
    UNION ALL \
    SELECT 1, format('ALTER %s %s OWNER TO satorom_owner;', \
        CASE type WHEN 'composite type' THEN 'TYPE' ELSE upper(type) END, identity) \
    FROM owned \
    UNION ALL \
    SELECT 2, format('GRANT %s ON %s %s TO satorom_web;', \
        CASE type WHEN 'schema' THEN 'USAGE' ELSE 'SELECT' END, \
        CASE type WHEN 'schema' THEN 'SCHEMA' ELSE 'TABLE' END, identity) \
    FROM owned \
    WHERE type IN ('schema', 'table') \
        AND (space = 'pub' OR space = 'meta' AND identity IN ('meta', 'meta.migration')) \
    UNION ALL \
    SELECT 3, format('REVOKE %s%s ON %s FROM %s;', \
        CASE WHEN privilege = reading THEN 'GRANT OPTION FOR ' ELSE '' END, \
        string_agg(privilege || columns, ', ' ORDER BY privilege, columns), object, \
        CASE grantee WHEN 0 THEN 'PUBLIC' ELSE 'satorom_web' END) \
    FROM held, me \
    WHERE grantee IN (me.oid, 0) AND NOT (grantee = me.oid AND owner = me.oid) \
        AND (privilege <> reading OR grantable) \
    GROUP BY object, grantee, privilege = reading) \
SELECT statement FROM statements ORDER BY step, statement";

/// Any right on the schema `core` or on anything in it: each is asked about,
/// because a right on a table can be held without one on its schema.
///
/// The right on a sequence is asked about inside a `CASE`: the server may ask
/// it before a plain filter has removed the tables, and the question fails for
/// what is not a sequence.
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
