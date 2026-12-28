//! What can go wrong, in words for the operator.
//!
//! A message says what is wrong and what to do, and names the role or the
//! setting. It never holds the address of the database or a password.

use std::error::Error;

/// The cause of a failure, as something that can be written to a log.
pub(crate) type Cause = Box<dyn Error + Send + Sync + 'static>;

/// Why the store could not do what was asked.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum StoreError {
    /// No connection to the database could be had.
    #[error("cannot connect to the database that SATOROM_DATABASE_URL names")]
    Connect(#[source] Cause),
    /// The database refused or failed something.
    #[error("the database could not do what was asked")]
    Database(#[source] Cause),
    /// The connection is as another role than the one that is needed.
    #[error(
        "this command needs the database role {needed}, and SATOROM_DATABASE_URL connects as \
         {given}: set it to the address for {needed}"
    )]
    Role {
        /// The role that the command needs.
        needed: &'static str,
        /// The role that the address connects as.
        given: String,
    },
    /// The database is not encoded in UTF-8.
    #[error(
        "the database is encoded in {found}, and satorom needs UTF8: make a database with \
         `createdb --encoding=UTF8 --template=template0` and use that one"
    )]
    Encoding {
        /// The encoding of the database.
        found: String,
    },
    /// Migrations of the program are not applied yet.
    #[error(
        "the database is not migrated: {waiting} of the migrations of this program wait. Run \
         `satorom db migrate`"
    )]
    MigrationsWait {
        /// How many migrations wait.
        waiting: usize,
    },
    /// The database holds a migration that the program does not know.
    #[error(
        "the database is newer than this program: it holds migration {version:04}, which the \
         program does not know. Use the version of the program that migrated it, or a later one"
    )]
    NewerDatabase {
        /// The first migration that the program does not know.
        version: i32,
    },
    /// A migration that was applied has another content now.
    #[error(
        "migration {name} is not the one that was applied to this database: a migration that \
         was applied must never change. Use the program that applied it"
    )]
    ChangedMigration {
        /// The migration that differs.
        name: String,
    },
    /// Something that the first migration needs is missing.
    #[error(
        "the database is not ready for satorom. An administrator of the database server has to \
         run these statements, connected to this database, and then give a password to each \
         role that they create:\n{statements}"
    )]
    NotReady {
        /// The statements, one on each line.
        statements: String,
    },
    /// A migration waited too long for a lock.
    #[error(
        "a migration could not have the lock that it needs, because another program holds it: \
         nothing of that migration was applied. Stop the website or try again"
    )]
    MigrationBlocked,
    /// The role of the website is an administrator of the database server.
    #[error(
        "the role satorom_web is an administrator of the database server ({attributes}), and \
         the website must not be one. Run `ALTER ROLE satorom_web NOSUPERUSER NOCREATEROLE \
         NOCREATEDB NOREPLICATION NOBYPASSRLS;`"
    )]
    Administrator {
        /// What makes it one.
        attributes: String,
    },
    /// The role of the website is a member of another role.
    #[error(
        "the role satorom_web is a member of {roles}, and the website's role may be a member of \
         no other role. Run `REVOKE {roles} FROM satorom_web;`"
    )]
    Member {
        /// The roles that it is a member of.
        roles: String,
    },
    /// The role of the website can change something, or owns something.
    #[error(
        "the role satorom_web can change the database, and the website's role may only read. An \
         administrator of the database server has to run these statements, connected to this \
         database:\n{statements}"
    )]
    CanChange {
        /// The statements that take away what is too much, one on each line.
        statements: String,
    },
    /// The role of the website has a right on the records.
    #[error(
        "the role satorom_web has a right on the schema core or on something in it, and the \
         website must have none. Run `REVOKE ALL ON SCHEMA core FROM satorom_web, PUBLIC;` and \
         the same `ON ALL TABLES IN SCHEMA core`, `ON ALL SEQUENCES IN SCHEMA core` and `ON ALL \
         FUNCTIONS IN SCHEMA core`"
    )]
    RightOnRecords,
    /// The role of the website cannot read what was published.
    #[error(
        "the role satorom_web cannot read the published tables of the schema pub: give it back \
         `USAGE` on the schema and `SELECT` on its tables"
    )]
    UnreadableProjection(#[source] Cause),
    /// The database holds something that the domain cannot take.
    #[error("the database holds something that satorom cannot read: {0}")]
    Unreadable(String),
    /// A batch cannot be stored as it is.
    #[error("the batch cannot be stored: {0}")]
    Unstorable(&'static str),
}

/// A failure of the database.
pub(crate) fn database(error: impl Into<Cause>) -> StoreError {
    StoreError::Database(error.into())
}

/// Something that was read from the database and is not what it should be.
pub(crate) fn unreadable(what: impl std::fmt::Display) -> StoreError {
    StoreError::Unreadable(what.to_string())
}
