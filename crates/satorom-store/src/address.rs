//! The address of the database, and the one rule about it: it names this
//! machine.
//!
//! The address holds a password. It is never shown: not by [`Debug`](fmt::Debug),
//! not in an error, not in a log.

use std::fmt;
use std::str::FromStr;

use tokio_postgres::Config;
use tokio_postgres::config::Host;

#[cfg(test)]
mod tests;

/// The address of a database on this machine.
#[derive(Clone)]
pub struct DatabaseAddress(Config);

impl DatabaseAddress {
    pub(crate) fn config(&self) -> &Config {
        &self.0
    }
}

impl fmt::Debug for DatabaseAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("DatabaseAddress(..)")
    }
}

impl FromStr for DatabaseAddress {
    type Err = AddressError;

    /// Reads an address in the form of a URL or of `key=value` pairs.
    ///
    /// Every host that the address names, as `host` or as `hostaddr`, has to
    /// be a local socket, `localhost`, `127.0.0.1` or `::1`.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // What the driver says about an address that it cannot read can
        // quote a part of it, so it is not passed on.
        let config = Config::from_str(text).map_err(|_| AddressError::Unreadable)?;
        let hosts = config.get_hosts();
        let addresses = config.get_hostaddrs();
        if hosts.is_empty() && addresses.is_empty() {
            return Err(AddressError::NoHost);
        }
        let local = hosts.iter().all(is_local)
            && addresses
                .iter()
                .all(|address| is_local_name(&address.to_string()));
        if !local {
            return Err(AddressError::NotThisMachine);
        }
        Ok(Self(config))
    }
}

fn is_local(host: &Host) -> bool {
    match host {
        Host::Tcp(name) => is_local_name(name),
        #[cfg(unix)]
        Host::Unix(_) => true,
    }
}

fn is_local_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("localhost") || name == "127.0.0.1" || name == "::1"
}

/// Why an address of a database is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AddressError {
    /// The text is not an address.
    #[error(
        "SATOROM_DATABASE_URL is not an address of a database that can be read: \
         write it as postgres://ROLE:PASSWORD@localhost/DATABASE"
    )]
    Unreadable,
    /// The address names no host.
    #[error("SATOROM_DATABASE_URL names no host: name a local socket, localhost, 127.0.0.1 or ::1")]
    NoHost,
    /// The address names a host that is not this machine.
    #[error(
        "SATOROM_DATABASE_URL names a host that is not this machine: a database on another \
         machine needs TLS, which is not supported yet. Name a local socket, localhost, \
         127.0.0.1 or ::1"
    )]
    NotThisMachine,
}
