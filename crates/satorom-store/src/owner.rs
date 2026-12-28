//! The way in for `satorom_owner`: looking at the migrations and applying
//! them.

use deadpool_postgres::Pool;
use tokio_postgres::error::SqlState;
use tokio_postgres::{GenericClient, IsolationLevel, Transaction};

use crate::address::DatabaseAddress;
use crate::connect::{self, Role};
use crate::error::{StoreError, database};
use crate::schema::{self, Difference, MIGRATIONS, Migration};

#[cfg(test)]
mod tests;

/// What two runners of the first migration wait for one another by, before
/// there is a table to lock. The number means nothing.
const FIRST_MIGRATION: i64 = 0x7361_746f_726f_6d01;

/// A connection as the role that owns the database objects.
#[derive(Debug)]
pub struct Owner {
    pool: Pool,
}

/// Which migrations a database holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaStatus {
    /// The migrations that are applied, as the database names them.
    pub applied: Vec<String>,
    /// The migrations of the program that wait.
    pub waiting: Vec<String>,
    /// Versions that the database holds and the program does not know.
    pub unknown: Vec<i32>,
    /// Migrations that were applied with another content than the program has.
    pub changed: Vec<String>,
}

impl SchemaStatus {
    /// Refuses what no migration could mend: a database that is newer than
    /// the program, and a migration that was changed. Migrations that wait
    /// are not refused.
    ///
    /// # Errors
    ///
    /// Fails with the first of the two that holds.
    pub fn check(&self) -> Result<(), StoreError> {
        if let Some(&version) = self.unknown.first() {
            return Err(StoreError::NewerDatabase { version });
        }
        if let Some(name) = self.changed.first() {
            return Err(StoreError::ChangedMigration { name: name.clone() });
        }
        Ok(())
    }
}

impl Owner {
    /// Connects, and refuses every role but `satorom_owner`.
    ///
    /// # Errors
    ///
    /// Fails when the database cannot be reached or the role is another.
    pub async fn connect(address: &DatabaseAddress) -> Result<Self, StoreError> {
        Ok(Self {
            pool: connect::pool(address, Role::Owner).await?,
        })
    }

    /// Says which migrations are applied and which wait. Creates nothing.
    ///
    /// # Errors
    ///
    /// Fails when the database is not encoded in UTF-8 or cannot be read.
    pub async fn status(&self) -> Result<SchemaStatus, StoreError> {
        let client = connect::connection(&self.pool).await?;
        schema::check_encoding(&**client).await?;
        let applied = schema::applied(&**client).await?;
        let difference = Difference::between(&applied, MIGRATIONS);
        Ok(SchemaStatus {
            applied: applied
                .iter()
                .map(|held| format!("{:04}_{}", held.version, held.name))
                .collect(),
            waiting: difference
                .waiting
                .iter()
                .map(Migration::file_name)
                .collect(),
            unknown: difference.unknown,
            changed: difference.changed,
        })
    }

    /// Applies the migrations that wait, each in a transaction of its own,
    /// and returns their names.
    ///
    /// No writer works while a migration is applied, and no two runners work
    /// at the same time.
    ///
    /// # Errors
    ///
    /// Fails when the database is not one that can be migrated: not encoded
    /// in UTF-8, newer than the program, holding a changed migration, or
    /// lacking something that an administrator has to set up.
    pub async fn migrate(&self) -> Result<Vec<String>, StoreError> {
        self.apply(MIGRATIONS).await
    }

    async fn apply(&self, migrations: &[Migration]) -> Result<Vec<String>, StoreError> {
        let mut client = connect::connection(&self.pool).await?;
        schema::check_encoding(&**client).await?;
        let mut done = Vec::new();
        loop {
            let transaction = client
                .build_transaction()
                .isolation_level(IsolationLevel::ReadCommitted)
                .start()
                .await
                .map_err(database)?;
            keep_out_writers_and_runners(&transaction).await?;
            // Read under the lock: another runner may just have been here.
            let applied = schema::applied(&*transaction).await?;
            let difference = Difference::between(&applied, migrations);
            difference.sound()?;
            let Some(next) = difference.waiting.first() else {
                return Ok(done);
            };
            if next.version == 1 {
                check_ready(&*transaction).await?;
            }
            run(&transaction, next).await?;
            transaction.commit().await.map_err(database)?;
            done.push(next.file_name());
        }
    }
}

/// Takes the lock that writers take, so that none of them works while a
/// migration is applied. Before the first migration there is no table to
/// lock, and no writer either; runners then wait for one another alone.
async fn keep_out_writers_and_runners(transaction: &Transaction<'_>) -> Result<(), StoreError> {
    if !has_table_of_writers(transaction).await? {
        transaction
            .execute("SELECT pg_advisory_xact_lock($1)", &[&FIRST_MIGRATION])
            .await
            .map_err(database)?;
    }
    if has_table_of_writers(transaction).await? {
        transaction
            .batch_execute("LOCK TABLE core.writing IN SHARE ROW EXCLUSIVE MODE")
            .await
            .map_err(database)?;
    }
    Ok(())
}

async fn has_table_of_writers(transaction: &Transaction<'_>) -> Result<bool, StoreError> {
    Ok(transaction
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = \
             c.relnamespace WHERE n.nspname = 'core' AND c.relname = 'writing')",
            &[],
        )
        .await
        .map_err(database)?
        .get(0))
}

/// Applies one migration and records it.
async fn run(transaction: &Transaction<'_>, migration: &Migration) -> Result<(), StoreError> {
    // A change of a table waits for those who read it. It gives up after a
    // while rather than hold up every import for as long as they read.
    transaction
        .batch_execute("SET LOCAL lock_timeout = '10s'")
        .await
        .map_err(database)?;
    transaction
        .batch_execute(migration.sql)
        .await
        .map_err(|error| {
            if error.code() == Some(&SqlState::LOCK_NOT_AVAILABLE) {
                StoreError::MigrationBlocked
            } else {
                database(error)
            }
        })?;
    transaction
        .execute(
            "INSERT INTO meta.migration (version, name, checksum) VALUES ($1, $2, $3)",
            &[&migration.version, &migration.name, &migration.checksum()],
        )
        .await
        .map_err(database)?;
    Ok(())
}

/// Refuses a database that lacks what only an administrator can set up, with
/// the statements that set it up.
async fn check_ready(client: &impl GenericClient) -> Result<(), StoreError> {
    let row = client
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'satorom_keeper'), \
             EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'satorom_web'), \
             EXISTS (SELECT 1 FROM pg_extension WHERE extname = 'postgis'), \
             has_database_privilege(current_database(), 'CREATE'), \
             quote_ident(current_database())",
            &[],
        )
        .await
        .map_err(database)?;
    let database_name: String = row.get(4);
    let needed = [
        (
            row.get::<_, bool>(0),
            "CREATE ROLE satorom_keeper LOGIN;".to_owned(),
        ),
        (row.get(1), "CREATE ROLE satorom_web LOGIN;".to_owned()),
        (row.get(2), "CREATE EXTENSION postgis;".to_owned()),
        (
            row.get(3),
            format!("GRANT CREATE ON DATABASE {database_name} TO satorom_owner;"),
        ),
    ];
    let missing: Vec<String> = needed
        .into_iter()
        .filter(|(there, _)| !there)
        .map(|(_, statement)| format!("  {statement}"))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(StoreError::NotReady {
            statements: missing.join("\n"),
        })
    }
}
