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
//! `SATOROM_DATABASE_URL`, and accepts one database role.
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

use std::io::{self, IsTerminal as _, Write as _};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use tracing::Level;
use tracing_subscriber::util::SubscriberInitExt as _;

use crate::log_writer::LogWriter;

/// What the program is asked to do.
#[derive(Debug, Parser)]
#[command(name = "satorom", version, about, propagate_version = true)]
struct Cli {
    /// How much is logged, on the standard error stream.
    #[arg(
        long,
        global = true,
        env = "SATOROM_LOG",
        value_name = "LEVEL",
        value_enum,
        default_value_t = LogLevel::Info
    )]
    log: LogLevel,

    #[command(subcommand)]
    command: Command,
}

/// How much is logged. Any other word is refused: a setting that is not
/// understood must not decide what is left unsaid.
#[derive(Debug, Clone, Copy, ValueEnum)]
enum LogLevel {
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
    #[command(about = "Serve the published places from the database (role satorom_web).")]
    Serve(ListenArgs),
}

#[derive(Debug, Args)]
struct ListenArgs {
    /// The address to listen on. The program speaks plain HTTP: anything
    /// that is reachable from outside belongs behind a proxy with TLS.
    #[arg(
        long,
        env = "SATOROM_LISTEN",
        default_value = "127.0.0.1:8080",
        value_parser = listen_address
    )]
    listen: SocketAddr,
}

/// An address to listen on. A name is not taken: it can stand for several
/// addresses.
fn listen_address(text: &str) -> Result<SocketAddr, &'static str> {
    text.parse().map_err(|_| {
        "an IP address and a port are needed, as in 127.0.0.1:8080; \
         a name such as localhost is not taken"
    })
}

/// Whether the log may hold the color codes of a terminal: only where one
/// reads it, and not where `NO_COLOR` says otherwise.
fn colored_log() -> bool {
    io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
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
    #[command(about = "Import a dataset into the database and publish it (role satorom_keeper).")]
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
    Status,
    /// Apply the migrations that wait.
    Migrate,
}

#[derive(Debug, Subcommand)]
enum PublicationCommand {
    /// Make the public places again from the records.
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
    log_writer::subscriber(Level::from(cli.log), writer.clone(), colored_log()).init();

    let done = match cli.command {
        Command::Demo(arguments) => demo::run(arguments.listen),
        Command::Import(ImportCommand::Check { manifest, data }) => check::run(&manifest, &data),
        Command::Import(ImportCommand::Apply {
            manifest,
            data,
            allow_withdrawals,
        }) => database::apply(&manifest, &data, allow_withdrawals),
        Command::Db(DbCommand::Status) => database::status(),
        Command::Db(DbCommand::Migrate) => database::migrate(),
        Command::Publication(PublicationCommand::Rebuild) => database::rebuild(),
        Command::Serve(arguments) => database::serve(arguments.listen),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Where the standard error stream does not take it either, the
            // code of the end is all that can be said.
            writeln!(writer.line(), "satorom: {error:#}").ok();
            ExitCode::FAILURE
        }
    }
}
