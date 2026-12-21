mod down;
mod up;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    #[command(about = "Create and start resources")]
    Up(up::Args),

    #[command(about = "Stop and remove resources")]
    Down(down::Args),
}

pub async fn run(cmd: Command) -> Result<(), clap::Error> {
    match cmd {
        Command::Up(args) => up::run(args).await,
        Command::Down(args) => down::run(args).await,
    }
}
