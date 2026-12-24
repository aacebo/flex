use crate::Error;

#[derive(Debug, clap::Args)]
pub struct Args {
    #[arg(short, long, default_value_t = "compose".to_string(), help = "Project file path, defaults to compose.(yml|yaml)")]
    file: String,
}

pub async fn run(args: Args) -> Result<(), Error> {
    let mut path = std::path::PathBuf::from(args.file);
    let homedir = dirs::home_dir().ok_or_else(|| Error::NotFound("Home directory".into()))?;
    let storage = flex_system::connect(homedir.join(".flex")).await.map_err(Error::Database)?;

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

    let Some(account_id) = storage
        .settings()
        .get_value_by_key::<String>("account.active_id")
        .await
        .map_err(Error::Database)?
    else {
        return Err(Error::NotFound("Active account".into()));
    };

    let account_id = account_id.parse()?;
    workspace.down(account_id).await.map_err(Error::Compose)?;
    Ok(())
}
