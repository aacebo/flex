use clap::Parser;

mod commands;
mod error;

pub use error::*;
use flex_core::Context;
use flex_storage::system::SystemStorageContext;

#[derive(Debug, clap::Parser)]
#[command(version, about, long_about)]
struct Argv {
    #[command(subcommand)]
    command: commands::Command,
}

#[tokio::main]
async fn main() {
    let argv = Argv::parse();
    let homedir = if let Some(v) = dirs::home_dir() {
        v
    } else {
        eprintln!("{}", Error::NotFound("Home directory".into()));
        std::process::exit(1);
    };

    let appdir = homedir.join(".flex");
    let system_storage = match flex_storage::system::connect(homedir.join(".flex")).await {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let active_account_id = match system_storage
        .settings()
        .get_value_by_key::<String>("account.active_id")
        .await
    {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let active_account_id: Option<uuid::Uuid> = active_account_id.map(|v| match v.parse() {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    });

    let context = Context::new()
        .with_key("app.directory", appdir)
        .with_key("settings.account.active_id", active_account_id)
        .with_system_storage(system_storage);

    match commands::run(&context, argv.command).await {
        Ok(()) => {
            std::process::exit(0);
        }
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}
