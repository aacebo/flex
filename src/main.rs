use clap::Parser;

mod commands;

#[derive(Debug, clap::Parser)]
#[command(version, about, long_about)]
struct Argv {
    #[command(subcommand)]
    command: commands::Command,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let argv = Argv::parse();
    commands::run(argv.command).await
}
