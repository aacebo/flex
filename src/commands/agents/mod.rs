mod list;

#[derive(Debug, clap::Subcommand)]
#[command(about = "Manage and inspect agents")]
pub enum Command {
    #[command(visible_alias = "ls", about = "List existing agents")]
    List,
}

pub async fn run(cmd: Command) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        Command::List => list::run().await,
    }
}
