use clap::CommandFactory;

use flex_core::Context;

use crate::{Argv, Error};

#[derive(Debug, clap::Args)]
pub struct Args {
    #[arg(short, long, default_value_t = ".".to_string(), help = "Project directory path, defaults to current working directory.")]
    project: String,
}

pub async fn run(context: &Context, args: Args) -> Result<(), Error> {
    let path = std::path::PathBuf::from(args.project);

    if !path.is_dir() {
        Argv::command()
            .error(clap::error::ErrorKind::InvalidValue, "project path must be a directory.")
            .exit();
    }

    let project_manifest_path = if tokio::fs::try_exists(path.join("flex.yml")).await? {
        path.join("flex.yml")
    } else if tokio::fs::try_exists(path.join("flex.yaml")).await? {
        path.join("flex.yaml")
    } else {
        return Err(Error::NotFound("project file".into()));
    };

    let workspace = flex_compose::load(project_manifest_path)
        .await
        .map_err(Error::Compose)?
        .with(flex_a365::A365Extension)
        .with(flex_entra::EntraExtension)
        .with(flex_teams::TeamsExtension);

    let tenant_id = context
        .try_get_by_key::<uuid::Uuid>("settings.tenants.active_id")
        .await
        .map_err(Error::Context)?;

    let account_id = context
        .try_get_by_key::<uuid::Uuid>("settings.accounts.active_id")
        .await
        .map_err(Error::Context)?;

    workspace
        .down(context, *tenant_id, *account_id)
        .await
        .map_err(Error::Compose)?;
    Ok(())
}
