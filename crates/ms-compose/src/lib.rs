mod env;
mod error;
mod manifest;
mod permissions;
mod project;
mod resources;
mod scope;
mod var;

pub use env::*;
pub use error::*;
pub use manifest::*;
pub use permissions::*;
pub use project::*;
pub use resources::*;
pub use scope::*;
pub use var::*;

pub trait Merge {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>>;
}

pub trait Compile {
    type Out;

    fn compile(self, scope: std::sync::Arc<Scope>) -> Result<Self::Out, Box<dyn std::error::Error>>;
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
