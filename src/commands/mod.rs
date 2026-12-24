mod down;
mod login;
mod tenants;
mod up;

use flex_core::Context;

use crate::Error;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    #[command(about = "Login to an account/tenant")]
    Login,

    #[command(about = "Create and start resources")]
    Up(up::Args),

    #[command(about = "Stop and remove resources")]
    Down(down::Args),

    Tenants {
        #[command(subcommand)]
        command: tenants::Command,
    },
}

pub async fn run(context: &Context, command: Command) -> Result<(), Error> {
    match command {
        Command::Login => login::run(context).await,
        Command::Up(args) => up::run(context, args).await,
        Command::Down(args) => down::run(context, args).await,
        Command::Tenants { command } => tenants::run(context, command).await,
    }
}
