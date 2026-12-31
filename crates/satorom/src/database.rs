//! The commands that need the database: looking after its schema, importing
//! a dataset into it, making the public places again, and serving them.
//!
//! Each connects as one role only, which the store checks before anything
//! else is asked of the database. Where the address names no user, the role
//! of the command is the one that signs in, and where that fails the operator
//! is told what to do about it.

use std::env;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, anyhow, bail};
use satorom_domain::ingest::BatchId;
use satorom_domain::text::is_bidi_format;
use satorom_domain::vocabulary::Vocabulary;
use satorom_store::{
    Applied, DatabaseAddress, Keeper, Outcome, Owner, PgCatalog, Recorded, SchemaStatus,
    StoreError, TakenAway, Withdrawals,
};
use satorom_web::{Clock, Mode, Site, router};
use time::OffsetDateTime;

use crate::serving::Start;
use crate::{check, output, serving, settings};

#[cfg(test)]
mod tests;

fn address() -> anyhow::Result<DatabaseAddress> {
    address_of(settings::database(settings::of_the_process)?)
}

/// The address that the setting gives, and without one that of a site that
/// sets nothing.
fn address_of(setting: Option<String>) -> anyhow::Result<DatabaseAddress> {
    Ok(match setting {
        Some(text) => text.parse()?,
        None => DatabaseAddress::without_setting(),
    })
}

/// Runs what a command does with the database, and says a failure of the way
/// into it in the words for an operator. `form` is the command as its help
/// writes it.
fn at_the_database(
    form: &str,
    command: impl Future<Output = anyhow::Result<()>>,
) -> anyhow::Result<()> {
    serving::runtime()?
        .block_on(command)
        .map_err(|error| match error.downcast::<StoreError>() {
            Ok(error) => in_words(error, form),
            Err(other) => other,
        })
}

/// What the operator is told of a failure of the store: at the first
/// connection, and at any later one.
fn in_words(error: StoreError, form: &str) -> anyhow::Error {
    let words = match &error {
        StoreError::SignInAtSocket {
            role, from_setting, ..
        } => {
            let arguments: Vec<OsString> = env::args_os().skip(1).collect();
            let line = line_to_type(role, *from_setting, &arguments, form);
            as_another_user(role, &line)
        }
        StoreError::SignInWithPassword { .. }
        | StoreError::NoSuchDatabase(_)
        | StoreError::NotAtTheSocket(_) => error.to_string(),
        _ => return error.into(),
    };
    // What the database said helps to find a fault, and is not what an
    // operator is told.
    tracing::debug!("{:#}", anyhow::Error::from(error));
    anyhow!(words)
}

/// What is said where the database did not let in the role of a command over
/// a local socket, where it goes by the name of the system user.
pub(crate) fn as_another_user(role: &str, line: &str) -> String {
    format!(
        "the database did not let this command in as the role {role}. Run the command as the \
         system user of that name:\n  {line}\nIf the database refuses that user as well, the role \
         or the user is not there yet: an installation by the guide creates both"
    )
}

/// The line that runs the command again as the system user of a role, made to
/// be pasted into a shell.
///
/// `sudo` hands no variable on, so where the address came from the setting the
/// line says to keep it. It names the variable and nothing of what it holds.
/// Where an argument cannot be repeated safely, the line has the command in
/// the words of its help.
fn line_to_type(role: &str, from_setting: bool, arguments: &[OsString], form: &str) -> String {
    // A character that the terminal acts on, or that makes a line read as
    // another than it is.
    let hides = |character: char| character.is_control() || is_bidi_format(character);
    let given: Option<Vec<String>> = arguments
        .iter()
        .map(|argument| {
            argument
                .to_str()
                .filter(|text| !text.chars().any(hides))
                .map(for_a_shell)
        })
        .collect();
    let rest = given.map_or_else(|| form.to_owned(), |words| words.join(" "));
    let keep = if from_setting {
        format!(" --preserve-env={}", settings::DATABASE_URL)
    } else {
        String::new()
    };
    format!("sudo -u {role}{keep} satorom {rest}")
}

/// An argument as a shell reads it back.
fn for_a_shell(argument: &str) -> String {
    let plain =
        |character: char| character.is_ascii_alphanumeric() || "_@%+=:,./-".contains(character);
    // At the beginning of a word, `zsh` puts the path of a command in the
    // place of `=` and what follows it.
    if !argument.is_empty() && !argument.starts_with('=') && argument.chars().all(plain) {
        argument.to_owned()
    } else {
        format!("'{}'", argument.replace('\'', r"'\''"))
    }
}

fn vocabulary() -> anyhow::Result<Vocabulary> {
    Vocabulary::builtin().context("the built-in vocabulary cannot be read")
}

/// `db status`: lists the migrations that are applied and those that wait.
pub(crate) fn status() -> anyhow::Result<()> {
    let address = address()?;
    at_the_database("db status", async {
        let status = Owner::connect(&address).await?.status().await?;
        output::print(&describe_status(&status)?)?;
        status.check()?;
        Ok(())
    })
}

fn describe_status(status: &SchemaStatus) -> anyhow::Result<String> {
    let mut text = String::new();
    for name in &status.applied {
        let note = if status.changed.contains(name) {
            ", and changed since"
        } else if status
            .unknown
            .iter()
            .any(|version| name.starts_with(&format!("{version:04}_")))
        {
            ", and not known to this program"
        } else {
            ""
        };
        writeln!(text, "{name:<30} applied{note}")?;
    }
    for name in &status.waiting {
        writeln!(text, "{name:<30} waits")?;
    }
    if status.unknown.is_empty() && status.changed.is_empty() {
        writeln!(text)?;
        match status.waiting.len() {
            0 => writeln!(
                text,
                "The database has the schema that this program expects."
            )?,
            waiting => writeln!(
                text,
                "Migrations that wait: {waiting}. Run `satorom db migrate`."
            )?,
        }
    }
    Ok(text)
}

