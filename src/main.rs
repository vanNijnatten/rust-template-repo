//! Command-line entry point of the Rust Template Repo.
//!
//! Parses arguments, sets up logging, calls the library, and maps errors to exit codes.
//! All logic lives in the library.

use std::process::ExitCode;

use anyhow::Context;
use clap::{ArgAction, Parser};
use tracing_subscriber::EnvFilter;

/// Prints a greeting.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// Who to greet
    #[arg(short, long, default_value = "world")]
    name: String,

    /// Increase log detail (-v info, -vv debug, -vvv trace)
    #[arg(short, long, action = ArgAction::Count)]
    verbose: u8,
}

/// Runs the program and returns exit code 0 on success, 1 on error.
///
/// clap exits with code 2 by itself on usage errors.
fn main() -> ExitCode {
    let cli = Cli::parse();
    init_logging(cli.verbose);
    match greet(&cli.name) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

/// Writes the greeting to stdout, turning library errors into actionable messages.
fn greet(name: &str) -> anyhow::Result<()> {
    match rust_template_repo::run(name, &mut std::io::stdout().lock()) {
        Ok(()) => Ok(()),
        Err(rust_template_repo::Error::EmptyName) => {
            anyhow::bail!("name must not be empty; pass a name with --name <NAME>")
        }
        Err(err) => Err(err).context("could not print the greeting"),
    }
}

/// Sends structured logs to stderr. `RUST_LOG` wins over the `-v` count.
fn init_logging(verbosity: u8) {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(level_for(verbosity)));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();
}

/// Maps the `-v` count to a log level: 0 = warn, 1 = info, 2 = debug, 3 or more = trace.
fn level_for(verbosity: u8) -> &'static str {
    match verbosity {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    }
}
