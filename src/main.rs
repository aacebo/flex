use clap::Parser;

mod commands;
mod error;

pub use error::*;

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
        Ok(()) => {
            std::process::exit(0);
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
