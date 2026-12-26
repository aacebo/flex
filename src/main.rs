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
    let system_storage = match flex_storage::system::connect(homedir.join(".flex").join("system.db")).await {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let active_tenant_id = match system_storage
        .settings()
        .get_value_by_key::<String>("settings.tenants.active_id")
        .await
    {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let active_account_id = match system_storage
        .settings()
        .get_value_by_key::<String>("settings.accounts.active_id")
        .await
    {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    };

    let active_tenant_id: Option<uuid::Uuid> = active_tenant_id.map(|v| match v.parse() {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    });

    let active_account_id: Option<uuid::Uuid> = active_account_id.map(|v| match v.parse() {
        Ok(v) => v,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    });

    let mut context = Context::new()
        .with_key("app.directory", appdir)
        .with_system_storage(system_storage);

    if let Some(tenant_id) = active_tenant_id {
        context = context.with_key("settings.tenants.active_id", tenant_id);
    }

    if let Some(account_id) = active_account_id {
        context = context.with_key("settings.accounts.active_id", account_id);
    }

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
