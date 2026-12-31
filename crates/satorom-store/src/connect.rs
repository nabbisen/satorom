//! Connections: a small pool, as one role.

use std::time::Duration;

use deadpool_postgres::{
    Manager, ManagerConfig, Object, Pool, PoolError, RecyclingMethod, Runtime,
};
use tokio_postgres::NoTls;
use tokio_postgres::error::SqlState;

use crate::address::DatabaseAddress;
use crate::error::{Cause, StoreError, database};

#[cfg(test)]
mod tests;

/// The most connections that one program holds.
const CONNECTIONS: usize = 8;
/// How long the program waits for a connection.
///
/// The tests of this crate wait longer. On a developer's machine the guard of
/// heavy runs stops them for as long as the machine is hot, and a clock does
/// not stop with them. A test of the program's commands shows that the built
/// program gives up on a database that does not answer.
const PATIENCE: Duration = Duration::from_secs(if cfg!(test) { 600 } else { 5 });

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
    let mut config = address.config_for(role.name());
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

    // Why the first connection cannot be had decides what the operator is
    // told to do.
    let client = pool.get().await.map_err(|error| match error {
        PoolError::Backend(cause) => {
            let code = cause.code().cloned();
            not_connected(address, role, code.as_ref(), cause.into())
        }
        other => not_connected(address, role, None, other.into()),
    })?;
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

/// The failure of the first connection, by what the address says and by the
/// code of SQLSTATE, if the database gave one.
fn not_connected(
    address: &DatabaseAddress,
    role: Role,
    code: Option<&SqlState>,
    cause: Cause,
) -> StoreError {
    let role = role.name();
    // The class 28: the database refused the sign-in.
    let refused = code.is_some_and(|code| code.code().starts_with("28"));
    // The command chose who signs in, so what was refused is its choice. Over
    // a socket the database goes by the name of the system user, and over the
    // network of the machine it asks for a password.
    if refused && !address.names_a_user() {
        if address.is_local_socket() {
            StoreError::SignInAtSocket { role, cause }
        } else {
            StoreError::SignInWithPassword { role, cause }
        }
    } else if address.is_without_setting() {
        if code == Some(&SqlState::INVALID_CATALOG_NAME) {
            StoreError::NoSuchDatabase(cause)
        } else {
            StoreError::NotAtTheSocket(cause)
        }
    } else {
        StoreError::Connect(cause)
    }
}

/// A connection of the pool.
pub(crate) async fn connection(pool: &Pool) -> Result<Object, StoreError> {
    pool.get().await.map_err(|error| match error {
        // The pool's own words would only repeat those of the driver.
        PoolError::Backend(cause) => StoreError::Connect(cause.into()),
        other => StoreError::Connect(other.into()),
    })
}
