mod down;
mod login;
mod up;

use crate::Error;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    #[command(about = "Login to an account/tenant")]
    Login,

    #[command(about = "Create and start resources")]
    Up(up::Args),

    #[command(about = "Stop and remove resources")]
    Down(down::Args),
}

pub async fn run(cmd: Command) -> Result<(), Error> {
    match cmd {
        Command::Login => login::run().await,
        Command::Up(args) => up::run(args).await,
        Command::Down(args) => down::run(args).await,
    }
}