/// `db migrate`: applies the migrations that wait.
pub(crate) fn migrate() -> anyhow::Result<()> {
    let address = address()?;
    at_the_database("db migrate", async {
        let applied = Owner::connect(&address).await?.migrate().await?;
        if applied.is_empty() {
            return output::print(
                "Nothing to apply: the database has the schema that this program expects.\n",
            );
        }
        let mut made = String::new();
        for name in &applied {
            writeln!(made, "Applied {name}.")?;
        }
        let report = format!("{made}The database has the schema that this program expects.\n");
        output::print_after_a_change(&report, &made)
    })
}

/// `import apply`: imports a dataset and publishes what speaks for its
/// source afterwards, in one transaction.
pub(crate) fn apply(manifest: &Path, data: &Path, allow_withdrawals: bool) -> anyhow::Result<()> {
    let address = address()?;
    let vocabulary = vocabulary()?;
    let withdrawals = if allow_withdrawals {
        Withdrawals::Allow
    } else {
        Withdrawals::Refuse
    };
    at_the_database("import apply MANIFEST DATA", async {
        // The role is checked before anything is read.
        let keeper = Keeper::connect(&address).await?;
        let (manifest, bytes) = check::read(manifest, data)?;
        let (report, batch) = check::describe(&manifest, &bytes, OffsetDateTime::now_utc())?;
        let outcome = keeper.apply(&vocabulary, &batch, withdrawals).await?;
        match outcome {
            Outcome::Applied(applied) => {
                let made = sentences(batch.id, &applied);
                output::print_after_a_change(&format!("{report}{made}"), &made)
            }
            Outcome::Refused(taken) => {
                let refusal = refusal(&taken)?;
                // Why nothing was stored is said whether or not the report of
                // the file can be written.
                match output::print(&report) {
                    Ok(()) => bail!("{refusal}"),
                    Err(error) => bail!("{refusal}\n{error:#}"),
                }
            }
        }
    })
}

/// The two sentences of an import: what was recorded, and what speaks for
/// the source now.
fn sentences(batch: BatchId, applied: &Applied) -> String {
    let recorded = match applied.recorded {
        Recorded::Stored => format!("Stored as batch {batch}."),
        Recorded::ReadAgain => format!(
            "Read in again as batch {batch}: this file was imported before with this manifest."
        ),
    };
    let speaking = applied.speaking;
    let (other, as_of) = (speaking.batch, speaking.as_of);
    let spoken = match (other == batch, speaking.changed) {
        (true, true) => "This batch speaks for its source now.".to_owned(),
        (true, false) => "This batch spoke for its source already. Nothing that is published \
                          has changed."
            .to_owned(),
        (false, false) => format!(
            "Batch {other}, as of {as_of}, speaks for this source as before. Nothing that is \
             published has changed."
        ),
        (false, true) => format!(
            "Batch {other}, as of {as_of}, speaks for this source now: it is newer than this \
             file as its manifest dates it."
        ),
    };
    format!("{recorded}\n{spoken}\n")
}

/// Why an import that would take something from the public pages was not
/// made, and what it would have taken.
fn refusal(taken: &TakenAway) -> anyhow::Result<String> {
    let mut text = String::from(
        "nothing was stored, because this import would take away what is published.\n",
    );
    let list = |text: &mut String, names: &[String], count: u64| -> std::fmt::Result {
        for name in names {
            writeln!(text, "  {name}")?;
        }
        let more = count.saturating_sub(names.len() as u64);
        if more > 0 {
            writeln!(text, "  and {more} more")?;
        }
        Ok(())
    };
    writeln!(text, "Places that would be withdrawn: {}", taken.places)?;
    list(&mut text, &taken.place_names, taken.places)?;
    writeln!(
        text,
        "Statements that would no longer be made: {}, about places that stay: {}",
        taken.statements, taken.statement_places
    )?;
    list(
        &mut text,
        &taken.statement_place_names,
        taken.statement_places,
    )?;
    text.push_str(
        "If this is what the source says now, run the command again with --allow-withdrawals.",
    );
    Ok(text)
}

/// `publication rebuild`: makes the public places again from the records.
pub(crate) fn rebuild() -> anyhow::Result<()> {
    let address = address()?;
    let vocabulary = vocabulary()?;
    at_the_database("publication rebuild", async {
        let made = Keeper::connect(&address)
            .await?
            .rebuild(&vocabulary)
            .await?;
        let made = format!(
            "The public places were made again from the records. Places: {}. Sources: {}.\n",
            made.places, made.sources
        );
        output::print_after_a_change(&made, &made)
    })
}

/// `serve`: serves the published places, after the checks of the start.
pub(crate) fn serve(start: Start) -> anyhow::Result<()> {
    let address = address()?;
    let vocabulary = vocabulary()?;
    at_the_database("serve", async {
        let catalog = PgCatalog::open(&address, vocabulary.clone()).await?;
        let site = router(Site {
            catalog,
            vocabulary,
            clock: Clock::Japan,
            mode: Mode::Live,
        })
        .context("the site cannot be made")?;
        serving::serve(start, site, "serving the published places").await
    })
}
