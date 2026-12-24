use flex_core::Context;

use crate::Error;

#[derive(Debug, clap::Args)]
pub struct Args {
    #[arg(short, long, default_value_t = "compose".to_string(), help = "Project file path, defaults to compose.(yml|yaml)")]
    file: String,
}

pub async fn run(context: &Context, args: Args) -> Result<(), Error> {
    let mut path = std::path::PathBuf::from(args.file);

    if path.extension().is_none() {
        if tokio::fs::try_exists(format!("{}.yml", path.display())).await? {
            path.add_extension("yml");
        } else if tokio::fs::try_exists(format!("{}.yaml", path.display())).await? {
            path.add_extension("yaml");
        } else {
            return Err(Error::NotFound("Project file".into()));
        }
    }

    let workspace = flex_compose::load(path)
        .await
        .map_err(Error::Compose)?
        .with(flex_a365::A365Extension)
        .with(flex_entra::EntraExtension)
        .with(flex_teams::TeamsExtension);

    let account_id = context
        .try_get_by_key::<uuid::Uuid>("settings.account.active_id")
        .await
        .map_err(Error::Context)?;

    workspace.down(context, *account_id).await.map_err(Error::Compose)?;
    Ok(())
}
