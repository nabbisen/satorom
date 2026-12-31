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

/// The folder of the local socket of the database, where Debian puts it.
pub(crate) const SOCKET_FOLDER: &str = "/var/run/postgresql";

/// The name of the database of a site that gives no address.
pub(crate) const DATABASE: &str = "satorom";

/// The address of a database on this machine.
#[derive(Clone)]
pub struct DatabaseAddress {
    config: Config,
    /// Whether the address is the one of a site that gives none.
    without_setting: bool,
}

impl DatabaseAddress {
    /// The address of a site that gives none: the local socket of the system,
    /// and the database `satorom`. It names no user, so a command signs in as
    /// its own role.
    #[must_use]
    pub fn without_setting() -> Self {
        let mut config = Config::new();
        config.host(SOCKET_FOLDER).dbname(DATABASE);
        Self {
            config,
            without_setting: true,
        }
    }

    /// The configuration of the driver for a command that needs a role. Where
    /// the address names no user, the user is that role.
    pub(crate) fn config_for(&self, role: &str) -> Config {
        let mut config = self.config.clone();
        if !self.names_a_user() {
            config.user(role);
        }
        config
    }

    /// Whether the address says who signs in. An empty name is no name.
    pub(crate) fn names_a_user(&self) -> bool {
        self.user().is_some()
    }

    /// Who signs in, where the address says it. An empty name is no name.
    pub(crate) fn user(&self) -> Option<&str> {
        self.config.get_user().filter(|user| !user.is_empty())
    }

    /// Whether every way to the database that the address names is a local
    /// socket.
    pub(crate) fn is_local_socket(&self) -> bool {
        self.config.get_hostaddrs().is_empty() && self.config.get_hosts().iter().all(is_socket)
    }

    pub(crate) fn is_without_setting(&self) -> bool {
        self.without_setting
    }

    /// An address that is treated as the one without a setting, and leads
    /// elsewhere: no gate has a database at the socket of the system.
    #[cfg(test)]
    pub(crate) fn treated_as_without_setting(mut self) -> Self {
        self.without_setting = true;
        self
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
        Ok(Self {
            config,
            without_setting: false,
        })
    }
}

fn is_socket(host: &Host) -> bool {
    match host {
        Host::Tcp(_) => false,
        #[cfg(unix)]
        Host::Unix(_) => true,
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
