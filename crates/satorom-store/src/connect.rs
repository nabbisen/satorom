//! Connections: a small pool, as one role.

use std::time::Duration;

use deadpool_postgres::{
    Manager, ManagerConfig, Object, Pool, PoolError, RecyclingMethod, Runtime,
};
use tokio_postgres::NoTls;

use crate::address::DatabaseAddress;
use crate::error::{StoreError, database};

/// The most connections that one program holds.
const CONNECTIONS: usize = 8;
/// How long the program waits for a connection.
///
/// The tests of this crate wait longer. On a developer's machine the guard of
/// heavy runs stops them for as long as the machine is hot, and a clock does
/// not stop with them. A test of the program's commands shows that the built
/// program gives up on a database that does not answer.
const PATIENCE: Duration = Duration::from_secs(if cfg!(test) { 120 } else { 5 });

/// The role that a way into the store needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    Owner,
    Keeper,
    Web,
}

impl Role {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Owner => "satorom_owner",
            Self::Keeper => "satorom_keeper",
            Self::Web => "satorom_web",
        }
    }
}

/// A pool of connections to the address, after the first of them has shown
/// that it is as the role that is needed. Nothing else is asked before.
pub(crate) async fn pool(address: &DatabaseAddress, role: Role) -> Result<Pool, StoreError> {
    let mut config = address.config().clone();
    config.connect_timeout(PATIENCE).application_name("satorom");
    let manager = Manager::from_config(
        config,
        NoTls,
        ManagerConfig {
            // A connection that the database has closed is found before it
            // is handed out, so that the site recovers with the next request.
            recycling_method: RecyclingMethod::Verified,
        },
    );
    let pool = Pool::builder(manager)
        .max_size(CONNECTIONS)
        .wait_timeout(Some(PATIENCE))
        .create_timeout(Some(PATIENCE))
        .recycle_timeout(Some(PATIENCE))
        .runtime(Runtime::Tokio1)
        .build()
        .map_err(|error| StoreError::Connect(error.into()))?;

    let client = connection(&pool).await?;
    let row = client
        .query_one("SELECT session_user::text, current_user::text", &[])
        .await
        .map_err(database)?;
    let (session, current): (String, String) = (row.get(0), row.get(1));
    // Both have to be the role: the one that signed in, and the one whose
    // rights are used.
    for given in [session, current] {
        if given != role.name() {
            return Err(StoreError::Role {
                needed: role.name(),
                given,
            });
        }
    }
    Ok(pool)
}

/// A connection of the pool.
pub(crate) async fn connection(pool: &Pool) -> Result<Object, StoreError> {
    pool.get().await.map_err(|error| match error {
        // The pool's own words would only repeat those of the driver.
        PoolError::Backend(cause) => StoreError::Connect(cause.into()),
        other => StoreError::Connect(other.into()),
    })
}
