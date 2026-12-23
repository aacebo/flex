use crate::error;

#[derive(Debug, clap::Args)]
pub struct Args {
    #[arg(short, long, default_value_t = "compose".to_string(), help = "Project file path, defaults to compose.(yml|yaml)")]
    file: String,
}

pub async fn run(args: Args) -> Result<(), clap::Error> {
    let mut path = std::path::PathBuf::from(args.file);
    let homedir = dirs::home_dir().ok_or_else(|| error(clap::error::ErrorKind::Io, "Home directory could not be found."))?;
    let storage = flex_system::connect(homedir.join(".flex"))
        .await
        .map_err(|err| error(clap::error::ErrorKind::Io, err))?;

    if path.extension().is_none() {
        if tokio::fs::try_exists(format!("{}.yml", path.display())).await? {
            path.add_extension("yml");
        } else if tokio::fs::try_exists(format!("{}.yaml", path.display())).await? {
            path.add_extension("yaml");
        } else {
            return Err(error(clap::error::ErrorKind::ValueValidation, "Project file not found."));
        }
    }

    let workspace = flex_compose::load(path)
        .await
        .map_err(|err| error(clap::error::ErrorKind::ValueValidation, err))?
        .with(flex_a365::A365Extension)
        .with(flex_entra::EntraExtension)
        .with(flex_teams::TeamsExtension);

    let account_id = storage
        .settings()
        .get_value_by_key::<uuid::Uuid>("active_account_id")
        .await
        .map_err(|err| error(clap::error::ErrorKind::Io, err))?;

    let Some(account_id) = account_id else {
        error(
            clap::error::ErrorKind::ValueValidation,
            "Please use `flex login` to add an account",
        )
        .exit();
    };

    workspace
        .down(account_id)
        .await
        .map_err(|err| error(clap::error::ErrorKind::Io, err))?;

    Ok(())
}
