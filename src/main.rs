use clap::{CommandFactory, Parser};

mod commands;

fn error(kind: clap::error::ErrorKind, message: impl std::fmt::Display) -> clap::Error {
    Argv::command().error(kind, message)
}

#[derive(Debug, clap::Parser)]
#[command(version, about, long_about)]
struct Argv {
    #[command(subcommand)]
    command: commands::Command,
}

#[tokio::main]
async fn main() {
    let argv = Argv::parse();

    match commands::run(argv.command).await {
        Ok(()) => {}
        Err(err) => err.exit(),
    }
}
