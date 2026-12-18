mod context;
mod env;
mod manifest;
mod permissions;
mod project;
mod resources;
mod var;

pub use context::*;
pub use env::*;
pub use manifest::*;
pub use permissions::*;
pub use project::*;
pub use resources::*;
pub use var::*;

pub trait Merge {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>>;
}

pub trait Evaluate {
    fn evaluate(&mut self, ctx: &Context) -> Result<(), Box<dyn std::error::Error>>;
}

pub async fn load(path: std::path::PathBuf) -> Result<Project, Box<dyn std::error::Error>> {
    let data = tokio::fs::read(path).await?;
    let mut project: Project = serde_yaml::from_slice(&data)?;

    for pattern in project.manifest.include.clone() {
        for path in glob::glob(&pattern)? {
            let path = path?;
            let data = tokio::fs::read(&path).await?;
            let manifest: Manifest = serde_yaml::from_slice(&data)?;
            project.manifest.merge(manifest)?;
        }
    }

    Ok(project)
}
