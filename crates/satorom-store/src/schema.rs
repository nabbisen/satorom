//! The schema that the program expects: the migrations that are built into
//! it, and the database that they are applied to.

use std::fmt::Write as _;

use sha2::{Digest, Sha256};
use tokio_postgres::GenericClient;

use crate::error::{StoreError, database};

#[cfg(test)]
mod tests;

/// One change of the schema, built into the program.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Migration {
    pub(crate) version: i32,
    pub(crate) name: &'static str,
    pub(crate) sql: &'static str,
}

impl Migration {
    /// The name of the file of the migration, without its ending.
    pub(crate) fn file_name(&self) -> String {
        format!("{:04}_{}", self.version, self.name)
    }

    /// The SHA-256 of the migration, in hexadecimal digits.
    pub(crate) fn checksum(&self) -> String {
        let mut hex = String::with_capacity(64);
        for byte in Sha256::digest(self.sql.as_bytes()) {
            // Writing to a `String` cannot fail.
            let _ = write!(hex, "{byte:02x}");
        }
        hex
    }
}

/// The migrations of this program, in order.
pub(crate) const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "schema",
    sql: include_str!("../migrations/0001_schema.sql"),
}];

/// A migration as a release shipped it. It is held against the program's own
/// in the tests, and nothing of it is built into the program.
#[cfg(test)]
#[derive(Debug, Clone, Copy)]
pub(crate) struct ReleasedMigration {
    /// The release that shipped it first.
    pub(crate) release: &'static str,
    /// Its number.
    pub(crate) version: i32,
    /// Its name.
    pub(crate) name: &'static str,
    /// Its checksum, as [`Migration::checksum`] gives it.
    pub(crate) checksum: &'static str,
}

/// Every migration that a release has shipped, in order. It is empty because
/// nothing has been released.
///
/// The commit that makes a release adds here one entry for each migration of
/// [`MIGRATIONS`] that no earlier release shipped:
///
/// ```text
/// ReleasedMigration {
///     release: "0.1.0",
///     version: 1,
///     name: "schema",
///     checksum: "the 64 hexadecimal digits that `Migration::checksum` gives",
/// },
/// ```
///
/// An entry is never changed or removed afterwards. A database that a release
/// has made holds the checksum, and the program refuses a database whose
/// checksum differs from its own.
#[cfg(test)]
pub(crate) const RELEASED: &[ReleasedMigration] = &[];

/// What a program's migrations have not kept of those that were released: one
/// sentence for each released migration that is missing, or has another name,
/// or another text. All is kept when there is no sentence.
#[cfg(test)]
pub(crate) fn not_kept(program: &[Migration], released: &[ReleasedMigration]) -> Vec<String> {
    let mut wrong = Vec::new();
    for shipped in released {
        let ReleasedMigration {
            release,
            version,
            name,
            checksum,
        } = *shipped;
        let what = format!("migration {version:04}_{name} of release {release}");
        let Some(held) = program.iter().find(|held| held.version == version) else {
            wrong.push(format!("the {what} is missing"));
            continue;
        };
        if held.name != name {
            wrong.push(format!("the {what} is now named {}", held.file_name()));
        }
        if held.checksum() != checksum {
            wrong.push(format!("the text of the {what} was changed"));
        }
    }
    wrong
}

/// A migration as the database records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AppliedMigration {
    pub(crate) version: i32,
    pub(crate) name: String,
    pub(crate) checksum: String,
}

/// How the migrations of a database stand against those of the program.
#[derive(Debug, Default)]
pub(crate) struct Difference {
    /// Migrations of the program that are not applied, in order.
    pub(crate) waiting: Vec<Migration>,
    /// Versions that the database holds and the program does not know.
    pub(crate) unknown: Vec<i32>,
    /// Migrations that were applied with another content.
    pub(crate) changed: Vec<String>,
}

impl Difference {
    /// Compares what a database holds with what a program knows.
    pub(crate) fn between(applied: &[AppliedMigration], known: &[Migration]) -> Self {
        let mut difference = Self::default();
        for migration in known {
            match applied
                .iter()
                .find(|held| held.version == migration.version)
            {
                None => difference.waiting.push(*migration),
                Some(held) if held.checksum != migration.checksum() => {
                    difference.changed.push(migration.file_name());
                }
                Some(_) => {}
            }
        }
        difference.unknown = applied
            .iter()
            .map(|held| held.version)
            .filter(|version| known.iter().all(|migration| migration.version != *version))
            .collect();
        difference
    }

    /// Refuses what no migration could mend: a database that is newer than
    /// the program, and a migration that was changed.
    pub(crate) fn sound(&self) -> Result<(), StoreError> {
        if let Some(&version) = self.unknown.first() {
            return Err(StoreError::NewerDatabase { version });
        }
        if let Some(name) = self.changed.first() {
            return Err(StoreError::ChangedMigration { name: name.clone() });
        }
        Ok(())
    }

    /// Refuses every database but the one that the program expects.
    pub(crate) fn expected(&self) -> Result<(), StoreError> {
        self.sound()?;
        if self.waiting.is_empty() {
            Ok(())
        } else {
            Err(StoreError::MigrationsWait {
                waiting: self.waiting.len(),
            })
        }
    }
}

/// Refuses a database that is not encoded in UTF-8: the order of lists rests
/// on the encoding.
pub(crate) async fn check_encoding(client: &impl GenericClient) -> Result<(), StoreError> {
    let found: String = client
        .query_one(
            "SELECT pg_encoding_to_char(encoding)::text FROM pg_database \
             WHERE datname = current_database()",
            &[],
        )
        .await
        .map_err(database)?
        .get(0);
    if found == "UTF8" {
        Ok(())
    } else {
        Err(StoreError::Encoding { found })
    }
}

/// The migrations that are applied to the database. A database without the
/// table `meta.migration` has none, and nothing is created here.
pub(crate) async fn applied(
    client: &impl GenericClient,
) -> Result<Vec<AppliedMigration>, StoreError> {
    let recorded: bool = client
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = \
             c.relnamespace WHERE n.nspname = 'meta' AND c.relname = 'migration')",
            &[],
        )
        .await
        .map_err(database)?
        .get(0);
    if !recorded {
        return Ok(Vec::new());
    }
    let rows = client
        .query(
            "SELECT version, name, checksum FROM meta.migration ORDER BY version",
            &[],
        )
        .await
        .map_err(database)?;
    Ok(rows
        .iter()
        .map(|row| AppliedMigration {
            version: row.get(0),
            name: row.get(1),
            checksum: row.get(2),
        })
        .collect())
}

/// Refuses every database but one that is encoded in UTF-8 and holds exactly
/// the migrations of this program.
pub(crate) async fn check_expected(client: &impl GenericClient) -> Result<(), StoreError> {
    check_encoding(client).await?;
    Difference::between(&applied(client).await?, MIGRATIONS).expected()
}
