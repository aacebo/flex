mod down;
mod up;

#[derive(Debug, clap::Subcommand)]
#[command(about = "Define and run multi-resource applications")]
pub enum Command {
    #[command(about = "Create and start resources")]
    Up(up::Args),

    #[command(about = "Stop and remove resources")]
    Down,
}

pub async fn run(cmd: Command) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        Command::Up(args) => up::run(args).await,
        Command::Down => down::run().await,
    }
}
