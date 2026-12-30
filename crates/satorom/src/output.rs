//! What a command prints: one way of writing it, for every command.
//!
//! The reader of a pipe can be gone and a disk can be full. That is a failure
//! which the program reports like any other, and no reason to end in a panic.

use std::io::{self, Write};

use anyhow::{Context as _, anyhow};

#[cfg(test)]
mod tests;

/// Writes what a command prints to the standard output stream.
///
/// # Errors
///
/// Fails when the stream cannot be written.
pub(crate) fn print(text: &str) -> anyhow::Result<()> {
    write(io::stdout().lock(), text)
}

/// Writes the report of a command that has changed the database.
///
/// # Errors
///
/// Fails when the standard output stream cannot be written. The failure says
/// first that the database was changed, and repeats `made`, which is what was
/// made of it: whoever reads the failure must not take the change for undone.
pub(crate) fn print_after_a_change(report: &str, made: &str) -> anyhow::Result<()> {
    print(report).map_err(|error| after_a_change(&error, made))
}

fn write(mut to: impl Write, text: &str) -> anyhow::Result<()> {
    to.write_all(text.as_bytes())
        .and_then(|()| to.flush())
        .context("the output could not be written")
}

fn after_a_change(error: &anyhow::Error, made: &str) -> anyhow::Error {
    // Without the last line break: the program ends the message with one.
    anyhow!(
        "the database was changed, but {error:#}\n{}",
        made.trim_end()
    )
}
