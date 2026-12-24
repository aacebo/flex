mod list;

use flex_core::Context;

use crate::Error;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    #[command(visible_alias = "ls", about = "List the tenants you are signed in to")]
    List,
}

pub async fn run(context: &Context, command: Command) -> Result<(), Error> {
    match command {
        Command::List => list::run(context).await,
    }
}
