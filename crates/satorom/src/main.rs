//! The satorom program.
//!
//! * `satorom demo` serves the public site with invented places, so that
//!   anyone can see and test it without a database and without real data.
//! * `satorom import check` reads a dataset exactly as an import would and
//!   reports what it would bring in. Nothing is stored.
//! * `satorom db status` and `satorom db migrate` look after the schema of
//!   the database.
//! * `satorom import apply` imports a dataset into the database and
//!   publishes it; `satorom publication rebuild` makes the public places
//!   again from the records.
//! * `satorom serve` serves the published places.
//!
//! A command that needs the database takes its address from
//! `SATOROM_DATABASE_URL`, or goes to the local socket of the system, and
//! accepts one database role.
//!
//! The log goes to the standard error stream. `--log` or `SATOROM_LOG` says
//! how much is logged, on every command. The program does not wait for that
//! stream, and does not fail with it.

mod check;
mod database;
mod demo;
mod log_writer;
mod output;
mod serving;
mod settings;

use std::io::{self, IsTerminal as _, Write as _};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use tracing::Level;
use tracing_subscriber::util::SubscriberInitExt as _;

use crate::log_writer::LogWriter;
use crate::serving::Start;
use crate::settings::LogLevel;

/// What the help of a command that needs the database says about it.
const DATABASE_HELP: &str = "The database is the one that SATOROM_DATABASE_URL names; there is \
                             no argument for it. Without it: the local socket in \
                             /var/run/postgresql, the database satorom, and the role of the \
                             command.";

/// What the program is asked to do.
#[derive(Debug, Parser)]
#[command(name = "satorom", version, about, propagate_version = true)]
struct Cli {
    // The words of the help stand here and not in a comment of documentation,
    // which would need the names of the variables marked as code.
    #[arg(
        long,
        global = true,
        value_name = "LEVEL",
        value_enum,
        help = "How much is logged, on the standard error stream. Without it: info. \
                Also taken from SATOROM_LOG."
    )]
    log: Option<LogLevel>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Serve the demonstration site: invented places, nothing stored.
    Demo(ListenArgs),
    /// Work with datasets from outside.
    #[command(subcommand)]
    Import(ImportCommand),
    #[command(
        subcommand,
        about = "Look after the schema of the database (role satorom_owner)."
    )]
    Db(DbCommand),
    #[command(
        subcommand,
        about = "Make the public places again from the records (role satorom_keeper)."
    )]
    Publication(PublicationCommand),
    #[command(
        about = "Serve the published places from the database (role satorom_web).",
        after_help = DATABASE_HELP
    )]
    Serve(ListenArgs),
}

#[derive(Debug, Args)]
struct ListenArgs {
    #[arg(
        long,
        value_name = "ADDRESS",
        value_parser = settings::listen_address,
        help = "The address to listen on, an IP address and a port. The program speaks plain \
                HTTP: anything that is reachable from outside belongs behind a proxy with TLS. \
                Without it: 127.0.0.1:8080. Also taken from SATOROM_LISTEN."
    )]
    listen: Option<SocketAddr>,

    #[arg(
        long,
        help = "Let other machines reach the program, at an address that they can reach. \
                Without it they may not. The variable takes yes or no. \
                Also taken from SATOROM_REACHABLE_FROM_OTHER_MACHINES."
    )]
    reachable_from_other_machines: bool,
}

impl ListenArgs {
    /// Reads what the arguments left to the environment, and looks whether
    /// the program may listen so.
    fn permitted(self) -> anyhow::Result<Start> {
        let listening = settings::listening(
            self.listen,
            self.reachable_from_other_machines,
            settings::of_the_process,
        )?;
        Start::check(listening)
    }
}

/// Whether the log may hold the color codes of a terminal: only where one
/// reads it, and not where `NO_COLOR` says otherwise.
fn colored_log() -> bool {
    io::stderr().is_terminal() && !settings::no_color(settings::of_the_process)
}

#[derive(Debug, Subcommand)]
enum ImportCommand {
    /// Read a dataset as an import would and report what it would bring in.
    /// Nothing is stored.
    Check {
        /// The manifest that describes the dataset: its source, its license
        /// and its date.
        manifest: PathBuf,
        /// The file of the dataset.
        data: PathBuf,
    },
    #[command(
        about = "Import a dataset into the database and publish it (role satorom_keeper).",
        after_help = DATABASE_HELP
    )]
    Apply {
        /// The manifest that describes the dataset: its source, its license
        /// and its date.
        manifest: PathBuf,
        /// The file of the dataset.
        data: PathBuf,
        /// Import even if places would be withdrawn or statements would no
        /// longer be made.
        #[arg(long)]
        allow_withdrawals: bool,
    },
}

#[derive(Debug, Subcommand)]
enum DbCommand {
    /// List the migrations that are applied and those that wait.
    #[command(after_help = DATABASE_HELP)]
    Status,
    /// Apply the migrations that wait.
    #[command(after_help = DATABASE_HELP)]
    Migrate,
}

#[derive(Debug, Subcommand)]
enum PublicationCommand {
    /// Make the public places again from the records.
    #[command(after_help = DATABASE_HELP)]
    Rebuild,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    // The log goes to standard error, so that standard output carries only
    // what was asked for. From here on whatever goes there is handed to a
    // writer of the program's own.
    let writer = match LogWriter::start(io::stderr(), log_writer::HELD) {
        Ok(writer) => writer,
        Err(error) => {
            // Without its thread there is no writer: this one line goes to the
            // stream itself.
            writeln!(io::stderr(), "satorom: the log cannot be started: {error}").ok();
            return ExitCode::FAILURE;
        }
    };
    writer.take_panics();
    // Held to the end of this function, on every way out of it.
    let _ending = writer.ending();

    match run(cli, &writer) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Where the standard error stream does not take it either, the
            // code of the end is all that can be said.
            writeln!(writer.line(), "satorom: {error:#}").ok();
            ExitCode::FAILURE
        }
    }
}

/// Reads the settings, starts the log and runs the command.
fn run(cli: Cli, writer: &LogWriter) -> anyhow::Result<()> {
    // A setting that is not understood ends the program before it does
    // anything else.
    let level = settings::log(cli.log, settings::of_the_process)?.value();
    log_writer::subscriber(Level::from(level), writer.clone(), colored_log()).init();

    match cli.command {
        Command::Demo(arguments) => demo::run(arguments.permitted()?),
        Command::Import(ImportCommand::Check { manifest, data }) => check::run(&manifest, &data),
        Command::Import(ImportCommand::Apply {
            manifest,
            data,
            allow_withdrawals,
        }) => database::apply(&manifest, &data, allow_withdrawals),
        Command::Db(DbCommand::Status) => database::status(),
        Command::Db(DbCommand::Migrate) => database::migrate(),
        Command::Publication(PublicationCommand::Rebuild) => database::rebuild(),
        Command::Serve(arguments) => database::serve(arguments.permitted()?),
    }
}
