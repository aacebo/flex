mod down;
mod up;

#[derive(Debug, clap::Subcommand)]
#[command(about = "Define and run multi-resource applications")]
pub enum Command {
    #[command(about = "Create and start resources")]
    Up,

    #[command(about = "Stop and remove resources")]
    Down,
}

pub async fn run(cmd: Command) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        Command::Up => up::run().await,
        Command::Down => down::run().await,
    }
}
