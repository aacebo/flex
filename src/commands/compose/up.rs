use compose::Project;
use config::Config;

#[derive(Debug, clap::Args)]
pub struct Args {
    #[arg(short, long, help = "Project file path, defaults to compose.(yml|yaml)")]
    file: Option<String>,

    #[arg(short, long, num_args = 1.., value_delimiter = ' ', help = "Compose files to include.")]
    include: Vec<String>,
}

pub async fn run(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let mut config_builder = Config::builder()
        .add_source(config::File::with_name("compose").required(false))
        .add_source(config::Environment::default());

    for path in args.include {
        config_builder = config_builder.add_source(config::File::with_name(&path))
    }

    let config = config_builder.build()?;
    let project: Project = config.try_deserialize()?;
    println!("{project:#?}");
    Ok(())
}
