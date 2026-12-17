mod agents;
mod compose;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    #[command(subcommand)]
    Agents(agents::Command),

    #[command(subcommand)]
    Compose(compose::Command),
}

pub async fn run(cmd: Command) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        Command::Agents(cmd) => agents::run(cmd).await,
        Command::Compose(cmd) => compose::run(cmd).await,
    }
}
