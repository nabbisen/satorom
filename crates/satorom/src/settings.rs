//! The settings of the program: what its arguments and its environment say,
//! and where each setting came from. Nothing else reads the environment.
//!
//! An argument goes before its variable, and the variable is read only when
//! the argument is not given. A wrong value of an argument is refused by the
//! argument parser. A wrong value of a variable is refused here, with the
//! name of the variable.

use std::ffi::OsString;
use std::net::SocketAddr;

use anyhow::{anyhow, bail};
use clap::ValueEnum;
use tracing::Level;

#[cfg(test)]
mod tests;

pub(crate) const LOG: &str = "SATOROM_LOG";
pub(crate) const LISTEN: &str = "SATOROM_LISTEN";
pub(crate) const REACHABLE: &str = "SATOROM_REACHABLE_FROM_OTHER_MACHINES";
/// There is no argument for it: a command line can be seen by other users of
/// the machine.
pub(crate) const DATABASE_URL: &str = "SATOROM_DATABASE_URL";
/// A convention of programs that write in color.
const NO_COLOR: &str = "NO_COLOR";

/// Where the program listens when nothing says otherwise.
const WITHOUT_LISTEN: SocketAddr =
    SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 8080);

/// The most of the value of a variable that is shown, in characters.
const SHOWN: usize = 64;

/// What the environment of the process holds under a name.
pub(crate) fn of_the_process(name: &str) -> Option<OsString> {
    std::env::var_os(name)
}

/// The value of a setting, and where it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Taken<T> {
    FromTheArgument(T),
    FromTheVariable(T),
    /// Neither says anything.
    Without(T),
}

impl<T> Taken<T> {
    pub(crate) fn value(self) -> T {
        match self {
            Self::FromTheArgument(value) | Self::FromTheVariable(value) | Self::Without(value) => {
                value
            }
        }
    }
}

/// How much is logged. Any other word is refused: a setting that is not
/// understood must not decide what is left unsaid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum LogLevel {
    /// Failures.
    Error,
    /// Failures and warnings.
    Warn,
    /// Those, what is served and where, and each request.
    Info,
    /// Those, and what helps to find a fault.
    Debug,
}

impl From<LogLevel> for Level {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Error => Self::ERROR,
            LogLevel::Warn => Self::WARN,
            LogLevel::Info => Self::INFO,
            LogLevel::Debug => Self::DEBUG,
        }
    }
}

/// What the words say that an address to listen on has to be.
const LISTEN_FORM: &str = "an IP address and a port are needed, as in 127.0.0.1:8080; \
                           a name such as localhost is not taken";

/// An address to listen on. A name is not taken: it can stand for several
/// addresses.
pub(crate) fn listen_address(text: &str) -> Result<SocketAddr, &'static str> {
    text.parse().map_err(|_| LISTEN_FORM)
}

/// Where a site is served, and whether other machines may reach it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Listening {
    pub(crate) address: SocketAddr,
    pub(crate) others_may_reach: bool,
}

/// The two settings of a command that serves a site, from what its arguments
/// gave.
///
/// # Errors
///
/// Fails when a variable that is read holds what is not understood.
pub(crate) fn listening(
    address: Option<SocketAddr>,
    others_may_reach: bool,
    environment: impl Fn(&str) -> Option<OsString>,
) -> anyhow::Result<Listening> {
    Ok(Listening {
        address: listen(address, &environment)?.value(),
        others_may_reach: reachable(others_may_reach, &environment)?.value(),
    })
}

/// How much is logged.
///
/// # Errors
///
/// Fails when the variable is read and holds what is not understood.
pub(crate) fn log(
    argument: Option<LogLevel>,
    environment: impl Fn(&str) -> Option<OsString>,
) -> anyhow::Result<Taken<LogLevel>> {
    if let Some(level) = argument {
        return Ok(Taken::FromTheArgument(level));
    }
    let Some(value) = variable(LOG, environment)? else {
        return Ok(Taken::Without(LogLevel::Info));
    };
    LogLevel::from_str(&value, false)
        .map(Taken::FromTheVariable)
        .map_err(|_| not_understood(LOG, &value, "it takes error, warn, info or debug"))
}

fn listen(
    argument: Option<SocketAddr>,
    environment: impl Fn(&str) -> Option<OsString>,
) -> anyhow::Result<Taken<SocketAddr>> {
    if let Some(address) = argument {
        return Ok(Taken::FromTheArgument(address));
    }
    let Some(value) = variable(LISTEN, environment)? else {
        return Ok(Taken::Without(WITHOUT_LISTEN));
    };
    listen_address(&value)
        .map(Taken::FromTheVariable)
        .map_err(|form| not_understood(LISTEN, &value, form))
}

/// The argument takes no value: it is given or it is not.
fn reachable(
    argument: bool,
    environment: impl Fn(&str) -> Option<OsString>,
) -> anyhow::Result<Taken<bool>> {
    if argument {
        return Ok(Taken::FromTheArgument(true));
    }
    let Some(value) = variable(REACHABLE, environment)? else {
        return Ok(Taken::Without(false));
    };
    match value.as_str() {
        "yes" => Ok(Taken::FromTheVariable(true)),
        "no" => Ok(Taken::FromTheVariable(false)),
        _ => Err(not_understood(REACHABLE, &value, "it takes yes or no")),
    }
}

/// The address of the database, if the environment gives one. What it holds
/// is for the store to judge, and is never shown.
///
/// # Errors
///
/// Fails when the variable is not text.
pub(crate) fn database(
    environment: impl Fn(&str) -> Option<OsString>,
) -> anyhow::Result<Option<String>> {
    environment(DATABASE_URL)
        .map(|value| value.into_string().map_err(|_| not_text(DATABASE_URL)))
        .transpose()
}

/// Whether the environment asks for a log without color codes: `NO_COLOR` is
/// set and holds something.
pub(crate) fn no_color(environment: impl Fn(&str) -> Option<OsString>) -> bool {
    environment(NO_COLOR).is_some_and(|value| !value.is_empty())
}

/// What a variable holds, if it is set.
fn variable(
    name: &str,
    environment: impl Fn(&str) -> Option<OsString>,
) -> anyhow::Result<Option<String>> {
    let Some(value) = environment(name) else {
        return Ok(None);
    };
    let value = value.into_string().map_err(|_| not_text(name))?;
    if value.is_empty() {
        bail!("{name} is set and empty: give it a value, or unset it");
    }
    Ok(Some(value))
}

fn not_text(name: &str) -> anyhow::Error {
    anyhow!("{name} is not text")
}

fn not_understood(name: &str, value: &str, takes: &str) -> anyhow::Error {
    anyhow!(
        "{name} is set to {}, which is not understood: {takes}",
        shown(value)
    )
}

/// A value as it is shown: between quotation marks, with a character that
/// could move or hide the text of a terminal written out, as in `\u{1b}`, and
/// no more than the first characters of a long one.
fn shown(value: &str) -> String {
    let mut characters = value.chars();
    let first: String = characters.by_ref().take(SHOWN).collect();
    let mut shown = format!("{first:?}");
    if characters.next().is_some() {
        shown.insert(shown.len() - 1, '…');
    }
    shown
}
