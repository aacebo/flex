mod env;
mod manifest;
mod permissions;
mod project;
mod var;

pub use env::*;
pub use manifest::*;
use msx_core::{CoreError, ResourceManifest};
pub use permissions::*;
pub use project::*;
pub use var::*;

pub trait Merge {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>>;
}

pub async fn load(path: std::path::PathBuf) -> Result<Project, Box<dyn std::error::Error>> {
    let data = tokio::fs::read_to_string(path).await?;
    let mut project: Project = serde_yaml::from_str(&data)?;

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

impl Merge for serde_yaml::Value {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self, other) {
            (Self::Mapping(a), Self::Mapping(b)) => {
                for (key, value) in b {
                    if let Some(current) = a.get_mut(&key) {
                        current.merge(value)?;
                    } else {
                        a.insert(key, value);
                    }
                }
            }
            (Self::Sequence(a), Self::Sequence(b)) => a.extend(b),
            (Self::Tagged(a), Self::Tagged(b)) if a.tag == b.tag => a.value.merge(b.value)?,
            (a, b) => *a = b,
        }

        Ok(())
    }
}

impl Merge for serde_json::Value {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        match (self, other) {
            (Self::Object(a), Self::Object(b)) => {
                for (key, value) in b {
                    if let Some(current) = a.get_mut(&key) {
                        current.merge(value)?;
                    } else {
                        a.insert(key, value);
                    }
                }
            }
            (Self::Array(a), Self::Array(b)) => a.extend(b),
            (a, b) => *a = b,
        }

        Ok(())
    }
}

impl Merge for ResourceManifest {
    fn merge(&mut self, other: Self) -> Result<(), Box<dyn std::error::Error>> {
        if self.kind != other.kind {
            return Err(CoreError::from_message("invalid resource type").into());
        }

        self.id = other.id.or(self.id.clone());
        self.name = other.name;
        self.properties.merge(other.properties)?;
        Ok(())
    }
}
