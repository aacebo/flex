use config::Config;
use schema::Schema;

#[derive(Debug, clap::Args)]
pub struct Args {
    #[arg(short, long, num_args = 1.., value_delimiter = ' ', help = "Compose files to include.")]
    include: Option<Vec<String>>,
}

pub async fn run(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let mut config_builder = Config::builder()
        .add_source(config::File::with_name("compose").required(false))
        .add_source(config::Environment::default());

    if let Some(include) = &args.include {
        for path in include {
            config_builder = config_builder.add_source(config::File::with_name(path.as_str()))
        }
    }

    let config = config_builder.build()?;
    let schema: Schema = config.try_deserialize()?;
    println!("{schema:#?}");
    Ok(())
}
