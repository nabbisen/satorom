//! The satorom program.
//!
//! * `satorom demo` serves the public site with invented places, so that
//!   anyone can see and test it without a database and without real data.
//! * `satorom import check` reads a dataset exactly as an import would and
//!   reports what it would bring in. Nothing is stored.

mod check;
mod demo;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use tracing_subscriber::EnvFilter;

/// What the program is asked to do.
#[derive(Debug, Parser)]
#[command(name = "satorom", version, about, propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Serve the demonstration site: invented places, nothing stored.
    Demo(DemoArgs),
    /// Work with datasets from outside.
    #[command(subcommand)]
    Import(ImportCommand),
}

#[derive(Debug, Args)]
struct DemoArgs {
    /// The address to listen on. The program speaks plain HTTP: anything
    /// that is reachable from outside belongs behind a proxy with TLS.
    #[arg(long, env = "SATOROM_LISTEN", default_value = "127.0.0.1:8080")]
    listen: SocketAddr,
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
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    // The log goes to standard error, so that standard output carries only
    // what was asked for. `SATOROM_LOG` sets how much is logged.
    let filter = EnvFilter::try_from_env("SATOROM_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();

    let done = match cli.command {
        Command::Demo(arguments) => demo::run(arguments.listen),
        Command::Import(ImportCommand::Check { manifest, data }) => check::run(&manifest, &data),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("satorom: {error:#}");
            ExitCode::FAILURE
        }
    }
}
