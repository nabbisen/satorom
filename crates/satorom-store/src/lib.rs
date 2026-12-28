//! The store of satorom: `PostgreSQL` with `PostGIS`.
//!
//! The database has three schemas. `core` holds the records, which are only
//! ever added to. `pub` holds the projection, what the public may read, and
//! is made from the records by the publication step of the domain. `meta`
//! records which migrations were applied.
//!
//! Three database roles keep the three apart, and each way into the store
//! accepts one of them:
//!
//! | Type | Role | Does |
//! |---|---|---|
//! | [`Owner`] | `satorom_owner` | Migrates the database |
//! | [`Keeper`] | `satorom_keeper` | Imports batches and publishes them |
//! | [`PgCatalog`] | `satorom_web` | Reads what was published |
//!
//! The crate depends on the domain only, and no type of the database driver
//! is part of its interface.

mod address;
mod catalog;
mod connect;
mod error;
mod keeper;
mod owner;
mod projection;
mod record;
mod schema;
mod speaking;
mod value;
mod website;

#[cfg(test)]
mod testing;

pub use address::{AddressError, DatabaseAddress};
pub use catalog::PgCatalog;
pub use error::StoreError;
pub use keeper::{
    Applied, Keeper, Outcome, PlaceChanges, Rebuilt, Recorded, Speaking, TakenAway, Withdrawals,
};
pub use owner::{Owner, SchemaStatus};
