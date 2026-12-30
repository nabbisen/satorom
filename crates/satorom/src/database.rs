//! The commands that need the database: looking after its schema, importing
//! a dataset into it, making the public places again, and serving them.
//!
//! Each connects as one role only, which the store checks before anything
//! else is asked of the database.

use std::env::{self, VarError};
use std::fmt::Write as _;
use std::net::SocketAddr;
use std::path::Path;

use anyhow::{Context, bail};
use satorom_domain::ingest::BatchId;
use satorom_domain::vocabulary::Vocabulary;
use satorom_store::{
    Applied, DatabaseAddress, Keeper, Outcome, Owner, PgCatalog, Recorded, SchemaStatus, TakenAway,
    Withdrawals,
};
use satorom_web::{Clock, Mode, Site, router};
use time::OffsetDateTime;

use crate::output;
use crate::{check, serving};

#[cfg(test)]
mod tests;

/// The setting that holds the address of the database. There is no option
/// for it: a command line can be seen by other users of the machine.
const SETTING: &str = "SATOROM_DATABASE_URL";

fn address() -> anyhow::Result<DatabaseAddress> {
    let text = env::var(SETTING).map_err(|error| match error {
        VarError::NotPresent => anyhow::anyhow!(
            "{SETTING} is not set: set it to the address of the database, for the role that the \
             command needs"
        ),
        VarError::NotUnicode(_) => anyhow::anyhow!("{SETTING} is not text"),
    })?;
    Ok(text.parse()?)
}

fn vocabulary() -> anyhow::Result<Vocabulary> {
    Vocabulary::builtin().context("the built-in vocabulary cannot be read")
}

/// `db status`: lists the migrations that are applied and those that wait.
pub(crate) fn status() -> anyhow::Result<()> {
    let address = address()?;
    serving::runtime()?.block_on(async {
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
    serving::runtime()?.block_on(async {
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
    serving::runtime()?.block_on(async {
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
    serving::runtime()?.block_on(async {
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
pub(crate) fn serve(listen: SocketAddr) -> anyhow::Result<()> {
    let address = address()?;
    let vocabulary = vocabulary()?;
    serving::runtime()?.block_on(async {
        let catalog = PgCatalog::open(&address, vocabulary.clone()).await?;
        let site = router(Site {
            catalog,
            vocabulary,
            clock: Clock::Japan,
            mode: Mode::Live,
        })
        .context("the site cannot be made")?;
        serving::serve(listen, site, "serving the published places").await
    })
}
